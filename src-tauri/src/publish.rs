//! Einmalige Freigabe. Der WebView erhält Anzeigedaten und eine Vorgangsnummer.
use super::{AtomicBool, Ordering, Workspace};
use gmf_core::publication::{Batch, Outcome};
use rfd::{AsyncMessageDialog, MessageButtons, MessageDialogResult, MessageLevel};
use std::sync::atomic::AtomicU64;
use tauri::{State, ipc::Channel};

type Progress = Channel<(usize, usize, String)>;

static SERIAL: AtomicU64 = AtomicU64::new(1);
type Response = Result<(u64, serde_json::Value), &'static str>;

pub(super) struct Pending {
    id: u64,
    verified: bool,
    batch: Batch,
}

pub(super) struct Operation<'a>(&'a AtomicBool);

impl Drop for Operation<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

impl Workspace {
    pub(super) fn begin(&self) -> Result<Operation<'_>, &'static str> {
        self.busy
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .map_err(|_| "busy")?;
        Ok(Operation(&self.busy))
    }

    fn keep(&self, batch: Batch, verified: bool) -> Response {
        let id = SERIAL.fetch_add(1, Ordering::Relaxed);
        let view = serde_json::to_value(&batch).map_err(|_| "selection")?;
        *self.pending.lock().unwrap() = Some(Pending {
            id,
            verified,
            batch,
        });
        Ok((id, view))
    }

    fn take(&self, id: u64, verified: bool) -> Result<Batch, &'static str> {
        let mut pending = self.pending.lock().unwrap();
        if !pending
            .as_ref()
            .is_some_and(|p| p.id == id && p.verified == verified)
        {
            return Err("selection");
        }
        Ok(pending.take().unwrap().batch)
    }
}

#[tauri::command]
pub(super) async fn preview_publication(
    state: State<'_, Workspace>,
    time: u64,
    indices: Vec<usize>,
) -> Response {
    let _operation = state.begin()?;
    *state.pending.lock().unwrap() = None;
    let data = state.last.lock().unwrap().clone().ok_or("selection")?;
    if data.time != u128::from(time) {
        return Err("selection");
    }
    let batch = tauri::async_runtime::spawn_blocking(move || data.publication(&indices))
        .await
        .map_err(|_| "selection")??;
    state.keep(batch, false)
}

#[tauri::command]
pub(super) async fn check_publication(
    state: State<'_, Workspace>,
    id: u64,
    indices: Vec<usize>,
    progress: Progress,
) -> Response {
    let _operation = state.begin()?;
    if state.smoke {
        return Err("selection");
    }
    let mut batch = state.take(id, false)?;
    let cancelled = state.cancelled.clone();
    cancelled.store(false, Ordering::Relaxed);
    let checked = tauri::async_runtime::spawn_blocking(move || {
        batch.verify_with_progress(&indices, &cancelled, |current, total, name| {
            let _ = progress.send((current, total, name.to_owned()));
        })?;
        Ok::<_, &'static str>(batch)
    })
    .await
    .map_err(|_| "fetch")??;
    state.keep(checked, true)
}

#[tauri::command]
pub(super) async fn confirm_publication(
    window: tauri::WebviewWindow,
    state: State<'_, Workspace>,
    id: u64,
    de: bool,
    progress: Progress,
) -> Result<Option<Vec<Outcome>>, &'static str> {
    let _operation = state.begin()?;
    if state.smoke {
        return Err("selection");
    }
    let batch = state.take(id, true)?;
    let targets: Vec<_> = batch
        .entries()
        .iter()
        .filter(|e| e.checked)
        .map(|e| {
            format!(
                "{} → github.com/{} · {}\n{} → {}",
                e.name, e.project, e.branch, e.base, e.head
            )
        })
        .collect();
    if targets.is_empty() {
        return Err("selection");
    }
    let text = if de {
        "Diese Branches jetzt auf GitHub veröffentlichen?"
    } else {
        "Publish these branches to GitHub now?"
    };
    let answer = AsyncMessageDialog::new()
        .set_parent(&window)
        .set_title(format!("Gitmaster Flash · GitHub ({})", targets.len()))
        .set_description(format!("{text}\n\n{}", targets.join("\n\n")))
        .set_level(MessageLevel::Warning)
        .set_buttons(MessageButtons::YesNo)
        .show()
        .await;
    if answer != MessageDialogResult::Yes {
        return Ok(None);
    }
    // Die einmalige Freigabe kann weder wiederverwendet noch um Ziele ergänzt werden.
    tauri::async_runtime::spawn_blocking(move || {
        Some(batch.publish_with_progress(|current, total, name| {
            let _ = progress.send((current, total, name.to_owned()));
        }))
    })
    .await
    .map_err(|_| "uncertain")
}

#[cfg(test)]
mod tests {
    use super::*;
    use gmf_core::{Repo, Snapshot};

    #[test]
    fn only_the_last_plan_can_advance_once_per_step() {
        let state = Workspace::default();
        let data = Snapshot {
            format: "gmf.local.v1",
            root: "projects".into(),
            time: 1,
            phase: "complete",
            local_ms: 0,
            elapsed_ms: 0,
            repos: vec![Repo::default()],
        };
        let preview = || {
            state
                .keep(data.publication(&[0]).unwrap(), false)
                .unwrap()
                .0
        };
        let old = preview();
        let id = preview();
        assert!(state.take(old, false).is_err());
        assert!(state.take(id, true).is_err());
        let plan = state.take(id, false).unwrap();
        assert!(state.take(id, false).is_err());
        let (checked, _) = state.keep(plan, true).unwrap();
        assert!(state.take(id, true).is_err());
        assert!(state.take(checked, true).is_ok());
        assert!(state.take(checked, true).is_err());
    }

    #[test]
    fn scans_and_publications_cannot_overlap() {
        let state = Workspace::default();
        let guard = state.begin().unwrap();
        assert!(matches!(state.begin(), Err("busy")));
        drop(guard);
        assert!(state.begin().is_ok());
    }
}
