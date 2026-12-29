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
            text.lines()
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
            '\t' => output.push_str("    "),
            '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' => output.extend(c.escape_default()),
            c if c.is_control() => output.extend(c.escape_default()),
            c => output.push(c),
        }
    }
    output
}

#[test]
fn diff_text_cannot_send_terminal_commands() {
    assert_eq!(terminal_text("+\x1b[2J\tok"), "+\\u{1b}[2J    ok");
}
