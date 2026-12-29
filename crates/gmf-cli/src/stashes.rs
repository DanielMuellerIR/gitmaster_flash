//! Ansicht und Auswahl ganzer Stashes. Die Reihenfolge und der Text der
//! Bestätigung stammen aus demselben geprüften Plan wie in der Desktop-App.
use super::{
    compact::{ACCENT, HEADING},
    confirm,
};
use crossterm::event::KeyCode::*;
use gmf_core::stash::{Shelf, message};
use ratatui::{
    prelude::*,
    widgets::{List, ListState, Paragraph},
};
use std::{collections::BTreeSet, io};

pub fn run(
    term: &mut ratatui::DefaultTerminal,
    shelf: &Shelf,
    de: bool,
) -> io::Result<Option<String>> {
    let tr = |a: &'static str, b: &'static str| if de { a } else { b };
    let mut files = vec![];
    for (i, e) in shelf.entries.iter().enumerate() {
        // Auch ein leerer Stash bleibt für eine ausdrücklich bestätigte Löschung erreichbar.
        for j in 0..e.files.len().max(1) {
            files.push((i, j));
        }
    }
    if files.is_empty() {
        return Ok(Some(
            tr("Keine Stashes mehr vorhanden.", "No stashes left.").into(),
        ));
    }
    let mut state = ListState::default();
    let mut picked = BTreeSet::new();
    let (mut pos, mut y, mut x) = (0usize, 0u16, 0u16);
    let mut cached = None;
    let mut diff = vec![];
    loop {
        let (i, j) = files[pos];
        let entry = &shelf.entries[i];
        if cached != Some(pos) {
            y = 0;
            x = 0;
            cached = Some(pos);
            let lines = if entry.files.is_empty() {
                vec![tr("Keine Dateien", "No files").into()]
            } else {
                shelf.diff(i, j, de).unwrap_or_else(|_| {
                    vec![tr("Vorschau nicht verfügbar", "Preview unavailable").into()]
                })
            };
            diff = lines
                .into_iter()
                .map(|text| {
                    let color = match text.as_bytes().first() {
                        Some(b'+') => Color::Green,
                        Some(b'-') => Color::Red,
                        Some(b'@') => HEADING,
                        _ => Color::Reset,
                    };
                    Line::from(text).fg(color)
                })
                .collect::<Vec<_>>();
        }
        term.draw(|frame| {
            let [header, subject, content, tips, actions] = Layout::vertical([
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Min(1),
                Constraint::Length(1),
                Constraint::Length(1),
            ])
            .areas(frame.area());
            let [patch, sidebar] =
                Layout::horizontal([Constraint::Percentage(63), Constraint::Percentage(37)])
                    .areas(content);
            frame.render_widget(
                Line::from(format!(
                    " Stashes · {} · {} · {} / {}   {}",
                    shelf.name,
                    shelf.branch,
                    pos + 1,
                    files.len(),
                    entry.selector
                ))
                .fg(HEADING)
                .bold(),
                header,
            );
            frame.render_widget(
                Line::from(format!(" {}  {}", &entry.oid[..8], entry.subject)).fg(ACCENT),
                subject,
            );
            y = y.min(diff.len().saturating_sub(patch.height.into()).min(65535) as u16);
            frame.render_widget(Paragraph::new(diff.clone()).scroll((y, x)), patch);
            let rows = files.iter().map(|&(n, f)| {
                let stash = &shelf.entries[n];
                let mark = if picked.contains(&n) { "×" } else { " " };
                let path = stash.files.get(f).map_or("—", |file| file.path.as_str());
                format!("[{mark}] #{n}  {path}")
            });
            state.select(Some(pos));
            frame.render_stateful_widget(
                List::new(rows).highlight_style(Style::new().fg(HEADING).bold().reversed()),
                sidebar,
                &mut state,
            );
            frame.render_widget(
                Line::from(tr(
                    " ↑↓ Datei   Bild ↑↓ Diff   ←→ Spalten   Leertaste Stash wählen   Esc zurück",
                    " ↑↓ File   PgUp/Dn Diff   ←→ Columns   Space select stash   Esc back",
                )),
                tips,
            );
            let action = tr(
                "A Anwenden & behalten   P Anwenden & löschen   D Nur löschen",
                "A Apply & keep   P Apply & delete   D Delete only",
            );
            frame.render_widget(
                Line::from(format!(
                    " {} {} · {action}",
                    picked.len(),
                    tr("gewählt", "selected")
                ))
                .fg(ACCENT)
                .bold(),
                actions,
            );
        })?;
        match confirm::key()? {
            Esc | Char('q') => return Ok(None),
            Up => pos = pos.saturating_sub(1),
            Down => pos = (pos + 1).min(files.len() - 1),
            Left => x = x.saturating_sub(10),
            Right => x = x.saturating_add(10),
            PageUp => y = y.saturating_sub(10),
            PageDown => y = y.saturating_add(10),
            Char(' ') if picked.contains(&i) => {
                picked.remove(&i);
            }
            Char(' ') => {
                picked.insert(i);
            }
            Char(key @ ('a' | 'A' | 'p' | 'P' | 'd' | 'D')) => {
                if picked.is_empty() {
                    confirm::report(
                        term,
                        "Stashes",
                        &[tr(
                            "Zuerst mit der Leertaste einen ganzen Stash auswählen.",
                            "Select an entire stash with Space first.",
                        )
                        .into()],
                        de,
                    )?;
                    continue;
                }
                let mode = match key.to_ascii_lowercase() {
                    'a' => "apply",
                    'p' => "pop",
                    _ => "drop",
                };
                let plan = match shelf.prepare(mode, &picked.iter().copied().collect::<Vec<_>>()) {
                    Ok(p) => p,
                    Err(error) => {
                        confirm::report(term, "Stashes", &[message(error, de).into()], de)?;
                        continue;
                    }
                };
                if confirm::prompt(term, "Stashes", &plan.confirmation(de), Some(mode), de)?
                    .is_some()
                {
                    let result = plan.execute();
                    return Ok(Some(format!(
                        "{} · {mode} · {} / {} · {}",
                        shelf.name,
                        result.completed,
                        picked.len(),
                        result.report(de)
                    )));
                }
            }
            _ => {}
        }
    }
}
