//! Zusätzliche Messung für Inventare und Details. Registrierte externe
//! Arbeitskopien werden nicht als neue Wurzeln gescannt.
use crate::{Config, Git, Repo, Snapshot, changes::os_path, display, parallel, status};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::AtomicBool;

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Topology {
    pub worktrees: Vec<Worktree>,
    pub submodules: Vec<Module>,
    pub worktrees_error: bool,
    pub submodules_error: bool,
}

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Worktree {
    pub path: String,
    pub head_oid: String,
    pub branch: String,
    pub bare: bool,
    pub detached: bool,
    pub locked: bool,
    pub lock_reason: String,
    pub prunable: bool,
    pub prune_reason: String,
    pub present: Option<bool>,
    pub in_scan_root: bool,
    pub is_current: bool,
}

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Module {
    pub path: String,
    pub path_key: String,
    pub head_oid: Option<String>,
    pub index_oid: Option<String>,
    pub index_entries: Vec<(String, String, u8)>,
    pub checked_out_oid: String,
    pub worktree_kind: String,
    pub initialized: bool,
    pub conflicted: bool,
    pub modified: usize,
    pub deleted: usize,
    pub untracked: usize,
    pub conflicts: usize,
    pub operation: String,
    pub error: bool,
}

pub(crate) fn path_key(raw: &[u8]) -> String {
    use std::fmt::Write;
    let mut key = String::with_capacity(raw.len() * 2);
    for b in raw {
        write!(&mut key, "{b:02x}").unwrap();
    }
    key
}

pub(crate) fn child_path(root: &Path, raw: &[u8]) -> Result<PathBuf, ()> {
    child_path_inner(root, raw, false)
}

/// Für rein lesende Dateiberichte darf ein bereits geprüfter regulärer Elternpfad
/// eine fehlende Arbeitsdatei (`NotADirectory`) tragen, etwa beim Wechsel Verzeichnis -> Datei.
pub(crate) fn child_path_for_read(root: &Path, raw: &[u8]) -> Result<PathBuf, ()> {
    child_path_inner(root, raw, true)
}

fn child_path_inner(root: &Path, raw: &[u8], allow_file_parent: bool) -> Result<PathBuf, ()> {
    let path = Path::new(os_path(raw).map_err(|_| ())?);
    if raw.is_empty() || raw.contains(&0) {
        return Err(());
    }
    let mut result = root.to_owned();
    let mut file_parent = false;
    for component in path.components() {
        let Component::Normal(part) = component else {
            return Err(());
        };
        if part.eq_ignore_ascii_case(".git") {
            return Err(());
        }
        result.push(part);
        if file_parent {
            continue;
        }
        match fs::symlink_metadata(&result) {
            #[cfg(windows)]
            Ok(m) if std::os::windows::fs::MetadataExt::file_attributes(&m) & 0x400 != 0 => {
                return Err(());
            }
            Ok(m) if m.is_symlink() => return Err(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) if allow_file_parent && e.kind() == std::io::ErrorKind::NotADirectory => {
                file_parent = true;
            }
            Err(_) => return Err(()),
            _ => {}
        }
    }
    Ok(result)
}

fn worktrees(git: &Git, row: &Repo) -> Result<Vec<Worktree>, ()> {
    let root = &row.scan_root;
    let mut found = Vec::new();
    let mut record = None;
    let args = ["worktree", "list", "--porcelain", "-z"];
    let data = git.run_git(&args)?;
    for item in data.split(|b| *b == 0) {
        if let Some(raw) = item.strip_prefix(b"worktree ") {
            if record.is_some() {
                return Err(());
            }
            let path = Path::new(os_path(raw).map_err(|_| ())?);
            let resolved = path.canonicalize().unwrap_or_else(|_| path.to_owned());
            let rel = resolved.strip_prefix(root).ok();
            let name = match rel {
                Some(p) if p.as_os_str().is_empty() => ".".into(),
                Some(p) => crate::label(p),
                None => display(path.file_name().unwrap_or_default().as_encoded_bytes()),
            };
            record = Some(Worktree {
                path: name,
                present: path.try_exists().ok(),
                in_scan_root: rel.is_some(),
                is_current: resolved == git.path,
                ..Default::default()
            });
        } else if item.is_empty() {
            if let Some(w) = record.take() {
                found.push(w);
            }
        } else {
            let w = record.as_mut().ok_or(())?;
            if let Some(id) = item.strip_prefix(b"HEAD ") {
                w.head_oid = display(id);
                if !status::oid(&w.head_oid) {
                    return Err(());
                }
            } else if let Some(b) = item.strip_prefix(b"branch refs/heads/") {
                w.branch = display(b);
            } else if item == b"bare" {
                w.bare = true;
            } else if item == b"detached" {
                w.detached = true;
            } else if item == b"locked" || item.starts_with(b"locked ") {
                w.locked = true;
                w.lock_reason = display(item.get(7..).unwrap_or_default());
            } else if item == b"prunable" || item.starts_with(b"prunable ") {
                w.prunable = true;
                w.prune_reason = display(item.get(9..).unwrap_or_default());
            } else {
                return Err(());
            }
        }
    }
    let current = found.iter().find(|w| w.is_current).ok_or(())?;
    if record.is_some()
        || (row.oid.is_empty() && !current.head_oid.bytes().all(|c| c == b'0'))
        || (!row.oid.is_empty() && current.head_oid != row.oid)
        || (row.named_branch && current.branch != row.branch)
        || (!row.named_branch && !row.oid.is_empty() && !current.detached)
        || git.run_git(&args)? != data
    {
        return Err(());
    }
    Ok(found)
}

fn child_state(parent: &Git, raw: &[u8], module: &mut Module) -> Result<(), ()> {
    let path = child_path(parent.path, raw)?;
    module.worktree_kind = if !path.try_exists().map_err(|_| ())? {
        "missing"
    } else if !path.is_dir() {
        "file"
    } else if !path.join(".git").try_exists().map_err(|_| ())? {
        "directory"
    } else {
        "repository"
    }
    .into();
    if module.worktree_kind != "repository" {
        return Ok(());
    }
    let git = Git {
        path: &path,
        config: parent.config,
        cancelled: parent.cancelled,
    };
    let actual = git.run_git(&["rev-parse", "--show-toplevel"])?;
    let dir = Path::new(os_path(actual.strip_suffix(b"\n").ok_or(())?).map_err(|_| ())?);
    if dir.canonicalize().map_err(|_| ())? != path.canonicalize().map_err(|_| ())? {
        return Err(());
    }
    let mut child = Repo::default();
    status::inspect(&git, &mut child)?;
    if git
        .run_git(&["rev-parse", "--verify", "HEAD"])?
        .trim_ascii()
        != child.oid.as_bytes()
    {
        return Err(());
    }
    module.checked_out_oid = child.oid;
    module.initialized = true;
    module.modified = child.modified;
    module.deleted = child.deleted;
    module.untracked = child.untracked;
    module.conflicts = child.conflicts;
    module.operation = child.operation;
    Ok(())
}

fn submodules(git: &Git, row: &Repo) -> Result<Vec<Module>, ()> {
    let args = ["ls-files", "--stage", "-z"];
    let index = git.run_git(&args)?;
    let mut entries = BTreeMap::<&[u8], Vec<_>>::new();
    let mut links = BTreeMap::new();
    let mut paths = BTreeSet::new();
    let tree = if row.oid.is_empty() {
        vec![]
    } else {
        git.run_git(&["ls-tree", "-r", "-z", &row.oid])?
    };
    for (records, is_index) in [(&index, true), (&tree, false)] {
        for line in records.split(|b| *b == 0).filter(|l| !l.is_empty()) {
            let tab = line.iter().position(|b| *b == b'\t').ok_or(())?;
            let path = &line[tab + 1..];
            let mut fields = std::str::from_utf8(&line[..tab])
                .map_err(|_| ())?
                .split(' ');
            let mode = fields.next().ok_or(())?;
            if mode == "160000" {
                paths.insert(path);
            }
            if is_index {
                let id = fields.next().ok_or(())?;
                let stage = fields.next().ok_or(())?.parse::<u8>().map_err(|_| ())?;
                if !status::oid(id) || stage > 3 {
                    return Err(());
                }
                entries
                    .entry(path)
                    .or_default()
                    .push((mode.to_owned(), id.to_owned(), stage));
            } else if mode == "160000" {
                if fields.next() != Some("commit") {
                    return Err(());
                }
                let oid = fields.next().ok_or(())?;
                if !status::oid(oid) {
                    return Err(());
                }
                links.insert(path, oid.to_string());
            }
        }
    }
    let mut result = Vec::new();
    for path in paths {
        let index_entries = entries.remove(path).unwrap_or_default();
        let mut item = Module {
            path: display(path),
            path_key: path_key(path),
            head_oid: links.remove(path),
            index_oid: index_entries
                .iter()
                .find(|(mode, _, stage)| mode == "160000" && *stage == 0)
                .map(|(_, id, _)| id.clone()),
            conflicted: index_entries.iter().any(|(_, _, stage)| *stage != 0),
            index_entries,
            ..Default::default()
        };
        if child_state(git, path, &mut item).is_err() {
            item.error = true;
            item.worktree_kind = "unavailable".into();
        }
        result.push(item);
    }
    if git.run_git(&args)? != index {
        return Err(());
    }
    if !row.oid.is_empty()
        && git
            .run_git(&["rev-parse", "--verify", "HEAD"])?
            .trim_ascii()
            != row.oid.as_bytes()
    {
        return Err(());
    }
    Ok(result)
}

impl Topology {
    pub(crate) fn inspect(git: &Git, repo: &Repo) -> Self {
        let mut data = Self::default();
        match worktrees(git, repo) {
            Ok(v) => data.worktrees = v,
            Err(()) => data.worktrees_error = true,
        }
        match submodules(git, repo) {
            Ok(v) => data.submodules = v,
            Err(()) => data.submodules_error = true,
        }
        data
    }
    pub fn incomplete(&self) -> bool {
        self.worktrees_error || self.submodules_error || self.submodules.iter().any(|m| m.error)
    }
}

impl Snapshot {
    pub fn inspect_topology(&mut self, config: &Config) {
        parallel(&mut self.repos, |r| {
            if r.unknown {
                return;
            }
            let git = Git {
                path: &r.path,
                config,
                cancelled: &AtomicBool::new(false),
            };
            let details = Topology::inspect(&git, r);
            if details.incomplete() {
                r.access = true;
                r.review = true;
            }
            r.topology = Some(details);
        });
    }
}

type Rows = Vec<(String, String)>;
impl Topology {
    pub fn summary(&self, de: bool) -> (Rows, Rows) {
        let tr = |a: &'static str, b: &'static str| if de { a } else { b };
        let short = |id: &str| {
            if id.is_empty() {
                "—".to_string()
            } else {
                id.chars().take(8).collect()
            }
        };
        let mut trees = vec![];
        for w in &self.worktrees {
            let mut labels = vec![if w.bare {
                "bare".into()
            } else if w.detached {
                format!("HEAD {}", short(&w.head_oid))
            } else {
                w.branch.clone()
            }];
            if w.locked {
                labels.push(tr("gesperrt", "locked").into());
            }
            if w.prunable {
                labels.push(tr("verwaist", "prunable").into());
            }
            if w.present == Some(false) {
                labels.push(tr("fehlt", "missing").into());
            }
            if w.is_current {
                labels.push(tr("hier", "current").into());
            }
            trees.push((w.path.clone(), labels.join(" · ")));
        }
        let mut modules = vec![];
        for m in &self.submodules {
            let mut info = format!(
                "HEAD {} · Index {} · Checkout {}",
                short(m.head_oid.as_deref().unwrap_or("")),
                short(m.index_oid.as_deref().unwrap_or("")),
                short(&m.checked_out_oid)
            );
            if m.error {
                info.push_str(" · ?");
            } else if !m.initialized {
                info.push_str(tr(" · nicht initialisiert", " · not initialized"));
            }
            if m.conflicted || m.conflicts > 0 {
                info.push_str(tr(" · Konflikt", " · conflict"));
            }
            if m.modified + m.deleted + m.untracked > 0 {
                info.push_str(&format!(
                    " · M{} D{} ?{}",
                    m.modified, m.deleted, m.untracked
                ));
            }
            modules.push((m.path.clone(), info));
        }
        let missing = || {
            (
                "?".into(),
                tr("Prüfung unvollständig", "Inspection incomplete").into(),
            )
        };
        if self.worktrees_error {
            trees.push(missing());
        }
        if self.submodules_error {
            modules.push(missing());
        }
        (trees, modules)
    }
}
