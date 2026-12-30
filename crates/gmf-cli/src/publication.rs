//! Vorschau und ausdrückliche Freigabe für Veröffentlichungen und Sync.
use gmf_core::{Snapshot, publication::Entry};
use std::io::Write;

fn reason(key: &str, de: bool) -> &'static str {
    let labels = match key {
        "target" => (
            "Ziel nicht eindeutig oder nicht unterstützt",
            "Ambiguous or unsupported target",
        ),
        "private" => (
            "Sync-Server in sync_remote_hosts eintragen",
            "Add the sync server to sync_remote_hosts",
        ),
        "collision" => (
            "Lokale Datei im Weg. Auch ignorierte Pfade prüfen",
            "Local file in the way. Check ignored paths too",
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

/// Zwei getrennte Freigaben. Der nicht-interaktive Modus ruft diese Funktion
/// nie auf. Die zweite Seite listet auch ausgelassene und gesperrte Ziele.
pub fn interact(
    term: &mut ratatui::DefaultTerminal,
    data: &Snapshot,
    ids: &[usize],
    de: bool,
) -> std::io::Result<Vec<String>> {
    use super::confirm::{prompt, report};
    let tr = |a, b| if de { a } else { b };
    let Ok(mut batch) = data.publication(ids) else {
        return Ok(vec![
            tr("! Vorschau fehlgeschlagen", "! Preview failed").into(),
        ]);
    };
    let mut list = Vec::new();
    let mut eligible = Vec::new();
    for entry in batch.entries() {
        if entry.reason.is_none() {
            eligible.push(entry.index);
        }
        list.extend(lines(entry, de));
        list.push(String::new());
    }
    let title = format!(
        " GitHub · {} · {} / {}",
        tr("Lokal, alle markierten Repos", "Local, all marked repos"),
        eligible.len(),
        ids.len()
    );
    if eligible.is_empty() {
        report(term, &title, &list, de)?;
        return Ok(vec![]);
    }
    if prompt(
        term,
        &format!("{title} · {}", tr("Ziele abrufen?", "Fetch targets?")),
        &list,
        Some("fetch"),
        de,
    )?
    .is_none()
    {
        return Ok(vec![]);
    }
    term.draw(|frame| {
        frame.render_widget(
            ratatui::widgets::Paragraph::new(tr(" Prüfe GitHub …", " Checking GitHub …")),
            frame.area(),
        )
    })?;
    if batch.verify(&eligible).is_err() {
        let message = vec![tr("! Prüfung fehlgeschlagen", "! Verification failed").into()];
        report(term, &title, &message, de)?;
        return Ok(message);
    }
    list.clear();
    let mut count = 0;
    for entry in batch.entries() {
        if entry.checked {
            count += 1;
        }
        list.push(
            if entry.checked {
                tr("✓ Zum Push freigegeben", "✓ Eligible for push")
            } else {
                tr("– Wird ausgelassen", "– Will skip")
            }
            .into(),
        );
        list.extend(lines(entry, de));
        list.push(String::new());
    }
    if count == 0 {
        report(
            term,
            tr("Kein Ziel freigegeben", "No targets verified"),
            &list,
            de,
        )?;
        return Ok(vec![]);
    }
    let title = format!(
        " GitHub · {} {count} / {} · {}",
        tr("Push für", "Push for"),
        ids.len(),
        tr("geprüfte Branches senden?", "send verified branches?")
    );
    if prompt(term, &title, &list, Some("push"), de)?.is_none() {
        return Ok(vec![]);
    }
    term.draw(|frame| {
        frame.render_widget(
            ratatui::widgets::Paragraph::new(tr(" Push läuft …", " Pushing …")),
            frame.area(),
        )
    })?;
    let result = batch
        .publish()
        .into_iter()
        .map(|item| format!("{} · {}", item.name, item.status))
        .collect::<Vec<_>>();
    report(
        term,
        tr(
            "Ergebnis · bei unklarem Ausgang Serverstand prüfen",
            "Results · check server if outcome is uncertain",
        ),
        &result,
        de,
    )?;
    Ok(result)
}

fn fetch_cancelled() -> std::io::Result<bool> {
    use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
    while event::poll(std::time::Duration::ZERO)? {
        if let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
            && (key.code == KeyCode::Esc
                || (key.code == KeyCode::Char('c')
                    && key.modifiers.contains(KeyModifiers::CONTROL)))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

pub fn sync(
    term: &mut ratatui::DefaultTerminal,
    data: &Snapshot,
    repo: Option<usize>,
    action: &str,
    de: bool,
) -> std::io::Result<Vec<String>> {
    use super::confirm::{prompt, report};
    let tr = |a, b| if de { a } else { b };
    let all = action == "all";
    let action = if all { "fetch" } else { action };
    let mut pairs = Vec::new();
    let mut labels = Vec::new();
    for (i, r) in data.repos.iter().enumerate() {
        if !all && Some(i) != repo {
            continue;
        }
        for (j, m) in r.remotes.iter().enumerate() {
            if action == "fetch" || m.sync && !m.public {
                pairs.push((i, j));
                labels.push(format!(" {}  {} · {}", pairs.len(), r.name, m.name));
            }
        }
    }
    if pairs.is_empty() {
        report(
            term,
            tr("Kein passendes Remote", "No suitable remote"),
            &[],
            de,
        )?;
        return Ok(vec![]);
    }
    if !all && pairs.len() > 1 {
        let Some(choice) = super::confirm::input(
            term,
            tr("Remote auswählen", "Select remote"),
            &labels,
            tr(
                " Nummer · ↵ Weiter · Esc Abbruch",
                " Number · ↵ Continue · Esc Cancel",
            ),
            de,
        )?
        else {
            return Ok(vec![]);
        };
        let Some(&pair) = choice
            .parse::<usize>()
            .ok()
            .and_then(|n| n.checked_sub(1))
            .and_then(|n| pairs.get(n))
        else {
            return Ok(vec![]);
        };
        pairs = vec![pair];
    }
    let Ok(steps) = data.steps(&pairs, action) else {
        return Ok(vec![]);
    };
    let mut lines = Vec::new();
    let mut plans = Vec::new();
    for s in steps {
        if let Some(p) = s.plan {
            lines.push(format!(
                "{} · {} · {} · {}",
                p.name, p.remote, p.project, p.branch
            ));
            lines.push(format!("HEAD {} · Remote {}", p.head, p.base));
            lines.extend(p.commits.clone());
            lines.extend(p.files.clone());
            plans.push(p);
        } else {
            lines.push(format!(
                "– {} · {} · {}",
                data.repos[s.repo].name,
                data.repos[s.repo].remotes[s.remote].name,
                reason(s.reason.unwrap_or("target"), de)
            ));
        }
    }
    let effect = match action {
        "fetch" if all => tr(
            "Alle geeigneten Ziele im Ordner abrufen, auch außerhalb des Filters?",
            "Fetch all eligible targets in the folder, even if filtered out?",
        ),
        "fetch" => tr("Tracking-Branch abrufen?", "Fetch the tracking branch?"),
        "push" => tr(
            "Commit an privates Sync-Ziel senden?",
            "Push commit to private sync remote?",
        ),
        _ => tr(
            "Fast-Forward in Arbeitskopie übernehmen?",
            "Fast-forward working tree?",
        ),
    };
    if plans.is_empty() {
        report(
            term,
            tr("Keine Freigabe möglich", "No eligible targets"),
            &lines,
            de,
        )?;
        return Ok(vec![]);
    }
    if prompt(
        term,
        &format!("{} · {effect}", plans.len()),
        &lines,
        Some(action),
        de,
    )?
    .is_none()
    {
        return Ok(vec![]);
    }
    let mut outcomes = Vec::new();
    let mut cancelled = false;
    for p in plans {
        let name = format!("{} · {}", p.name, p.remote);
        // Einen laufenden Ref-Wechsel erst abschließen. Der Abbruch gilt ab
        // dem nächsten Ziel und bleibt für den Rest der Liste bestehen.
        if all && (cancelled || fetch_cancelled()?) {
            cancelled = true;
            outcomes.push(format!(
                "{name} · {}",
                tr("Ausgelassen (Abbruch)", "Skipped (cancelled)")
            ));
            continue;
        }
        term.draw(|frame| {
            frame.render_widget(
                ratatui::widgets::Paragraph::new(format!(
                    " {action} · {name} … {}",
                    if all {
                        tr(
                            "Esc / Strg+C · danach stoppen",
                            "Esc / Ctrl+C · stop after this one",
                        )
                    } else {
                        ""
                    }
                )),
                frame.area(),
            )
        })?;
        let status = p.execute().unwrap_or_else(|reason| reason);
        outcomes.push(format!("{name} · {status}"));
    }
    report(
        term,
        tr(
            "Ergebnis · bei unklarem Ausgang Git-Stand prüfen",
            "Results · check Git state if outcome is uncertain",
        ),
        &outcomes,
        de,
    )?;
    Ok(outcomes)
}
