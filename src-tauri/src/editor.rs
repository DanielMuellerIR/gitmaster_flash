//! Nur der native Teil löst Repo- und Dateinummern auf. Eine neu eingelesene
//! Ansicht entwertet die bisherigen Freigaben und laufende Diff-Anfragen.
use super::{Arc, Ordering, State, Workspace};
use gmf_core::changes::{Changes, Preview};
use rfd::{AsyncMessageDialog, MessageButtons, MessageDialogResult, MessageLevel};
use std::sync::atomic::AtomicU64;
use tauri::async_runtime::spawn_blocking;

type Result<T> = std::result::Result<T, &'static str>;
type Response = (u64, serde_json::Value);
static SERIAL: AtomicU64 = AtomicU64::new(1);

pub(super) struct Session {
    id: u64,
    pub(super) changes: Arc<Changes>,
    request: u64,
    sequence: u64,
    preview: Option<(usize, Preview)>,
}

impl Workspace {
    fn show_changes(&self, data: Changes) -> Result<Response> {
        let id = SERIAL.fetch_add(1, Ordering::Relaxed);
        let view = serde_json::to_value(&data).map_err(|_| "selection")?;
        *self.editor.lock().unwrap() = Some(Session {
            id,
            changes: Arc::new(data),
            request: 0,
            sequence: 0,
            preview: None,
        });
        Ok((id, view))
    }

    pub(super) fn edit<T>(
        &self,
        id: u64,
        work: impl FnOnce(&mut Session) -> Result<T>,
    ) -> Result<T> {
        let mut current = self.editor.lock().unwrap();
        work(current.as_mut().filter(|s| s.id == id).ok_or("selection")?)
    }
}

#[tauri::command]
pub(super) async fn open_changes(
    state: State<'_, Workspace>,
    time: u64,
    repo: usize,
) -> Result<Response> {
    let _operation = state.begin()?;
    let data = state
        .last
        .lock()
        .unwrap()
        .clone()
        .filter(|s| s.time == u128::from(time))
        .ok_or("selection")?;
    state.clear_actions();
    state.show_changes(
        spawn_blocking(move || data.changes(repo))
            .await
            .map_err(|_| "git")??,
    )
}

#[tauri::command]
pub(super) async fn change_diff(
    state: State<'_, Workspace>,
    id: u64,
    file: usize,
    layer: String,
    sequence: u64,
) -> Result<Response> {
    let request = SERIAL.fetch_add(1, Ordering::Relaxed);
    let data = state.edit(id, |s| {
        // Auch umgekehrt zugestellte IPC-Anfragen dürfen die neuere
        // Vorschau und ihre Freigabe nicht wieder überschreiben.
        if sequence <= s.sequence {
            return Err("selection");
        }
        s.sequence = sequence;
        s.request = request;
        s.preview = None;
        Ok(s.changes.clone())
    })?;
    let preview = spawn_blocking(move || data.preview(file, &layer))
        .await
        .map_err(|_| "diff")??;
    let view = serde_json::to_value(&preview).map_err(|_| "diff")?;
    state.edit(id, |s| {
        if s.request != request {
            return Err("selection");
        }
        s.preview = Some((file, preview));
        Ok((request, view))
    })
}

pub(super) async fn confirm(window: &tauri::WebviewWindow, title: &str, text: String) -> bool {
    AsyncMessageDialog::new()
        .set_parent(window)
        .set_title(title)
        .set_description(text)
        .set_level(MessageLevel::Warning)
        .set_buttons(MessageButtons::YesNo)
        .show()
        .await
        == MessageDialogResult::Yes
}

#[tauri::command]
pub(super) async fn stage_change(
    window: tauri::WebviewWindow,
    state: State<'_, Workspace>,
    id: u64,
    request: u64,
    stage: bool,
    de: bool,
) -> Result<Option<Response>> {
    let _operation = state.begin()?;
    if state.smoke {
        return Err("selection");
    }
    let (data, file, preview) = state.edit(id, |s| {
        if request != s.request {
            return Err("selection");
        }
        let (file, preview) = s.preview.take().ok_or("selection")?;
        Ok((s.changes.clone(), file, preview))
    })?;
    let item = data.files.get(file).ok_or("selection")?;
    if item.unstaged && item.staged {
        let question = match (de, stage) {
            (true, true) => "Die bisherige Vormerkung durch die gesamte Arbeitsdatei ersetzen?",
            (true, false) => "Die Vormerkung entfernen? Die Arbeitsdatei bleibt unverändert.",
            (false, true) => "Replace the staged version with the entire working file?",
            (false, false) => "Unstage this file? The working file stays unchanged.",
        };
        if !confirm(
            &window,
            "Gitmaster Flash",
            format!(
                "{question}\n\n{} · {}\n{}",
                data.name, data.branch, item.name
            ),
        )
        .await
        {
            return Ok(None);
        }
    }
    *state.pending.lock().unwrap() = None;
    let next = spawn_blocking(move || data.set_staged(file, &preview, stage))
        .await
        .map_err(|_| "uncertain")??;
    state.show_changes(next).map(Some)
}

#[tauri::command]
pub(super) async fn commit_changes(
    window: tauri::WebviewWindow,
    state: State<'_, Workspace>,
    id: u64,
    files: Vec<usize>,
    message: String,
    de: bool,
) -> Result<Option<String>> {
    let _operation = state.begin()?;
    if state.smoke {
        return Err("selection");
    }
    let data = state.edit(id, |s| Ok(s.changes.clone()))?;
    let paths = data
        .selected(&files)?
        .iter()
        .map(|f| f.name.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let message = message.trim().to_owned();
    if message.is_empty() || message.len() > 16384 || message.contains('\0') {
        return Err("message");
    }
    let question = if de {
        "Nur die vorgemerkten Fassungen dieser Dateien lokal committen?"
    } else {
        "Commit only the staged versions of these files locally?"
    };
    if !confirm(
        &window,
        "Gitmaster Flash · Commit",
        format!(
            "{question}\n\n{} · {} ({})\n{paths}\n\n{message}",
            data.name,
            data.branch,
            files.len()
        ),
    )
    .await
    {
        return Ok(None);
    }
    *state.editor.lock().unwrap() = None;
    *state.pending.lock().unwrap() = None;
    spawn_blocking(move || data.commit(&files, &message).map(Some))
        .await
        .map_err(|_| "uncertain")?
}
