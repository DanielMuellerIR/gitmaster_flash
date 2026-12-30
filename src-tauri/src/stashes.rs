//! Der WebView wählt Stashes über ihre Nummer in einer gebundenen Ansicht.
//! Nur der native Dialog gibt eine geprüfte Aktion frei.
use super::{Arc, Ordering, State, Workspace};
use gmf_core::stash::{Outcome, Shelf};
use std::sync::atomic::AtomicU64;
use tauri::async_runtime::spawn_blocking;

type Result<T> = std::result::Result<T, &'static str>;
static SERIAL: AtomicU64 = AtomicU64::new(1);

impl Workspace {
    fn shelf(&self, id: u64) -> Result<Arc<Shelf>> {
        self.stashes
            .lock()
            .unwrap()
            .as_ref()
            .filter(|(n, _)| *n == id)
            .map(|(_, data)| data.clone())
            .ok_or("selection")
    }
}

#[tauri::command]
pub(super) async fn open_stashes(
    state: State<'_, Workspace>,
    time: u64,
    repo: usize,
) -> Result<(u64, serde_json::Value)> {
    let _operation = state.begin()?;
    let data = state
        .last
        .lock()
        .unwrap()
        .clone()
        .filter(|s| s.time == u128::from(time))
        .ok_or("selection")?;
    state.clear_actions();
    let shelf = spawn_blocking(move || data.stashes(repo))
        .await
        .map_err(|_| "git")??;
    let view = serde_json::to_value(&shelf).map_err(|_| "stash")?;
    let id = SERIAL.fetch_add(1, Ordering::Relaxed);
    *state.stashes.lock().unwrap() = Some((id, Arc::new(shelf)));
    Ok((id, view))
}

#[tauri::command]
pub(super) async fn stash_diff(
    state: State<'_, Workspace>,
    id: u64,
    entry: usize,
    file: usize,
    de: bool,
) -> Result<Vec<String>> {
    let shelf = state.shelf(id)?;
    spawn_blocking(move || shelf.diff(entry, file, de))
        .await
        .map_err(|_| "diff")?
}

#[tauri::command]
pub(super) async fn run_stash(
    window: tauri::WebviewWindow,
    state: State<'_, Workspace>,
    id: u64,
    mode: String,
    indices: Vec<usize>,
    de: bool,
) -> Result<Option<(Outcome, String)>> {
    let _operation = state.begin()?;
    if state.smoke {
        return Err("selection");
    }
    let shelf = state.shelf(id)?;
    let plan = spawn_blocking(move || shelf.prepare(&mode, &indices))
        .await
        .map_err(|_| "git")??;
    let note = plan.confirmation(de).join("\n");
    if note.chars().count() > 5000 {
        return Err("long");
    }
    if !super::editor::confirm(&window, "Gitmaster Flash · Stashes", note).await {
        return Ok(None);
    }
    state.clear_actions();
    let result = spawn_blocking(move || plan.execute())
        .await
        .map_err(|_| "uncertain")?;
    let text = result.report(de);
    Ok(Some((result, text)))
}
