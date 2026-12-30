//! Lokale Dateivorschau und explizite Systemaktionen. Der WebView liefert
//! weder einen Dateipfad noch ein Programm oder eine Befehlszeile.
use super::{AppHandle, Manager, State, Workspace};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tauri::async_runtime::spawn_blocking;

type Result<T> = std::result::Result<T, &'static str>;

fn preview(path: &Path) -> Result<Value> {
    let file = fs::File::open(path).map_err(|_| "missing")?;
    let size = file.metadata().map_err(|_| "missing")?.len();
    let mut bytes = Vec::new();
    const IMAGE: u64 = 8 * 1024 * 1024;
    const TEXT: usize = 512 * 1024;
    file.take(IMAGE + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "missing")?;
    // Nur Rasterformate. HTML und SVG immer als inerten Quelltext behandeln.
    let mime = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("image/jpeg")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("image/gif")
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        Some("image/webp")
    } else {
        None
    };
    if let Some(mime) = mime {
        if bytes.len() as u64 > IMAGE {
            return Err("large");
        }
        return Ok(
            json!({"size":size,"image":format!("data:{mime};base64,{}",STANDARD.encode(&bytes))}),
        );
    }
    let cut = bytes.len() > TEXT;
    bytes.truncate(TEXT);
    if bytes.contains(&0) {
        return Err("binary");
    }
    let text = match std::str::from_utf8(&bytes) {
        Ok(s) => s,
        Err(e) if cut && e.error_len().is_none() => {
            std::str::from_utf8(&bytes[..e.valid_up_to()]).map_err(|_| "binary")?
        }
        Err(_) => return Err("binary"),
    };
    Ok(json!({"size":size,"text":text,"cut":cut}))
}

fn slot(app: &AppHandle, tool: &str) -> Result<PathBuf> {
    let file = match tool {
        "editor" => "editor.json",
        "codium" => "codium.json",
        _ => return Err("tool"),
    };
    Ok(app
        .path()
        .app_config_dir()
        .map_err(|_| "config")?
        .join(file))
}
fn allowed(path: &Path) -> bool {
    if !path.is_absolute() {
        return false;
    }
    #[cfg(target_os = "macos")]
    return path.is_dir()
        && path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("app"));
    #[cfg(windows)]
    return path.is_file()
        && path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("exe"));
    #[cfg(target_os = "linux")]
    return path.is_file()
        && fs::metadata(path)
            .is_ok_and(|m| std::os::unix::fs::PermissionsExt::mode(&m.permissions()) & 0o111 != 0);
}

fn configured(app: &AppHandle, tool: &str) -> Result<Option<PathBuf>> {
    match fs::read(slot(app, tool)?) {
        Ok(bytes) => serde_json::from_slice::<PathBuf>(&bytes)
            .map(Some)
            .map_err(|_| "config"),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        _ => Err("config"),
    }
}

#[tauri::command]
pub(super) fn editors(app: AppHandle) -> [String; 2] {
    ["editor", "codium"].map(|tool| {
        configured(&app, tool)
            .ok()
            .flatten()
            .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
            .unwrap_or_else(|| {
                if tool == "editor" {
                    "Fastra"
                } else {
                    "VSCodium"
                }
                .into()
            })
    })
}

pub(super) fn editor_picker() -> rfd::AsyncFileDialog {
    let picker = rfd::AsyncFileDialog::new();
    #[cfg(target_os = "macos")]
    let picker = picker
        .set_directory("/Applications")
        .add_filter("App", &["app"]);
    #[cfg(windows)]
    let picker = picker.add_filter("App", &["exe"]);
    picker
}

#[tauri::command]
pub(super) async fn choose_editor(
    window: tauri::WebviewWindow,
    app: AppHandle,
    state: State<'_, Workspace>,
    tool: String,
    reset: bool,
) -> Result<[String; 2]> {
    let _operation = state.begin()?;
    if state.smoke {
        return Err("selection");
    }
    let file = slot(&app, &tool)?;
    if reset {
        if file.exists() {
            fs::remove_file(file).map_err(|_| "config")?;
        }
    } else {
        if let Some(choice) = editor_picker().set_parent(&window).pick_file().await {
            if !allowed(choice.path()) {
                return Err("tool");
            }
            fs::create_dir_all(file.parent().ok_or("config")?).map_err(|_| "config")?;
            fs::write(
                file,
                serde_json::to_vec(choice.path()).map_err(|_| "config")?,
            )
            .map_err(|_| "config")?;
        }
    }
    Ok(editors(app))
}

fn launch(command: &mut Command, wait: bool) -> Result<()> {
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(command, 0x08000000);
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "tool")?;
    if wait {
        if !child.wait().is_ok_and(|s| s.success()) {
            return Err("tool");
        }
    } else {
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }
    Ok(())
}

#[cfg(target_os = "macos")]
pub(super) fn open(path: &Path, tool: &str, custom: Option<PathBuf>) -> Result<()> {
    let mut cmd = Command::new("/usr/bin/open");
    if tool == "reveal" {
        cmd.arg("-R");
    } else {
        let default = if tool == "editor" {
            "Fastra"
        } else {
            "VSCodium"
        };
        cmd.arg("-a").arg(custom.unwrap_or_else(|| default.into()));
    }
    launch(cmd.arg(path), true)
}

#[cfg(target_os = "linux")]
pub(super) fn open(path: &Path, tool: &str, custom: Option<PathBuf>) -> Result<()> {
    if tool == "reveal" {
        let uri = url::Url::from_file_path(path).map_err(|_| "path")?;
        if launch(
            Command::new("gdbus")
                .args([
                    "call",
                    "--session",
                    "--timeout",
                    "3",
                    "--dest",
                    "org.freedesktop.FileManager1",
                    "--object-path",
                    "/org/freedesktop/FileManager1",
                    "--method",
                    "org.freedesktop.FileManager1.ShowItems",
                ])
                .arg(format!("[\"{uri}\"]"))
                .arg(""),
            true,
        )
        .is_ok()
        {
            return Ok(());
        }
        return launch(
            Command::new("xdg-open").arg(path.parent().ok_or("path")?),
            false,
        );
    }
    let default = if tool == "editor" { "fastra" } else { "codium" };
    launch(
        Command::new(custom.unwrap_or_else(|| default.into())).arg(path),
        false,
    )
}

#[cfg(windows)]
pub(super) fn open(path: &Path, tool: &str, custom: Option<PathBuf>) -> Result<()> {
    let path = path.to_str().ok_or("path")?;
    let path = if let Some(share) = path.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{share}")
    } else {
        path.strip_prefix(r"\\?\").unwrap_or(path).to_owned()
    };
    if tool == "reveal" {
        let windows = PathBuf::from(std::env::var_os("SystemRoot").ok_or("tool")?);
        return launch(
            Command::new(windows.join("explorer.exe"))
                .arg("/select,")
                .arg(path),
            false,
        );
    }
    let default = if tool == "editor" {
        "Fastra.exe"
    } else {
        "VSCodium.exe"
    };
    let package = if tool == "editor" {
        "Fastra"
    } else {
        "VSCodium"
    };
    let exe = custom
        .or_else(|| {
            ["LOCALAPPDATA", "ProgramFiles", "ProgramW6432"]
                .iter()
                .filter_map(|k| std::env::var_os(k))
                .flat_map(|base| {
                    let root = PathBuf::from(base);
                    [
                        root.join("Programs").join(package).join(default),
                        root.join(package).join(default),
                    ]
                })
                .find(|p| allowed(p))
        })
        .ok_or("tool")?;
    launch(Command::new(exe).arg(path), false)
}

#[tauri::command]
pub(super) async fn working_action(
    app: AppHandle,
    state: State<'_, Workspace>,
    id: u64,
    file: usize,
    tool: String,
) -> Result<Value> {
    let data = state.edit(id, |s| Ok(s.changes.clone()))?;
    if tool == "look" {
        return spawn_blocking(move || preview(&data.working_file(file)?))
            .await
            .map_err(|_| "missing")?;
    }
    if state.smoke {
        return Err("selection");
    }
    let custom = if tool == "reveal" {
        None
    } else {
        configured(&app, &tool)?
    };
    if custom.as_deref().is_some_and(|p| !allowed(p)) {
        return Err("tool");
    }
    spawn_blocking(move || {
        open(&data.working_file(file)?, &tool, custom)?;
        Ok(Value::Null)
    })
    .await
    .map_err(|_| "tool")?
}

fn inventory_root(state: &Workspace, time: u64) -> Result<PathBuf> {
    if state
        .last
        .lock()
        .unwrap()
        .as_ref()
        .is_none_or(|s| s.time != u128::from(time))
    {
        return Err("selection");
    }
    state.root.lock().unwrap().clone().ok_or("folder")
}

// Zwischen der angezeigten Tabelle und dem Dialog können Repos hinzugekommen
// oder verschwunden sein. Export und Gegenprobe messen den ganzen Ordner neu.
fn fresh_inventory(root: &Path) -> Result<gmf_core::Snapshot> {
    let config = gmf_core::Config::load()?;
    let mut snapshot = gmf_core::scan(root, &config, |_| {})?;
    snapshot.inspect_topology(&config);
    Ok(snapshot)
}

/// Dateinamen und Zielpfade ausschließlich im Systemdialog wählen. Ein Export
/// darf weder eine bestehende Datei noch einen symbolischen Link überschreiben.
#[tauri::command]
pub(super) async fn inventory_file(
    window: tauri::WebviewWindow,
    state: State<'_, Workspace>,
    time: u64,
    save: bool,
) -> Result<Option<Value>> {
    use std::io::Write;
    let _operation = state.begin()?;
    if state.smoke {
        return Err("selection");
    }
    let root = inventory_root(&state, time)?;
    let picker = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .add_filter("JSON", &["json"]);
    let choice = if save {
        picker
            .set_file_name("gitmaster-flash.json")
            .save_file()
            .await
    } else {
        picker.pick_file().await
    };
    let Some(choice) = choice else {
        return Ok(None);
    };
    let path = choice.path().to_owned();
    spawn_blocking(move || {
        let data = fresh_inventory(&root)?;
        if save {
            let bytes = serde_json::to_vec(&data).map_err(|_| "snapshot")?;
            if bytes.len() > 32 * 1024 * 1024 {
                return Err("large");
            }
            let mut opts = fs::OpenOptions::new();
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
            let mut dest = opts
                .create_new(true)
                .write(true)
                .open(path)
                .map_err(|_| "exists")?;
            dest.write_all(&bytes).map_err(|_| "output")?;
            Ok(Some(Value::Bool(true)))
        } else {
            Ok(Some(json!(data.compare(&path)?)))
        }
    })
    .await
    .map_err(|_| "snapshot")?
}

#[tauri::command]
pub(super) async fn compare_ssh(
    window: tauri::WebviewWindow,
    state: State<'_, Workspace>,
    time: u64,
    target: String,
    de: bool,
) -> Result<Vec<gmf_core::inventory::Finding>> {
    let _operation = state.begin()?;
    if state.smoke {
        return Err("selection");
    }
    let root = inventory_root(&state, time)?;
    let peer = gmf_core::ssh::Peer::parse(&target, &root)?;
    let prompt = if de {
        "Repo-Stände per SSH lesen? Die Gegenstelle erhält den Ordnerpfad."
    } else {
        "Read repository state via SSH? The peer receives the folder path."
    };
    if !super::editor::confirm(
        &window,
        "Gitmaster Flash · SSH",
        format!("{prompt}\n\n{}", peer.description()),
    )
    .await
    {
        return Err("cancelled");
    }
    spawn_blocking(move || {
        let data = fresh_inventory(&root)?;
        peer.compare(&data)
    })
    .await
    .map_err(|_| "ssh")?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_treats_markup_as_text_and_limits_content() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("test.svg");
        fs::write(&file, b"<svg onload='x()'/>").unwrap();
        assert_eq!(preview(&file).unwrap()["text"], "<svg onload='x()'/>");
        fs::write(&file, b"\x89PNG\r\n\x1a\n").unwrap();
        assert!(
            preview(&file).unwrap()["image"]
                .as_str()
                .unwrap()
                .starts_with("data:image/png;base64,")
        );
        fs::write(&file, b"\x00\x01").unwrap();
        assert_eq!(preview(&file), Err("binary"));
        fs::write(&file, vec![b'a'; 512 * 1024 + 1]).unwrap();
        assert_eq!(preview(&file).unwrap()["cut"], true);
    }
}
