//! Terminal-Freigaben werden ausschließlich aus einer sichtbaren Vorschau
//! erzeugt. Die Eingabeaufforderung hat keinen zustimmenden Standardwert.
use super::compact::{ACCENT, HEADING};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::prelude::*;
use ratatui::widgets::Paragraph;
use std::io;

pub fn key() -> io::Result<KeyCode> {
    loop {
        if let Event::Key(k) = event::read()?
            && k.kind == KeyEventKind::Press
        {
            if k.modifiers.contains(KeyModifiers::CONTROL) {
                return Ok(KeyCode::Esc);
            }
            return Ok(k.code);
        }
    }
}

pub fn input(
    term: &mut ratatui::DefaultTerminal,
    title: &str,
    lines: &[String],
    hint: &str,
    de: bool,
) -> io::Result<Option<String>> {
    read(term, title, lines, None, Some(hint), de)
}
pub fn prompt(
    term: &mut ratatui::DefaultTerminal,
    title: &str,
    lines: &[String],
    word: Option<&str>,
    de: bool,
) -> io::Result<Option<String>> {
    read(term, title, lines, word, None, de)
}
fn read(
    term: &mut ratatui::DefaultTerminal,
    title: &str,
    lines: &[String],
    word: Option<&str>,
    label: Option<&str>,
    de: bool,
) -> io::Result<Option<String>> {
    use KeyCode::*;
    let mut typed = String::new();
    let mut y = 0u16;
    let mut x = 0u16;
    let text = lines
        .iter()
        .map(|s| Line::from(s.as_str()))
        .collect::<Vec<_>>();
    let width = text.iter().map(Line::width).max().unwrap_or_default();
    loop {
        term.draw(|frame| {
            let [header, body, hint, input] = Layout::vertical([
                Constraint::Length(1),
                Constraint::Min(1),
                Constraint::Length(1),
                Constraint::Length(1),
            ])
            .areas(frame.area());
            frame.render_widget(Line::from(title).fg(HEADING).bold(), header);
            y = y.min(text.len().saturating_sub(body.height.into()).min(65535) as u16);
            x = x.min(width.saturating_sub(body.width.into()).min(65535) as u16);
            frame.render_widget(
                Paragraph::new(
                    text.iter()
                        .skip(usize::from(y))
                        .take(body.height.into())
                        .cloned()
                        .collect::<Vec<_>>(),
                )
                .scroll((0, x)),
                body,
            );
            let ask = match (word, de) {
                (Some(""), true) => " ↵ Zurück".to_string(),
                (Some(""), false) => " ↵ Back".to_string(),
                (Some(value), true) => {
                    format!(" Zur Bestätigung „{value}“ eingeben und ↵ drücken · Esc Abbruch")
                }
                (Some(value), false) => {
                    format!(" Type “{value}” and press ↵ to confirm · Esc Cancel")
                }
                (None, true) => " Commit-Nachricht · ↵ Weiter · Esc Abbruch".into(),
                (None, false) => " Commit message · ↵ Continue · Esc Cancel".into(),
            };
            frame.render_widget(Line::from(label.unwrap_or(&ask)).fg(ACCENT).bold(), hint);
            let value = Line::from(format!(" › {typed}▏"));
            let scroll = value.width().saturating_sub(input.width.into()) as u16;
            frame.render_widget(Paragraph::new(value).scroll((0, scroll)), input);
        })?;
        match key()? {
            Esc => return Ok(None),
            PageUp => y = y.saturating_sub(10),
            PageDown => y = y.saturating_add(10),
            Up => y = y.saturating_sub(1),
            Down => y = y.saturating_add(1),
            Right => x = x.saturating_add(10),
            Left => x = x.saturating_sub(10),
            Backspace => {
                typed.pop();
            }
            Enter if word == Some("") => return Ok(None),
            Enter if !typed.trim().is_empty() && word.is_none_or(|v| v == typed) => {
                return Ok(Some(typed));
            }
            Char(c)
                if word != Some("")
                    && !c.is_control()
                    && typed.len() < 2048
                    && !matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}') =>
            {
                typed.push(c)
            }
            _ => {}
        }
    }
}

pub fn report(
    term: &mut ratatui::DefaultTerminal,
    title: &str,
    lines: &[String],
    de: bool,
) -> io::Result<()> {
    prompt(term, title, lines, Some(""), de).map(|_| ())
}
