//! Die bestätigte Teilmenge wird aus dem letzten nativen Plan entnommen.
use crate::{Workspace, editor::confirm};
use gmf_core::publication::Step;
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::{State, async_runtime::spawn_blocking, ipc::Channel};

pub(super) struct Plan {
    id: u64,
    steps: Vec<Step>,
}
static SERIAL: AtomicU64 = AtomicU64::new(1);

#[tauri::command]
pub(super) async fn plan_transfers(
    state: State<'_, Workspace>,
    time: u64,
    pairs: Vec<(usize, usize)>,
    action: String,
) -> Result<(u64, serde_json::Value), &'static str> {
    let _operation = state.begin()?;
    *state.transfers.lock().unwrap() = None;
    let data = state
        .last
        .lock()
        .unwrap()
        .clone()
        .filter(|s| s.time == u128::from(time))
        .ok_or("selection")?;
    let steps = spawn_blocking(move || data.steps(&pairs, &action))
        .await
        .map_err(|_| "git")??;
    let id = SERIAL.fetch_add(1, Ordering::Relaxed);
    let response = serde_json::to_value(&steps).map_err(|_| "selection")?;
    *state.transfers.lock().unwrap() = Some(Plan { id, steps });
    Ok((id, response))
}

type Results = Result<Option<Vec<(usize, &'static str)>>, &'static str>;

#[tauri::command]
pub(super) async fn run_transfers(
    window: tauri::WebviewWindow,
    state: State<'_, Workspace>,
    id: u64,
    indices: Vec<usize>,
    de: bool,
    progress: Channel<(usize, usize)>,
) -> Results {
    let _operation = state.begin()?;
    if state.smoke {
        return Err("selection");
    }
    let mut batch = state
        .transfers
        .lock()
        .unwrap()
        .take()
        .filter(|p| p.id == id)
        .ok_or("selection")?;
    let mut targets = Vec::new();
    let mut steps = Vec::new();
    for i in indices {
        let step = batch
            .steps
            .get_mut(i)
            .and_then(|s| s.plan.take())
            .ok_or("selection")?;
        targets.push(format!(
            "{} · {} · {}\n{} · {} → {}",
            step.name,
            step.remote,
            step.project,
            step.branch,
            if step.action == "pull" {
                &step.head
            } else {
                &step.base
            },
            match step.action {
                "fetch" =>
                    if de {
                        "Serverstand"
                    } else {
                        "server tip"
                    },
                "pull" => &step.base,
                _ => &step.head,
            }
        ));
        steps.push((i, step));
    }
    let kind = steps.first().ok_or("selection")?.1.action;
    let title = match (kind, de) {
        ("fetch", true) => "Tracking-Branches vom Server aktualisieren?",
        ("fetch", false) => "Update tracking branches from the server?",
        ("pull", true) => "Fast-Forward übernehmen und Arbeitsdateien aktualisieren?",
        ("pull", false) => "Fast-forward and update working files?",
        ("push", true) => "Diesen Commit zum Sync-Ziel senden?",
        ("push", false) => "Push this commit to the sync remote?",
        _ => return Err("selection"),
    };
    // Die vollständige Liste bleibt in der scrollbaren Vorschau. Ein
    // übergroßer Systemdialog kann die Bestätigung unerreichbar machen.
    let summary = if kind == "fetch"
        && (targets.len() > 4 || targets.iter().map(String::len).sum::<usize>() > 900)
    {
        if de {
            "Alle ausgewählten Ziele aus der Vorschau abrufen. Arbeitsdateien bleiben unverändert."
        } else {
            "Fetch all selected targets in the preview. Working files will not change."
        }
        .to_owned()
    } else {
        targets.join("\n\n")
    };
    if !confirm(
        &window,
        "Gitmaster Flash",
        format!("{title} ({})\n\n{summary}", steps.len()),
    )
    .await
    {
        return Ok(None);
    }
    *state.pending.lock().unwrap() = None;
    *state.editor.lock().unwrap() = None;
    state.cancelled.store(false, Ordering::Relaxed);
    let cancel = state.cancelled.clone();
    spawn_blocking(move || {
        let total = steps.len();
        let outcomes = steps
            .into_iter()
            .enumerate()
            .map(|(n, (i, p))| {
                if kind == "fetch" && cancel.load(Ordering::Relaxed) {
                    return (i, "skipped");
                }
                let _ = progress.send((n + 1, total));
                (i, p.execute().unwrap_or_else(|reason| reason))
            })
            .collect();
        Some(outcomes)
    })
    .await
    .map_err(|_| "uncertain")
}
