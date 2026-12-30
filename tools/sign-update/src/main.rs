//! Erst die endgültigen, geprüften Installationspakete signieren. Die Tauri-CLI
//! schreibt bei Einzelsignaturen nicht immer die Version ins signierte Kommentarfeld.
use base64::{Engine, engine::general_purpose::STANDARD};
use minisign::{PublicKey, PublicKeyBox, SecretKey, SecretKeyBox, SignatureBox};
use serde_json::{Value, json};
use std::env;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const PACKAGES: [(&str, &str, &str, &str); 5] = [
    ("darwin-aarch64-app", "macos-arm64.app.tar.gz", "arm64", "app.tar.gz"),
    ("linux-x86_64-appimage", "linux-x64.AppImage", "x64", "AppImage"),
    ("linux-x86_64-deb", "linux-x64.deb", "x64", "deb"),
    ("windows-aarch64-nsis", "windows-arm64-setup.exe", "arm64", "nsis"),
    ("windows-x86_64-nsis", "windows-x64-setup.exe", "x64", "nsis"),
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

fn sha256_file(path: &Path) -> Result<String> {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut state: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let compress = |state: &mut [u32; 8], block: &[u8; 64]| {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(block[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        for (slot, delta) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *slot = slot.wrapping_add(delta);
        }
    };
    let mut file = File::open(path)?;
    let mut buf = [0u8; 64 * 1024];
    let mut tail = Vec::with_capacity(64);
    let mut total: u64 = 0;
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        total += n as u64;
        let mut slice = &buf[..n];
        if !tail.is_empty() {
            let need = 64 - tail.len();
            if slice.len() < need {
                tail.extend_from_slice(slice);
                continue;
            }
            tail.extend_from_slice(&slice[..need]);
            compress(&mut state, tail.as_slice().try_into().unwrap());
            tail.clear();
            slice = &slice[need..];
        }
        let chunks = slice.chunks_exact(64);
        let rem = chunks.remainder();
        for chunk in chunks {
            compress(&mut state, chunk.try_into().unwrap());
        }
        tail.extend_from_slice(rem);
    }
    tail.push(0x80);
    if tail.len() > 56 {
        tail.resize(64, 0);
        compress(&mut state, tail.as_slice().try_into().unwrap());
        tail.clear();
    }
    tail.resize(56, 0);
    tail.extend_from_slice(&(total * 8).to_be_bytes());
    compress(&mut state, tail.as_slice().try_into().unwrap());
    let mut out = String::with_capacity(64);
    for word in state {
        use std::fmt::Write;
        let _ = write!(&mut out, "{word:08x}");
    }
    Ok(out)
}

fn check_package_format(path: &Path, format: &str, arch: &str) -> Result<()> {
    let mut file = File::open(path)?;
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
fn verify_build_manifest(dir: &Path, expected_version: &str) -> Result<()> {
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
        if !path.is_file() || path.metadata()?.len() == 0 {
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
            || record["size"].as_u64() != Some(path.metadata()?.len())
        {
            return Err(format!("Build-Nachweis weicht für {name} ab").into());
        }
        check_package_format(&path, format, arch)?;
        if sha256_file(&path)? != expected_sha {
            return Err(format!("Paketbytes weichen vom Build-Nachweis ab: {name}").into());
        }
    }
    Ok(())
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
    verify_build_manifest(dir, version)?;
    let secret = if sign { Some(key()?) } else { None };
    let mut feed = json!({"version":version,"platforms":{}});
    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    for (platform, suffix, _, _) in PACKAGES {
        let name = format!("Gitmaster-Flash-{suffix}");
        let path = dir.join(&name);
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
            let digest = sha256_file(&path).unwrap();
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
