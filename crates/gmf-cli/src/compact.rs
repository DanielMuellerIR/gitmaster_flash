//! Spaltenweise Anordnung für das Terminal und die umgeleitete Kurzausgabe.
use gmf_core::Repo;
use ratatui::prelude::*;
use ratatui::widgets::Paragraph;
use std::io::{self, Write};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

pub const HEADING: Color = Color::Rgb(106, 202, 223);
pub const ACCENT: Color = Color::Rgb(255, 145, 122);

pub fn priority(repo: &Repo) -> u8 {
    if repo.access || repo.unknown {
        0
    } else if repo.conflicts > 0 {
        1
    } else if repo.changed() {
        2
    } else if repo.review {
        3
    } else {
        4
    }
}

fn marker(repo: &Repo) -> (String, Color) {
    use Color::*;
    let (label, color) = if repo.access || repo.unknown {
        ("✘", LightRed)
    } else if repo.conflicts > 0 {
        ("⚠", LightRed)
    } else if !repo.operation.is_empty() {
        ("↻", LightRed)
    } else if repo.modified + repo.deleted + repo.untracked > 0 {
        ("●", ACCENT)
    } else if repo.stashes > 0 {
        ("⚑", Yellow)
    } else if repo.modules > 0 {
        ("O", Yellow)
    } else if let Some(sync) = repo.remotes.iter().find(|r| r.sync && r.checked) {
        match (sync.ahead, sync.behind) {
            (1.., 1..) => ("⇅", LightRed),
            (0, n @ 1..) => return (format!("↓{n}"), LightRed),
            (n @ 1.., 0) => return (format!("↑{n}"), Yellow),
            _ if repo.publish => ("G", HEADING),
            _ if repo.other_branches > 0 => return (format!("⑂{}", repo.other_branches), Yellow),
            _ if repo.review => ("?", Yellow),
            _ => ("✔", LightGreen),
        }
    } else if repo.publish {
        ("G", HEADING)
    } else {
        ("?", Yellow)
    };
    (label.into(), color)
}

/// Graphemgrenzen beachten, insbesondere bei kombinierten Umlauten und Emojis.
pub fn shorten(name: &str, width: usize) -> String {
    if name.width() <= width {
        return name.to_owned();
    }
    if width == 0 {
        return String::new();
    }
    let mut left = 0;
    for part in name.graphemes(true) {
        if name[..left + part.len()].width() > width / 2 {
            break;
        }
        left += part.len();
    }
    let rest = width - 1 - name[..left].width();
    let mut right = name.len();
    for part in name.graphemes(true).rev() {
        if name[right - part.len()..].width() > rest {
            break;
        }
        right -= part.len();
    }
    format!("{}…{}", &name[..left], &name[right..])
}

#[derive(Clone, Copy, Default)]
pub struct Grid {
    pub rows: usize,
    pub page: usize,
    cell: usize,
}

impl Grid {
    pub fn new(count: usize, width: usize, height: usize) -> Self {
        // Bei Platzmangel zuerst schmalere Spalten, dann weitere Seiten.
        let needed = count.div_ceil(height.max(1));
        let preferred = (width / 32).max(1);
        let columns = preferred.max(needed.min(width / 21)).min(count.max(1));
        let rows = count.div_ceil(columns).clamp(1, height.max(1));
        Self {
            rows,
            page: rows * columns,
            cell: width / columns,
        }
    }

    pub fn draw(
        self,
        frame: &mut Frame,
        area: Rect,
        repos: &[&Repo],
        selected: usize,
        highlight: Style,
    ) {
        let first = selected / self.page * self.page;
        for (i, repo) in repos.iter().skip(first).take(self.page).enumerate() {
            let x = (i / self.rows * self.cell) as u16;
            let y = (i % self.rows) as u16;
            if y >= area.height || x >= area.width {
                break;
            }
            let bounds = Rect::new(
                area.x + x,
                area.y + y,
                self.cell.saturating_sub(1) as u16,
                1,
            );
            let active = i + first == selected;
            let (mark, color) = marker(repo);
            let width = self.cell.saturating_sub(4 + mark.width());
            let line = Line::from(vec![
                Span::raw(if active { "▍ " } else { "  " }),
                Span::styled(mark, Style::new().fg(color).bold()),
                Span::raw(" "),
                Span::raw(shorten(&repo.name, width)),
            ]);
            let row = Paragraph::new(line);
            frame.render_widget(if active { row.style(highlight) } else { row }, bounds);
        }
    }
}

pub fn print(repos: &[Repo], width: usize, output: &mut impl Write) -> io::Result<()> {
    let grid = Grid::new(repos.len(), width, usize::MAX);
    for row in 0..grid.rows.min(repos.len()) {
        let mut line = String::new();
        for r in repos.iter().skip(row).step_by(grid.rows) {
            let item = format!("{} {}", marker(r).0, r.name);
            let padding = grid.cell.saturating_sub(item.width()).max(2);
            line.push_str(&item);
            line.push_str(&" ".repeat(padding));
        }
        writeln!(output, "{}", line.trim_end())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grid_fits_typical_collections_and_pages_small_windows() {
        let g = Grid::new(63, 120, 21);
        assert_eq!((g.rows, g.page), (21, 63));
        let g = Grid::new(63, 80, 10);
        assert_eq!((g.rows, g.page), (10, 30));
        for w in 0..24 {
            let value = shorten("A\u{308}nderungen/東京/Projekt", w);
            assert!(value.width() <= w);
            assert!(!value.starts_with("A…"));
        }
    }
}
