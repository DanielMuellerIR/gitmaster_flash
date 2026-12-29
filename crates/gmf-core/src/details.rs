//! Zusätzliche lokale Informationen nur für das gerade gewählte Repo laden.
use super::{Config, Git, Snapshot, display};
use serde::Serialize;
use std::sync::atomic::AtomicBool;

#[derive(Default, Serialize)]
pub struct Details {
    pub commits: Vec<(String, String)>,
    pub stashes: Vec<(String, String)>,
    pub worktrees: Vec<(String, String)>,
    pub topology: crate::topology::Topology,
    pub modules: Vec<(String, String)>,
}

fn history(bytes: &[u8]) -> Vec<(String, String)> {
    bytes
        .split(|b| *b == b'\n')
        .filter_map(|line| {
            let (id, subject) = line.split_at_checked(line.iter().position(|b| *b == 0)?)?;
            Some((display(id), display(&subject[1..])))
        })
        .collect()
}

impl Snapshot {
    pub fn details(&self, index: usize, de: bool) -> Result<Details, &'static str> {
        let row = self
            .repos
            .get(index)
            .filter(|r| !r.unknown)
            .ok_or("selection")?;
        let git = Git {
            path: &row.path,
            config: &Config::load()?,
            cancelled: &AtomicBool::new(false),
        };
        let read = |args: &[&str]| git.run_git(args).map_err(|_| "git");
        let mut data = Details::default();
        if !row.oid.is_empty() {
            data.commits = history(&read(&[
                "log",
                "-6",
                "--no-decorate",
                "--no-notes",
                "--format=%h%x00%s",
                &row.oid,
                "--",
            ])?);
        }
        if row.stashes > 0 {
            data.stashes = history(&read(&["stash", "list", "-80", "--format=%gd%x00%gs"])?);
        }
        data.topology = crate::topology::Topology::inspect(&git, row);
        (data.worktrees, data.modules) = data.topology.summary(de);
        Ok(data)
    }
}
