//! Nur die lokale Vorschau. Die native Freigabe gehört zur Desktop-App.
use gmf_core::{Snapshot, publication::Entry};
use std::io::Write;

fn reason(key: &str, de: bool) -> &'static str {
    let labels = match key {
        "target" => (
            "GitHub-Ziel nicht eindeutig oder nicht unterstützt",
            "Ambiguous or unsupported GitHub target",
        ),
        "branch" => ("Kein Branch", "No branch"),
        "duplicate" => ("Zielbranch mehrfach gewählt", "Duplicate target branch"),
        "dirty" => (
            "Offene Änderungen oder laufender Git-Vorgang",
            "Dirty working tree or Git operation in progress",
        ),
        "behind" => ("Eingehende Commits prüfen", "Review incoming commits"),
        "missing" => ("Zielbranch fehlt", "Missing tracking branch"),
        "changed" => (
            "Stand geändert, erneut prüfen",
            "State changed, review again",
        ),
        "excluded" => (
            "Ausgeschlossener Pfad in der Historie",
            "Excluded path in history",
        ),
        "unsupported" => (
            "Sonderkonfiguration oder verknüpfter Worktree",
            "Custom configuration or linked worktree",
        ),
        "index" => ("Index-Markierungen prüfen", "Check index flags"),
        "submodule" => (
            "Submodule im Terminal prüfen",
            "Check submodules in the terminal",
        ),
        "lfs" => (
            "Zum Hochladen Git LFS verwenden",
            "Use Git LFS to upload these files",
        ),
        _ => ("Prüfung fehlgeschlagen", "Inspection failed"),
    };
    if de { labels.0 } else { labels.1 }
}

pub fn lines(entry: &Entry, de: bool) -> Vec<String> {
    let mut title = format!("{}  ·  {}", entry.name, entry.branch);
    if !entry.remote.is_empty() {
        title.push_str(&format!(" → {}", entry.remote));
    }
    if !entry.project.is_empty() {
        title.push_str(&format!(" · github.com/{}", entry.project));
    }
    let mut lines = vec![title];
    if let Some(key) = entry.reason {
        lines.push(format!("! {}", reason(key, de)));
    }
    if !entry.commits.is_empty() {
        lines.push(format!(
            "{} → {}  ·  {} Commits",
            entry.base,
            entry.head,
            entry.commits.len()
        ));
        lines.extend(
            entry
                .commits
                .iter()
                .map(|(oid, title)| format!("  {}  {title}", &oid[..10])),
        );
        lines.push(format!(
            "{} {}",
            entry.files.len(),
            if de { "Dateien" } else { "files" }
        ));
        lines.extend(entry.files.iter().map(|path| format!("  {path}")));
    }
    lines
}

pub fn print(
    data: &Snapshot,
    de: bool,
    json: bool,
    out: &mut impl Write,
) -> Result<bool, &'static str> {
    let indices: Vec<_> = data
        .repos
        .iter()
        .enumerate()
        .filter(|(_, r)| r.publish)
        .map(|(i, _)| i)
        .collect();
    let preview = if indices.is_empty() {
        None
    } else {
        Some(data.publication(&indices)?)
    };
    let entries = preview.as_ref().map_or(&[][..], |b| b.entries());
    if json {
        serde_json::to_writer(
            &mut *out,
            &serde_json::json!({"format":"gmf.publication.v1","entries":entries}),
        )
        .map_err(|_| "output")?;
        writeln!(out).map_err(|_| "output")?;
    } else {
        writeln!(
            out,
            "{} · {}",
            if de {
                "GitHub-Vorschau · lokal"
            } else {
                "GitHub preview · local"
            },
            entries.len()
        )
        .map_err(|_| "output")?;
        for entry in entries {
            writeln!(out, "\n{}", lines(entry, de).join("\n")).map_err(|_| "output")?;
        }
    }
    Ok(entries.iter().any(|e| e.reason.is_some()) || data.repos.iter().any(|r| r.access))
}
