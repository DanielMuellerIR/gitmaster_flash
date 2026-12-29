#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use gmf_core::{Config, FileDiff, Snapshot};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Manager, State, ipc::Channel};
mod editor;
mod publish;

#[derive(Default)]
struct Workspace {
    root: Mutex<Option<PathBuf>>,
    last: Mutex<Option<Arc<Snapshot>>>,
    cancelled: Arc<AtomicBool>,
    busy: AtomicBool,
    pending: Mutex<Option<publish::Pending>>,
    editor: Mutex<Option<editor::Session>>,
    smoke: bool,
}

#[tauri::command]
fn startup(state: State<'_, Workspace>) -> (bool, bool) {
    (state.root.lock().unwrap().is_some(), state.smoke)
}

// Der WebView darf keine Pfade an Rust übergeben. Nur der Startparameter und
// der native Dialog bestimmen, welchen Verzeichnisbaum der Scanner lesen darf.
#[tauri::command]
async fn scan(
    app: AppHandle,
    choose: bool,
    progress: Channel<Snapshot>,
) -> Result<Option<Snapshot>, &'static str> {
    let workspace = app.state::<Workspace>();
    let _operation = workspace.begin()?;
    let candidate = if choose {
        let Some(folder) = rfd::AsyncFileDialog::new().pick_folder().await else {
            return Ok(None);
        };
        Some(folder.path().to_owned())
    } else {
        None
    };
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<Workspace>();
        let mut current = state.root.try_lock().map_err(|_| "busy")?;
        let root = candidate.as_ref().or(current.as_ref()).ok_or("folder")?;
        state.cancelled.store(false, Ordering::Relaxed);
        let data =
            gmf_core::scan_with_cancel(root, &Config::load()?, &state.cancelled, |partial| {
                let _ = progress.send(partial.clone());
            })?;
        if candidate.is_some() {
            *current = candidate;
        }
        *state.pending.lock().unwrap() = None;
        *state.editor.lock().unwrap() = None;
        *state.last.lock().unwrap() = Some(Arc::new(data.clone()));
        Ok(Some(data))
    })
    .await
    .map_err(|_| "scan")?
}

#[tauri::command]
fn cancel_scan(state: State<'_, Workspace>) {
    state.cancelled.store(true, Ordering::Relaxed);
}

#[tauri::command]
async fn file_diff(
    app: AppHandle,
    time: u64,
    repo: usize,
    file: usize,
) -> Result<FileDiff, &'static str> {
    let data = app
        .state::<Workspace>()
        .last
        .lock()
        .unwrap()
        .clone()
        .ok_or("selection")?;
    if data.time != u128::from(time) {
        return Err("selection");
    }
    tauri::async_runtime::spawn_blocking(move || data.file_diff(repo, file))
        .await
        .map_err(|_| "diff")?
}

// Ein unsichtbarer Testlauf prüft den eingebetteten WebView, IPC und die Tabelle.
#[tauri::command]
fn finish_smoke(app: AppHandle, success: bool) {
    if app.state::<Workspace>().smoke {
        app.exit(if success { 0 } else { 1 });
    }
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let first = args.next();
    let smoke = first.as_deref() == Some(std::ffi::OsStr::new("--smoke-test"));
    let root = if smoke { args.next() } else { first }.map(PathBuf::from);
    tauri::Builder::default()
        .manage(Workspace {
            root: Mutex::new(root),
            smoke,
            ..Workspace::default()
        })
        .setup(move |app| {
            if smoke {
                #[cfg(target_os = "macos")]
                app.set_activation_policy(tauri::ActivationPolicy::Accessory);
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(40));
                    handle.exit(2);
                });
            } else {
                app.get_webview_window("main").unwrap().show()?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            startup,
            scan,
            cancel_scan,
            file_diff,
            editor::open_changes,
            editor::change_diff,
            editor::stage_change,
            editor::commit_changes,
            publish::preview_publication,
            publish::check_publication,
            publish::confirm_publication,
            finish_smoke
        ])
        .run(tauri::generate_context!())
        .expect("Gitmaster Flash");
}
