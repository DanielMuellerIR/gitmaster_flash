//! GitHub-Freigaben werden ausschließlich aus dem letzten Scan erzeugt.
//! Der Aufrufer wählt Indizes, niemals URLs, Commit-IDs oder Ref-Namen.
mod sync;
mod transfer;
use sync::Purpose;
pub use sync::{Step, Transfer};

use super::{Config, Git, Repo, Snapshot, display, refs, status};
use serde::Serialize;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

type Result<T> = std::result::Result<T, &'static str>;

#[derive(Clone, PartialEq)]
pub(crate) struct Destination {
    name: String,
    url: String,
    project: String,
    base: String,
    spec: String,
    explicit_push: bool,
}

impl Destination {
    pub fn parse(
        url: &str,
        name: &str,
        base: &str,
        spec: &str,
        explicit_push: bool,
    ) -> Option<Self> {
        // Für die erste Freigabestufe nur die drei kanonischen Schreibweisen.
        let raw = [
            "https://github.com/",
            "git@github.com:",
            "ssh://git@github.com/",
        ]
        .iter()
        .find_map(|prefix| url.strip_prefix(prefix))?;
        let project = raw.strip_suffix(".git").unwrap_or(raw);
        let (owner, repo) = project.split_once('/')?;
        if ![owner, repo, name].into_iter().all(|s| {
            !s.is_empty()
                && !s.starts_with(['.', '-'])
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        }) {
            return None;
        }
        Some(Self {
            name: name.into(),
            url: url.into(),
            project: project.into(),
            base: base.into(),
            spec: spec.into(),
            explicit_push,
        })
    }
}

#[derive(Clone)]
struct Ticket {
    purpose: Purpose,
    #[cfg(test)]
    test_remote: Option<PathBuf>,
    path: PathBuf,
    destination: Destination,
    branch: String,
    head: String,
}

// Auch rohe URLs und lokale absolute Pfade bleiben im Kern.
#[derive(Serialize)]
pub struct Entry {
    pub index: usize,
    pub name: String,
    pub branch: String,
    pub remote: String,
    pub project: String,
    pub head: String,
    pub base: String,
    pub commits: Vec<(String, String)>,
    pub files: Vec<String>,
    pub reason: Option<&'static str>,
    pub checked: bool,
    #[serde(skip)]
    ticket: Option<Ticket>,
}

#[derive(Serialize)]
pub struct Batch {
    entries: Vec<Entry>,
}

#[derive(Serialize)]
pub struct Outcome {
    pub name: String,
    pub status: &'static str,
}

impl Snapshot {
    pub fn publication(&self, indices: &[usize]) -> Result<Batch> {
        if self.phase != "complete" || indices.is_empty() {
            return Err("selection");
        }
        let mut unique = BTreeSet::new();
        let config = Config::load()?;
        let mut entries = Vec::new();
        for &idx in indices {
            if !unique.insert(idx) {
                return Err("selection");
            }
            let row = self.repos.get(idx).ok_or("selection")?;
            let mut item = Entry {
                index: idx,
                name: row.name.clone(),
                branch: row.branch.clone(),
                head: row.oid.clone(),
                base: String::new(),
                remote: String::new(),
                project: String::new(),
                commits: vec![],
                files: vec![],
                reason: None,
                checked: false,
                ticket: None,
            };
            match item.prepare(row, &config) {
                Ok(ticket) => item.ticket = Some(ticket),
                Err(why) => item.reason = Some(why),
            }
            entries.push(item);
        }
        // Zwei Arbeitskopien für denselben Zielbranch dürfen sich nicht gegenseitig überholen.
        let mut destinations = BTreeSet::new();
        let mut duplicates = BTreeSet::new();
        for e in entries.iter().filter(|e| e.ticket.is_some()) {
            let key = (e.project.to_lowercase(), e.branch.clone());
            if !destinations.insert(key.clone()) {
                duplicates.insert(key);
            }
        }
        for e in entries.iter_mut().filter(|e| e.ticket.is_some()) {
            if duplicates.contains(&(e.project.to_lowercase(), e.branch.clone())) {
                e.reason = Some("duplicate");
                e.ticket = None;
            }
        }
        Ok(Batch { entries })
    }
}

impl Entry {
    fn prepare(&mut self, repo: &Repo, cfg: &Config) -> Result<Ticket> {
        if !repo.named_branch || repo.unknown {
            return Err("branch");
        }
        let mut targets = repo.remotes.iter().filter(|r| r.public);
        let target = targets.next().ok_or("target")?;
        if targets.next().is_some() {
            return Err("target");
        }
        self.remote = target.name.clone();
        if target.missing {
            return Err("missing");
        }
        if target.error || !target.checked {
            return Err("target");
        }
        let dest = repo.destination.clone().ok_or("target")?;
        self.base = dest.base.clone();
        self.project = dest.project.clone();
        if target.behind != 0 {
            return Err("behind");
        }
        if target.ahead == 0 || target.equal {
            return Err("current");
        }
        let ticket = Ticket {
            purpose: Purpose::Publish,
            #[cfg(test)]
            test_remote: None,
            path: repo.path.clone(),
            destination: dest,
            branch: repo.branch.clone(),
            head: repo.oid.clone(),
        };
        let git = Git {
            path: &ticket.path,
            config: cfg,
            cancelled: &AtomicBool::new(false),
        };
        // Nur OIDs aus Git verwenden. Alle berührten Pfade anzeigen, selbst wenn
        // eine Datei innerhalb der ausgehenden Historie wieder entfernt wurde.
        let range = format!("{}..{}", ticket.destination.base, ticket.head);
        let log = git
            .run_git(&[
                "log",
                "--no-decorate",
                "--format=%H%x00%s",
                "-z",
                &range,
                "--",
            ])
            .map_err(|_| "history")?;
        let mut parts = log
            .strip_suffix(&[0])
            .ok_or("history")?
            .split(|&byte| byte == 0);
        while let Some(id) = parts.next() {
            let subject = parts.next().ok_or("history")?;
            if !status::oid(&display(id)) {
                return Err("history");
            }
            self.commits.push((display(id), display(subject)));
        }
        if self.commits.len() != target.ahead {
            return Err("changed");
        }
        // Der kombinierte Merge-Diff vermeidet bereits im Ziel enthaltene Pfade.
        // Der zusätzliche Baumvergleich zeigt auch Löschungen durch einen Ours-Merge.
        let history = git
            .run_git(&[
                "log",
                "--format=",
                "--name-only",
                "--no-renames",
                "-z",
                "--no-ext-diff",
                "--no-textconv",
                "--diff-merges=combined",
                &range,
                "--",
            ])
            .map_err(|_| "history")?;
        let net = git
            .run_git(&[
                "diff",
                "--name-only",
                "--no-renames",
                "-z",
                "--no-ext-diff",
                "--no-textconv",
                "--ignore-submodules=none",
                &ticket.destination.base,
                &ticket.head,
                "--",
            ])
            .map_err(|_| "history")?;
        self.files = history
            .split(|&b| b == 0)
            .chain(net.split(|&b| b == 0))
            .filter(|p| !p.is_empty())
            .map(display)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        ticket.validate(cfg)?;
        Ok(ticket)
    }
}

impl Ticket {
    fn reference(&self) -> String {
        format!("refs/heads/{}", self.branch)
    }
    fn tracking(&self) -> String {
        format!("refs/remotes/{}/{}", self.destination.name, self.branch)
    }
    fn validate(&self, cfg: &Config) -> Result<()> {
        let git = Git {
            path: &self.path,
            config: cfg,
            cancelled: &AtomicBool::new(false),
        };
        let read = |args: &[&str]| git.run_git(args).map_err(|_| "changed");
        // Keine verknüpften oder umgebogenen Arbeitskopien, Teilklone, Ersetzungen
        // und keine aus dem Repo steuerbare Transportumleitung zulassen.
        let dir = self.path.join(".git");
        if self.path.canonicalize().ok().as_ref() != Some(&self.path)
            || !git.local_directory()
            || !dir.is_dir()
            || dir.is_symlink()
            || dir.join("objects").is_symlink()
            || dir.join("commondir").exists()
            || dir.join("info/grafts").exists()
            || dir.join("objects/info/alternates").exists()
            || read(&["rev-parse", "--is-shallow-repository"])?.trim_ascii() != b"false"
            || !read(&["for-each-ref", "--format=%(refname)", "refs/replace/"])?.is_empty()
        {
            return Err("unsupported");
        }
        // Git liest bei extensions.worktreeConfig zusätzlich config.worktree.
        // Nur Schlüsselnamen lesen, insbesondere keine Proxy- oder Header-Werte.
        for scope in ["--local", "--worktree"] {
            let (code, keys) = git.run(&[
                "config", scope, "--includes", "--null", "--name-only", "--get-regexp",
                r"^(core\.(worktree|gitproxy|sshcommand)|http\.|url\.|extensions\.|remote\..*\.(promisor|partialclonefilter)|filter\.lfs\.)",
            ]).map_err(|_| "unsupported")?;
            if !matches!(code, 0 | 1)
                || keys.split(|&b| b == 0).any(|k| {
                    !matches!(
                        k,
                        b"" | b"extensions.worktreeconfig" | b"extensions.objectformat"
                    )
                })
            {
                return Err("unsupported");
            }
        }
        if read(&["symbolic-ref", "--no-recurse", "-q", "HEAD"])?.trim_ascii()
            != self.reference().as_bytes()
        {
            return Err("changed");
        }
        let mut row = Repo::default();
        status::inspect(&git, &mut row).map_err(|_| "changed")?;
        if row.oid != self.head || row.branch != self.branch || !row.named_branch {
            return Err("changed");
        }
        if self.purpose == Purpose::Fetch {
            refs::inspect(&git, &mut row).map_err(|_| "changed")?;
            self.match_remote(&row)?;
            return Ok(());
        }
        if row.modified + row.deleted + row.untracked + row.conflicts + row.modules > 0
            || !row.operation.is_empty()
        {
            return Err("dirty");
        }
        let index = read(&["ls-files", "-v", "--stage", "-z"])?;
        for item in index.split(|&b| b == 0).filter(|p| !p.is_empty()) {
            if item.starts_with(b"H 160000 ") {
                return Err("submodule");
            }
            if !item.starts_with(b"H ") {
                return Err("index");
            }
        }
        refs::inspect(&git, &mut row).map_err(|_| "changed")?;
        self.match_remote(&row)?;
        if matches!(self.purpose, Purpose::Pull | Purpose::Push) {
            let host = refs::endpoint(&self.destination.url).0;
            if host.is_empty()
                || refs::github_host(&host)
                || !cfg.sync_remote_hosts.iter().any(|entry| {
                    entry
                        .trim()
                        .trim_end_matches('.')
                        .eq_ignore_ascii_case(&host)
                })
            {
                return Err("private");
            }
        }
        let range = if self.purpose == Purpose::Pull {
            if matches!(git.run(&["config","--type=bool","--get","core.sparseCheckout"]),Ok((0,v)) if v.trim_ascii()==b"true")
            {
                return Err("unsupported");
            }
            for scope in ["--local", "--worktree"] {
                if !matches!(
                    git.run(&[
                        "config",
                        scope,
                        "--includes",
                        "--name-only",
                        "--get-regexp",
                        r"^(filter\.|hook\.)"
                    ]),
                    Ok((1, _))
                ) {
                    return Err("unsupported");
                }
            }
            if read(&["ls-tree", "-r", "-z", &self.destination.base])?
                .split(|v| *v == 0)
                .any(|line| line.starts_with(b"160000 "))
            {
                return Err("submodule");
            }
            // Auch von .git/info/exclude ausgeblendete Dateien darf der
            // Checkout nicht überschreiben. Git betrachtet diese als ersetzbar.
            let added = read(&[
                "diff-tree",
                "-r",
                "--no-commit-id",
                "--no-renames",
                "--diff-filter=A",
                "--name-only",
                "-z",
                &self.head,
                &self.destination.base,
                "--",
            ])?;
            for raw in added.split(|b| *b == 0).filter(|p| !p.is_empty()) {
                let name = std::str::from_utf8(raw).map_err(|_| "unsupported")?;
                let mut path = self.path.clone();
                let mut components = std::path::Path::new(name).components().peekable();
                while let Some(part) = components.next() {
                    let std::path::Component::Normal(part) = part else {
                        return Err("unsupported");
                    };
                    path.push(part);
                    match std::fs::symlink_metadata(&path) {
                        Ok(m) if components.peek().is_some() && m.is_dir() => (),
                        Err(e) if e.kind() == std::io::ErrorKind::NotFound => break,
                        _ => return Err("collision"),
                    }
                }
            }
            format!("{}..{}", self.head, self.destination.base)
        } else {
            format!("{}..{}", self.destination.base, self.head)
        };
        // Auch beim Ersetzen eines bestehenden LFS-Zeigers bleibt seine
        // Versionszeile gleich. Deshalb ebenfalls die geänderte Objekt-ID prüfen.
        if !read(&[
            "log",
            "-1",
            "--format=%H",
            "--no-ext-diff",
            "--no-textconv",
            "--diff-merges=separate",
            "--no-renames",
            "--text",
            "-G^(version https://git-lfs[.]github[.]com/spec/v1|oid sha256:[0-9a-f]{64})",
            &range,
            "--",
        ])?
        .is_empty()
        {
            return Err("lfs");
        }
        if self.purpose == Purpose::Pull {
            return Ok(());
        }
        // Ein Ausschluss gilt nur für den Inhaltsvergleich. Ausgehende Commits
        // dürfen darin genannte Pfade auch nicht vorübergehend enthalten.
        for (_, paths) in cfg
            .publication_excludes
            .iter()
            .filter(|(k, _)| k.eq_ignore_ascii_case(&self.destination.project))
        {
            for path in paths {
                let net = git.run(&[
                    "--literal-pathspecs",
                    "diff",
                    "--quiet",
                    "--no-ext-diff",
                    "--no-textconv",
                    "--ignore-submodules=none",
                    &self.destination.base,
                    &self.head,
                    "--",
                    path,
                ]);
                if !matches!(net, Ok((0, _)))
                    || !read(&[
                        "--literal-pathspecs",
                        "log",
                        "--full-history",
                        "--no-ext-diff",
                        "--no-textconv",
                        "-1",
                        "--format=%H",
                        &range,
                        "--",
                        path,
                    ])?
                    .is_empty()
                {
                    return Err("excluded");
                }
            }
        }
        Ok(())
    }
}

impl Batch {
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }
    pub fn verify(&mut self, indices: &[usize]) -> Result<()> {
        self.verify_with_progress(indices, &AtomicBool::new(false), |_, _, _| {})
    }

    pub fn verify_with_progress(
        &mut self,
        indices: &[usize],
        cancelled: &AtomicBool,
        mut progress: impl FnMut(usize, usize, &str),
    ) -> Result<()> {
        let ids: BTreeSet<_> = indices.iter().copied().collect();
        if ids.is_empty()
            || ids.len() != indices.len()
            || !ids.iter().all(|i| {
                self.entries
                    .iter()
                    .any(|e| e.index == *i && e.ticket.is_some())
            })
        {
            return Err("selection");
        }
        let mut current = 0;
        // Erst eine vollständig abgeschlossene Prüfung erzeugt freigegebene Einträge.
        for item in &mut self.entries {
            item.checked = false;
        }
        for item in &mut self.entries {
            if !ids.contains(&item.index) {
                item.ticket = None;
                if item.reason.is_none() {
                    item.reason = Some("skipped");
                }
                continue;
            }
            let ticket = item.ticket.as_ref().ok_or("selection")?;
            current += 1;
            progress(current, ids.len(), &item.name);
            if cancelled.load(std::sync::atomic::Ordering::Relaxed) {
                return Err("cancelled");
            }
            if let Err(why) = transfer::verify(ticket, cancelled) {
                item.reason = Some(why);
                item.ticket = None;
            }
            if cancelled.load(std::sync::atomic::Ordering::Relaxed) {
                return Err("cancelled");
            }
        }
        for item in &mut self.entries {
            item.checked = item.ticket.is_some();
        }
        Ok(())
    }

    /// Die Freigabe gehört der Anwendung, niemals einem im WebView nachgebauten Plan.
    pub fn publish(self) -> Vec<Outcome> {
        self.publish_with_progress(|_, _, _| {})
    }

    pub fn publish_with_progress(
        self,
        mut progress: impl FnMut(usize, usize, &str),
    ) -> Vec<Outcome> {
        let total = self.entries.iter().filter(|e| e.checked).count();
        let mut current = 0;
        self.entries
            .into_iter()
            .map(|item| {
                let status = match item.ticket {
                    Some(ticket) if item.checked => {
                        current += 1;
                        progress(current, total, &item.name);
                        transfer::publish(&ticket).unwrap_or_else(|why| why)
                    }
                    _ => item.reason.unwrap_or("skipped"),
                };
                Outcome {
                    name: item.name,
                    status,
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
