#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use gmf_core::{Config, Snapshot};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager, State, ipc::Channel};
mod editor;
mod files;
mod folders;
mod publish;
mod stashes;
mod sync;
#[cfg(feature = "system-test")]
mod system_test;
mod updates;
mod window;

#[derive(Default)]
struct Workspace {
    root: Mutex<Option<PathBuf>>,
    folders: Mutex<folders::Folders>,
    dropped: Mutex<Option<(u64, PathBuf)>>,
    scans: Mutex<HashMap<PathBuf, (Instant, Arc<Snapshot>)>>,
    last: Mutex<Option<Arc<Snapshot>>>,
    cancelled: Arc<AtomicBool>,
    busy: AtomicBool,
    pending: Mutex<Option<publish::Pending>>,
    transfers: Mutex<Option<sync::Plan>>,
    stashes: Mutex<Option<(u64, Arc<gmf_core::stash::Shelf>)>>,
    editor: Mutex<Option<editor::Session>>,
    smoke: bool,
}

impl Workspace {
    fn clear_actions(&self) {
        *self.stashes.lock().unwrap() = None;
        *self.pending.lock().unwrap() = None;
        *self.transfers.lock().unwrap() = None;
        *self.editor.lock().unwrap() = None;
    }
}

#[tauri::command]
fn startup(
    state: State<'_, Workspace>,
    chrome: State<'_, window::Chrome>,
) -> (bool, bool, &'static str, serde_json::Value) {
    let explicit = state.root.lock().unwrap().is_some();
    (
        explicit,
        state.smoke,
        chrome.0,
        state.folders.lock().unwrap().summary(),
    )
}

// Ein Tabwechsel muss auch das Ziel aller nativen Aktionen umschalten.
// Der Zeitstempel der Anzeige muss zum gespeicherten Scan passen.
#[tauri::command]
fn resume_folder(state: State<'_, Workspace>, id: String, time: u64) -> Result<bool, &'static str> {
    let _operation = state.begin()?;
    let root = state.folders.lock().unwrap().resolve(&id)?;
    let (completed, data) = state
        .scans
        .lock()
        .unwrap()
        .get(&root)
        .filter(|(_, data)| data.time == u128::from(time))
        .cloned()
        .ok_or("selection")?;
    state.clear_actions();
    *state.root.lock().unwrap() = Some(root);
    *state.last.lock().unwrap() = Some(data);
    Ok(scan_is_fresh(completed, Instant::now()))
}

fn scan_is_fresh(completed: Instant, now: Instant) -> bool {
    now.checked_duration_since(completed)
        .is_some_and(|age| age < Duration::from_secs(300))
}

#[test]
fn refresh_at_five_minutes_or_after_clock_rollback() {
    let start = Instant::now();
    assert!(scan_is_fresh(start, start + Duration::from_millis(299_999)));
    assert!(!scan_is_fresh(start, start + Duration::from_secs(300)));
    assert!(!scan_is_fresh(start + Duration::from_secs(1), start));
}

// Neue Pfade kommen ausschließlich aus Startparameter, Dialog oder Drop.
// Zum Wiederöffnen ist nur die Kennung eines vorhandenen Tabs zulässig.
#[tauri::command]
async fn scan(
    window: tauri::WebviewWindow,
    app: AppHandle,
    choose: bool,
    drop_id: Option<u64>,
    tab_id: Option<String>,
    progress: Channel<Snapshot>,
) -> Result<Option<(Snapshot, String, serde_json::Value)>, &'static str> {
    let workspace = app.state::<Workspace>();
    let _operation = workspace.begin()?;
    workspace.cancelled.store(false, Ordering::Relaxed);
    let candidate = if let Some(id) = tab_id {
        if choose || drop_id.is_some() {
            return Err("selection");
        }
        Some(workspace.folders.lock().unwrap().resolve(&id)?)
    } else if let Some(id) = drop_id {
        let (_, path) = workspace
            .dropped
            .lock()
            .unwrap()
            .take()
            .filter(|(n, _)| *n == id)
            .ok_or("selection")?;
        Some(path)
    } else if choose {
        let Some(folder) = rfd::AsyncFileDialog::new()
            .set_parent(&window)
            .pick_folder()
            .await
        else {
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
        let root = root.canonicalize().map_err(|_| "folder")?;
        if state.cancelled.load(Ordering::Relaxed) {
            return Err("cancelled");
        }
        let data =
            gmf_core::scan_with_cancel(&root, &Config::load()?, &state.cancelled, |partial| {
                let _ = progress.send(partial.clone());
            })?;
        if state.cancelled.load(Ordering::Relaxed) {
            return Err("cancelled");
        }
        let key = folders::key(&root);
        let mut tabs = state.folders.lock().unwrap();
        tabs.opened(&root);
        let snapshot = Arc::new(data.clone());
        {
            let mut scans = state.scans.lock().unwrap();
            scans.retain(|path, _| tabs.contains(path));
            scans.insert(root.clone(), (Instant::now(), snapshot.clone()));
        }
        *current = Some(root);
        state.clear_actions();
        *state.last.lock().unwrap() = Some(snapshot);
        Ok(Some((data, key, tabs.summary())))
    })
    .await
    .map_err(|_| "scan")?
}

#[tauri::command]
fn cancel_scan(state: State<'_, Workspace>) {
    state.cancelled.store(true, Ordering::Relaxed);
}

#[tauri::command]
async fn repo_details(
    state: State<'_, Workspace>,
    time: u64,
    repo: usize,
    de: bool,
) -> Result<gmf_core::details::Details, &'static str> {
    let data = state
        .last
        .lock()
        .unwrap()
        .clone()
        .filter(|s| s.time == u128::from(time))
        .ok_or("selection")?;
    tauri::async_runtime::spawn_blocking(move || data.details(repo, de))
        .await
        .map_err(|_| "git")?
}

// Ein unsichtbarer Testlauf prüft den eingebetteten WebView, IPC und die Tabelle.
#[tauri::command]
fn finish_smoke(app: AppHandle, success: bool, checks: serde_json::Value) {
    if app.state::<Workspace>().smoke {
        if !success {
            eprintln!("WebView: {checks}");
        }
        app.exit(if success { 0 } else { 1 });
    }
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let first = args.next();
    #[cfg(feature = "system-test")]
    if first.as_deref() == Some(std::ffi::OsStr::new("--system-test")) {
        return system_test::run();
    }
    let smoke = first.as_deref() == Some(std::ffi::OsStr::new("--smoke-test"));
    let root = if smoke { args.next() } else { first }.map(PathBuf::from);
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(updates::Updates::default())
        .manage(Workspace {
            root: Mutex::new(root),
            smoke,
            ..Workspace::default()
        })
        .setup(move |app| {
            let main = app.get_webview_window("main").unwrap();
            app.manage(window::configure_chrome(&main));
            if smoke {
                #[cfg(target_os = "macos")]
                app.set_activation_policy(tauri::ActivationPolicy::Accessory);
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(40));
                    handle.exit(2);
                });
            } else {
                *app.state::<Workspace>().folders.lock().unwrap() =
                    folders::Folders::load(app.path().app_config_dir().ok());
                window::attach(main.clone());
                main.show()?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            startup,
            window::set_caption_theme,
            updates::update_info,
            updates::check_update,
            updates::install_update,
            folders::change_folder_tab,
            scan,
            resume_folder,
            cancel_scan,
            repo_details,
            files::working_action,
            files::inventory_file,
            files::compare_ssh,
            stashes::open_stashes,
            stashes::stash_diff,
            stashes::run_stash,
            files::editors,
            files::choose_editor,
            editor::open_changes,
            editor::change_diff,
            editor::stage_change,
            editor::commit_changes,
            sync::plan_transfers,
            sync::run_transfers,
            publish::preview_publication,
            publish::check_publication,
            publish::confirm_publication,
            finish_smoke
        ])
        .run(tauri::generate_context!())
        .expect("Gitmaster Flash");
}
