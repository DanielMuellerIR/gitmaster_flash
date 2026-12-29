//! Gemeinsamer lokaler Scan für Desktop und CLI. Git-Aktionen und
//! Netzwerkzugriffe laufen nur auf ausdrückliche Anforderung.
pub mod changes;
pub mod details;
mod git;
pub mod inventory;
pub mod publication;
mod refs;
pub mod ssh;
pub mod stash;
mod status;
pub mod topology;

use git::Git;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Instant, SystemTime};

#[derive(Deserialize)]
#[serde(default)]
pub struct Config {
    pub compact_from: usize,
    pub skip_dirs: Vec<String>,
    pub sync_remote_names: Vec<String>,
    pub sync_remote_hosts: Vec<String>,
    pub publication_excludes: BTreeMap<String, Vec<String>>,
    pub git_timeout: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            compact_from: 20,
            skip_dirs: [
                "node_modules",
                "Library",
                ".Trash",
                "venv",
                ".venv",
                "__pycache__",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            sync_remote_names: vec!["origin".into()],
            sync_remote_hosts: vec![],
            publication_excludes: BTreeMap::new(),
            git_timeout: 10,
        }
    }
}

impl Config {
    pub fn load() -> Result<Self, &'static str> {
        // Die Git-Fixtures der Unit-Tests dürfen keine privaten Zielregeln
        // übernehmen. Die Einstiegstests prüfen das Laden mit eigenem HOME.
        if cfg!(test) {
            return Ok(Self {
                sync_remote_hosts: vec!["example.org".into()],
                ..Self::default()
            });
        }
        let home = std::env::home_dir().ok_or("config")?;
        match fs::read(home.join(".config/gitmaster_flash/config.json")) {
            Ok(raw) => serde_json::from_slice(&raw).map_err(|_| "config"),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(_) => Err("config"),
        }
    }
}

#[derive(Default, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Repo {
    pub name: String,
    pub branch: String,
    pub named_branch: bool,
    pub oid: String,
    pub modified: usize,
    pub deleted: usize,
    pub untracked: usize,
    pub conflicts: usize,
    pub operation: String,
    pub stashes: usize,
    pub modules: usize,
    pub access: bool,
    pub unknown: bool,
    pub publish: bool,
    pub review: bool,
    pub files: Vec<(char, String)>,
    pub branches: Vec<(String, String, String, &'static str)>,
    pub other_branches: usize,
    pub branch_ids: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topology: Option<topology::Topology>,
    pub uncovered_commits: BTreeMap<String, usize>,
    pub remotes: Vec<Remote>,
    #[serde(skip)]
    path: PathBuf,
    #[serde(skip)]
    scan_root: PathBuf,
    #[serde(skip)]
    destination: Option<publication::Destination>,
    #[serde(skip)]
    raw_files: Vec<Vec<u8>>,
    #[serde(skip)]
    file_states: Vec<[u8; 2]>,
}

impl Repo {
    /// Nur der Shell-Wrapper benötigt zum Verzeichniswechsel den Originalpfad.
    pub fn directory(&self) -> &Path {
        &self.path
    }

    pub fn changed(&self) -> bool {
        self.modified + self.deleted + self.untracked + self.conflicts + self.modules + self.stashes
            > 0
            || !self.operation.is_empty()
    }
}

#[derive(Default, Serialize, Deserialize, Clone)]
pub struct Remote {
    #[serde(skip)]
    destination: Option<publication::Destination>,
    pub name: String,
    #[serde(default, rename = "endpointId")]
    pub endpoint_id: String,
    #[serde(default)]
    pub tip: String,
    pub sync: bool,
    pub public: bool,
    pub ahead: usize,
    pub behind: usize,
    pub checked: bool,
    pub missing: bool,
    pub error: bool,
    pub equal: bool,
    pub different: bool,
    pub history: bool,
    pub exclusions: usize,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub format: &'static str,
    pub root: String,
    pub time: u128,
    pub phase: &'static str,
    pub local_ms: u128,
    pub elapsed_ms: u128,
    pub repos: Vec<Repo>,
}

// Terminal-Steuerfolgen, Zeilenumbrüche und ungültige Bytes nie roh darstellen.
// Verdoppelte Backslashes halten die Darstellung von echten Escape-Texten getrennt.
fn display(bytes: &[u8]) -> String {
    let mut out = String::new();
    for chunk in bytes.utf8_chunks() {
        for c in chunk.valid().chars() {
            if c == '\\'
                || c.is_control()
                || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
            {
                out.extend(c.escape_default());
            } else {
                out.push(c);
            }
        }
        for b in chunk.invalid() {
            out.push_str(&format!("\\x{b:02x}"));
        }
    }
    out
}

fn label(path: &Path) -> String {
    path.components()
        .map(|c| display(c.as_os_str().as_encoded_bytes()))
        .collect::<Vec<_>>()
        .join("/")
}

fn discover(root: &Path, config: &Config, cancelled: &AtomicBool) -> std::io::Result<Vec<Repo>> {
    let mut todo = vec![root.to_owned()];
    let mut repos = Vec::new();
    while let Some(path) = todo.pop() {
        if cancelled.load(Ordering::Relaxed) {
            break;
        }
        if path.join(".git").try_exists()? {
            let name = if path == root {
                label(path.file_name().map(Path::new).unwrap_or(root))
            } else {
                label(path.strip_prefix(root).unwrap())
            };
            repos.push(Repo {
                path,
                scan_root: root.into(),
                name,
                review: true,
                ..Repo::default()
            });
            continue;
        }
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            if !entry.file_type()?.is_dir()
                || config
                    .skip_dirs
                    .iter()
                    .any(|d| entry.file_name() == d.as_str())
            {
                continue;
            }
            todo.push(entry.path());
        }
    }
    repos.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(repos)
}

fn parallel(repos: &mut [Repo], inspect: impl Fn(&mut Repo) + Sync) {
    let workers = std::thread::available_parallelism()
        .map_or(4, usize::from)
        .min(8);
    let queue = std::sync::Mutex::new(repos.iter_mut());
    std::thread::scope(|scope| {
        for _ in 0..workers.min(queue.lock().unwrap().len()) {
            scope.spawn(|| {
                loop {
                    let Some(row) = queue.lock().unwrap().next() else {
                        break;
                    };
                    inspect(row);
                }
            });
        }
    });
}

/// Zwei frühe Stände für die Oberfläche. Die CLI erhält nur den fertigen Stand.
pub fn scan(
    root: &Path,
    config: &Config,
    progress: impl Fn(&Snapshot),
) -> Result<Snapshot, &'static str> {
    scan_with_cancel(root, config, &AtomicBool::new(false), progress)
}

pub fn scan_with_cancel(
    root: &Path,
    config: &Config,
    cancelled: &AtomicBool,
    progress: impl Fn(&Snapshot),
) -> Result<Snapshot, &'static str> {
    let started = Instant::now();
    if !root.is_dir() {
        return Err("folder");
    }
    let root = root.canonicalize().map_err(|_| "folder")?;
    let mut data = Snapshot {
        format: "gmf.local.v1",
        root: label(root.file_name().map(Path::new).unwrap_or(&root)),
        time: SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis(),
        phase: "names",
        local_ms: 0,
        elapsed_ms: 0,
        repos: discover(&root, config, cancelled).map_err(|_| "folder")?,
    };
    if cancelled.load(Ordering::Relaxed) {
        return Err("cancelled");
    }
    progress(&data);
    parallel(&mut data.repos, |repo| {
        let path = repo.path.clone();
        let git = Git {
            path: &path,
            config,
            cancelled,
        };
        if status::inspect(&git, repo).is_err() {
            repo.unknown = true;
            repo.access = true;
        }
    });
    if cancelled.load(Ordering::Relaxed) {
        return Err("cancelled");
    }
    data.local_ms = started.elapsed().as_millis();
    data.phase = "local";
    progress(&data);
    parallel(&mut data.repos, |repo| {
        if repo.unknown {
            return;
        }
        let path = repo.path.clone();
        let git = Git {
            path: &path,
            config,
            cancelled,
        };
        if refs::inspect(&git, repo).is_err() {
            repo.remotes.clear();
            repo.branches.clear();
            repo.branch_ids.clear();
            repo.access = true;
            return;
        }
        repo.access = repo.remotes.iter().any(|r| r.error);
        repo.publish = repo.named_branch
            && repo.remotes.iter().any(|r| {
                r.public && !r.error && !r.equal && (r.different || r.ahead > 0 || r.missing)
            });
        repo.review = repo.access
            || repo.publish
            || repo.other_branches > 0
            || repo.changed()
            || !repo.named_branch
            || !repo
                .remotes
                .iter()
                .any(|r| r.sync && !r.missing && r.ahead == 0 && r.behind == 0);
    });
    if cancelled.load(Ordering::Relaxed) {
        return Err("cancelled");
    }
    data.phase = "complete";
    data.elapsed_ms = started.elapsed().as_millis();
    Ok(data)
}

#[derive(Serialize)]
pub struct FileDiff {
    pub staged: String,
    pub unstaged: String,
}

impl Snapshot {
    /// Nur eine Datei aus dieser Messung zulassen. Rohpfade bleiben im Kern.
    pub fn file_diff(&self, repo: usize, file: usize) -> Result<FileDiff, &'static str> {
        let row = self.repos.get(repo).ok_or("selection")?;
        let path = row.raw_files.get(file).ok_or("selection")?;
        if row.unknown {
            return Err("unknown");
        }
        if row.files.get(file).ok_or("selection")?.0 == 'U' {
            return Err("untracked");
        }
        #[cfg(unix)]
        let file = <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(path);
        #[cfg(windows)]
        let file = std::ffi::OsStr::new(std::str::from_utf8(path).map_err(|_| "path")?);
        let git = Git {
            path: &row.path,
            config: &Config::load()?,
            cancelled: &AtomicBool::new(false),
        };
        let read = |staged| {
            let mut args = vec![
                "--literal-pathspecs",
                "diff",
                "--no-color",
                "--no-textconv",
                "--no-ext-diff",
                "--no-renames",
                "--submodule=short",
                "--ignore-submodules=none",
            ];
            if staged {
                args.push("--cached");
            }
            args.push("--");
            let (code, bytes) = git.command(&args, Some(file))?;
            if code != 0 {
                return Err("diff");
            }
            if bytes.iter().filter(|b| **b == b'\n').count() > 4000 {
                return Err("large");
            }
            Ok(String::from_utf8_lossy(&bytes).into_owned())
        };
        Ok(FileDiff {
            staged: read(true)?,
            unstaged: read(false)?,
        })
    }
}
