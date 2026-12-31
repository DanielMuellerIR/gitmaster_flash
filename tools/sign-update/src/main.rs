//! Erst die endgültigen, geprüften Installationspakete signieren. Die Tauri-CLI
//! schreibt bei Einzelsignaturen nicht immer die Version ins signierte Kommentarfeld.
use base64::{Engine, engine::general_purpose::STANDARD};
use minisign::{PublicKey, PublicKeyBox, SecretKey, SecretKeyBox, SignatureBox};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::env;
use std::fs::{self, File};
use std::io::{Read, Seek};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const PACKAGES: [(&str, &str, &str, &str); 5] = [
    (
        "darwin-aarch64-app",
        "macos-arm64.app.tar.gz",
        "arm64",
        "app.tar.gz",
    ),
    (
        "linux-x86_64-appimage",
        "linux-x64.AppImage",
        "x64",
        "AppImage",
    ),
    ("linux-x86_64-deb", "linux-x64.deb", "x64", "deb"),
    (
        "windows-aarch64-nsis",
        "windows-arm64-setup.exe",
        "arm64",
        "nsis",
    ),
    (
        "windows-x86_64-nsis",
        "windows-x64-setup.exe",
        "x64",
        "nsis",
    ),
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

fn sha256_file(file: &mut File) -> Result<String> {
    file.rewind()?;
    let mut hash = Sha256::new();
    std::io::copy(file, &mut hash)?;
    file.rewind()?;
    Ok(format!("{:x}", hash.finalize()))
}

fn check_package_format(file: &mut File, format: &str, arch: &str) -> Result<()> {
    let mut head = [0u8; 64];
    let n = file.read(&mut head)?;
    match format {
        "app.tar.gz" => {
            if n < 2 || &head[..2] != b"\x1f\x8b" {
                return Err("macOS-Paket ist kein gzip-Archiv".into());
            }
        }
        "deb" => {
            if n < 8 || &head[..8] != b"!<arch>\n" {
                return Err("Linux-Paket ist kein Debian-Archiv".into());
            }
        }
        "AppImage" => {
            if n < 20 || &head[..4] != b"\x7fELF" {
                return Err("AppImage ist keine ELF-Datei".into());
            }
            let machine = u16::from_le_bytes([head[18], head[19]]);
            if arch == "x64" && machine != 0x003e {
                return Err("AppImage-Architektur passt nicht".into());
            }
        }
        "nsis" => {
            if n < 64 || &head[..2] != b"MZ" {
                return Err("Windows-Installer ist keine PE-Datei".into());
            }
        }
        _ => return Err("Unbekanntes Paketformat".into()),
    }
    Ok(())
}

/// Bindet alle fünf endgültigen Pakete vor dem Signieren an Version,
/// Zielarchitektur, Paketformat und SHA-256 aus `build-manifest.json`.
fn verify_build_manifest(dir: &Path, expected_version: &str) -> Result<Vec<File>> {
    let mut snapshots = Vec::new();
    let manifest_path = dir.join("build-manifest.json");
    let manifest: Value = serde_json::from_slice(&fs::read(&manifest_path)?)?;
    if manifest["version"].as_str() != Some(expected_version) {
        return Err("Build-Nachweis passt nicht zur Workspace-Version".into());
    }
    let platforms = manifest["platforms"]
        .as_object()
        .ok_or("Build-Nachweis ohne Plattformzuordnung")?;
    if platforms.len() != PACKAGES.len() {
        return Err("Build-Nachweis enthält nicht exakt alle fünf Pakete".into());
    }
    for (platform, suffix, arch, format) in PACKAGES {
        let name = format!("Gitmaster-Flash-{suffix}");
        let path = dir.join(&name);
        // Anonyme Kopien bleiben auch bei einem parallelen Neubau an dieselben Bytes gebunden.
        let mut source = File::open(&path)?;
        let mut snapshot = tempfile::tempfile()?;
        if !source.metadata()?.is_file() || std::io::copy(&mut source, &mut snapshot)? == 0 {
            return Err(format!("Fehlendes oder leeres Paket {name}").into());
        }
        let record = platforms
            .get(platform)
            .ok_or("Plattform fehlt im Build-Nachweis")?;
        let expected_sha = record["sha256"]
            .as_str()
            .filter(|s| s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
            .ok_or("Ungültige Prüfsumme im Build-Nachweis")?;
        if record["file"].as_str() != Some(name.as_str())
            || record["version"].as_str() != Some(expected_version)
            || record["arch"].as_str() != Some(arch)
            || record["format"].as_str() != Some(format)
            || record["size"].as_u64() != Some(snapshot.metadata()?.len())
        {
            return Err(format!("Build-Nachweis weicht für {name} ab").into());
        }
        snapshot.rewind()?;
        check_package_format(&mut snapshot, format, arch)?;
        if sha256_file(&mut snapshot)? != expected_sha {
            return Err(format!("Paketbytes weichen vom Build-Nachweis ab: {name}").into());
        }
        snapshots.push(snapshot);
    }
    Ok(snapshots)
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
    // Vor dem ersten Signiervorgang alle fünf Pakete gegen den Build-Nachweis prüfen.
    let snapshots = verify_build_manifest(dir, version)?;
    let secret = if sign { Some(key()?) } else { None };
    let mut feed = json!({"version":version,"platforms":{}});
    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    for ((platform, suffix, _, _), mut snapshot) in PACKAGES.into_iter().zip(snapshots) {
        let name = format!("Gitmaster-Flash-{suffix}");
        let sig_path = dir.join(format!("{name}.sig"));
        let binding = format!("file:{name}\tversion:{version}");
        let signature = if let Some(sk) = &secret {
            let comment = format!("timestamp:{timestamp}\t{binding}");
            snapshot.rewind()?;
            let sig = minisign::sign(Some(&pk), sk, &mut snapshot, Some(&comment), None)?;
            STANDARD.encode(sig.to_string())
        } else {
            fs::read_to_string(&sig_path)?.trim().to_owned()
        };
        let sig = SignatureBox::from_string(&decode(&signature)?)?;
        if !sig.trusted_comment()?.ends_with(&format!("\t{binding}")) {
            return Err("Paketname oder Version weicht ab".into());
        }
        snapshot.rewind()?;
        minisign::verify(&pk, &sig, &mut snapshot, true, false, false)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_bytes(format: &str) -> Vec<u8> {
        let mut data = vec![0u8; 64];
        match format {
            "app.tar.gz" => data[..2].copy_from_slice(b"\x1f\x8b"),
            "deb" => data[..8].copy_from_slice(b"!<arch>\n"),
            "AppImage" => {
                data[..4].copy_from_slice(b"\x7fELF");
                data[18..20].copy_from_slice(&0x003eu16.to_le_bytes());
            }
            "nsis" => data[..2].copy_from_slice(b"MZ"),
            _ => unreachable!(),
        }
        data
    }

    fn write_valid_dir(dir: &Path, version: &str) {
        let mut platforms = serde_json::Map::new();
        for (platform, suffix, arch, format) in PACKAGES {
            let name = format!("Gitmaster-Flash-{suffix}");
            let path = dir.join(&name);
            let bytes = sample_bytes(format);
            fs::write(&path, &bytes).unwrap();
            let digest = sha256_file(&mut File::open(&path).unwrap()).unwrap();
            platforms.insert(
                platform.into(),
                json!({
                    "file": name,
                    "version": version,
                    "arch": arch,
                    "format": format,
                    "size": bytes.len(),
                    "sha256": digest,
                }),
            );
        }
        fs::write(
            dir.join("build-manifest.json"),
            serde_json::to_vec_pretty(&json!({"version": version, "platforms": platforms}))
                .unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn reads_verified_snapshot_after_path_changes() {
        let dir = tempfile::tempdir().unwrap();
        write_valid_dir(dir.path(), "1");
        let mut snapshots = verify_build_manifest(dir.path(), "1").unwrap();
        fs::write(
            dir.path().join("Gitmaster-Flash-macos-arm64.app.tar.gz"),
            b"abc",
        )
        .unwrap();
        let mut bytes = vec![];
        snapshots[0].read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes, sample_bytes("app.tar.gz"));
        let mut abc =
            File::open(dir.path().join("Gitmaster-Flash-macos-arm64.app.tar.gz")).unwrap();
        assert_eq!(
            sha256_file(&mut abc).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn rejects_older_package_placed_under_current_name() {
        let base = env::temp_dir().join(format!("gmf-sign-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        write_valid_dir(&base, "0.34.9");
        assert!(verify_build_manifest(&base, "0.34.9").is_ok());
        // Älteres Paket mit abweichendem Inhalt unter dem aktuellen Namen ablegen.
        let mut older = sample_bytes("nsis");
        older[63] = 0x42;
        fs::write(base.join("Gitmaster-Flash-windows-x64-setup.exe"), older).unwrap();
        assert!(verify_build_manifest(&base, "0.34.9").is_err());
        // Auch ein älterer Build-Nachweis unter aktueller Workspace-Version wird abgelehnt.
        write_valid_dir(&base, "0.34.8");
        assert!(verify_build_manifest(&base, "0.34.9").is_err());
        let _ = fs::remove_dir_all(&base);
    }
}
