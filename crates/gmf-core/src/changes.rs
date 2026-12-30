//! Lokale Dateiansicht. Die Oberfläche kennt nur Indizes dieser Messung.
//! Bei Umbenennungen bleiben Quelllöschung und Ziel getrennt auswählbar.
mod write;

use super::{Config, Git, Repo, Snapshot, display, status};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

type Result<T> = std::result::Result<T, &'static str>;
type Index = BTreeMap<Vec<u8>, Vec<u8>>;

#[derive(Serialize)]
pub struct Change {
    pub name: String,
    pub staged: bool,
    pub unstaged: bool,
    pub code: char,
    #[serde(skip)]
    raw: Vec<u8>,
}

#[derive(Serialize)]
pub struct Changes {
    pub name: String,
    pub branch: String,
    pub head: String,
    pub files: Vec<Change>,
    pub blocked: Option<&'static str>,
    #[serde(rename = "commitBlocked")]
    pub commit_blocked: Option<&'static str>,
    #[serde(skip)]
    path: PathBuf,
    #[serde(skip)]
    index: Index,
    #[serde(skip)]
    generation: Arc<()>,
}

#[derive(PartialEq)]
enum Layer {
    Total,
    Staged,
    Unstaged,
}

#[derive(Serialize)]
pub struct Preview {
    pub text: String,
    pub binary: bool,
    #[serde(skip)]
    path: Vec<u8>,
    #[serde(skip)]
    generation: Arc<()>,
    #[serde(skip)]
    layer: Layer,
    #[serde(skip)]
    working: Option<Working>,
}

#[derive(PartialEq)]
struct Working {
    oid: String,
    executable: bool,
}

pub(crate) fn os_path(raw: &[u8]) -> Result<&OsStr> {
    #[cfg(unix)]
    return Ok(<OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(raw));
    #[cfg(windows)]
    return Ok(OsStr::new(std::str::from_utf8(raw).map_err(|_| "path")?));
}

impl Snapshot {
    pub fn changes(&self, repo: usize) -> Result<Changes> {
        let row = self.repos.get(repo).ok_or("selection")?;
        if self.phase != "complete" || row.unknown {
            return Err("selection");
        }
        Changes::read(&row.path, &row.name)
    }
}

fn inspect(git: &Git) -> Result<Repo> {
    let mut repo = Repo::default();
    status::inspect_files(git, &mut repo, true).map_err(|_| "changed")?;
    Ok(repo)
}

fn parse_index(data: &[u8]) -> Result<Index> {
    let mut index = Index::new();
    for line in data.split(|&v| v == 0).filter(|v| !v.is_empty()) {
        // -v meldet u. a. assume-unchanged und skip-worktree. Solche Einträge
        // lassen sich nicht mit einer gewöhnlichen Dateivorschau freigeben.
        let line = line.strip_prefix(b"H ").ok_or("index")?;
        let sep = line.iter().position(|&b| b == b'\t').ok_or("index")?;
        let (entry, name) = line.split_at(sep);
        if !entry.ends_with(b" 0") || index.insert(name[1..].to_vec(), entry.to_vec()).is_some() {
            return Err("index");
        }
    }
    Ok(index)
}

fn read_index(git: &Git) -> Result<Index> {
    parse_index(
        &git.run_git(&["ls-files", "-v", "--stage", "-z"])
            .map_err(|_| "git")?,
    )
}

pub(crate) fn supported(git: &Git, row: &Repo) -> Result<()> {
    if !row.operation.is_empty() || row.conflicts > 0 {
        return Err("operation");
    }
    // Ein Platzhalter von add -N trägt dieselbe Blob-ID wie eine vorgemerkte
    // leere Datei. Die Statusinformation muss diese Zustände unterscheiden.
    if row.file_states.contains(b".A") {
        return Err("intent");
    }
    let missing = row.oid.is_empty();
    if (!missing && !row.named_branch) || row.branch.is_empty() {
        return Err("branch");
    }
    let dir = git.path.join(".git");
    if git.path.canonicalize().ok().as_deref() != Some(git.path)
        || !git.local_directory()
        || !dir.is_dir()
        || dir.is_symlink()
        || dir.join("commondir").exists()
        || dir.join("index").is_symlink()
        || dir.join("info/grafts").exists()
        || !git
            .run_git(&["rev-parse", "--shared-index-path"])
            .map_err(|_| "git")?
            .trim_ascii()
            .is_empty()
        || !matches!(git.run(&["config", "--get", "core.worktree"]), Ok((1, _)))
    {
        return Err("unsupported");
    }
    for key in ["core.sparseCheckout", "core.splitIndex"] {
        match git.run(&["config", "--type=bool", "--get", key]) {
            Ok((1, _)) => {}
            Ok((0, value)) if value.trim_ascii() == b"false" => {}
            _ => return Err("unsupported"),
        }
    }
    let reference = format!("refs/heads/{}", row.branch);
    let direct = match git.run(&["symbolic-ref", "--no-recurse", "-q", &reference]) {
        Ok((1, _)) => true,
        Ok((128, _)) => missing,
        _ => false,
    };
    if !direct
        || git
            .run_git(&["symbolic-ref", "--no-recurse", "-q", "HEAD"])
            .map_err(|_| "git")?
            .trim_ascii()
            != reference.as_bytes()
    {
        return Err("branch");
    }
    Ok(())
}

impl Changes {
    fn read(path: &Path, name: &str) -> Result<Self> {
        let git = Git {
            path,
            config: &Config::load()?,
            cancelled: &AtomicBool::new(false),
        };
        let row = inspect(&git)?;
        let mut blocked = supported(&git, &row).err();
        let index = if blocked.is_none() {
            match read_index(&git) {
                Ok(data) => data,
                Err(reason) => {
                    blocked = Some(reason);
                    Index::new()
                }
            }
        } else {
            Index::new()
        };
        let commit_blocked = blocked.or_else(|| write::no_hooks(&git, true).err());
        let mut files: Vec<Change> = Vec::new();
        let mut positions = BTreeMap::new();
        for ((raw, xy), (code, label)) in row
            .raw_files
            .into_iter()
            .zip(row.file_states)
            .zip(row.files)
        {
            // Nach rm --cached kann derselbe Pfad zusätzlich unversioniert sein.
            if let Some(&pos) = positions.get(&raw) {
                let item: &mut Change = &mut files[pos];
                item.staged |= xy[0] != b'.';
                item.unstaged |= xy[1] != b'.';
                continue;
            }
            positions.insert(raw.clone(), files.len());
            files.push(Change {
                name: label,
                raw,
                code: if xy[0] == b'A' { 'A' } else { code },
                staged: xy[0] != b'.',
                unstaged: xy[1] != b'.',
            });
        }
        Ok(Self {
            name: name.into(),
            branch: row.branch,
            head: row.oid,
            files,
            blocked,
            commit_blocked,
            path: path.into(),
            index,
            generation: Arc::new(()),
        })
    }

    /// Der Aufrufer verwendet die Dateinummer dieser Ansicht. Anzeigenamen sind
    /// weder Pfade noch Befehlsargumente. Nur bestehende Arbeitsdateien öffnen.
    pub fn working_file(&self, file: usize) -> Result<PathBuf> {
        let entry = self.files.get(file).ok_or("selection")?;
        let path = entry.resolve(&self.path)?;
        let resolved = path.canonicalize().map_err(|_| "missing")?;
        if !resolved.starts_with(&self.path) || !resolved.is_file() || resolved != path {
            return Err("path");
        }
        Ok(resolved)
    }

    pub fn refresh(&self) -> Result<Self> {
        Self::read(&self.path, &self.name)
    }

    fn validate(&self, git: &Git) -> Result<Repo> {
        if let Some(reason) = self.blocked {
            return Err(reason);
        }
        let now = inspect(git)?;
        supported(git, &now)?;
        if now.oid != self.head || now.branch != self.branch || read_index(git)? != self.index {
            return Err("changed");
        }
        Ok(now)
    }

    fn validate_file(&self, git: &Git, entry: &Change) -> Result<()> {
        let now = self.validate(git)?;
        // Auch ein anderer Bearbeitungszustand derselben Datei kann eine
        // zusätzliche Rückfrage erfordern, etwa nach einer Teilvormerkung.
        let mut flags = (false, false);
        for (raw, xy) in now.raw_files.iter().zip(now.file_states) {
            if raw == &entry.raw {
                flags.0 |= xy[0] != b'.';
                flags.1 |= xy[1] != b'.';
            }
        }
        if flags != (entry.staged, entry.unstaged) {
            return Err("changed");
        }
        Ok(())
    }

    pub fn selected(&self, ids: &[usize]) -> Result<Vec<&Change>> {
        let mut seen = BTreeSet::new();
        if ids.is_empty() {
            return Err("selection");
        }
        ids.iter()
            .map(|&id| {
                self.files
                    .get(id)
                    .filter(|c| c.staged && seen.insert(id))
                    .ok_or("selection")
            })
            .collect()
    }
}

impl Change {
    fn resolve(&self, root: &Path) -> Result<PathBuf> {
        let name = os_path(&self.raw)?;
        let mut path = root.to_owned();
        for part in Path::new(name).components() {
            let std::path::Component::Normal(part) = part else {
                return Err("path");
            };
            if part.eq_ignore_ascii_case(".git") {
                return Err("path");
            }
            path.push(part);
            if let Ok(meta) = fs::symlink_metadata(&path) {
                #[cfg(windows)]
                let link = std::os::windows::fs::MetadataExt::file_attributes(&meta) & 0x400 != 0;
                #[cfg(unix)]
                let link = meta.is_symlink();
                if link {
                    return Err("path");
                }
            }
        }
        Ok(path)
    }

    fn working(&self, git: &Git) -> Result<Working> {
        let name = os_path(&self.raw)?;
        let path = self.resolve(git.path)?;
        let meta = match fs::symlink_metadata(&path) {
            Ok(m) if m.is_dir() => {
                return Ok(Working {
                    oid: String::new(),
                    executable: false,
                });
            }
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                ) =>
            {
                return Ok(Working {
                    oid: String::new(),
                    executable: false,
                });
            }
            other => other.map_err(|_| "path")?,
        };
        if !meta.is_file() {
            return Err("path");
        }
        #[cfg(unix)]
        let executable = std::os::unix::fs::PermissionsExt::mode(&meta.permissions()) & 0o111 != 0;
        #[cfg(windows)]
        let executable = false;
        let (code, hash) = git.command(&["hash-object", "--"], Some(name))?;
        let oid = display(hash.trim_ascii());
        if code != 0 || !status::oid(&oid) {
            return Err("changed");
        }
        Ok(Working { oid, executable })
    }
}

impl Changes {
    pub fn preview(&self, file: usize, layer: &str) -> Result<Preview> {
        let entry = self.files.get(file).ok_or("selection")?;
        let git = Git {
            path: &self.path,
            config: &Config::load()?,
            cancelled: &AtomicBool::new(false),
        };
        if self.blocked.is_none() {
            self.validate_file(&git, entry)?;
        }
        let layer = match layer {
            "total" => Layer::Total,
            "staged" if entry.staged => Layer::Staged,
            "unstaged" if entry.unstaged => Layer::Unstaged,
            _ => return Err("selection"),
        };
        let staged = layer == Layer::Staged;
        let total = layer == Layer::Total;
        let working = if staged {
            None
        } else {
            Some(entry.working(&git)?)
        };
        let new_file = !staged
            && (entry.code == 'U'
                || entry.unstaged
                    && !self.index.contains_key(&entry.raw)
                    && self.blocked.is_none()
                    && !total
                || total && self.head.is_empty());
        let mut args = vec![
            "diff",
            "--no-color",
            "--no-textconv",
            "--no-ext-diff",
            "--no-renames",
            "--submodule=short",
            "--ignore-submodules=none",
        ];
        let name = os_path(&entry.raw)?;
        let (code, bytes) = if new_file {
            args.extend(["--no-index", "--", "/dev/null"]);
            // Selbst nach -- hat der einzelne Bindestrich die Bedeutung stdin.
            let file = Path::new(".").join(name);
            git.command(&args, Some(file.as_os_str()))?
        } else if total
            && entry.staged
            && entry.unstaged
            && !self.index.contains_key(&entry.raw)
            && self.blocked.is_none()
            && working.as_ref().is_some_and(|w| !w.oid.is_empty())
        {
            // Nach rm --cached ignoriert diff HEAD die Arbeitsdatei. Git
            // stattdessen den exakten Blob und den Arbeitsdateipfad geben.
            let (rc, tree) = git.command(
                &["--literal-pathspecs", "ls-tree", "-z", &self.head, "--"],
                Some(name),
            )?;
            let tab = tree.iter().position(|b| *b == b'\t').ok_or("diff")?;
            if rc != 0 || tree[tab + 1..].strip_suffix(b"\0") != Some(entry.raw.as_slice()) {
                return Err("diff");
            }
            let mut fields = tree[..tab].split(|b| *b == b' ');
            let mode = fields.next();
            if !matches!(mode, Some(b"100644" | b"100755")) || fields.next() != Some(b"blob") {
                return Err("path");
            }
            let oid = std::str::from_utf8(fields.next().ok_or("diff")?).map_err(|_| "diff")?;
            if !status::oid(oid) {
                return Err("diff");
            }
            args.insert(0, "--literal-pathspecs");
            args.extend([oid, "--"]);
            git.command(&args, Some(name))?
        } else {
            if staged {
                args.push("--cached");
            }
            if !self.head.is_empty() && (staged || total) {
                args.push(&self.head);
            }
            args.push("--");
            git.path_diff(&args, name)?
        };
        if code != 0 && !(new_file && code == 1) {
            return Err("diff");
        }
        if bytes.iter().filter(|b| **b == b'\n').count() > 4000 {
            return Err("large");
        }
        if let Some(before) = &working
            && entry.working(&git)? != *before
        {
            return Err("changed");
        }
        if self.blocked.is_none() {
            let now = inspect(&git)?;
            if now.oid != self.head
                || now.branch != self.branch
                || now.file_states.contains(b".A")
                || read_index(&git)? != self.index
            {
                return Err("changed");
            }
        }
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let binary = text.lines().any(|line| line.starts_with("Binary files "));
        Ok(Preview {
            text,
            binary,
            path: entry.raw.clone(),
            layer,
            generation: self.generation.clone(),
            working,
        })
    }
}
#[cfg(test)]
mod tests;

/// Einzelbericht ohne rekursiven Scan. Nur ein genau passender Git-Pfad ist erlaubt.
pub fn file_report(root: &Path, file: &Path, mode: &str) -> Result<(String, String, String)> {
    let path = root.canonicalize().map_err(|_| "folder")?;
    let git = Git {
        path: &path,
        config: &Config::load()?,
        cancelled: &AtomicBool::new(false),
    };
    if git
        .run_git(&["rev-parse", "--show-prefix"])
        .map_err(|_| "folder")?
        != b"\n"
    {
        return Err("folder");
    }
    #[cfg(windows)]
    let file = PathBuf::from(file.to_str().ok_or("path")?.replace('\\', "/"));
    let raw = file.as_os_str().as_encoded_bytes();
    if raw
        .split(|b| *b == b'/')
        .any(|p| matches!(p, b"" | b".." | b"."))
    {
        return Err("path");
    }
    crate::topology::child_path_for_read(&path, raw).map_err(|_| "path")?;
    let changes = Changes::read(&path, "")?;
    let text =
        if let Some((idx, item)) = changes.files.iter().enumerate().find(|(_, f)| f.raw == raw) {
            if (mode == "staged" && !item.staged) || (mode == "unstaged" && !item.unstaged) {
                String::new()
            } else {
                changes
                    .preview(idx, if mode == "combined" { "total" } else { mode })?
                    .text
            }
        } else {
            let (code, out) = git.command(
                &[
                    "--literal-pathspecs",
                    "ls-files",
                    "-z",
                    "--error-unmatch",
                    "--",
                ],
                Some(os_path(raw)?),
            )?;
            if code != 0 || !out.split(|b| *b == 0).any(|entry| entry == raw) {
                return Err("path");
            }
            String::new()
        };
    let safe = text
        .split('\n')
        .map(|s| display(s.as_bytes()))
        .collect::<Vec<_>>()
        .join("\n");
    Ok((display(raw), crate::topology::path_key(raw), safe))
}
