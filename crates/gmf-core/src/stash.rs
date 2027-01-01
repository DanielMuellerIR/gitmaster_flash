//! Stashes werden mit vollständiger Objekt-ID geprüft. Selektoren stehen
//! ausschließlich zum Löschen zur Verfügung und können sich jederzeit ändern.
use crate::{
    Config, Git, Repo, Snapshot,
    changes::{os_path, supported},
    display,
    git::WriteTarget,
    status,
    topology::{child_path, path_key},
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

type Result<T> = std::result::Result<T, &'static str>;

#[derive(Default, Serialize, Clone)]
pub struct File {
    pub path: String,
    pub path_key: String,
    pub working: String,
    pub staged: String,
    pub untracked: bool,
    #[serde(skip)]
    raw: Vec<u8>,
}
#[derive(Serialize, Clone)]
pub struct Entry {
    pub selector: String,
    pub subject: String,
    pub oid: String,
    pub files: Vec<File>,
    #[serde(skip)]
    parents: Vec<String>,
    #[serde(skip)]
    has_symlink: bool,
}
#[derive(Serialize, Clone)]
pub struct Shelf {
    pub name: String,
    pub branch: String,
    pub entries: Vec<Entry>,
    #[serde(skip)]
    path: PathBuf,
    #[serde(skip)]
    head: String,
}
#[derive(Clone, Copy, PartialEq)]
enum Action {
    Apply,
    Pop,
    Drop,
}

#[derive(PartialEq)]
struct Target {
    branch: String,
    head: String,
    index: Vec<u8>,
    files: Vec<(Vec<u8>, [u8; 2], Vec<u8>)>,
}
pub struct Plan {
    shelf: Shelf,
    action: Action,
    indices: Vec<usize>,
    target: Option<Target>,
}
#[derive(Serialize, Debug)]
pub struct Outcome {
    pub completed: usize,
    pub recovery_oid: Option<String>,
    pub status: &'static str,
}

fn read(git: &Git, args: &[&str]) -> Result<Vec<u8>> {
    git.run_git(args).map_err(|_| "git")
}

fn stack(git: &Git) -> Result<Vec<(String, String)>> {
    if !matches!(
        git.run(&["symbolic-ref", "-q", "--no-recurse", "refs/stash"]),
        Ok((1, _))
    ) {
        return Err("stash");
    }
    let list = read(git, &["stash", "list", "-z", "--format=%H%x00%gd%x00%gs"])?;
    if list.is_empty() {
        return Ok(vec![]);
    }
    let fields = list
        .strip_suffix(&[0])
        .ok_or("stash")?
        .split(|b| *b == 0)
        .collect::<Vec<_>>();
    if fields.len() % 3 != 0 {
        return Err("stash");
    }
    fields
        .chunks_exact(3)
        .enumerate()
        .map(|(i, f)| {
            let id = display(f[0]);
            if !status::oid(&id) || display(f[1]) != format!("stash@{{{i}}}") {
                return Err("stash");
            }
            Ok((id, display(f[2])))
        })
        .collect()
}

fn diff_args(entry: &Entry, layer: usize, patch: bool) -> Vec<&str> {
    let mut args = Vec::with_capacity(18);
    // Für Einzelpatches nutzt Git::path_diff Ausschluss-Pathspecs; --literal-pathspecs
    // würde :(top,exclude,literal) deaktivieren.
    if !patch {
        args.push("--literal-pathspecs");
    }
    args.extend([
        "diff-tree",
        "--root",
        "--no-commit-id",
        "-r",
        "--no-renames",
        "--no-relative",
        "--no-ext-diff",
        "--no-textconv",
        "--no-color",
        "--ignore-submodules=none",
        "--submodule=short",
    ]);
    if patch {
        args.push("-p");
    } else {
        args.extend(["--raw", "-z"]);
    }
    match layer {
        0 => args.extend([entry.parents[0].as_str(), &entry.oid]),
        1 => args.extend([entry.parents[0].as_str(), &entry.parents[1]]),
        _ => args.push(&entry.parents[2]),
    }
    args.push("--");
    args
}

fn describe(git: &Git, i: usize, oid: String, subject: String) -> Result<Entry> {
    let raw = read(git, &["rev-list", "--parents", "-1", &oid, "--"])?;
    let fields = raw
        .split(u8::is_ascii_whitespace)
        .filter(|s| !s.is_empty())
        .map(display)
        .collect::<Vec<_>>();
    if !matches!(fields.len(), 3 | 4)
        || fields[0] != oid
        || !fields.iter().all(|id| status::oid(id))
    {
        return Err("stash");
    }
    let mut entry = Entry {
        selector: format!("stash@{{{i}}}"),
        subject,
        oid,
        parents: fields[1..].to_vec(),
        files: vec![],
        has_symlink: false,
    };
    let mut files = BTreeMap::<Vec<u8>, File>::new();
    for layer in 0..entry.parents.len() {
        let raw = read(git, &diff_args(&entry, layer, false))?;
        let mut items = raw.split(|b| *b == 0);
        while let Some(meta) = items.next() {
            if meta.is_empty() {
                break;
            }
            // --raw -z liefert `:<oldmode> <newmode> <oldsha> <newsha> <status>\0<path>\0`.
            let header = meta.strip_prefix(b":").ok_or("stash")?;
            let mut parts = header.split(|b| *b == b' ');
            let _old_mode = parts.next().ok_or("stash")?;
            let new_mode = parts.next().ok_or("stash")?;
            let _old_sha = parts.next().ok_or("stash")?;
            let _new_sha = parts.next().ok_or("stash")?;
            let code = parts.next().ok_or("stash")?;
            if parts.next().is_some() || !matches!(code, b"A" | b"M" | b"D" | b"T") {
                return Err("stash");
            }
            let name = items.next().filter(|n| !n.is_empty()).ok_or("stash")?;
            if new_mode == b"120000" {
                entry.has_symlink = true;
            }
            let file = files.entry(name.to_vec()).or_insert_with(|| File {
                path: display(name),
                path_key: path_key(name),
                raw: name.to_vec(),
                ..Default::default()
            });
            match layer {
                0 => file.working = display(code),
                1 => file.staged = display(code),
                _ => file.untracked = true,
            }
        }
    }
    entry.files = files.into_values().collect();
    Ok(entry)
}

impl Snapshot {
    pub fn stashes(&self, repo: usize) -> Result<Shelf> {
        let row = self
            .repos
            .get(repo)
            .filter(|r| !r.unknown && self.phase == "complete")
            .ok_or("selection")?;
        Shelf::open(&row.path, &row.name, &row.branch, &row.oid)
    }
}
impl Shelf {
    pub fn report(path: &Path) -> Result<Self> {
        let path = path.canonicalize().map_err(|_| "folder")?;
        let git = Git {
            path: &path,
            config: &Config::load()?,
            cancelled: &AtomicBool::new(false),
        };
        // Ein maschinenlesbarer Bericht ist nur am Repo-Stamm zulässig.
        if read(&git, &["rev-parse", "--show-prefix"])? != b"\n" {
            return Err("folder");
        }
        Self::open(&path, "", "", "")
    }
    fn open(path: &Path, name: &str, branch: &str, head: &str) -> Result<Self> {
        let git = Git {
            path,
            config: &Config::load()?,
            cancelled: &AtomicBool::new(false),
        };
        let before = stack(&git)?;
        let entries = before
            .iter()
            .enumerate()
            .map(|(i, (id, s))| describe(&git, i, id.clone(), s.clone()))
            .collect::<Result<Vec<_>>>()?;
        if stack(&git)? != before {
            return Err("changed");
        }
        Ok(Self {
            name: name.into(),
            branch: branch.into(),
            head: head.into(),
            path: path.into(),
            entries,
        })
    }
    pub fn diff(&self, entry: usize, file: usize, de: bool) -> Result<Vec<String>> {
        let e = self.entries.get(entry).ok_or("selection")?;
        let f = e.files.get(file).ok_or("selection")?;
        let git = Git {
            path: &self.path,
            config: &Config::load()?,
            cancelled: &AtomicBool::new(false),
        };
        let labels = if de {
            ["Arbeitsbaum", "Vorgemerkt", "Neue Dateien"]
        } else {
            ["Working tree", "Staged", "Untracked"]
        };
        let mut lines = vec![];
        let mut previous = vec![];
        let mut working_header = None;
        for (i, present) in [!f.working.is_empty(), !f.staged.is_empty(), f.untracked]
            .into_iter()
            .enumerate()
        {
            if !present {
                continue;
            }
            let (code, raw) = git.path_diff(&diff_args(e, i, true), os_path(&f.raw)?)?;
            if code != 0 {
                return Err("git");
            }
            if i == 1 && raw == previous {
                if let Some(idx) = working_header {
                    lines[idx] = if de {
                        "Arbeitsbaum und Vorgemerkt"
                    } else {
                        "Working tree and Staged"
                    }
                    .into();
                }
                continue;
            }
            if i == 0 {
                working_header = Some(lines.len());
            }
            lines.push(labels[i].into());
            lines.extend(
                raw.split(|b| *b == b'\n')
                    .filter(|l| !l.is_empty())
                    .map(display),
            );
            previous = raw;
        }
        Ok(lines)
    }

    pub fn prepare(&self, mode: &str, selected: &[usize]) -> Result<Plan> {
        let action = match mode {
            "apply" => Action::Apply,
            "pop" => Action::Pop,
            "drop" => Action::Drop,
            _ => return Err("selection"),
        };
        let ids = selected.iter().copied().collect::<BTreeSet<_>>();
        if ids.is_empty()
            || ids.len() != selected.len()
            || ids.last().is_some_and(|i| *i >= self.entries.len())
        {
            return Err("selection");
        }
        let indices = ids.into_iter().rev().collect::<Vec<_>>();
        let git = Git {
            path: &self.path,
            config: &Config::load()?,
            cancelled: &AtomicBool::new(false),
        };
        if stack(&git)? != self.expected() {
            return Err("changed");
        }
        let target = if action == Action::Drop {
            None
        } else {
            let target = Target::read(&git, true)?;
            if self.branch != target.branch || self.head != target.head {
                return Err("changed");
            }
            let mut used = BTreeSet::new();
            for &i in &indices {
                target.check_paths(&git, &self.entries[i])?;
                for file in &self.entries[i].files {
                    let mut key = file.raw.clone();
                    if cfg!(any(windows, target_os = "macos")) {
                        key.make_ascii_lowercase();
                    }
                    if !used.insert(key) {
                        return Err("overlap");
                    }
                }
            }
            for path in &used {
                for (offset, _) in path.iter().enumerate().filter(|(_, b)| **b == b'/') {
                    if used.contains(&path[..offset]) {
                        return Err("overlap");
                    }
                }
            }
            Some(target)
        };
        Ok(Plan {
            shelf: self.clone(),
            action,
            indices,
            target,
        })
    }
    fn expected(&self) -> Vec<(String, String)> {
        self.entries
            .iter()
            .map(|s| (s.oid.clone(), s.subject.clone()))
            .collect()
    }
}

impl Target {
    fn read(git: &Git, clean: bool) -> Result<Self> {
        let mut row = Repo::default();
        status::inspect_files(git, &mut row, true).map_err(|_| "git")?;
        if !row.named_branch
            || !row.operation.is_empty()
            || row.conflicts != 0
            || (clean && !row.files.is_empty())
        {
            return Err("dirty");
        }
        supported(git, &row)?;
        let index = read(git, &["ls-files", "-v", "--stage", "-z"])?;
        for r in index.split(|b| *b == 0).filter(|r| !r.is_empty()) {
            if !r.starts_with(b"H ") || r.starts_with(b"H 160000 ") {
                return Err("index");
            }
        }
        git.reject_repo_config(r"^(filter\.|merge\..*\.driver|hook\.|core\.worktree)", &[])?;
        let mut files = vec![];
        for (name, xy) in row.raw_files.into_iter().zip(row.file_states) {
            let path = child_path(git.path, &name).map_err(|_| "collision")?;
            let oid = if path.try_exists().map_err(|_| "git")? {
                let (code, out) = git.command(
                    &["hash-object", "--no-filters", "--"],
                    Some(os_path(&name)?),
                )?;
                if code != 0 {
                    return Err("changed");
                }
                out
            } else {
                vec![]
            };
            files.push((name, xy, oid));
        }
        if read(git, &["rev-parse", "--verify", "HEAD"])?.trim_ascii() != row.oid.as_bytes() {
            return Err("changed");
        }
        Ok(Self {
            branch: row.branch,
            head: row.oid,
            index,
            files,
        })
    }
    fn check_paths(&self, git: &Git, entry: &Entry) -> Result<()> {
        if entry.has_symlink {
            return Err("collision");
        }
        let tracked: BTreeSet<_> = self
            .index
            .split(|b| *b == 0)
            .filter_map(|s| s.iter().position(|b| *b == b'\t').map(|i| &s[i + 1..]))
            .collect();
        for f in &entry.files {
            if self.files.iter().any(|(path, _, _)| path == &f.raw) {
                return Err("overlap");
            }
            let path = child_path(git.path, &f.raw).map_err(|_| "collision")?;
            if path.try_exists().map_err(|_| "collision")?
                && (!tracked.contains(f.raw.as_slice()) || f.untracked || path.is_dir())
            {
                return Err("collision");
            }
        }
        Ok(())
    }
}

impl Plan {
    pub fn execute(self) -> Outcome {
        let mut completed = 0;
        let mut applied = false;
        let mut recovery_oid = None;
        let result = (|| -> Result<()> {
            let git = Git {
                path: &self.shelf.path,
                config: &Config::load()?,
                cancelled: &AtomicBool::new(false),
            };
            let hooks = tempfile::tempdir().map_err(|_| "scratch")?;
            let option = format!("core.hooksPath={}", hooks.path().to_str().ok_or("path")?);
            let mut expected = self.shelf.expected();
            let mut target = self.target;
            let mut staged = false;
            for i in self.indices {
                applied = false;
                if let Some(before) = &target {
                    if staged {
                        return Err("staged");
                    }
                    if Target::read(&git, completed == 0)? != *before {
                        return Err("changed");
                    }
                    before.check_paths(&git, &self.shelf.entries[i])?;
                    if stack(&git)? != expected {
                        return Err("changed");
                    }
                    git.run_git_logged(
                        &[
                            "-c",
                            &option,
                            "-c",
                            "submodule.recurse=false",
                            "-c",
                            "rerere.enabled=false",
                            "stash",
                            "apply",
                            "--index",
                            &expected[i].0,
                        ],
                        WriteTarget::Local {
                            index: None,
                            input: &[],
                        },
                    )
                    .map_err(|_| "conflict")?;
                    applied = true;
                    let after = Target::read(&git, false)?;
                    if after.head != before.head || after.branch != before.branch {
                        return Err("changed");
                    }
                    staged = before.index != after.index;
                    target = Some(after);
                }
                if self.action != Action::Apply {
                    if let Some(t) = &target
                        && Target::read(&git, false)? != *t
                    {
                        return Err("changed");
                    }
                    if stack(&git)? != expected {
                        return Err("changed");
                    }
                    let write = |args: &[&str]| {
                        git.run_git_logged(
                            args,
                            WriteTarget::Local {
                                index: None,
                                input: &[],
                            },
                        )
                    };
                    let oid = &expected[i].0;
                    if expected.len() == 1 {
                        // Den gesamten Reflog nur löschen, wenn Spitze UND Eintragszahl
                        // unter derselben update-ref-Sperre noch exakt übereinstimmen.
                        git.delete_ref_logged(&option, "refs/stash", oid, || {
                            if stack(&git)? == expected {
                                Ok(())
                            } else {
                                Err("changed")
                            }
                        })?;
                    } else {
                        // Git bietet für einzelne Reflog-Positionen keinen atomaren
                        // OID-Vergleich. Auch die tatsächlich entfernte ID prüfen.
                        let reply =
                            write(&["-c", &option, "stash", "drop", &format!("stash@{{{i}}}")])
                                .map_err(|_| "uncertain")?;
                        let actual = reply
                            .trim_ascii()
                            .rsplit(|b| *b == b'(')
                            .next()
                            .and_then(|s| s.strip_suffix(b")"))
                            .map(display)
                            .filter(|id| status::oid(id))
                            .ok_or("uncertain")?;
                        if actual != *oid {
                            // Eine externe Umnummerierung im letzten Zeitfenster:
                            // keine weiteren Löschungen. Das Objekt lokal festhalten
                            // und seine volle ID auch bei einem Schreibfehler melden.
                            let name = format!("refs/gmf/recovery/{actual}");
                            let _ = write(&[
                                "-c",
                                &option,
                                "update-ref",
                                "--no-deref",
                                &name,
                                &actual,
                                &"0".repeat(actual.len()),
                            ]);
                            recovery_oid = Some(actual);
                            return Err("uncertain");
                        }
                    }
                    expected.remove(i);
                }
                completed += 1;
                applied = false;
                if stack(&git)? != expected {
                    return Err("uncertain");
                }
            }
            Ok(())
        })();
        Outcome {
            completed,
            recovery_oid,
            status: match result {
                Ok(()) => "done",
                Err("uncertain") => "uncertain",
                Err(_) if applied => "kept",
                Err(e) => e,
            },
        }
    }
}

impl Outcome {
    pub fn report(&self, de: bool) -> String {
        let text = message(self.status, de);
        if let Some(id) = &self.recovery_oid {
            let warning = if de {
                "Unerwartet entfernter Stash. Wiederherstellung prüfen"
            } else {
                "Unexpected stash removal. Check recovery"
            };
            format!("{text} {warning} · {id}")
        } else {
            text.into()
        }
    }
}

impl Plan {
    /// Beide Oberflächen bestätigen exakt die zuvor geprüfte Reihenfolge.
    pub fn confirmation(&self, de: bool) -> Vec<String> {
        let action = match (self.action, de) {
            (Action::Apply, true) => {
                "Anwenden und Stashes behalten. Vormerkungen werden wiederhergestellt."
            }
            (Action::Apply, false) => "Apply and keep stashes. Restore staged changes.",
            (Action::Pop, true) => {
                "Mit Vormerkungen anwenden. Jeden erfolgreichen Stash danach endgültig löschen."
            }
            (Action::Pop, false) => {
                "Apply with staged changes. Permanently delete each successful stash afterwards."
            }
            (Action::Drop, true) => {
                "Ausgewählte Stashes endgültig löschen. Die Dateien werden nicht wiederhergestellt."
            }
            (Action::Drop, false) => {
                "Permanently delete the selected stashes without restoring their files."
            }
        };
        let mut lines = vec![
            action.into(),
            format!("{} · {}", self.shelf.name, self.shelf.branch),
        ];
        if self.indices.len() > 1 {
            lines.push(if de {"Älteste zuerst. Bei Fehlern oder Vormerkungen nach einem Schritt stoppt die Serie. Frühere Schritte bleiben wirksam."}else{"Oldest first. Stops on errors or staged changes after a step. Earlier steps stay in effect."}.into());
        }
        for &idx in &self.indices {
            let entry = &self.shelf.entries[idx];
            lines.push(format!(
                "{} · {} · {}",
                entry.selector, entry.oid, entry.subject
            ));
            lines.extend(entry.files.iter().map(|f| format!("    {}", f.path)));
        }
        lines
    }
}
pub fn message(status: &str, de: bool) -> &'static str {
    let (a, b) = match status {
        "done" => ("Auswahl abgeschlossen.", "Selection completed."),
        "overlap" => (
            "Mehrere Stashes ändern denselben Pfad. Einzeln anwenden und dazwischen sichern.",
            "Several stashes affect the same path. Apply individually and save between steps.",
        ),
        "dirty" => (
            "Zum Anwenden einen sauberen lokalen Branch ohne laufenden Vorgang wählen.",
            "Applying requires a clean local branch with no operation in progress.",
        ),
        "staged" => (
            "Stopp nach wiederhergestellten Vormerkungen. Erst prüfen und sichern.",
            "Stopped after restoring staged changes. Review and save them before continuing.",
        ),
        "changed" | "selection" => (
            "Stash-Liste oder Arbeitsstand geändert. Neu einlesen.",
            "Stash list or working state changed. Reload first.",
        ),
        "collision" => (
            "Datei oder Verknüpfung im Weg. Auch ignorierte Pfade prüfen.",
            "Path collision or link. Check ignored files too.",
        ),
        "kept" => (
            "Angewendet. Löschen nicht bestätigt. Stash-Liste und Dateien prüfen.",
            "Applied. Removal unconfirmed. Check the stash list and files.",
        ),
        "conflict" => (
            "Anwenden fehlgeschlagen. Stash behalten. Dateien, Index und Konflikte prüfen.",
            "Apply failed. Stash kept. Check files, index and conflicts.",
        ),
        "uncertain" => (
            "Ausgang unklar. Stash-Liste und Dateien vor jedem weiteren Schritt prüfen.",
            "Uncertain result. Review stash list and files before continuing.",
        ),
        "unsupported" | "index" | "operation" | "intent" => (
            "Besondere Git-Konfiguration, Indexeinträge oder Arbeitskopie. Im Terminal prüfen.",
            "Special configuration, index entries or worktree. Review in the terminal.",
        ),
        _ => (
            "Stash nicht sicher lesbar. Neu einlesen und mit Git prüfen.",
            "Cannot safely read stash. Reload and verify with Git.",
        ),
    };
    if de { a } else { b }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::process::Command;

    fn git_cmd(repo: &Path, args: &[&str]) -> String {
        let mut git = Command::new("git");
        crate::git::clear_git_context(&mut git);
        let out = git
            .args(args)
            .current_dir(repo)
            .env("GIT_AUTHOR_NAME", "Test")
            .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
            .env("GIT_COMMITTER_NAME", "Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    }

    fn init_repo() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        git_cmd(dir.path(), &["init", "-q", "-b", "main"]);
        fs::write(dir.path().join("a.txt"), "base\n").unwrap();
        git_cmd(dir.path(), &["add", "a.txt"]);
        git_cmd(dir.path(), &["commit", "-qm", "init"]);
        dir
    }

    #[test]
    fn staged_only_stash_diff_shows_both_layers_and_excludes_descendants() {
        let dir = init_repo();
        let repo = dir.path();
        // Fall 1: Nur vorgemerkte Änderung vs nur Arbeitsbaum-Änderung.
        fs::write(repo.join("a.txt"), "changed\n").unwrap();
        git_cmd(repo, &["stash", "push", "-qm", "working-only"]);
        fs::write(repo.join("a.txt"), "changed\n").unwrap();
        git_cmd(repo, &["add", "a.txt"]);
        git_cmd(repo, &["stash", "push", "-qm", "staged-only"]);

        let shelf = Shelf::report(repo).unwrap();
        let staged_lines = shelf.diff(0, 0, true).unwrap();
        let working_lines = shelf.diff(1, 0, true).unwrap();
        assert_eq!(
            staged_lines.first().map(String::as_str),
            Some("Arbeitsbaum und Vorgemerkt")
        );
        assert_eq!(
            working_lines.first().map(String::as_str),
            Some("Arbeitsbaum")
        );
        assert_ne!(staged_lines, working_lines);

        // Fall 2: Datei x -> Verzeichnis x/y schließt im Patch für x den Nachfahren x/y aus.
        git_cmd(repo, &["rm", "-q", "a.txt"]);
        fs::create_dir(repo.join("a.txt")).unwrap();
        fs::write(repo.join("a.txt/child.txt"), "child-secret\n").unwrap();
        git_cmd(repo, &["add", "a.txt/child.txt"]);
        git_cmd(repo, &["stash", "push", "-qm", "dir-replace"]);
        let shelf = Shelf::report(repo).unwrap();
        let idx = shelf.entries[0]
            .files
            .iter()
            .position(|f| f.path == "a.txt")
            .unwrap();
        let patch = shelf.diff(0, idx, false).unwrap().join("\n");
        assert!(!patch.contains("child-secret"), "{patch}");
    }

    #[test]
    fn symlink_stash_is_rejected_before_modifying_worktree() {
        let dir = init_repo();
        let repo = dir.path();
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("a.txt", repo.join("link.txt")).unwrap();
            git_cmd(repo, &["add", "link.txt"]);
            git_cmd(repo, &["stash", "push", "-qm", "with-symlink"]);
            let head = git_cmd(repo, &["rev-parse", "HEAD"]);
            let shelf = Shelf::open(repo, "repo", "main", &head).unwrap();
            assert_eq!(shelf.prepare("pop", &[0]).err(), Some("collision"));
            assert!(!repo.join("link.txt").exists());
        }
    }

    #[test]
    fn last_stash_delete_aborts_on_aba_reflog_growth() {
        let dir = init_repo();
        let repo = dir.path();
        fs::write(repo.join("a.txt"), "A\n").unwrap();
        git_cmd(repo, &["stash", "push", "-qm", "stash-A"]);
        let oid_a = git_cmd(repo, &["rev-parse", "refs/stash"]);

        let git = Git {
            path: repo,
            config: &Config::load().unwrap(),
            cancelled: &AtomicBool::new(false),
        };
        let expected = stack(&git).unwrap();
        assert_eq!(expected.len(), 1);

        // Zwischen Prüfung und Löschen: B und erneut A auf denselben Reflog legen (A -> B -> A).
        fs::write(repo.join("a.txt"), "B\n").unwrap();
        git_cmd(repo, &["stash", "push", "-qm", "stash-B"]);
        let oid_b = git_cmd(repo, &["rev-parse", "refs/stash"]);
        git_cmd(repo, &["stash", "store", "-m", "stash-A-again", &oid_a]);
        assert_eq!(git_cmd(repo, &["rev-parse", "refs/stash"]), oid_a);
        assert_eq!(stack(&git).unwrap().len(), 3);

        let hooks = tempfile::tempdir().unwrap();
        let option = format!("core.hooksPath={}", hooks.path().to_str().unwrap());
        let res = git.delete_ref_logged(&option, "refs/stash", &oid_a, || {
            if stack(&git)? == expected {
                Ok(())
            } else {
                Err("changed")
            }
        });
        assert_eq!(res, Err("changed"));
        let remaining = stack(&git).unwrap();
        assert_eq!(remaining.len(), 3);
        assert!(remaining.iter().any(|(id, _)| id == &oid_b));
    }

    #[test]
    fn main_repo_with_extra_worktree_applies_stash_without_worktree_config_extension() {
        let dir = init_repo();
        let repo = dir.path();
        let extra_parent = tempfile::tempdir().unwrap();
        let linked = extra_parent.path().join("linked");
        git_cmd(
            repo,
            &["worktree", "add", "--detach", linked.to_str().unwrap()],
        );
        fs::write(repo.join("a.txt"), "stashed\n").unwrap();
        git_cmd(repo, &["stash", "push", "-qm", "worktree-stash"]);

        let snapshot = crate::scan(repo, &Config::default(), |_| {}).unwrap();
        let shelf = snapshot.stashes(0).unwrap();
        let plan = shelf.prepare("apply", &[0]).unwrap();
        let outcome = plan.execute();
        assert_eq!(outcome.status, "done");
        assert_eq!(fs::read_to_string(repo.join("a.txt")).unwrap(), "stashed\n");
    }
}
