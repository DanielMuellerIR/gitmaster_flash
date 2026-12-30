//! Lesender Dateivergleich. Nur ein Dateiwechsel oder eine andere Ebene
//! führt neue Git-Aufrufe aus, Scrollen bleibt vollständig im Speicher.
use super::compact::{ACCENT, HEADING};
use gmf_core::changes::Changes;
use ratatui::prelude::*;
use ratatui::widgets::Paragraph;

pub struct Viewer {
    data: Changes,
    file: usize,
    layer: usize,
    de: bool,
    rows: Vec<Line<'static>>,
    width: usize,
}

impl Viewer {
    pub fn new(data: Changes, de: bool) -> Option<Self> {
        if data.files.is_empty() {
            return None;
        }
        let mut view = Self {
            data,
            file: 0,
            layer: 0,
            de,
            rows: Vec::new(),
            width: 0,
        };
        view.load();
        Some(view)
    }

    pub fn change(&mut self, delta: isize, layer: Option<usize>) {
        let index = self
            .file
            .saturating_add_signed(delta)
            .min(self.data.files.len() - 1);
        let mode = layer.unwrap_or(self.layer);
        if index != self.file || mode != self.layer {
            self.file = index;
            self.layer = mode;
            self.load();
        }
    }

    fn load(&mut self) {
        let f = &self.data.files[self.file];
        let key = ["total", "staged", "unstaged"][self.layer];
        let text = if self.layer == 1 && !f.staged || self.layer == 2 && !f.unstaged {
            String::new()
        } else {
            match self.data.preview(self.file, key) {
                Ok(diff) => diff.text,
                Err("large") => if self.de {
                    "! Vorschau zu groß"
                } else {
                    "! Preview too large"
                }
                .into(),
                Err(_) => if self.de {
                    "! Vergleich nicht verfügbar. Mit Esc zurück und N neu einlesen."
                } else {
                    "! Comparison unavailable. Press Esc and refresh with N."
                }
                .into(),
            }
        };
        let empty = if self.de {
            "Keine Unterschiede auf dieser Ebene."
        } else {
            "No changes in this view."
        };
        self.rows = if text.is_empty() {
            vec![Line::from(empty).fg(Color::DarkGray)]
        } else {
            text.split_terminator('\n')
                .map(|line| {
                    let row = Line::from(terminal_text(line));
                    match line.as_bytes().first() {
                        Some(b'+') => row.fg(Color::LightGreen),
                        Some(b'-') => row.fg(Color::LightRed),
                        Some(b'@') => row.fg(HEADING),
                        Some(b'!') => row.fg(ACCENT),
                        _ => row,
                    }
                })
                .collect()
        };
        self.width = self.rows.iter().map(Line::width).max().unwrap_or_default();
    }

    pub fn draw(&self, frame: &mut Frame, area: Rect, y: &mut u16, x: &mut u16) {
        let [title, body] =
            Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);
        let labels = if self.de {
            ["Gesamt", "Vorgemerkt", "Nicht vorgemerkt"]
        } else {
            ["Total", "Staged", "Unstaged"]
        };
        let file = &self.data.files[self.file];
        frame.render_widget(
            Line::from(format!(
                " {}/{}   {}   {}  {}",
                self.file + 1,
                self.data.files.len(),
                labels[self.layer],
                file.code,
                file.name
            ))
            .bold()
            .fg(HEADING),
            title,
        );
        *y = (*y).min(
            self.rows
                .len()
                .saturating_sub(body.height.into())
                .min(65535) as u16,
        );
        *x = (*x).min(self.width.saturating_sub(body.width.into()).min(65535) as u16);
        let lines = self
            .rows
            .iter()
            .skip(usize::from(*y))
            .take(usize::from(body.height))
            .cloned()
            .collect::<Vec<_>>();
        frame.render_widget(Paragraph::new(lines).scroll((0, *x)), body);
    }
}

fn terminal_text(input: &str) -> String {
    let mut output = String::new();
    for c in input.chars() {
        match c {
            '\\' => output.push_str("\\\\"),
            '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' => output.extend(c.escape_default()),
            c if c.is_control() => output.extend(c.escape_default()),
            c => output.push(c),
        }
    }
    output
}

#[test]
fn diff_text_cannot_send_terminal_commands() {
    assert_eq!(terminal_text("+\x1b[2J\tok"), "+\\u{1b}[2J\\tok");
    assert_ne!(terminal_text("\t"), terminal_text("    "));
    assert_ne!(terminal_text("\r"), terminal_text(r"\r"));
}

// Die Auswahl enthält ausschließlich explizit angekreuzte Vormerkungen und
// neu vorgemerkte Dateien dieser Sitzung. Jede Git-Änderung liefert eine
// neue Ansicht zurück. Dabei können sich die Dateinummern verschieben.
pub fn edit(
    term: &mut ratatui::DefaultTerminal,
    data: Changes,
    de: bool,
) -> std::io::Result<String> {
    use super::confirm::{key, prompt};
    use crossterm::event::KeyCode::*;
    use std::collections::BTreeSet;
    let tr = |a, b| if de { a } else { b };
    let Some(mut view) = Viewer::new(data, de) else {
        return Ok(tr("Keine Änderungen", "No changes").into());
    };
    let mut chosen = BTreeSet::<String>::new();
    let mut y = 0;
    let mut x = 0;
    let mut note = "";
    let mut dirty = false;
    loop {
        let f = &view.data.files[view.file];
        term.draw(|frame| {
            let [heading, body, state, footer] = Layout::vertical([
                Constraint::Length(1),
                Constraint::Min(1),
                Constraint::Length(1),
                Constraint::Length(1),
            ])
            .areas(frame.area());
            frame.render_widget(
                Line::from(format!(
                    " {} · {}   {} {}",
                    view.data.name,
                    view.data.branch,
                    chosen.len(),
                    tr("ausgewählt", "selected")
                ))
                .bold()
                .fg(ACCENT),
                heading,
            );
            view.draw(frame, body, &mut y, &mut x);
            let status = if !note.is_empty() {
                note
            } else if view.data.blocked.is_some() {
                tr(
                    "Schreiben gesperrt · Git-Zustand prüfen",
                    "Read only · check Git state",
                )
            } else if chosen.contains(&f.name) {
                tr("[x] Vorgemerkt und ausgewählt", "[x] Staged and selected")
            } else if f.staged {
                tr(
                    "[ ] Vorgemerkt · Leertaste wählt aus",
                    "[ ] Staged · Space selects",
                )
            } else {
                tr("Nicht vorgemerkt · + vormerken", "Unstaged · + stage file")
            };
            frame.render_widget(Line::from(format!(" {status}")).fg(HEADING), state);
            frame.render_widget(
                Line::from(tr(
                    " ←→ Datei · 1/2/3 Diff · +/- Vormerkung · Leertaste Auswahl · C Commit · Esc",
                    " ←→ File · 1/2/3 Diff · +/- Stage · Space Select · C Commit · Esc",
                ))
                .bold(),
                footer,
            );
        })?;
        note = "";
        match key()? {
            Esc | Char('q') => {
                return Ok(if dirty {
                    tr("Vormerkungen aktualisiert", "Staging updated")
                } else {
                    tr("Keine Änderungen übernommen", "No changes applied")
                }
                .into());
            }
            k @ (Left | Right | Char('1'..='3')) => {
                match k {
                    Left => view.change(-1, None),
                    Right => view.change(1, None),
                    Char(c) => view.change(0, Some(c as usize - '1' as usize)),
                    _ => {}
                }
                y = 0;
                x = 0;
            }
            Up => y = y.saturating_sub(1),
            Down => y = y.saturating_add(1),
            PageUp => y = y.saturating_sub(10),
            PageDown => y = y.saturating_add(10),
            Char('h') => x = x.saturating_sub(10),
            Char('l') => x = x.saturating_add(10),
            Char(' ') if f.staged && !chosen.remove(&f.name) => {
                chosen.insert(f.name.clone());
            }
            Char(c @ ('+' | '-')) => {
                let stage = c == '+';
                if stage && !f.unstaged || !stage && !f.staged || view.data.blocked.is_some() {
                    note = tr("Aktion nicht verfügbar", "Action unavailable");
                    continue;
                }
                let layer = if stage { "unstaged" } else { "staged" };
                let Ok(preview) = view.data.preview(view.file, layer) else {
                    note = tr("Vorschau nicht verfügbar", "Preview unavailable");
                    continue;
                };
                let title = if stage && f.staged {
                    tr(
                        "Teilvormerkung durch gesamte Datei ersetzen?",
                        "Replace partial staging with entire file?",
                    )
                } else if stage {
                    tr("Gesamte Datei vormerken?", "Stage entire file?")
                } else {
                    tr(
                        "Vormerkung aufheben? Arbeitsdatei bleibt unverändert.",
                        "Unstage? Working file remains unchanged.",
                    )
                };
                let mut lines = vec![format!(
                    "{} · {} · {}",
                    view.data.name, view.data.branch, f.name
                )];
                lines.extend(preview.text.split_terminator('\n').map(terminal_text));
                if prompt(term, title, &lines, Some(if stage { "+" } else { "-" }), de)?.is_none() {
                    continue;
                }
                let name = f.name.clone();
                let next = match view.data.set_staged(view.file, &preview, stage) {
                    Ok(next) => next,
                    Err(_) => {
                        return Ok(tr(
                            "! Vormerkung prüfen · Git-Stand neu einlesen",
                            "! Check staging · rescan Git status",
                        )
                        .into());
                    }
                };
                if stage {
                    chosen.insert(name.clone());
                } else {
                    chosen.remove(&name);
                }
                dirty = true;
                if next.files.is_empty() {
                    return Ok(tr("Vormerkung aufgehoben", "Unstaged").into());
                }
                let pos = next
                    .files
                    .iter()
                    .position(|v| v.name == name)
                    .unwrap_or_default();
                chosen.retain(|name| next.files.iter().any(|f| f.staged && f.name == *name));
                view.data = next;
                view.file = pos;
                view.layer = if stage { 1 } else { 0 };
                view.load();
                x = 0;
                y = 0;
            }
            Char('c' | 'C') => {
                if view.data.commit_blocked.is_some() {
                    note = tr(
                        "Commit gesperrt · Hooks, Signatur oder Git-Zustand prüfen",
                        "Commit blocked · check hooks, signing or Git state",
                    );
                    continue;
                }
                if chosen.is_empty() {
                    note = tr(
                        "Zuerst vorgemerkte Dateien mit Leertaste auswählen",
                        "Select staged files with Space first",
                    );
                    continue;
                }
                let ids = view
                    .data
                    .files
                    .iter()
                    .enumerate()
                    .filter_map(|(i, f)| (f.staged && chosen.contains(&f.name)).then_some(i))
                    .collect::<Vec<_>>();
                let mut lines = vec![format!("{} · {}", view.data.name, view.data.branch)];
                lines.extend(ids.iter().map(|i| view.data.files[*i].name.clone()));
                let Some(message) = prompt(
                    term,
                    tr(
                        "Nur ausgewählte Vormerkungen",
                        "Only selected staged versions",
                    ),
                    &lines,
                    None,
                    de,
                )?
                else {
                    continue;
                };
                lines.push(String::new());
                lines.push(message.clone());
                if prompt(
                    term,
                    tr("Lokal committen?", "Commit locally?"),
                    &lines,
                    Some("commit"),
                    de,
                )?
                .is_none()
                {
                    continue;
                }
                return Ok(match view.data.commit(&ids, &message) {
                    Ok(oid) => format!("Commit · {oid}"),
                    Err("uncertain") => tr(
                        "! Ausgang unklar · git log -1 und git status prüfen",
                        "! Outcome uncertain · check git log -1 and git status",
                    )
                    .into(),
                    Err(_) => tr(
                        "! Commit gestoppt · Zustand und Git-Identität prüfen",
                        "! Commit stopped · check state and Git identity",
                    )
                    .into(),
                });
            }
            _ => {}
        }
    }
}
