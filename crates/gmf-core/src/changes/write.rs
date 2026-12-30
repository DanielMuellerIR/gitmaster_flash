//! Vormerken ersetzt nur den Index. Ein Commit bewegt nur den ausgewählten
//! Branch und lässt den echten Index einschließlich fremder Einträge intakt.
use super::*;
use crate::git::WriteTarget;

struct IndexLock(PathBuf);

impl IndexLock {
    fn acquire(git: &Git) -> Result<Self> {
        if !git.local_directory() {
            return Err("unsupported");
        }
        let path = git.path.join(".git/index.lock");
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|_| "locked")?;
        Ok(Self(path))
    }
}
impl Drop for IndexLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn local(git: &Git, index: Option<&Path>, args: &[&str], input: &[u8]) -> Result<Vec<u8>> {
    git.run_git_logged(args, WriteTarget::Local { index, input })
}

fn oid(bytes: &[u8]) -> Result<String> {
    let id = display(bytes.trim_ascii());
    if !status::oid(&id) {
        return Err("git");
    }
    Ok(id)
}

fn entry_oid(entry: &[u8]) -> Result<&[u8]> {
    entry.split(|&v| v == b' ').nth(1).ok_or("index")
}

fn safe_mode(entry: Option<&Vec<u8>>) -> Result<()> {
    if entry.is_some_and(|v| !v.starts_with(b"100644 ") && !v.starts_with(b"100755 ")) {
        return Err("path");
    }
    Ok(())
}

pub(super) fn no_hooks(git: &Git, commit: bool) -> Result<()> {
    // commit-tree würde Commit-Hooks still übergehen. Solche Repos bleiben
    // für Commits beim normalen Git. Auch konfigurierte Hooks berücksichtigen.
    if !matches!(
        git.run(&["config", "--name-only", "--get-regexp", r"^hook\."]),
        Ok((1, _))
    ) {
        return Err("hooks");
    }
    let raw = git
        .run_git(&["rev-parse", "--path-format=absolute", "--git-path", "hooks"])
        .map_err(|_| "git")?;
    let dir = Path::new(os_path(raw.strip_suffix(b"\n").ok_or("hooks")?)?);
    let list = if commit {
        &[
            "pre-commit",
            "prepare-commit-msg",
            "commit-msg",
            "post-commit",
            "reference-transaction",
            "post-index-change",
        ][..]
    } else {
        &["post-index-change"][..]
    };
    for name in list {
        match fs::metadata(dir.join(name)) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            #[cfg(unix)]
            Ok(meta)
                if std::os::unix::fs::PermissionsExt::mode(&meta.permissions()) & 0o111 == 0 =>
            {
                continue;
            }
            _ => return Err("hooks"),
        }
    }
    if commit {
        match git.run(&["config", "--type=bool", "--get", "commit.gpgsign"]) {
            Ok((1, _)) => {}
            Ok((0, v)) if v.trim_ascii() == b"false" => {}
            _ => return Err("signing"),
        }
    }
    Ok(())
}

fn write_data(out: &mut Vec<u8>, name: &[u8], entry: Option<&Vec<u8>>, zero: &str) {
    match entry {
        Some(record) => out.extend(record),
        None => out.extend(format!("0 {zero}").as_bytes()),
    }
    out.push(b'\t');
    out.extend(name);
    out.push(0);
}

impl Changes {
    fn git<'a>(&'a self, config: &'a Config) -> Git<'a> {
        static ACTIVE: AtomicBool = AtomicBool::new(false);
        Git {
            path: &self.path,
            config,
            cancelled: &ACTIVE,
        }
    }
    fn zero(&self, git: &Git) -> Result<String> {
        match git
            .run_git(&["rev-parse", "--show-object-format"])
            .map_err(|_| "git")?
            .trim_ascii()
        {
            b"sha1" => Ok("0".repeat(40)),
            b"sha256" => Ok("0".repeat(64)),
            _ => Err("unsupported"),
        }
    }

    /// Die Vorschau bindet die gewählte Datei an genau den angezeigten Inhalt.
    /// Bei einer Zurücknahme bleibt die Arbeitsdatei vollständig unangetastet.
    pub fn set_staged(&self, file: usize, preview: &Preview, stage: bool) -> Result<Self> {
        let item = self.files.get(file).ok_or("selection")?;
        if !Arc::ptr_eq(&self.generation, &preview.generation)
            || item.raw != preview.path
            || preview.layer
                != if stage {
                    Layer::Unstaged
                } else {
                    Layer::Staged
                }
            || !(if stage { item.unstaged } else { item.staged })
        {
            return Err("selection");
        }
        let cfg = Config::load()?;
        let git = self.git(&cfg);
        if let Some(reason) = self.blocked {
            return Err(reason);
        }
        let _lock = IndexLock::acquire(&git)?;
        self.validate_file(&git, item)?;
        no_hooks(&git, false)?;
        safe_mode(self.index.get(&item.raw))?;
        let dir = self.path.join(".git");
        let work = tempfile::tempdir_in(&dir).map_err(|_| "scratch")?;
        let real = dir.join("index");
        let copy = work.path().join("index");
        if real.try_exists().map_err(|_| "index")? {
            // Bei gleicher Größe und Zeit prüft Git den Inhalt nur, wenn der
            // Index nicht neuer ist. Eine frische Kopie würde das verbergen.
            let modified = fs::metadata(&real)
                .and_then(|meta| meta.modified())
                .map_err(|_| "index")?;
            fs::copy(&real, &copy).map_err(|_| "scratch")?;
            fs::File::options()
                .write(true)
                .open(&copy)
                .and_then(|file| file.set_modified(modified))
                .map_err(|_| "scratch")?;
        } else {
            local(&git, Some(&copy), &["read-tree", "--empty"], &[])?;
        }
        let mut input = item.raw.clone();
        input.push(0);
        if let Some(approval) = &preview.working {
            if item.working(&git)? != *approval {
                return Err("changed");
            }
            local(
                &git,
                Some(&copy),
                &[
                    "add",
                    "--all",
                    "--pathspec-from-file=-",
                    "--pathspec-file-nul",
                ],
                &input,
            )?;
        } else if self.head.is_empty() {
            local(
                &git,
                Some(&copy),
                &["update-index", "--force-remove", "-z", "--stdin"],
                &input,
            )?;
        } else {
            local(
                &git,
                Some(&copy),
                &[
                    "reset",
                    "-q",
                    &self.head,
                    "--pathspec-from-file=-",
                    "--pathspec-file-nul",
                ],
                &input,
            )?;
        }
        let mut next = parse_index(&local(
            &git,
            Some(&copy),
            &["ls-files", "-v", "--stage", "-z"],
            &[],
        )?)?;
        let chosen = next.remove(&item.raw);
        safe_mode(chosen.as_ref())?;
        let mut expected = self.index.clone();
        let old = expected.remove(&item.raw);
        if expected != next || old == chosen {
            return Err("changed");
        }
        if let Some(approval) = &preview.working {
            let hash = chosen
                .as_deref()
                .map(entry_oid)
                .transpose()?
                .unwrap_or_default();
            if hash != approval.oid.as_bytes() || item.working(&git)? != *approval {
                return Err("changed");
            }
        }
        self.validate_file(&git, item)?;
        if real.exists() {
            fs::set_permissions(
                &copy,
                fs::metadata(&real).map_err(|_| "index")?.permissions(),
            )
            .map_err(|_| "index")?;
        }
        fs::File::options()
            .write(true)
            .open(&copy)
            .and_then(|f| f.sync_all())
            .map_err(|_| "index")?;
        fs::rename(copy, real).map_err(|_| "index")?;
        // Die nächste Ansicht unter derselben Sperre laden. So können Häkchen
        // nach dem Vormerken nicht auf inzwischen fremde Fassungen übergehen.
        if let Some(record) = chosen {
            next.insert(item.raw.clone(), record);
        }
        let updated = self.refresh().map_err(|_| "refresh")?;
        if updated.index != next || updated.head != self.head || updated.branch != self.branch {
            return Err("refresh");
        }
        Ok(updated)
    }

    fn commit_tree(&self, git: &Git, selected: &[&Change], zero: &str) -> Result<String> {
        let work = tempfile::tempdir().map_err(|_| "scratch")?;
        let path = work.path().join("index");
        let index = Some(path.as_path());
        let base = if self.head.is_empty() {
            "--empty"
        } else {
            &self.head
        };
        local(git, index, &["read-tree", base], &[])?;
        // Bei einer Löschung fehlt der neue Eintrag. Den alten Modus deshalb
        // am unveränderten HEAD-Index prüfen, auch bei Pfadwechseln.
        let original = parse_index(&local(
            git,
            index,
            &["ls-files", "-v", "--stage", "-z"],
            &[],
        )?)?;
        let mut input = Vec::new();
        // Löschungen vor neuen Dateien einspielen, auch bei Datei/Ordner-Wechseln.
        for add in [false, true] {
            for item in selected {
                let record = self.index.get(&item.raw);
                if add == record.is_some() {
                    safe_mode(original.get(&item.raw))?;
                    safe_mode(record)?;
                    write_data(&mut input, &item.raw, record, zero);
                }
            }
        }
        local(git, index, &["update-index", "-z", "--index-info"], &input)?;
        // Bei einer reinen Änderung der Großschreibung darf die Teilauswahl
        // keinen Baum erzeugen, der sich vor Ort nicht auschecken lässt.
        let ignore_case = match git.run(&["config", "--type=bool", "--get", "core.ignorecase"]) {
            Ok((0, value)) => value.trim_ascii() == b"true",
            Ok((1, _)) => false,
            _ => return Err("config"),
        };
        if ignore_case {
            let paths = local(git, index, &["ls-files", "-z"], &[])?;
            let mut seen = BTreeSet::new();
            for name in paths.split(|&v| v == 0).filter(|p| !p.is_empty()) {
                if !seen.insert(display(name).to_lowercase()) {
                    return Err("case");
                }
            }
            if seen.iter().any(|name| {
                name.match_indices('/')
                    .any(|(i, _)| seen.contains(&name[..i]))
            }) {
                return Err("case");
            }
        }
        let mut args = vec![
            "diff",
            "--cached",
            "--name-only",
            "-z",
            "--no-renames",
            "--no-ext-diff",
            "--no-textconv",
            "--ignore-submodules=none",
        ];
        if !self.head.is_empty() {
            args.push(&self.head);
        }
        args.push("--");
        let paths = local(git, index, &args, &[])?;
        let actual: BTreeSet<_> = paths.split(|&b| b == 0).filter(|p| !p.is_empty()).collect();
        let approved: BTreeSet<_> = selected.iter().map(|e| e.raw.as_slice()).collect();
        if actual != approved {
            return Err("selection");
        }
        oid(&local(git, index, &["write-tree"], &[])?)
    }

    pub fn commit(&self, ids: &[usize], message: &str) -> Result<String> {
        let selected = self.selected(ids)?;
        let message = message.trim();
        if message.is_empty() || message.len() > 16384 || message.contains('\0') {
            return Err("message");
        }
        if let Some(reason) = self.blocked {
            return Err(reason);
        }
        let config = Config::load()?;
        let git = self.git(&config);
        let _lock = IndexLock::acquire(&git)?;
        self.validate(&git)?;
        no_hooks(&git, true)?;
        let zero = self.zero(&git)?;
        let tree = self.commit_tree(&git, &selected, &zero)?;
        let mut args = vec!["commit-tree", &tree];
        if !self.head.is_empty() {
            args.extend(["-p", &self.head]);
        }
        let input = format!("{message}\n");
        let commit = oid(&local(&git, None, &args, input.as_bytes()).map_err(|_| "identity")?)?;
        let reference = format!("refs/heads/{}", self.branch);
        let old = if self.head.is_empty() {
            &zero
        } else {
            &self.head
        };
        // Nur den festgehaltenen Branch und den erwarteten Vorgänger ändern.
        // Ein Commit bewegt den echten Index nie, auch nicht bei Teilvormerkungen.
        no_hooks(&git, true)?;
        self.validate(&git)?;
        let update = local(
            &git,
            None,
            &[
                "update-ref",
                "--no-deref",
                "-m",
                "commit: Gitmaster Flash",
                &reference,
                &commit,
                old,
            ],
            &[],
        );
        if update.is_err() {
            return Err("uncertain");
        }
        let current = inspect(&git).map_err(|_| "uncertain")?;
        if current.oid != commit
            || current.branch != self.branch
            || read_index(&git).as_ref() != Ok(&self.index)
        {
            return Err("uncertain");
        }
        Ok(commit)
    }
}
