//! Der entfernte Befehl ist konstant. Nur der Rust-Leser auf der Gegenseite
//! löst den als JSON auf stdin übergebenen Ordner auf.
use crate::{
    Snapshot,
    inventory::{Finding, LIMIT},
};
use std::{
    io::{Read, Seek, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::AtomicBool,
    time::Duration,
};
type Result<T> = std::result::Result<T, &'static str>;
const MAX_REQUEST: u64 = 64 * 1024;

pub struct Peer {
    host: String,
    folder: String,
}

impl Peer {
    pub fn parse(target: &str, root: &Path) -> Result<Self> {
        let (host, path) = target
            .split_once(':')
            .map_or((target, None), |(h, p)| (h, Some(p)));
        if host.is_empty()
            || host.len() > 255
            || host.matches('@').count() > 1
            || host.split('@').any(|s| {
                s.is_empty()
                    || s.starts_with(['-', '.'])
                    || !s
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"-._".contains(&c))
            })
        {
            return Err("target");
        }
        let folder = if let Some(path) = path {
            path.to_owned()
        } else {
            let root = root.canonicalize().map_err(|_| "folder")?;
            let relative = std::env::home_dir()
                .and_then(|h| h.canonicalize().ok())
                .and_then(|h| root.strip_prefix(h).ok().map(PathBuf::from));
            let path = relative.map_or(root, |p| Path::new("~").join(p));
            let folder = path.to_str().ok_or("target")?.to_owned();
            #[cfg(windows)]
            let folder = folder.trim_start_matches(r"\\?\").replace('\\', "/");
            folder
        };
        validate(&folder)?;
        Ok(Self {
            host: host.to_owned(),
            folder,
        })
    }
    pub fn description(&self) -> String {
        format!("{} · {}", self.host, self.folder)
    }
    pub fn compare(&self, local: &Snapshot) -> Result<Vec<Finding>> {
        let mut input = tempfile::tempfile().map_err(|_| "scratch")?;
        let data = serde_json::to_vec(&self.folder).map_err(|_| "target")?;
        if data.len() as u64 > MAX_REQUEST {
            return Err("target");
        }
        input
            .write_all(&data)
            .and_then(|_| input.rewind())
            .map_err(|_| "scratch")?;
        let mut cmd = Command::new("ssh");
        cmd.args([
            "-T",
            "-o",
            "BatchMode=yes",
            "-o",
            "StrictHostKeyChecking=yes",
            "-o",
            "ConnectTimeout=10",
            "-o",
            "ClearAllForwardings=yes",
            "-o",
            "ForwardAgent=no",
            "-o",
            "ForwardX11=no",
            "--",
            &self.host,
            "gmf-rs --inventory-stdin",
        ])
        .stdin(input)
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
        let (code, bytes) = crate::git::run_bounded(
            cmd,
            LIMIT,
            Duration::from_secs(120),
            &AtomicBool::new(false),
            true,
        )
        .map_err(|_| "ssh")?;
        if code != 0 {
            return Err("ssh");
        }
        local.compare_bytes(&bytes)
    }
}
fn validate(folder: &str) -> Result<()> {
    if folder.is_empty()
        || folder
            .chars()
            .any(|c| c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
    {
        return Err("target");
    }
    Ok(())
}
pub fn requested_root(input: impl Read) -> Result<PathBuf> {
    let mut data = vec![];
    input
        .take(MAX_REQUEST + 1)
        .read_to_end(&mut data)
        .map_err(|_| "target")?;
    if data.len() as u64 > MAX_REQUEST {
        return Err("target");
    }
    let path: String = serde_json::from_slice(&data).map_err(|_| "target")?;
    validate(&path)?;
    if path == "~" || path.starts_with("~/") {
        let mut home = std::env::home_dir().ok_or("folder")?;
        let rest = path.get(2..).unwrap_or("");
        if rest.starts_with('/') || Path::new(rest).is_absolute() {
            return Err("target");
        }
        home.push(rest);
        Ok(home)
    } else {
        Ok(path.into())
    }
}
