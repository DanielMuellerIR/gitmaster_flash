//! Nur der native Teil bestimmt Downloadquelle, Version und Installationsziel.
//! Die Oberfläche erhält weder eine frei wählbare URL noch einen Installationspfad.
use crate::{Workspace, editor::confirm};
use base64::{Engine, engine::general_purpose::STANDARD};
use reqwest::{Url, redirect::Policy};
use std::sync::Mutex;
use std::time::Duration;
use tauri::utils::{config::BundleType, platform::bundle_type};
use tauri::{AppHandle, State};
use tauri_plugin_updater::{Update, UpdaterExt};

#[derive(Default)]
pub(super) struct Updates(Mutex<Option<Update>>);

fn package() -> Option<&'static str> {
    match (bundle_type()?, std::env::consts::ARCH) {
        (BundleType::App, "aarch64")
            if std::env::current_exe().is_ok_and(|p| {
                p.parent()
                    .is_some_and(|dir| dir.ends_with("Contents/MacOS"))
            }) =>
        {
            Some("macos-arm64.app.tar.gz")
        }
        (BundleType::Nsis, "aarch64") => Some("windows-arm64-setup.exe"),
        (BundleType::Nsis, "x86_64") => Some("windows-x64-setup.exe"),
        (BundleType::AppImage, "x86_64") => Some("linux-x64.AppImage"),
        (BundleType::Deb, "x86_64") => Some("linux-x64.deb"),
        _ => None,
    }
}

fn trusted_origin(url: &Url) -> bool {
    url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
        && matches!(
            url.host_str(),
            Some(
                "github.com"
                    | "release-assets.githubusercontent.com"
                    | "objects.githubusercontent.com"
            )
        )
}

fn expected_url(url: &Url, version: &str, suffix: &str) -> bool {
    url.as_str()
        == format!(
            "https://github.com/DanielMuellerIR/gitmaster_flash/releases/download/v{version}/Gitmaster-Flash-{suffix}"
        )
}

// Das Plugin prüft beim Download die Signatur über Paket und Kommentar.
// Zusätzlich zum Versionsvergleich muss auch das signierte Zielpaket stimmen.
fn matching_package(update: &Update, suffix: &str) -> bool {
    if !expected_url(&update.download_url, &update.version, suffix) {
        return false;
    }
    let Ok(bytes) = STANDARD.decode(update.signature.trim()) else {
        return false;
    };
    let Ok(text) = std::str::from_utf8(&bytes) else {
        return false;
    };
    let Ok(signature) = minisign_verify::Signature::decode(text) else {
        return false;
    };
    let mut fields = signature.trusted_comment().split('\t');
    fields.next().is_some_and(|s| s.starts_with("timestamp:"))
        && fields.next() == Some(format!("file:Gitmaster-Flash-{suffix}").as_str())
        && fields.next() == Some(format!("version:{}", update.version).as_str())
        && fields.next().is_none()
}

#[tauri::command]
pub(super) fn update_info(app: AppHandle) -> (String, bool) {
    (app.package_info().version.to_string(), package().is_some())
}

#[tauri::command]
pub(super) async fn check_update(
    app: AppHandle,
    state: State<'_, Workspace>,
    updates: State<'_, Updates>,
) -> Result<Option<String>, &'static str> {
    // Früheren Kandidaten vor jeder neuen Prüfung verwerfen, damit ein
    // anschließender Netzwerk- oder Quellfehler keinen Altstand installierbar lässt.
    *updates.0.lock().unwrap() = None;
    let suffix = package().filter(|_| !state.smoke).ok_or("portable")?;
    let updater = app
        .updater_builder()
        .timeout(Duration::from_secs(20))
        .configure_client(|client| {
            client.redirect(Policy::custom(|attempt| {
                if attempt.previous().len() < 5 && trusted_origin(attempt.url()) {
                    attempt.follow()
                } else {
                    attempt.stop()
                }
            }))
        })
        .build()
        .map_err(|_| "config")?;
    let mut next = updater.check().await.map_err(|_| "network")?;
    if let Some(update) = &mut next {
        if !matching_package(update, suffix) {
            return Err("source");
        }
        update.timeout = Some(Duration::from_secs(300));
    }
    let version = next.as_ref().map(|u| u.version.clone());
    *updates.0.lock().unwrap() = next;
    Ok(version)
}

#[tauri::command]
pub(super) async fn install_update(
    window: tauri::WebviewWindow,
    app: AppHandle,
    state: State<'_, Workspace>,
    updates: State<'_, Updates>,
    version: String,
    de: bool,
) -> Result<(), &'static str> {
    // Bis zum Neustart darf kein Git-Schreibvorgang beginnen.
    let _operation = state.begin()?;
    let update = updates
        .0
        .lock()
        .unwrap()
        .take()
        .filter(|u| !state.smoke && u.version == version)
        .ok_or("expired")?;
    let text = if de {
        format!(
            "Version {version} laden und installieren? Gitmaster Flash wird anschließend neu gestartet."
        )
    } else {
        format!("Download and install version {version}? Gitmaster Flash will restart afterwards.")
    };
    if !confirm(&window, "Gitmaster Flash", text).await {
        *updates.0.lock().unwrap() = Some(update);
        return Err("cancelled");
    }
    let bytes = update
        .download(|_, _| {}, || {})
        .await
        .map_err(|_| "download")?;
    tauri::async_runtime::spawn_blocking(move || update.install(bytes))
        .await
        .map_err(|_| "install")?
        .map_err(|_| "install")?;
    app.restart()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_release_assets_for_this_package_and_version() {
        let path = "https://github.com/DanielMuellerIR/gitmaster_flash/releases/download/v1.2.3/Gitmaster-Flash-linux-x64.deb";
        let url = Url::parse(path).unwrap();
        assert!(expected_url(&url, "1.2.3", "linux-x64.deb"));
        assert!(!expected_url(&url, "1.2.4", "linux-x64.deb"));
        assert!(!expected_url(&url, "1.2.3", "linux-x64.AppImage"));
        for other in [
            "http://github.com",
            "https://github.com.invalid",
            "https://github.com:444",
            "https://other@github.com",
        ] {
            let replaced = Url::parse(&path.replace("https://github.com", other)).unwrap();
            assert!(!trusted_origin(&replaced));
            assert!(!expected_url(&replaced, "1.2.3", "linux-x64.deb"));
        }
        assert!(trusted_origin(
            &Url::parse("https://release-assets.githubusercontent.com/item").unwrap()
        ));
    }
}

// Beim Paketbau mit den tatsächlich signierten Artefakten prüfen. Der Test
// erlaubt keine HTTP-Anfrage und ruft die Installationsroutine nie auf.
#[test]
#[ignore = "benötigt fertig signierte Pakete unter GMF_UPDATE_DIR"]
fn verify_release_packages() {
    use tauri::test::{mock_builder, mock_context, noop_assets};
    let root = std::path::PathBuf::from(std::env::var_os("GMF_UPDATE_DIR").unwrap());
    let feed: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("latest.json")).unwrap()).unwrap();
    let conf: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    let plugin = &conf["plugins"]["updater"];
    assert_eq!(plugin["requireSignedVersion"], true);
    let mut context = mock_context(noop_assets());
    context
        .config_mut()
        .plugins
        .0
        .insert("updater".into(), plugin.clone());
    let app = mock_builder()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .build(context)
        .unwrap();
    assert_eq!(feed["version"], env!("CARGO_PKG_VERSION"));
    for (target, suffix) in [
        ("darwin-aarch64-app", "macos-arm64.app.tar.gz"),
        ("windows-aarch64-nsis", "windows-arm64-setup.exe"),
        ("windows-x86_64-nsis", "windows-x64-setup.exe"),
        ("linux-x86_64-appimage", "linux-x64.AppImage"),
        ("linux-x86_64-deb", "linux-x64.deb"),
    ] {
        let updater = app
            .updater_builder()
            .target(target)
            .endpoints(vec![
                plugin["endpoints"][0].as_str().unwrap().parse().unwrap(),
            ])
            .unwrap()
            .version_comparator(|_, _| true)
            .configure_client(|_| panic!("Netzwerkzugriff"))
            .build()
            .unwrap();
        let package = updater.restore_update(feed.clone()).unwrap().unwrap();
        assert!(expected_url(
            &package.download_url,
            &package.version,
            suffix
        ));
        let mut bytes = std::fs::read(root.join(format!("Gitmaster-Flash-{suffix}"))).unwrap();
        assert!(matching_package(&package, suffix));
        let mut swapped = package.clone();
        swapped.download_url = package
            .download_url
            .join("Gitmaster-Flash-other.deb")
            .unwrap();
        assert!(!matching_package(&swapped, "other.deb"));
        package.verify(&bytes).unwrap();
        let mut changed = feed.clone();
        changed["version"] = "999.0.0".into();
        let wrong_version = updater.restore_update(changed).unwrap().unwrap();
        assert!(wrong_version.verify(&bytes).is_err());
        bytes[0] ^= 1;
        assert!(package.verify(&bytes).is_err());
    }
}
