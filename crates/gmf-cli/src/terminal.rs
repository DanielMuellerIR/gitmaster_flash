//! Interaktiver Lesemodus. Die Leertaste öffnet eine durchsuchbare Liste mit Erklärungen.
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
    Filter(View),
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
            (Search, "Suchen", "Nach Repository oder Branch filtern"),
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
            (Search, "Search", "Filter by repository or branch"),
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
    Browse,
    Search,
    Palette,
    Details,
}

pub fn run(args: Args, data: Snapshot, de: bool) -> io::Result<()> {
    let mut term = ratatui::try_init()?;
    let result = interact(&mut term, args, data, de);
    ratatui::try_restore()?;
    result
}

fn interact(
    term: &mut ratatui::DefaultTerminal,
    mut args: Args,
    mut data: Snapshot,
    de: bool,
) -> io::Result<()> {
    let tr = |a, b| if de { a } else { b };
    let catalog = actions(de);
    let mut mode = Mode::Browse;
    let mut selected = 0usize;
    let mut cursor = 0usize;
    let mut offset = 0u16;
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
        term.draw(|frame| {
            let area = frame.area();
            let [header, content, footer] = Layout::vertical([
                Constraint::Length(2),
                Constraint::Min(1),
                Constraint::Length(1),
            ])
            .areas(area);
            let banner = format!(
                " Gitmaster Flash   /   {}   ·   {title}   {}/{}   {} ms",
                data.root,
                indices.len(),
                data.repos.len(),
                data.elapsed_ms
            );
            frame.render_widget(
                Paragraph::new(banner).bold().fg(Color::Rgb(255, 145, 122)),
                header,
            );
            if mode == Mode::Details
                && let Some(r) = current
            {
                let mut lines = vec![
                    Line::from(format!("{}   {}   {}", r.name, r.branch, state(r, de))).bold(),
                ];
                lines.push(Line::from(" Remotes").yellow());
                for m in &r.remotes {
                    lines.push(Line::from(format!(
                        " {}   {}",
                        m.name,
                        comparison(r, |x| x.name == m.name, m.public, de)
                    )));
                }
                lines.push(Line::from(tr(" Dateien", " Files")).yellow());
                for (code, name) in &r.files {
                    lines.push(Line::from(format!(" {code}   {name}")));
                }
                lines.push(Line::from(" Branches").yellow());
                for (name, oid, date, _) in &r.branches {
                    lines.push(Line::from(format!(" {oid}   {date}   {name}")));
                }
                offset = offset
                    .min((lines.len().saturating_sub(content.height as usize)).min(65535) as u16);
                frame.render_widget(Paragraph::new(lines).scroll((offset, 0)), content);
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
                        .bold(),
                    )
                    .row_highlight_style(highlight)
                    .highlight_symbol("▍ ");
                frame.render_stateful_widget(
                    table,
                    content,
                    &mut TableState::new().with_selected(Some(selected)),
                );
            }
            let hint = match mode {
                Mode::Search => format!(" / {search}▏   ↵ OK   Esc"),
                Mode::Details => tr(" ↑↓ Scrollen   Esc Zurück", " ↑↓ Scroll   Esc Back").into(),
                _ if !notice.is_empty() => notice.into(),
                _ => format!(
                    " {}   {}",
                    tr(
                        "Leertaste Aktionen   / Suchen   ↵ Details   Q Ende",
                        "Space Actions   / Search   ↵ Details   Q Quit"
                    ),
                    search
                ),
            };
            frame.render_widget(Paragraph::new(hint).reversed(), footer);
            if mode == Mode::Palette {
                let area = area.inner(Margin::new(2, 1));
                let w = area.width.min(78);
                let h = area.height.min(23);
                let pane = Rect::new(area.x + (area.width - w) / 2, area.y, w, h);
                frame.render_widget(Clear, pane);
                let items = commands.iter().map(|(_, label, hint)| {
                    ListItem::new(vec![Line::from(*label).bold(), Line::from(*hint)])
                });
                let block = Block::bordered().title(format!(
                    " {}   / {action_query}▏ ",
                    tr("Aktionen", "Actions")
                ));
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
            Mode::Details => match key.code {
                Esc | Enter | Char('q') => mode = Mode::Browse,
                Up => offset = offset.saturating_sub(1),
                Down => offset = offset.saturating_add(1),
                _ => {}
            },
            Mode::Browse => match key.code {
                Char(' ' | '?') => {
                    mode = Mode::Palette;
                    action_query.clear();
                    cursor = 0;
                }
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
