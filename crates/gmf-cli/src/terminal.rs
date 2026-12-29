//! Interaktiver Lesemodus. Die Leertaste öffnet eine durchsuchbare Liste mit Erklärungen.
use super::compact::{self, ACCENT, Grid, HEADING};
use super::{Args, Config, View, comparison, matches_view, state};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use gmf_core::Snapshot;
use ratatui::prelude::*;
use ratatui::widgets::{
    Block, Clear, List, ListItem, ListState, Paragraph, Row, Table, TableState,
};
use std::io;

#[derive(Clone, Copy)]
enum Action {
    Compare,
    Filter(View),
    Layout,
    Help,
    Preview,
    Refresh,
    Details,
    Search,
    Quit,
}

fn actions(de: bool) -> Vec<(Action, &'static str, &'static str)> {
    use Action::*;
    use View::*;
    if de {
        vec![
            (
                Action::Layout,
                "Kompaktansicht umschalten · M",
                "Zwischen Spalten und Tabelle wechseln",
            ),
            (
                Help,
                "Hilfe und Symbole · ?",
                "Statusmarken und Tastenkürzel nachschlagen",
            ),
            (
                Preview,
                "GitHub-Vorschau · V",
                "Ausgehende Commits und Dateien lokal prüfen",
            ),
            (Search, "Suchen", "Nach Repository oder Branch filtern"),
            (
                Compare,
                "Dateivergleich · A",
                "Diff der vorgemerkten und übrigen Änderungen lesen",
            ),
            (
                Filter(Publish),
                "GitHub · Ausstehend",
                "Offene Veröffentlichungen prüfen, kein Push",
            ),
            (
                Filter(Changes),
                "Änderungen",
                "Geänderte Dateien, Vorgänge und Stashes",
            ),
            (
                Filter(Stash),
                "Stashes",
                "Repos mit zwischengespeicherten Änderungen",
            ),
            (
                Filter(Access),
                "Prüfprobleme",
                "Fehlende oder unsichere Messungen",
            ),
            (Filter(Github), "Mit GitHub", "Repos mit einem GitHub-Ziel"),
            (
                Filter(All),
                "Alle Repositories",
                "Suche und Filter zurücksetzen",
            ),
            (Details, "Details", "Dateien, Branches und Remotes anzeigen"),
            (
                Refresh,
                "Neu einlesen",
                "Ordner lokal prüfen, kein Fetch oder Push",
            ),
            (Quit, "Beenden", "Zur Shell zurückkehren"),
        ]
    } else {
        vec![
            (
                Action::Layout,
                "Toggle compact view · M",
                "Switch between columns and the table",
            ),
            (
                Help,
                "Help and symbols · ?",
                "Look up status symbols and shortcuts",
            ),
            (
                Preview,
                "GitHub preview · V",
                "Inspect outgoing commits and files locally",
            ),
            (Search, "Search", "Filter by repository or branch"),
            (
                Compare,
                "Compare files · A",
                "Read the diff of staged and unstaged changes",
            ),
            (
                Filter(Publish),
                "GitHub · Pending",
                "Review pending publications without pushing",
            ),
            (
                Filter(Changes),
                "Changes",
                "Changed files, operations and stashes",
            ),
            (
                Filter(Stash),
                "Stashes",
                "Repositories with shelved changes",
            ),
            (
                Filter(Access),
                "Inspection issues",
                "Missing or unreliable measurements",
            ),
            (
                Filter(Github),
                "On GitHub",
                "Repositories with a GitHub remote",
            ),
            (Filter(All), "All repositories", "Reset filters and search"),
            (Details, "Details", "Show files, branches and remotes"),
            (
                Refresh,
                "Refresh",
                "Scan the folder locally without fetching or pushing",
            ),
            (Quit, "Quit", "Return to the shell"),
        ]
    }
}

#[derive(PartialEq)]
enum Mode {
    Comparison,
    Browse,
    Search,
    Palette,
    Info,
    Details,
}

pub fn run(args: Args, data: Snapshot, de: bool, compact: bool) -> io::Result<()> {
    let mut term = ratatui::try_init()?;
    let result = interact(&mut term, args, data, de, compact);
    ratatui::try_restore()?;
    result
}

fn interact(
    term: &mut ratatui::DefaultTerminal,
    mut args: Args,
    mut data: Snapshot,
    de: bool,
    mut compact: bool,
) -> io::Result<()> {
    let tr = |a, b| if de { a } else { b };
    data.repos.sort_by_key(compact::priority);
    let catalog = actions(de);
    let mut mode = Mode::Browse;
    let mut selected = 0usize;
    let mut table_state = TableState::default();
    let mut cursor = 0usize;
    let mut offset = 0u16;
    let mut horizontal = 0u16;
    let mut info: Vec<String> = Vec::new();
    let mut viewer: Option<super::diff::Viewer> = None;
    let mut search = String::new();
    let mut action_query = String::new();
    let mut notice = "";
    let highlight = Style::new()
        .bg(Color::Rgb(77, 42, 37))
        .fg(Color::Rgb(255, 215, 196))
        .bold();
    loop {
        let needle = search.to_lowercase();
        let path_filter = args.filter.to_lowercase();
        let visible = |r: &&gmf_core::Repo| {
            matches_view(r, args.view)
                && r.name.to_lowercase().contains(&path_filter)
                && format!("{} {}", r.name, r.branch)
                    .to_lowercase()
                    .contains(&needle)
        };
        let indices: Vec<_> = data.repos.iter().filter(visible).collect();
        selected = selected.min(indices.len().saturating_sub(1));
        let current = indices.get(selected);
        let mut commands: Vec<_> = catalog
            .iter()
            .filter(|(cmd, name, hint)| {
                (!matches!(cmd, Action::Details) || current.is_some())
                    && (!matches!(cmd, Action::Preview) || current.is_some_and(|r| r.publish))
                    && (!matches!(cmd, Action::Compare)
                        || current.is_some_and(|r| !r.files.is_empty()))
                    && action_query.split_whitespace().all(|word| {
                        format!("{name} {hint}")
                            .to_lowercase()
                            .contains(&word.to_lowercase())
                    })
            })
            .collect();
        // Ein Treffer im Aktionsnamen hat Vorrang vor einem Hinweis im Erklärungstext.
        commands.sort_by_key(|(_, name, _)| {
            !name.to_lowercase().contains(&action_query.to_lowercase())
        });
        cursor = cursor.min(commands.len().saturating_sub(1));
        let title = catalog
            .iter()
            .find_map(|(cmd, name, _)| match cmd {
                Action::Filter(v) if *v == args.view => Some(*name),
                _ => None,
            })
            .unwrap_or_default();
        let mut grid = Grid::default();
        let mut table_page = 1;
        term.draw(|frame| {
            let area = frame.area();
            let summary = compact
                && !matches!(mode, Mode::Details | Mode::Info | Mode::Comparison)
                && area.height >= 6;
            let [header, content, context, footer] = Layout::vertical([
                Constraint::Length(if area.height > 8 { 2 } else { 1 }),
                Constraint::Min(1),
                Constraint::Length(if summary { 1 } else { 0 }),
                Constraint::Length(1),
            ])
            .areas(area);
            grid = Grid::new(indices.len(), content.width.into(), content.height.into());
            table_page = usize::from(content.height.saturating_sub(1)).max(1);
            let layout = if compact {
                tr("Kompakt", "Compact")
            } else {
                tr("Tabelle", "Table")
            };
            let banner = Line::from(vec![
                Span::styled(" Gitmaster Flash  ", Style::new().fg(ACCENT).bold()),
                Span::styled(
                    format!("{layout}  ·  {title}  "),
                    Style::new().fg(HEADING).bold(),
                ),
                Span::raw(format!(
                    "{}/{}  ·  {}  ·  {} ms",
                    indices.len(),
                    data.repos.len(),
                    data.root,
                    data.elapsed_ms
                )),
            ]);
            frame.render_widget(banner, header);
            if summary && let Some(r) = current {
                let info = format!(
                    "  {}   {}   Sync {}   GitHub {}",
                    compact::shorten(&r.branch, 18),
                    state(r, de),
                    comparison(r, |m| m.sync, false, de),
                    comparison(r, |m| m.public, true, de)
                );
                let label = compact::shorten(
                    &r.name,
                    usize::from(area.width)
                        .saturating_sub(Line::from(info.as_str()).width() + 1)
                        .max(16),
                );
                frame.render_widget(
                    Line::from(vec![
                        Span::styled(format!(" {label}"), Style::new().fg(HEADING).bold()),
                        Span::raw(info),
                    ]),
                    context,
                );
            }
            if let Some(view) = &viewer
                && mode == Mode::Comparison
            {
                view.draw(frame, content, &mut offset, &mut horizontal);
            } else if mode == Mode::Info {
                let lines: Vec<Line> = info
                    .iter()
                    .enumerate()
                    .map(|(i, line)| {
                        let text = Line::from(line.as_str());
                        if i == 0 {
                            text.bold().fg(HEADING)
                        } else if line.starts_with('!') {
                            text.fg(ACCENT)
                        } else {
                            text
                        }
                    })
                    .collect();
                offset =
                    offset.min(info.len().saturating_sub(content.height.into()).min(65535) as u16);
                let width = lines.iter().map(Line::width).max().unwrap_or_default();
                horizontal =
                    horizontal.min(width.saturating_sub(content.width.into()).min(65535) as u16);
                frame.render_widget(Paragraph::new(lines).scroll((offset, horizontal)), content);
            } else if mode == Mode::Details
                && let Some(r) = current
            {
                let mut lines = vec![
                    Line::from(format!("{}   {}   {}", r.name, r.branch, state(r, de)))
                        .bold()
                        .fg(ACCENT),
                ];
                lines.push(Line::from(" Remotes").fg(HEADING).bold());
                for m in &r.remotes {
                    lines.push(Line::from(format!(
                        " {}   {}",
                        m.name,
                        comparison(r, |x| x.name == m.name, m.public, de)
                    )));
                }
                lines.push(Line::from(tr(" Dateien", " Files")).fg(HEADING).bold());
                for (code, name) in &r.files {
                    lines.push(Line::from(format!(" {code}   {name}")));
                }
                lines.push(Line::from(" Branches").fg(HEADING).bold());
                for (name, oid, date, _) in &r.branches {
                    lines.push(Line::from(format!(" {oid}   {date}   {name}")));
                }
                offset = offset
                    .min((lines.len().saturating_sub(content.height as usize)).min(65535) as u16);
                let width = lines.iter().map(Line::width).max().unwrap_or_default();
                horizontal =
                    horizontal.min(width.saturating_sub(content.width.into()).min(65535) as u16);
                frame.render_widget(Paragraph::new(lines).scroll((offset, horizontal)), content);
            } else if indices.is_empty() {
                frame.render_widget(
                    Paragraph::new(tr(
                        " Keine Treffer · Esc zeigt alle Repos",
                        " No results · Esc shows all repos",
                    )),
                    content,
                );
            } else if compact {
                grid.draw(frame, content, &indices, selected, highlight);
            } else {
                let rows = indices.iter().map(|r| {
                    Row::new([
                        format!("{}{}", if r.access { "! " } else { "" }, r.name),
                        r.branch.clone(),
                        state(r, de),
                        comparison(r, |m| m.sync, false, de),
                        comparison(r, |m| m.public, true, de),
                    ])
                });
                let widths = [
                    Constraint::Fill(3),
                    Constraint::Fill(2),
                    Constraint::Fill(2),
                    Constraint::Length(9),
                    Constraint::Length(9),
                ];
                let table = Table::new(rows, widths)
                    .header(
                        Row::new([
                            "Repository",
                            "Branch",
                            tr("Lokal", "Local"),
                            "Sync",
                            "GitHub",
                        ])
                        .fg(HEADING)
                        .bold(),
                    )
                    .row_highlight_style(highlight)
                    .highlight_symbol("▍ ");
                table_state.select(Some(selected));
                frame.render_stateful_widget(table, content, &mut table_state);
            }
            let footer_text = match mode {
                Mode::Comparison => Line::from(tr(
                    " ←→ Datei  1 Gesamt  2 Vorgemerkt  3 Übrige  ↑↓ Scrollen  Esc Zurück",
                    " ←→ File  1 Total  2 Staged  3 Unstaged  ↑↓ Scroll  Esc Back",
                )),
                Mode::Details if current.is_some_and(|r| !r.files.is_empty()) => Line::from(tr(
                    " A Dateivergleich   ↑↓ ←→ Scrollen   Esc Zurück",
                    " A Compare files   ↑↓ ←→ Scroll   Esc Back",
                )),
                Mode::Search => Line::from(format!(" / {search}▏   ↵ OK   Esc")),
                Mode::Info | Mode::Details => Line::from(tr(
                    " ↑↓ ←→ Scrollen   Esc Zurück",
                    " ↑↓ ←→ Scroll   Esc Back",
                )),
                Mode::Palette => Line::from(tr(
                    " Tippen zum Suchen   ↑↓ Auswahl   ↵ Öffnen   Esc Zurück",
                    " Type to search   ↑↓ Select   ↵ Open   Esc Back",
                )),
                Mode::Browse if !notice.is_empty() => Line::from(notice),
                Mode::Browse => {
                    let mut spans = vec![Span::raw(" ")];
                    let mut shortcut = |key, meaning| {
                        spans.push(Span::styled(key, Style::new().fg(HEADING).bold()));
                        spans.push(Span::raw(format!(" {meaning}   ")));
                    };
                    shortcut(
                        "M",
                        if compact {
                            tr("Tabelle", "Table")
                        } else {
                            tr("Kompakt", "Compact")
                        },
                    );
                    if args.view == View::Publish {
                        shortcut("V", tr("Vorschau", "Preview"));
                    }
                    shortcut(tr("Leertaste", "Space"), tr("Aktionen", "Actions"));
                    if args.view == View::Publish {
                        shortcut("Esc", tr("Alle", "All"));
                    } else {
                        shortcut("/", tr("Suchen", "Search"));
                        shortcut("↵", "Details");
                        shortcut("?", tr("Hilfe", "Help"));
                        shortcut("Q", tr("Ende", "Quit"));
                    }
                    spans.push(Span::raw(search.as_str()));
                    Line::from(spans)
                }
            };
            frame.render_widget(
                Paragraph::new(footer_text)
                    .bg(Color::Rgb(45, 48, 53))
                    .fg(Color::Rgb(241, 232, 219)),
                footer,
            );
            if mode == Mode::Palette {
                let area = area.inner(Margin::new(2, 1));
                let w = area.width.min(78);
                let h = area.height.min(23);
                let pane = Rect::new(area.x + (area.width - w) / 2, area.y, w, h);
                frame.render_widget(Clear, pane);
                let items = commands.iter().map(|(_, label, hint)| {
                    ListItem::new(vec![Line::from(*label).bold(), Line::from(*hint)])
                });
                let block = Block::bordered()
                    .border_style(Style::new().fg(HEADING))
                    .title(format!(
                        " {}   / {action_query}▏ ",
                        tr("Aktionen", "Actions")
                    ));
                if commands.is_empty() {
                    frame.render_widget(
                        Paragraph::new(tr(" Keine passende Aktion", " No matching action"))
                            .block(block),
                        pane,
                    );
                    return;
                }
                let list = List::new(items)
                    .block(block)
                    .highlight_style(highlight)
                    .highlight_symbol("› ");
                frame.render_stateful_widget(
                    list,
                    pane,
                    &mut ListState::default().with_selected(Some(cursor)),
                );
            }
        })?;
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind == KeyEventKind::Release {
            continue;
        }
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            break;
        }
        notice = "";
        let mut action = None;
        use KeyCode::*;
        match mode {
            Mode::Palette => match key.code {
                Esc => mode = Mode::Browse,
                Up => cursor = cursor.saturating_sub(1),
                Down => cursor += 1,
                Enter => action = commands.get(cursor).map(|v| v.0),
                Char(c) => {
                    action_query.push(c);
                    cursor = 0;
                }
                Backspace => {
                    action_query.pop();
                    cursor = 0;
                }
                _ => {}
            },
            Mode::Search => match key.code {
                Esc => {
                    search.clear();
                    mode = Mode::Browse;
                }
                Enter => mode = Mode::Browse,
                Backspace => {
                    search.pop();
                    selected = 0;
                }
                Char(c) => {
                    search.push(c);
                    selected = 0;
                }
                _ => {}
            },
            Mode::Info | Mode::Details | Mode::Comparison => match key.code {
                Char('a' | 'A')
                    if mode == Mode::Details && current.is_some_and(|r| !r.files.is_empty()) =>
                {
                    action = Some(Action::Compare)
                }
                Esc | Enter | Char('q') if mode == Mode::Comparison => {
                    viewer = None;
                    mode = Mode::Browse;
                }
                Left | Right | Char('1'..='3') if mode == Mode::Comparison => {
                    if let Some(view) = &mut viewer {
                        match key.code {
                            Left => view.change(-1, None),
                            Right => view.change(1, None),
                            Char(c) => view.change(0, Some(c as usize - '1' as usize)),
                            _ => {}
                        }
                        offset = 0;
                        horizontal = 0;
                    }
                }
                Char('h') if mode == Mode::Comparison => horizontal = horizontal.saturating_sub(12),
                Char('l') if mode == Mode::Comparison => horizontal = horizontal.saturating_add(12),
                Esc | Enter | Char('q') => mode = Mode::Browse,
                Up => offset = offset.saturating_sub(1),
                Down => offset = offset.saturating_add(1),
                PageUp => offset = offset.saturating_sub(10),
                PageDown => offset = offset.saturating_add(10),
                Left => horizontal = horizontal.saturating_sub(10),
                Right => horizontal = horizontal.saturating_add(10),
                _ => {}
            },
            Mode::Browse => match key.code {
                Char('a' | 'A') if current.is_some_and(|r| !r.files.is_empty()) => {
                    action = Some(Action::Compare)
                }
                Char('?') => action = Some(Action::Help),
                Char('v' | 'V') if current.is_some_and(|r| r.publish) => {
                    action = Some(Action::Preview)
                }
                Char(' ') => {
                    mode = Mode::Palette;
                    action_query.clear();
                    cursor = 0;
                }
                Char('m' | 'M') => action = Some(Action::Layout),
                Char('n' | 'N') => action = Some(Action::Refresh),
                Char('g' | 'G') => action = Some(Action::Filter(View::Publish)),
                Home => selected = 0,
                End => selected = indices.len().saturating_sub(1),
                Left if compact && selected >= grid.rows => selected -= grid.rows,
                Right if compact && selected + grid.rows < indices.len() => selected += grid.rows,
                PageUp => {
                    selected = selected.saturating_sub(if compact { grid.page } else { table_page })
                }
                PageDown => selected += if compact { grid.page } else { table_page },
                Char('/') => action = Some(Action::Search),
                Char('q' | 'Q') => break,
                Esc => action = Some(Action::Filter(View::All)),
                Up => selected = selected.saturating_sub(1),
                Down => selected += 1,
                Enter if current.is_some() => action = Some(Action::Details),
                _ => {}
            },
        }
        let Some(command) = action else { continue };
        mode = Mode::Browse;
        match command {
            Action::Compare => {
                viewer = current
                    .and_then(|row| data.repos.iter().position(|r| std::ptr::eq(r, *row)))
                    .and_then(|index| data.changes(index).ok())
                    .and_then(|changes| super::diff::Viewer::new(changes, de));
                if viewer.is_some() {
                    mode = Mode::Comparison;
                    offset = 0;
                    horizontal = 0;
                } else {
                    notice = tr(
                        " Keine Dateien verfügbar · N Neu einlesen",
                        " No files available · N Refresh",
                    );
                }
            }
            Action::Layout => compact = !compact,
            Action::Help => {
                info = if de {
                    vec![
                        " Tasten und Symbole",
                        "",
                        " M     Spaltenansicht und Tabelle wechseln",
                        " ↑↓    Repo wählen     ←→  Spalte wechseln",
                        " Home / Ende     Erstes und letztes Repo     Bild ↑↓  Blättern",
                        " ↵     Details         /   Repo oder Branch suchen",
                        " A     Dateivergleich  1/2/3 Ebenen    H/L  Seitlich scrollen",
                        " G     GitHub ausstehend     V   Lokale Vorschau",
                        " N     Neu einlesen    Esc Zurück     Q  Beenden",
                        "",
                        " ✔   Sauber und synchron      ●  Lokale Änderungen",
                        " ⚠   Konflikt                 ↻  Git-Vorgang",
                        " ⚑   Stash                    O  Submodul prüfen",
                        " ↑↓  Voraus / zurück          ⇅  Verzweigte Historie",
                        " G   GitHub ausstehend        ?  Kein Sync-Vergleich",
                        " ✘   Prüfung fehlgeschlagen",
                    ]
                } else {
                    vec![
                        " Shortcuts and symbols",
                        "",
                        " M     Toggle columns and table",
                        " ↑↓    Select repository     ←→  Change column",
                        " Home / End    First and last repo    Page ↑↓  Change page",
                        " ↵     Details         /   Search repository or branch",
                        " A     File diff       1/2/3 Layers    H/L  Scroll sideways",
                        " G     Pending on GitHub     V   Local preview",
                        " N     Refresh         Esc Back    Q Quit",
                        "",
                        " ✔   Clean and in sync        ●  Local changes",
                        " ⚠   Conflict                 ↻  Git operation",
                        " ⚑   Stash                    O  Review submodule",
                        " ↑↓  Ahead / behind           ⇅  Divergent history",
                        " G   Pending on GitHub        ?  No sync comparison",
                        " ✘   Inspection failed",
                    ]
                }
                .into_iter()
                .map(String::from)
                .collect();
                mode = Mode::Info;
                offset = 0;
                horizontal = 0;
            }
            Action::Preview => {
                if let Some(row) = current
                    && let Some(index) = data.repos.iter().position(|r| r.name == row.name)
                {
                    info = vec![tr(" GitHub-Vorschau · lokal", " GitHub preview · local").into()];
                    match data.publication(&[index]) {
                        Ok(batch) => {
                            info.extend(super::publication::lines(&batch.entries()[0], de))
                        }
                        Err(_) => {
                            info.push(tr("! Vorschau fehlgeschlagen", "! Preview failed").into())
                        }
                    }
                    mode = Mode::Info;
                    offset = 0;
                    horizontal = 0;
                }
            }
            Action::Search => mode = Mode::Search,
            Action::Filter(view) => {
                args.view = view;
                args.filter.clear();
                search.clear();
                selected = 0;
            }
            Action::Details => {
                mode = Mode::Details;
                offset = 0;
                horizontal = 0;
            }
            Action::Quit => break,
            Action::Refresh => {
                let name = current.map(|r| r.name.clone());
                term.draw(|frame| {
                    frame.render_widget(
                        Paragraph::new(tr("Lese Ordner…", "Reading folder…")),
                        frame.area(),
                    )
                })?;
                match Config::load().and_then(|cfg| gmf_core::scan(&args.root, &cfg, |_| {})) {
                    Ok(next) => {
                        data = next;
                        data.repos.sort_by_key(compact::priority);
                        selected = data
                            .repos
                            .iter()
                            .filter(visible)
                            .position(|r| Some(&r.name) == name.as_ref())
                            .unwrap_or_default();
                    }
                    Err(_) => {
                        notice = tr("Fehler · voriger Stand", "Failed · showing previous scan")
                    }
                }
            }
        }
    }
    Ok(())
}
