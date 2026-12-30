//! Interaktiver Integrationstest. Nur mit dem Feature system-test verfügbar.
//! Der Test verwendet die echten Dialoge und speichert keine Benutzeroptionen.
use crate::{editor, files};
use std::fs;
use tauri::Manager;

pub(super) fn run() {
    let mut context = tauri::generate_context!();
    let window = &mut context.config_mut().app.windows[0];
    window.visible = true;
    window.title = "GMF Systemtest".into();
    window.min_width = None;
    window.min_height = None;
    window.width = 530.;
    window.height = 390.;
    window.decorations = true;
    window.url = tauri::WebviewUrl::External("about:blank".parse().unwrap());
    tauri::Builder::default()
        .setup(|app| {
            let handle = app.handle().clone();
            let window = app.get_webview_window("main").unwrap();
            window.set_focus()?;
            // Der erste modale Dialog braucht unter macOS das bereits aktive Hauptfenster.
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(1));
                let success = tauri::async_runtime::block_on(test(window));
                handle.exit(if success { 0 } else { 1 });
            });
            Ok(())
        })
        .build(context)
        .expect("Test")
        .run(|_, _| {});
}

async fn test(window: tauri::WebviewWindow) -> bool {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("GMF Prüfung 42.txt");
    fs::write(&path, "Gitmaster Flash · Systemtest 42\n").unwrap();
    window.set_title("GMF Test 1 · Nein / No").unwrap();
    let no = !editor::confirm(
        &window,
        "GMF Test 1",
        "Bitte Nein wählen / Choose No".into(),
    )
    .await;
    window.set_title("GMF Test 2 · Ja / Yes").unwrap();
    let yes = editor::confirm(&window, "GMF Test 2", "Bitte Ja wählen / Choose Yes".into()).await;
    window.set_title("GMF Test 3 · Abbrechen / Cancel").unwrap();
    let folder = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .set_title("GMF Test 3")
        .set_directory(temp.path())
        .pick_folder()
        .await
        .is_none();
    window.set_title("GMF Test 4 · Abbrechen / Cancel").unwrap();
    let picker = files::editor_picker()
        .set_parent(&window)
        .set_title("GMF Test 4")
        .pick_file()
        .await
        .is_none();
    let mut ok = no && yes && folder && picker;
    for tool in ["editor", "codium"] {
        window.set_title(&format!("GMF Test 42 · {tool}")).unwrap();
        let launched = files::open(&path, tool, None).is_ok();
        let text = format!("{tool} · {launched} · GMF Prüfung 42.txt\nGeöffnet? / Opened?");
        let visible = editor::confirm(&window, "GMF Test 42", text).await;
        ok &= launched && visible;
    }
    ok
}
