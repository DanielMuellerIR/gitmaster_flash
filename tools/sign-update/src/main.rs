//! Erst die endgültigen, geprüften Installationspakete signieren. Die Tauri-CLI
//! schreibt bei Einzelsignaturen nicht immer die Version ins signierte Kommentarfeld.
use base64::{Engine, engine::general_purpose::STANDARD};
use minisign::{PublicKey, PublicKeyBox, SecretKey, SecretKeyBox, SignatureBox};
use serde_json::{Value, json};
use std::env;
use std::fs::{self, File};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const PACKAGES: [(&str, &str); 5] = [
    ("darwin-aarch64-app", "macos-arm64.app.tar.gz"),
    ("linux-x86_64-appimage", "linux-x64.AppImage"),
    ("linux-x86_64-deb", "linux-x64.deb"),
    ("windows-aarch64-nsis", "windows-arm64-setup.exe"),
    ("windows-x86_64-nsis", "windows-x64-setup.exe"),
];
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn decode(text: &str) -> Result<String> {
    Ok(String::from_utf8(STANDARD.decode(text.trim())?)?)
}

fn key() -> Result<SecretKey> {
    let encoded = env::var("TAURI_SIGNING_PRIVATE_KEY")?;
    let password = env::var("TAURI_SIGNING_PRIVATE_KEY_PASSWORD")?;
    let boxed = SecretKeyBox::from_string(&decode(&encoded)?)?;
    Ok(SecretKey::from_box(boxed, Some(password))?)
}

fn run(dir: &Path, sign: bool) -> Result<()> {
    let config: Value = serde_json::from_str(include_str!("../../../src-tauri/tauri.conf.json"))?;
    let public = config["plugins"]["updater"]["pubkey"]
        .as_str()
        .ok_or("pubkey")?;
    let pk = PublicKey::from_box(PublicKeyBox::from_string(&decode(public)?)?)?;
    let version = include_str!("../../../Cargo.toml")
        .split("[workspace.package]")
        .nth(1)
        .ok_or("workspace")?
        .lines()
        .find_map(|s| {
            s.strip_prefix("version = \"")
                .and_then(|v| v.strip_suffix('"'))
        })
        .ok_or("version")?;
    let secret = if sign { Some(key()?) } else { None };
    let mut feed = json!({"version":version,"platforms":{}});
    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    for (platform, suffix) in PACKAGES {
        let name = format!("Gitmaster-Flash-{suffix}");
        let path = dir.join(&name);
        if !path.is_file() || path.metadata()?.len() == 0 {
            return Err(format!("Fehlendes oder leeres Paket {name}").into());
        }
        let sig_path = dir.join(format!("{name}.sig"));
        let binding = format!("file:{name}\tversion:{version}");
        let signature = if let Some(sk) = &secret {
            let comment = format!("timestamp:{timestamp}\t{binding}");
            let sig = minisign::sign(Some(&pk), sk, File::open(&path)?, Some(&comment), None)?;
            STANDARD.encode(sig.to_string())
        } else {
            fs::read_to_string(&sig_path)?.trim().to_owned()
        };
        let sig = SignatureBox::from_string(&decode(&signature)?)?;
        if !sig.trusted_comment()?.ends_with(&format!("\t{binding}")) {
            return Err("Paketname oder Version weicht ab".into());
        }
        minisign::verify(&pk, &sig, File::open(&path)?, true, false, false)?;
        if sign {
            fs::write(sig_path, &signature)?;
        }
        let url = format!(
            "https://github.com/DanielMuellerIR/gitmaster_flash/releases/download/v{version}/{name}"
        );
        feed["platforms"][platform] = json!({"url":url,"signature":signature});
        println!("OK {platform} {version}");
    }
    let file = dir.join("latest.json");
    if sign {
        fs::write(file, serde_json::to_string_pretty(&feed)? + "\n")?;
    } else if serde_json::from_slice::<Value>(&fs::read(file)?)? != feed {
        return Err("Abweichende Update-Metadaten".into());
    }
    Ok(())
}

fn main() -> std::process::ExitCode {
    let args: Vec<_> = env::args_os().collect();
    if args.len() != 3 || !(args[1] == "sign" || args[1] == "verify") {
        eprintln!("gmf-sign-update sign|verify <Verzeichnis>");
        return std::process::ExitCode::FAILURE;
    }
    if run(Path::new(&args[2]), args[1] == "sign").is_err() {
        // Fehler der Schlüsselbibliothek können Teile der Eingabe wiedergeben.
        eprintln!("Paket, Version, Schlüssel oder Signatur ungültig.");
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}
