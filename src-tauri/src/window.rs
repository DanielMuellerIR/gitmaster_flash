//! Fensterposition nur auf weiterhin angeschlossenen Bildschirmen verwenden.
//! Beim Ablegen eines Ordners sieht JavaScript nur die Nummer des Ereignisses.
use crate::{Manager, Workspace};
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::{DragDropEvent, Emitter, PhysicalPosition, PhysicalSize, WebviewWindow, WindowEvent};

#[cfg(windows)]
mod windows;

static DROP: AtomicU64 = AtomicU64::new(1);

pub(super) struct Chrome(pub &'static str);

pub(super) fn configure_chrome(window: &WebviewWindow) -> Chrome {
    #[cfg(target_os = "linux")]
    if matches!(window.is_decorated(), Ok(false)) {
        return Chrome("linux");
    }
    #[cfg(windows)]
    if windows::install(window) {
        return Chrome("windows");
    }
    let _ = window;
    Chrome(if cfg!(target_os = "macos") { "mac" } else { "" })
}

#[tauri::command]
pub(super) fn set_caption_theme(window: WebviewWindow, dark: bool, colors: [u32; 3], german: bool) {
    #[cfg(windows)]
    windows::set_theme(&window, dark, colors, german);
    #[cfg(not(windows))]
    let _ = (window, dark, colors, german);
}

fn restore(window: &WebviewWindow) {
    let Ok(folder) = window.path().app_config_dir() else {
        return;
    };
    let Ok(bytes) = fs::read(folder.join("window.json")) else {
        return;
    };
    let Ok((x, y, w, h, max)) = serde_json::from_slice::<(i32, i32, u32, u32, bool)>(&bytes) else {
        return;
    };
    let Ok(monitors) = window.available_monitors() else {
        return;
    };
    let Some(area) = monitors.iter().map(|m| m.work_area()).find(|a| {
        x >= a.position.x
            && y >= a.position.y
            && x.saturating_sub(a.position.x) as u32 + 240 < a.size.width
            && y.saturating_sub(a.position.y) as u32 + 80 < a.size.height
    }) else {
        return;
    };
    if w < 400 || h < 300 {
        return;
    }
    let _ = window.set_size(PhysicalSize::new(
        w.min(area.size.width),
        h.min(area.size.height),
    ));
    let _ = window.set_position(PhysicalPosition::new(x, y));
    if max {
        let _ = window.maximize();
    }
}

fn save(window: &WebviewWindow) {
    if window.is_minimized().unwrap_or(true) || window.is_fullscreen().unwrap_or(true) {
        return;
    }
    let (Ok(folder), Ok(p), Ok(s)) = (
        window.path().app_config_dir(),
        window.outer_position(),
        window.inner_size(),
    ) else {
        return;
    };
    let Ok(bytes) = serde_json::to_vec(&(
        p.x,
        p.y,
        s.width,
        s.height,
        window.is_maximized().unwrap_or(false),
    )) else {
        return;
    };
    if fs::create_dir_all(&folder).is_ok() {
        let _ = fs::write(folder.join("window.json"), bytes);
    }
}

pub(super) fn attach(window: WebviewWindow) {
    restore(&window);
    let handle = window.clone();
    window.on_window_event(move |event| match event {
        WindowEvent::CloseRequested { .. } => save(&handle),
        WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) => {
            let state = handle.state::<Workspace>();
            let id = DROP.fetch_add(1, Ordering::Relaxed);
            if let [path] = paths.as_slice()
                && path.is_dir()
            {
                *state.dropped.lock().unwrap() = Some((id, path.clone()));
                let _ = handle.emit("project-drop", id);
            } else {
                let _ = handle.emit("project-drop", 0u64);
            }
        }
        _ => {}
    });
}
