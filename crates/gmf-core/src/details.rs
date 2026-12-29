//! Zusätzliche lokale Informationen nur für das gerade gewählte Repo laden.
use super::{Config, Git, Snapshot, display};
use serde::Serialize;
use std::sync::atomic::AtomicBool;

#[derive(Default, Serialize)]
pub struct Details {
    pub commits: Vec<(String, String)>,
    pub stashes: Vec<(String, String)>,
    pub worktrees: Vec<(String, String)>,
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
    pub fn details(&self, index: usize) -> Result<Details, &'static str> {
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
        let mut tree = None;
        for item in read(&["worktree", "list", "--porcelain", "-z"])?.split(|b| *b == 0) {
            if let Some(path) = item.strip_prefix(b"worktree ") {
                let last = path
                    .rsplit(|b| *b == b'/' || cfg!(windows) && *b == b'\\')
                    .next()
                    .unwrap_or(path);
                tree = Some((display(last), String::new()));
            } else if let Some(branch) = item.strip_prefix(b"branch refs/heads/")
                && let Some(t) = tree.as_mut()
            {
                t.1 = display(branch);
            } else if let Some(id) = item.strip_prefix(b"HEAD ")
                && let Some(t) = tree.as_mut()
            {
                t.1 = display(&id[..id.len().min(8)]);
            } else if item.is_empty()
                && let Some(t) = tree.take()
            {
                data.worktrees.push(t);
            }
        }
        if row.modules > 0 || row.path.join(".gitmodules").is_file() {
            for field in read(&["ls-files", "--stage", "-z"])?.split(|b| *b == 0) {
                if let Some(parts) = field.strip_prefix(b"160000 ")
                    && let Some(tab) = parts.iter().position(|b| *b == b'\t')
                {
                    data.modules
                        .push((display(&parts[tab + 1..]), display(&parts[..tab.min(8)])));
                }
            }
        }
        Ok(data)
    }
}
