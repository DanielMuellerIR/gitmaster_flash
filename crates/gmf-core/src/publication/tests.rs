//! Der einzige Transport in diesen Tests führt in ein lokales Bare-Repo.
use super::*;
use std::fs;
use std::path::Path;
use std::process::Command;

fn git(path: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(path)
        .env("GIT_ALLOW_PROTOCOL", "file")
        .env("GIT_TERMINAL_PROMPT", "0")
        .args([
            "-c",
            "commit.gpgSign=false",
            "-c",
            "tag.gpgSign=false",
            "-c",
            "core.hooksPath=disabled",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "git operation failed: {}", args[0]);
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

struct Fixture {
    _tmp: tempfile::TempDir,
    repo: PathBuf,
    target: PathBuf,
    base: String,
    head: String,
}

impl Fixture {
    fn new() -> Self {
        Self::with_format("--object-format=sha1")
    }

    fn with_format(format: &str) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path().join("project");
        fs::create_dir(&repo).unwrap();
        let target = tmp.path().join("test.git");
        git(&repo, &["init", format, "--template=", "-q", "-b", "main"]);
        git(&repo, &["config", "user.name", "Test"]);
        git(&repo, &["config", "user.email", "developer@example.org"]);
        fs::write(repo.join("hello.txt"), "base").unwrap();
        git(&repo, &["add", "hello.txt"]);
        git(&repo, &["commit", "-qm", "first"]);
        let base = git(&repo, &["rev-parse", "HEAD"]);
        git(
            &repo,
            &[
                "clone",
                "--bare",
                "--no-local",
                "--template=",
                ".",
                "../test.git",
            ],
        );
        git(
            &repo,
            &[
                "remote",
                "add",
                "public",
                "git@github.com:example/project.git",
            ],
        );
        git(&repo, &["update-ref", "refs/remotes/public/main", &base]);
        fs::write(repo.join("new file.txt"), "publish").unwrap();
        git(&repo, &["add", "new file.txt"]);
        git(&repo, &["commit", "-qm", "second <title>"]);
        git(&repo, &["tag", "-a", "unrelated", "-m", "never send"]);
        git(&repo, &["config", "push.followTags", "true"]);
        let head = git(&repo, &["rev-parse", "HEAD"]);
        Self {
            _tmp: tmp,
            repo,
            target,
            base,
            head,
        }
    }

    fn preview(&self) -> Batch {
        let snap = crate::scan(&self.repo, &Config::default(), |_| {}).unwrap();
        assert!(snap.publication(&[0, 0]).is_err());
        assert!(snap.publication(&[42]).is_err());
        let mut batch = snap.publication(&[0]).unwrap();
        if let Some(ticket) = &mut batch.entries[0].ticket {
            ticket.test_remote = Some(self.target.clone());
        }
        batch
    }
    fn checked(&self) -> Batch {
        let mut batch = self.preview();
        assert_eq!(batch.entries[0].reason, None);
        batch.verify(&[0]).unwrap();
        assert_eq!(batch.entries[0].reason, None);
        assert!(batch.entries[0].checked);
        batch
    }
    fn tip(&self) -> String {
        git(&self.target, &["rev-parse", "refs/heads/main"])
    }
}

#[test]
fn scratch_repository_uses_the_same_object_format_as_the_source() {
    let f = Fixture::with_format("--object-format=sha256");
    assert_eq!(f.head.len(), 64);
    assert_eq!(f.checked().publish()[0].status, "sent");
    assert_eq!(f.tip(), f.head);
}

#[test]
fn explicit_verification_and_existing_branch_only() {
    let f = Fixture::new();
    let preview = f.preview();
    let item = &preview.entries[0];
    assert_eq!(item.reason, None);
    assert_eq!(item.commits, [(f.head.clone(), "second <title>".into())]);
    assert_eq!(item.files, ["new file.txt"]);
    let json = serde_json::to_string(&preview).unwrap();
    assert!(!json.contains("git@github.com") && !json.contains("test.git"));
    assert_eq!(preview.publish()[0].status, "skipped");
    assert_eq!(f.tip(), f.base);
    let batch = f.checked();
    let index = fs::read(f.repo.join(".git/index")).unwrap();
    assert_eq!(batch.publish()[0].status, "sent");
    assert_eq!(f.tip(), f.head);
    assert_eq!(
        git(&f.target, &["for-each-ref", "--format=%(refname)"]),
        "refs/heads/main"
    );
    assert_eq!(
        git(&f.repo, &["rev-parse", "refs/remotes/public/main"]),
        f.head
    );
    assert_eq!(fs::read(f.repo.join(".git/index")).unwrap(), index);
}

#[test]
fn modified_tree_branch_head_and_target_revoke_approval() {
    for change in [
        "dirty", "branch", "head", "url", "tracking", "proxy", "index",
    ] {
        let f = Fixture::new();
        let batch = f.checked();
        match change {
            "dirty" => fs::write(f.repo.join("local"), "change").unwrap(),
            "branch" => {
                git(&f.repo, &["switch", "-qc", "other"]);
            }
            "head" => {
                git(&f.repo, &["commit", "--allow-empty", "-qm", "next"]);
            }
            "url" => {
                git(
                    &f.repo,
                    &[
                        "remote",
                        "set-url",
                        "public",
                        "https://github.com/other/project.git",
                    ],
                );
            }
            "tracking" => {
                git(
                    &f.repo,
                    &[
                        "symbolic-ref",
                        "refs/remotes/public/main",
                        "refs/heads/main",
                    ],
                );
            }
            "proxy" => {
                git(&f.repo, &["config", "http.proxy", "http://example.invalid"]);
            }
            _ => {
                git(&f.repo, &["update-index", "--skip-worktree", "hello.txt"]);
            }
        }
        let status = batch.publish()[0].status;
        assert!(
            matches!(status, "dirty" | "changed" | "unsupported" | "index"),
            "{change}: {status}"
        );
        assert_eq!(f.tip(), f.base);
    }
}

#[test]
fn remote_deletion_between_check_and_push_never_recreates_branch() {
    let f = Fixture::new();
    let batch = f.checked();
    git(&f.target, &["update-ref", "-d", "refs/heads/main"]);
    assert_eq!(batch.publish()[0].status, "fetch");
    assert_eq!(git(&f.target, &["for-each-ref", "--format=%(refname)"]), "");
}

#[test]
fn changed_remote_and_new_local_tags_do_not_override_the_plan() {
    let f = Fixture::new();
    let batch = f.checked();
    git(
        &f.target,
        &[
            "fetch",
            "--no-tags",
            "../project",
            "refs/heads/main:refs/heads/other",
        ],
    );
    git(&f.target, &["update-ref", "refs/heads/main", &f.head]);
    assert_eq!(batch.publish()[0].status, "changed");
    assert_eq!(
        git(&f.repo, &["rev-parse", "refs/remotes/public/main"]),
        f.base
    );
}

#[test]
fn only_canonical_endpoints_and_no_ambiguous_destinations() {
    for value in [
        "https://github.com.invalid/owner/repo",
        "https://user@github.com/x/y",
        "ssh://git@github.com:22/x/y",
        "git@github.com:org/../name",
        "https://github.com/org/repo?flag",
        "file:///tmp/x",
    ] {
        assert!(Destination::parse(value, "public", "id", "spec", false).is_none());
    }
    let f = Fixture::new();
    git(
        &f.repo,
        &[
            "remote",
            "add",
            "other",
            "https://github.com/owner/second.git",
        ],
    );
    assert_eq!(f.preview().entries[0].reason, Some("target"));
}

fn pair(first: &Fixture, second: &Fixture) -> Batch {
    let mut snap = crate::scan(&first.repo, &Config::default(), |_| {}).unwrap();
    let other = crate::scan(&second.repo, &Config::default(), |_| {}).unwrap();
    snap.repos.extend(other.repos);
    let mut batch = snap.publication(&[0, 1]).unwrap();
    for (entry, fixture) in batch.entries.iter_mut().zip([first, second]) {
        if let Some(ticket) = &mut entry.ticket {
            ticket.test_remote = Some(fixture.target.clone());
        }
    }
    batch
}

#[test]
fn same_target_is_blocked_and_unchecked_repos_stay_local() {
    let a = Fixture::new();
    let b = Fixture::new();
    let mut duplicate = pair(&a, &b);
    assert!(
        duplicate
            .entries
            .iter()
            .all(|e| e.reason == Some("duplicate"))
    );
    assert_eq!(duplicate.verify(&[1]), Err("selection"));
    git(
        &b.repo,
        &[
            "remote",
            "set-url",
            "public",
            "https://github.com/example/other.git",
        ],
    );
    let mut batch = pair(&a, &b);
    assert_eq!(batch.verify(&[0, 0]), Err("selection"));
    batch.verify(&[1]).unwrap();
    assert_eq!(batch.verify(&[0, 1]), Err("selection"));
    let results = batch.publish();
    assert_eq!((results[0].status, results[1].status), ("skipped", "sent"));
    assert_eq!(a.tip(), a.base);
    assert_eq!(b.tip(), b.head);
}

#[test]
fn a_concurrent_change_only_blocks_the_affected_target() {
    let a = Fixture::new();
    let b = Fixture::new();
    git(
        &b.repo,
        &[
            "remote",
            "set-url",
            "public",
            "git@github.com:example/other.git",
        ],
    );
    let mut batch = pair(&a, &b);
    batch.verify(&[0, 1]).unwrap();
    assert!(batch.entries.iter().all(|e| e.checked));
    git(&a.repo, &["commit", "--allow-empty", "-qm", "after review"]);
    let results = batch.publish();
    assert_eq!((results[0].status, results[1].status), ("changed", "sent"));
    assert_eq!(a.tip(), a.base);
    assert_eq!(b.tip(), b.head);
}

#[test]
fn temporary_excluded_file_stays_visible_and_blocks_the_push() {
    let f = Fixture::new();
    fs::write(f.repo.join("temporary"), "example").unwrap();
    git(&f.repo, &["add", "temporary"]);
    git(&f.repo, &["commit", "-qm", "temporary file"]);
    git(&f.repo, &["rm", "temporary"]);
    git(&f.repo, &["commit", "-qm", "remove file"]);
    let view = f.preview();
    assert_eq!(view.entries[0].files, ["new file.txt", "temporary"]);
    let mut config = Config::default();
    config
        .publication_excludes
        .insert("Example/Project".into(), vec!["temporary".into()]);
    assert_eq!(
        view.entries[0].ticket.as_ref().unwrap().validate(&config),
        Err("excluded")
    );
    assert_eq!(f.tip(), f.base);
}

#[test]
fn cancelling_a_check_invalidates_even_the_already_verified_targets() {
    let a = Fixture::new();
    let b = Fixture::new();
    git(
        &b.repo,
        &[
            "remote",
            "set-url",
            "public",
            "git@github.com:example/other.git",
        ],
    );
    let mut batch = pair(&a, &b);
    let cancel = AtomicBool::new(false);
    let mut sequence = Vec::new();
    let check = batch.verify_with_progress(&[0, 1], &cancel, |position, total, _| {
        sequence.push((position, total));
        if position == 2 {
            cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    });
    assert_eq!(sequence, [(1, 2), (2, 2)]);
    assert_eq!(check, Err("cancelled"));
    assert!(batch.publish().iter().all(|e| e.status == "skipped"));
    assert_eq!(a.tip(), a.base);
    assert_eq!(b.tip(), b.base);
}

#[test]
fn separate_worktree_configuration_is_checked_on_every_transfer() {
    let f = Fixture::new();
    git(&f.repo, &["config", "extensions.worktreeConfig", "true"]);
    git(&f.repo, &["config", "--worktree", "color.ui", "auto"]);
    let batch = f.checked();
    git(
        &f.repo,
        &[
            "config",
            "--worktree",
            "http.proxy",
            "http://example.invalid",
        ],
    );
    assert_eq!(batch.publish()[0].status, "unsupported");
    assert_eq!(f.tip(), f.base);
}

#[test]
fn main_repo_with_extra_worktree_publishes_without_worktree_config_extension() {
    let f = Fixture::new();
    let linked = f._tmp.path().join("linked");
    git(
        &f.repo,
        &["worktree", "add", "--detach", linked.to_str().unwrap()],
    );
    // Eine liegengebliebene config.worktree ohne aktiviertes extensions.worktreeConfig
    // wird von Git ignoriert und darf das Haupt-Repo nicht blockieren.
    fs::write(
        f.repo.join(".git/config.worktree"),
        "[http]\n\tproxy = http://example.invalid\n",
    )
    .unwrap();
    assert_eq!(f.checked().publish()[0].status, "sent");
    assert_eq!(f.tip(), f.head);
}

#[test]
fn main_repo_with_extra_worktree_still_blocks_forbidden_active_worktree_config() {
    let f = Fixture::new();
    let linked = f._tmp.path().join("linked");
    git(
        &f.repo,
        &["worktree", "add", "--detach", linked.to_str().unwrap()],
    );
    git(&f.repo, &["config", "extensions.worktreeConfig", "true"]);
    git(
        &f.repo,
        &[
            "config",
            "--worktree",
            "http.proxy",
            "http://example.invalid",
        ],
    );
    assert_eq!(f.preview().entries()[0].reason, Some("unsupported"));
    assert_eq!(f.tip(), f.base);
}

#[test]
fn linked_worktree_itself_remains_unsupported() {
    let f = Fixture::new();
    let linked = f._tmp.path().join("linked");
    git(&f.repo, &["checkout", "-qb", "other"]);
    git(
        &f.repo,
        &["worktree", "add", linked.to_str().unwrap(), "main"],
    );
    let snapshot = crate::scan(&linked, &Config::default(), |_| {}).unwrap();
    let batch = snapshot.publication(&[0]).unwrap();
    assert_eq!(batch.entries()[0].reason, Some("unsupported"));
}

#[test]
fn blocked_clone_does_not_hide_the_eligible_one() {
    let a = Fixture::new();
    let b = Fixture::new();
    fs::write(a.repo.join("local"), "unfinished").unwrap();
    let mut batch = pair(&a, &b);
    assert_eq!(batch.entries[0].reason, Some("dirty"));
    assert_eq!(batch.entries[1].reason, None);
    batch.verify(&[1]).unwrap();
    assert!(batch.entries[1].checked);
}

#[test]
fn an_updated_lfs_pointer_cannot_bypass_the_missing_lfs_upload() {
    let f = Fixture::new();
    for oid in ["a", "b"] {
        let pointer = format!(
            "version https://git-lfs.github.com/spec/v1\noid sha256:{}\nsize 12\n",
            oid.repeat(64)
        );
        fs::write(f.repo.join("asset"), pointer).unwrap();
        git(&f.repo, &["add", "asset"]);
        git(&f.repo, &["commit", "-qm", "asset"]);
        if oid == "a" {
            git(&f.repo, &["update-ref", "refs/remotes/public/main", "HEAD"]);
        }
    }
    assert_eq!(f.preview().entries[0].reason, Some("lfs"));
}

#[test]
fn merge_preview_separates_remote_files_from_outgoing_deletions() {
    for strategy in ["ours", "ort"] {
        let f = Fixture::new();
        git(&f.repo, &["switch", "-qc", "upstream", &f.base]);
        fs::write(f.repo.join("remote-only"), "upstream").unwrap();
        git(&f.repo, &["add", "remote-only"]);
        git(&f.repo, &["commit", "-qm", "upstream"]);
        git(&f.repo, &["update-ref", "refs/remotes/public/main", "HEAD"]);
        git(&f.repo, &["switch", "-q", "main"]);
        git(
            &f.repo,
            &["merge", "-q", "--no-edit", "-s", strategy, "upstream"],
        );
        let preview = f.preview();
        let entry = &preview.entries[0];
        assert_eq!(entry.reason, None);
        if strategy == "ours" {
            assert_eq!(entry.files, ["new file.txt", "remote-only"]);
            let mut cfg = Config::default();
            cfg.publication_excludes
                .insert("example/project".into(), vec!["remote-only".into()]);
            assert_eq!(
                entry.ticket.as_ref().unwrap().validate(&cfg),
                Err("excluded")
            );
        } else {
            assert_eq!(entry.files, ["new file.txt"]);
        }
    }
}

#[test]
fn sync_targets_reject_ambiguous_credentials_and_local_commands() {
    for url in [
        "alice@example.org:org/repo",
        "bob@example.org:/org/repo",
        "ssh://alice@example.org/org/repo",
    ] {
        assert_eq!(
            Destination::server(url, "origin", "id", "spec", false)
                .unwrap()
                .project,
            url
        );
    }
    for s in [
        "https://user:token@example.org/a",
        "ssh://bad:pass@server/project",
        "-oProxyCommand=x:a",
        "file:///tmp/x",
        "local:../repo",
        "git@github.com:org/project.git",
        "git@ssh.github.com:org/project.git",
        "https://www.GITHUB.com/org/repo.git",
        "https://example.org/a?auth=x",
    ] {
        assert!(Destination::server(s, "origin", "id", "spec", false).is_none());
    }
}

#[test]
fn sync_fetch_and_fast_forward_are_separate_and_pin_the_reviewed_tip() {
    let f = Fixture::new();
    git(&f.repo, &["remote", "rename", "public", "origin"]);
    git(
        &f.repo,
        &[
            "remote",
            "set-url",
            "origin",
            "git@example.org:group/project.git",
        ],
    );
    let prepare = |action: &str| {
        let snap = crate::scan(&f.repo, &Config::default(), |_| {}).unwrap();
        let mut p = snap.transfer(0, 0, action).unwrap();
        p.ticket.test_remote = Some(f.target.clone());
        p
    };
    let push = prepare("push");
    assert_eq!(push.ticket.validate(&Config::default()), Err("private"));
    assert!(!push.commits.is_empty() && push.files.contains(&"new file.txt".to_owned()));
    assert_eq!(push.execute(), Ok("sent"));
    assert_eq!(git(&f.target, &["rev-parse", "main"]), f.head);
    git(&f.repo, &["switch", "-qc", "behind", &f.base]);
    git(&f.repo, &["branch", "-D", "main"]);
    git(&f.repo, &["branch", "-m", "main"]);
    git(
        &f.repo,
        &["update-ref", "refs/remotes/origin/main", &f.base],
    );
    assert_eq!(prepare("fetch").execute(), Ok("fetched"));
    assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), f.base);
    let pull = prepare("pull");
    git(&f.target, &["update-ref", "refs/heads/main", &f.base]);
    assert_eq!(pull.execute(), Err("changed"));
    assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), f.base);
    git(&f.target, &["update-ref", "refs/heads/main", &f.head]);
    fs::create_dir_all(f.repo.join(".git/info")).unwrap();
    fs::write(f.repo.join(".git/info/exclude"), "new file.txt\n").unwrap();
    let approved = prepare("pull");
    let ignored = f.repo.join("new file.txt");
    fs::write(&ignored, "saved").unwrap();
    assert_eq!(approved.execute(), Err("collision"));
    assert!(matches!(
        crate::scan(&f.repo, &Config::default(), |_| {})
            .unwrap()
            .transfer(0, 0, "pull"),
        Err("collision")
    ));
    assert_eq!(fs::read_to_string(&ignored).unwrap(), "saved");
    assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), f.base);
    assert!(!f.repo.join(".git/HEAD.lock").exists());
    fs::remove_file(ignored).unwrap();
    for lock in [".git/refs/heads/main.lock", ".git/HEAD.lock"] {
        let ready = prepare("pull");
        let index = git(&f.repo, &["write-tree"]);
        fs::write(f.repo.join(lock), "other").unwrap();
        assert!(ready.execute().is_err());
        assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), f.base);
        assert_eq!(git(&f.repo, &["write-tree"]), index);
        assert!(git(&f.repo, &["status", "--porcelain"]).is_empty());
        assert_eq!(fs::read_to_string(f.repo.join(lock)).unwrap(), "other");
        fs::remove_file(f.repo.join(lock)).unwrap();
    }
    assert_eq!(prepare("pull").execute(), Ok("pulled"));
    assert_eq!(git(&f.repo, &["rev-parse", "HEAD"]), f.head);
}
