//! Gezielter Fetch, Fast-Forward und privater Sync sind eigene Freigaben.
//! GitHub-Push bleibt ausschließlich dem Veröffentlichungsablauf vorbehalten.
use super::{Config, Destination, Git, Repo, Result, Snapshot, Ticket, display, transfer};
use serde::Serialize;
use std::sync::atomic::AtomicBool;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Purpose {
    Publish,
    Fetch,
    Pull,
    Push,
}

impl Destination {
    pub(crate) fn server(
        url: &str,
        name: &str,
        base: &str,
        spec: &str,
        explicit_push: bool,
    ) -> Option<Self> {
        let valid = |s: &str| {
            !s.is_empty()
                && !s.starts_with(['-', '.'])
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        };
        if !valid(name) {
            return None;
        }
        let (authority, path) = if let Some(part) = url.strip_prefix("https://") {
            let (host, path) = part.split_once('/')?;
            if !valid(host) {
                return None;
            }
            (host, path)
        } else if let Some(part) = url.strip_prefix("ssh://") {
            part.split_once('/')?
        } else {
            if url.contains("://") {
                return None;
            }
            url.split_once(':')?
        };
        let host = if let Some((user, host)) = authority.split_once('@') {
            if !valid(user) {
                return None;
            }
            host
        } else {
            authority
        };
        if !valid(host)
            || host.len() < 2
            || crate::refs::github_host(host)
            || path.is_empty()
            || !path.trim_start_matches('/').split('/').all(valid)
        {
            return None;
        }
        Some(Self {
            name: name.into(),
            url: url.into(),
            // Bereits validiert. Konto und Trennung durch ":" oder "/" sind
            // bei SSH Teil der Zielidentität. HTTPS erlaubt keine Nutzerdaten.
            project: url.to_owned(),
            base: base.into(),
            spec: spec.into(),
            explicit_push,
        })
    }
}

impl Ticket {
    fn target<'a>(&self, row: &'a Repo) -> Result<&'a crate::Remote> {
        row.remotes
            .iter()
            .find(|r| r.checked && !r.error && r.destination.as_ref() == Some(&self.destination))
            .ok_or("changed")
    }
    pub(super) fn match_remote(&self, row: &Repo) -> Result<()> {
        let r = self.target(row)?;
        match self.purpose {
            Purpose::Publish
                if r.public
                    && row.remotes.iter().filter(|r| r.public).count() == 1
                    && row.destination.as_ref() == Some(&self.destination)
                    && r.ahead > 0
                    && r.behind == 0
                    && !r.equal =>
            {
                Ok(())
            }
            Purpose::Push if r.sync && !r.public && r.ahead > 0 && r.behind == 0 => Ok(()),
            Purpose::Pull if r.sync && !r.public && r.ahead == 0 && r.behind > 0 => Ok(()),
            Purpose::Fetch => Ok(()),
            _ => Err("changed"),
        }
    }
}

#[derive(Serialize)]
pub struct Transfer {
    pub action: &'static str,
    pub name: String,
    pub branch: String,
    pub remote: String,
    pub project: String,
    pub head: String,
    pub base: String,
    pub commits: Vec<String>,
    pub files: Vec<String>,
    #[serde(skip)]
    pub(super) ticket: Ticket,
}

impl Snapshot {
    pub fn transfer(&self, repo: usize, remote: usize, action: &str) -> Result<Transfer> {
        let row = self
            .repos
            .get(repo)
            .filter(|r| self.phase == "complete" && !r.unknown && r.named_branch)
            .ok_or("branch")?;
        let r = row.remotes.get(remote).ok_or("target")?;
        if r.missing {
            return Err("missing");
        }
        let dest = r.destination.clone().ok_or("target")?;
        let (purpose, action) = match action {
            "fetch" => (Purpose::Fetch, "fetch"),
            "pull" if r.sync && !r.public && r.ahead == 0 && r.behind > 0 => {
                (Purpose::Pull, "pull")
            }
            "push" if r.sync && !r.public && r.behind == 0 && r.ahead > 0 => {
                (Purpose::Push, "push")
            }
            _ => return Err("target"),
        };
        let ticket = Ticket {
            purpose,
            path: row.path.clone(),
            destination: dest.clone(),
            head: row.oid.clone(),
            branch: row.branch.clone(),
            #[cfg(test)]
            test_remote: None,
        };
        let cfg = Config::load()?;
        ticket.validate(&cfg)?;
        let mut plan = Transfer {
            action,
            name: row.name.clone(),
            remote: r.name.clone(),
            project: if r.public {
                format!("github.com/{}", dest.project)
            } else {
                dest.project
            },
            head: row.oid.clone(),
            base: dest.base,
            branch: row.branch.clone(),
            commits: vec![],
            files: vec![],
            ticket,
        };
        if purpose != Purpose::Fetch {
            let git = Git {
                path: &row.path,
                config: &cfg,
                cancelled: &AtomicBool::new(false),
            };
            let (from, to) = if purpose == Purpose::Pull {
                (&plan.head, &plan.base)
            } else {
                (&plan.base, &plan.head)
            };
            let range = format!("{from}..{to}");
            let log = git
                .run_git(&[
                    "log",
                    "--no-decorate",
                    "--no-notes",
                    "--format=%H %s",
                    "-z",
                    &range,
                    "--",
                ])
                .map_err(|_| "history")?;
            plan.commits = log
                .split(|b| *b == 0)
                .filter(|v| !v.is_empty())
                .map(display)
                .collect();
            let files = git
                .run_git(&[
                    "log",
                    "--format=",
                    "--no-ext-diff",
                    "--no-textconv",
                    "--no-renames",
                    "--diff-merges=separate",
                    "--name-only",
                    "-z",
                    &range,
                    "--",
                ])
                .map_err(|_| "history")?;
            let net = git
                .run_git(&[
                    "diff",
                    "--no-ext-diff",
                    "--no-textconv",
                    "--no-renames",
                    "--name-only",
                    "-z",
                    from,
                    to,
                    "--",
                ])
                .map_err(|_| "history")?;
            plan.files = files
                .split(|b| *b == 0)
                .chain(net.split(|b| *b == 0))
                .filter(|v| !v.is_empty())
                .map(display)
                .collect();
            plan.files.sort();
            plan.files.dedup();
            if plan.commits.len() != r.ahead + r.behind {
                return Err("changed");
            }
        }
        Ok(plan)
    }
}
impl Transfer {
    pub fn execute(self) -> Result<&'static str> {
        match self.ticket.purpose {
            Purpose::Fetch => transfer::refresh(&self.ticket),
            Purpose::Pull => transfer::pull(&self.ticket),
            Purpose::Push => transfer::publish(&self.ticket),
            Purpose::Publish => Err("selection"),
        }
    }
}

#[derive(Serialize)]
pub struct Step {
    pub repo: usize,
    pub remote: usize,
    pub plan: Option<Transfer>,
    pub reason: Option<&'static str>,
}

impl Snapshot {
    /// Auswahl und Rückmeldungen beziehen sich auch bei Filtern immer auf die
    /// vollständige Messung. Schreibende Sync-Aktionen bleiben Einzelaktionen.
    pub fn steps(&self, pairs: &[(usize, usize)], action: &str) -> Result<Vec<Step>> {
        let mut seen = std::collections::BTreeSet::new();
        if pairs.is_empty() || (action != "fetch" && pairs.len() != 1) {
            return Err("selection");
        }
        pairs
            .iter()
            .map(|&(repo, remote)| {
                if !seen.insert((repo, remote))
                    || self
                        .repos
                        .get(repo)
                        .and_then(|r| r.remotes.get(remote))
                        .is_none()
                {
                    return Err("selection");
                }
                let (plan, reason) = match self.transfer(repo, remote, action) {
                    Ok(p) => (Some(p), None),
                    Err(why) => (None, Some(why)),
                };
                Ok(Step {
                    repo,
                    remote,
                    plan,
                    reason,
                })
            })
            .collect()
    }
}
