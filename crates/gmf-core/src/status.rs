use super::{Git, Repo, display};
use std::path::PathBuf;

pub fn inspect(git: &Git, repo: &mut Repo) -> Result<(), ()> {
    inspect_files(git, repo, false)
}

pub fn inspect_files(git: &Git, repo: &mut Repo, separate_renames: bool) -> Result<(), ()> {
    // Ein kaputtes .git darf Git nicht unbemerkt zum Elternrepo führen.
    // Der Git-Pfad für Grafts verweist auch bei Worktrees ins gemeinsame Repo.
    let actual = git.run_git(&[
        "rev-parse",
        "--show-prefix",
        "--is-inside-work-tree",
        "--path-format=absolute",
        "--git-path",
        "info/grafts",
    ])?;
    let raw = actual
        .strip_prefix(b"\ntrue\n")
        .and_then(|b| b.strip_suffix(b"\n"))
        .ok_or(())?;
    let grafts = super::changes::os_path(raw).map_err(|_| ())?;
    repo.grafts = std::path::Path::new(grafts).try_exists().map_err(|_| ())?;
    let mut args = vec![
        "status",
        "--porcelain=v2",
        "--branch",
        "--no-ahead-behind",
        "--show-stash",
        "--untracked-files=all",
        "--ignore-submodules=none",
        "-z",
    ];
    if separate_renames {
        args.push("--no-renames");
    }
    let output = git.run_git(&args)?;
    parse(&output, repo)?;
    let dir = git.path.join(".git");
    let dir = if dir.is_file() {
        let marker = std::fs::read(dir).map_err(|_| ())?;
        let path = marker.strip_prefix(b"gitdir: ").ok_or(())?.trim_ascii_end();
        #[cfg(unix)]
        let path =
            PathBuf::from(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(path));
        #[cfg(windows)]
        let path = PathBuf::from(std::str::from_utf8(path).map_err(|_| ())?);
        git.path.join(path)
    } else {
        dir
    };
    for (marker, operation) in [
        ("rebase-merge", "Rebase"),
        ("rebase-apply", "Rebase / am"),
        ("MERGE_HEAD", "Merge"),
        ("CHERRY_PICK_HEAD", "Cherry-pick"),
        ("REVERT_HEAD", "Revert"),
        ("BISECT_LOG", "Bisect"),
        ("sequencer", "Sequencer"),
    ] {
        if dir.join(marker).try_exists().map_err(|_| ())? {
            repo.operation = operation.into();
            break;
        }
    }
    Ok(())
}

pub fn oid(value: &str) -> bool {
    matches!(value.len(), 40 | 64) && value.bytes().all(|c| c.is_ascii_hexdigit())
}

fn parse(output: &[u8], repo: &mut Repo) -> Result<(), ()> {
    let mut records = output.split(|&b| b == 0);
    let mut head_seen = false;
    while let Some(record) = records.next() {
        if let Some(value) = record.strip_prefix(b"# branch.oid ") {
            head_seen = true;
            if value != b"(initial)" {
                repo.oid = display(value);
                if !oid(&repo.oid) {
                    return Err(());
                }
            }
        } else if let Some(value) = record.strip_prefix(b"# branch.head ") {
            repo.branch = display(value);
        } else if let Some(value) = record.strip_prefix(b"# stash ") {
            repo.stashes = display(value).parse().map_err(|_| ())?;
        } else if record.is_empty() || record.starts_with(b"# ") {
            continue;
        } else if let Some(path) = record.strip_prefix(b"? ") {
            repo.file_states.push(*b".?");
            repo.untracked += 1;
            repo.files.push(('U', display(path)));
            repo.raw_files.push(path.to_vec());
        } else {
            // Bei einer Umbenennung folgt der alte Name als eigener NUL-Eintrag.
            let count = match record[0] {
                b'1' => 9,
                b'2' => 10,
                b'u' => 11,
                _ => return Err(()),
            };
            let mut fields = record.splitn(count, |&b| b == b' ');
            fields.next();
            let xy = fields.next().ok_or(())?;
            repo.file_states.push(xy.try_into().map_err(|_| ())?);
            if fields.next().ok_or(())?.starts_with(b"S") {
                repo.modules += 1;
            }
            let path = fields.nth(count - 4).ok_or(())?;
            if record[0] == b'2' {
                records.next().ok_or(())?;
            }
            let code = if record[0] == b'u' {
                repo.conflicts += 1;
                'C'
            } else if xy.contains(&b'D') {
                repo.deleted += 1;
                'D'
            } else {
                repo.modified += 1;
                'M'
            };
            repo.files.push((code, display(path)));
            repo.raw_files.push(path.to_vec());
        }
    }
    if !head_seen || repo.branch.is_empty() {
        return Err(());
    }
    repo.named_branch =
        !repo.oid.is_empty() && !matches!(repo.branch.as_str(), "(detached)" | "(unknown)");
    Ok(())
}
