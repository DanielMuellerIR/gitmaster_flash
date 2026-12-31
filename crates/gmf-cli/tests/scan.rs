//! Echtes Git und der installierbare Einstiegspunkt. Keine externen Remotes kontaktieren.
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::{TempDir, tempdir};

struct Fixture {
    home: TempDir,
    root: PathBuf,
    repo: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let home = tempdir().unwrap();
        let root = home.path().join("projects");
        let repo = root.join("group/project one");
        fs::create_dir_all(&repo).unwrap();
        let f = Self { home, root, repo };
        f.git(&["init", "-q", "-b", "main"]);
        f.git(&["config", "user.email", "developer@example.org"]);
        f.git(&["config", "user.name", "Test"]);
        f
    }

    fn command(&self, binary: &str) -> Command {
        let mut cmd = Command::new(binary);
        for (k, _) in std::env::vars_os() {
            if k.to_string_lossy().starts_with("GIT_") {
                cmd.env_remove(k);
            }
        }
        cmd.env("HOME", self.home.path())
            .env("USERPROFILE", self.home.path())
            .env("XDG_CONFIG_HOME", self.home.path())
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", self.home.path().join("empty"));
        cmd
    }

    fn git(&self, args: &[&str]) {
        let result = self
            .command("git")
            .current_dir(&self.repo)
            .args(args)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
    }

    fn commit(&self) {
        fs::write(self.repo.join("first file"), "content\n").unwrap();
        self.git(&["add", "--", "first file"]);
        self.git(&["commit", "-qm", "first"]);
    }

    fn run(&self, path: &Path, args: &[&str], code: i32) -> Output {
        let out = self
            .command(env!("CARGO_BIN_EXE_gmf-rs"))
            .arg(path)
            .args(args)
            .env("GIT_DIR", self.home.path().join("wrong"))
            .env("GIT_INDEX_FILE", self.home.path().join("wrong-index"))
            .output()
            .unwrap();
        assert_eq!(
            out.status.code(),
            Some(code),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        out
    }

    fn scan(&self) -> Value {
        let out = self.run(&self.root, &["--json"], 0);
        let value: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(value["format"], "gmf.local.v1");
        assert_eq!(value["phase"], "complete");
        assert_eq!(value["repos"].as_array().unwrap().len(), 1);
        value["repos"][0].clone()
    }
}

#[test]
fn discovery_paths_changes_and_index() {
    let f = Fixture::new();
    fs::create_dir_all(f.root.join("node_modules/ignored/.git")).unwrap();
    let row = f.scan();
    assert_eq!(row["branch"], "main");
    assert_eq!(row["namedBranch"], false);
    assert_eq!(row["name"], "group/project one");
    f.commit();
    f.git(&["mv", "first file", "renamed file"]);
    fs::write(f.repo.join("untracked file"), "private body").unwrap();
    let index = f.repo.join(".git/index");
    let before = fs::read(&index).unwrap();
    let row = f.scan();
    assert_eq!(row["modified"], 1);
    assert_eq!(row["untracked"], 1);
    assert_eq!(row["files"][0][1], "renamed file");
    assert_eq!(row["files"][1][1], "untracked file");
    assert!(!row.to_string().contains("private body"));
    assert_eq!(fs::read(index).unwrap(), before);
    f.git(&["stash", "push", "-q", "-u"]);
    assert_eq!(f.scan()["stashes"], 1);
    f.git(&["checkout", "-q", "--detach"]);
    assert_eq!(f.scan()["namedBranch"], false);
}

#[test]
fn local_remote_content_history_and_filters() {
    let f = Fixture::new();
    f.commit();
    f.git(&[
        "remote",
        "add",
        "origin",
        "https://github.com.invalid/owner/project",
    ]);
    f.git(&[
        "remote",
        "add",
        "public",
        "git@github.com:owner/project.git",
    ]);
    f.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let row = f.scan();
    assert_eq!(row["remotes"][0]["public"], false);
    assert_eq!(row["remotes"][0]["sync"], true);
    assert_eq!(row["remotes"][0]["checked"], true);
    assert_eq!(row["remotes"][1]["missing"], true);
    assert_eq!(row["publish"], true);
    assert!(!row.to_string().contains("github.com"));
    f.git(&["update-ref", "refs/remotes/public/main", "HEAD"]);
    f.git(&["commit", "-q", "--allow-empty", "-m", "second"]);
    let row = f.scan();
    assert_eq!(row["remotes"][1]["equal"], true);
    assert_eq!(row["remotes"][1]["history"], true);
    assert_eq!(row["publish"], false);
    fs::remove_file(f.repo.join("first file")).unwrap();
    assert_eq!(f.scan()["deleted"], 1);
    f.git(&["commit", "-qam", "third"]);
    let row = f.scan();
    assert_eq!(row["remotes"][1]["different"], true);
    assert_eq!(row["remotes"][1]["ahead"], 2);
    assert_eq!(row["publish"], true);
    let preview = f.run(&f.root, &["--github-preview", "--json"], 0);
    let view: Value = serde_json::from_slice(&preview.stdout).unwrap();
    assert_eq!(view["format"], "gmf.publication.v1");
    let entry = &view["entries"][0];
    assert_eq!(entry["project"], "owner/project");
    assert_eq!(entry["commits"].as_array().unwrap().len(), 2);
    assert_eq!(entry["files"][0], "first file");
    assert_eq!(entry["checked"], false);
    assert!(entry["reason"].is_null());
    assert!(!view.to_string().contains("git@github.com"));
    let compact = f.run(&f.root, &["--list", "--compact"], 0);
    let line = String::from_utf8(compact.stdout).unwrap();
    assert!(line.contains("group/project one") && !line.contains("Repository"));
    f.run(&f.root, &["--table", "-m"], 2);
    f.run(&f.root, &["--json", "--compact"], 2);
    let list = f.run(
        &f.root,
        &[
            "--list", "--filter", "GROUP", "--view", "publish", "--lang", "de",
        ],
        0,
    );
    assert!(
        String::from_utf8(list.stdout)
            .unwrap()
            .contains("group/project one")
    );
    let cfg = f.home.path().join(".config/gitmaster_flash");
    fs::create_dir_all(&cfg).unwrap();
    fs::write(
        cfg.join("config.json"),
        r#"{"publication_excludes":{"Owner/Project":["first file"]}}"#,
    )
    .unwrap();
    let row = f.scan();
    assert_eq!(row["remotes"][1]["exclusions"], 1);
    assert_eq!(row["publish"], false);
}

#[test]
fn invalid_mapping_and_failed_scans_are_explicit() {
    let f = Fixture::new();
    f.commit();
    f.git(&[
        "remote",
        "add",
        "origin",
        "https://github.com/owner/example.git",
    ]);
    f.git(&[
        "config",
        "remote.origin.fetch",
        "+refs/heads/*:refs/remotes/unrelated/*",
    ]);
    let data: Value = serde_json::from_slice(&f.run(&f.root, &["--json"], 1).stdout).unwrap();
    let row = &data["repos"][0];
    assert_eq!(row["remotes"][0]["error"], true);
    assert_eq!(row["remotes"][0]["missing"], false);
    assert_eq!(row["publish"], false);
    f.run(&f.root.join("not-present"), &["--json"], 2);
    fs::create_dir_all(f.root.join("broken/.git")).unwrap();
    let data: Value =
        serde_json::from_slice(&f.run(&f.root, &["--json", "--view", "access"], 1).stdout).unwrap();
    assert_eq!(data["repos"][0]["unknown"], true);
    assert_eq!(data["repos"].as_array().unwrap().len(), 2);
}

#[test]
fn worktree_conflicts_and_unmerged_paths() {
    let f = Fixture::new();
    f.commit();
    f.git(&["worktree", "add", "-q", "-b", "other", "../other"]);
    fs::write(f.repo.join("first file"), "ours").unwrap();
    f.git(&["commit", "-qam", "ours"]);
    f.git(&["checkout", "-qb", "side", "HEAD~1"]);
    fs::write(f.repo.join("first file"), "theirs").unwrap();
    f.git(&["commit", "-qam", "theirs"]);
    let merge = f
        .command("git")
        .current_dir(&f.repo)
        .args(["merge", "main"])
        .output()
        .unwrap();
    assert_eq!(merge.status.code(), Some(1));
    let data: Value = serde_json::from_slice(&f.run(&f.root, &["--json"], 0).stdout).unwrap();
    assert_eq!(data["repos"][0]["branch"], "other");
    assert_eq!(data["repos"][1]["operation"], "Merge");
    assert_eq!(data["repos"][1]["conflicts"], 1);
    assert_eq!(data["repos"][1]["files"][0][1], "first file");
}

#[cfg(unix)]
#[test]
fn byte_paths_cannot_control_the_terminal() {
    use std::os::unix::ffi::OsStrExt;
    let f = Fixture::new();
    // APFS lässt keine ungültigen UTF-8-Folgen als Dateinamen zu.
    #[cfg(target_os = "macos")]
    let file = std::ffi::OsStr::from_bytes(b"bad\n\x1b");
    #[cfg(not(target_os = "macos"))]
    let file = std::ffi::OsStr::from_bytes(b"bad\xff\n\x1b");
    fs::write(f.repo.join(file), "x").unwrap();
    #[cfg(target_os = "macos")]
    assert_eq!(f.scan()["files"][0][1], r"bad\n\u{1b}");
    #[cfg(not(target_os = "macos"))]
    assert_eq!(f.scan()["files"][0][1], r"bad\xff\n\u{1b}");
}

#[test]
fn progress_and_cancellation_never_return_partial_success() {
    use gmf_core::{Config, scan_with_cancel};
    use std::sync::atomic::{AtomicBool, Ordering};
    let f = Fixture::new();
    let cancelled = AtomicBool::new(false);
    let result = scan_with_cancel(&f.root, &Config::default(), &cancelled, |data| {
        assert_eq!(data.phase, "names");
        assert_eq!(data.repos[0].name, "group/project one");
        cancelled.store(true, Ordering::Relaxed);
    });
    assert!(matches!(result, Err("cancelled")));
}

#[test]
fn diff_is_literal_and_separates_index_from_worktree() {
    let f = Fixture::new();
    f.commit();
    let file = f.repo.join("[test]");
    fs::write(&file, "staged\n").unwrap();
    f.git(&["add", "--", "[test]"]);
    fs::write(&file, "unstaged\n").unwrap();
    fs::write(f.repo.join("t"), "not selected\n").unwrap();
    f.git(&["add", "t"]);
    f.git(&["config", "diff.external", "nonexistent-external-diff"]);
    f.git(&["config", "diff.demo.textconv", "nonexistent-textconv"]);
    fs::write(f.repo.join(".gitattributes"), "* diff=demo\n").unwrap();
    let data = gmf_core::scan(&f.repo, &gmf_core::Config::default(), |_| {}).unwrap();
    let changes = data.changes(0).unwrap();
    let selected = changes
        .files
        .iter()
        .position(|f| f.name == "[test]")
        .unwrap();
    let staged = changes.preview(selected, "staged").unwrap().text;
    assert!(staged.contains("+staged"));
    assert!(
        changes
            .preview(selected, "unstaged")
            .unwrap()
            .text
            .contains("+unstaged")
    );
    assert!(!staged.contains("not selected"));
    fs::write(&file, "x".repeat(600 * 1024)).unwrap();
    assert!(matches!(
        changes.preview(selected, "unstaged"),
        Err("large")
    ));
    assert!(changes.preview(changes.files.len(), "total").is_err());
}

#[test]
fn compare_native_snapshots_and_reject_filtered_or_ambiguous_names() {
    let f = Fixture::new();
    f.commit();
    let file = f.home.path().join("scan.json");
    let full = f.run(&f.root, &["--json"], 0).stdout;
    fs::write(&file, &full).unwrap();
    let check = |code| {
        f.run(
            &f.root,
            &["--against", file.to_str().unwrap(), "--json"],
            code,
        )
    };
    let same: Value = serde_json::from_slice(&check(0).stdout).unwrap();
    assert_eq!(same["findings"], serde_json::json!([]));
    fs::write(f.repo.join("new"), "untracked").unwrap();
    let changed: Value = serde_json::from_slice(&check(1).stdout).unwrap();
    assert_eq!(changed["findings"][0]["reasons"][0], "work");
    fs::write(
        &file,
        f.run(&f.root, &["--json", "--filter", "project"], 0).stdout,
    )
    .unwrap();
    assert!(check(2).stdout.is_empty());
    let mut invalid: Value = serde_json::from_slice(&full).unwrap();
    let copy = invalid["repos"][0].clone();
    invalid["repos"].as_array_mut().unwrap().push(copy);
    fs::write(&file, invalid.to_string()).unwrap();
    assert!(check(2).stdout.is_empty());
}

#[test]
fn branch_coverage_matches_individual_count_ignoring_symbolic_tracking_refs() {
    let f = Fixture::new();
    f.commit();
    f.git(&["branch", "covered"]);
    f.git(&["update-ref", "refs/remotes/demo/main", "HEAD"]);
    fs::write(f.repo.join("new"), "v2").unwrap();
    f.git(&["add", "new"]);
    f.git(&["commit", "-qm", "second"]);
    f.git(&["branch", "other"]);
    f.git(&[
        "symbolic-ref",
        "refs/remotes/demo/symbolic",
        "refs/heads/main",
    ]);
    let status = f.scan();
    assert_eq!(status["otherBranches"], 1);
    for branch in ["main", "covered", "other"] {
        let expected = f
            .command("git")
            .current_dir(&f.repo)
            .args([
                "rev-list",
                "--count",
                branch,
                "--not",
                "refs/remotes/demo/main",
            ])
            .output()
            .unwrap();
        assert!(expected.status.success());
        let count = String::from_utf8(expected.stdout)
            .unwrap()
            .trim()
            .parse::<usize>()
            .unwrap();
        assert_eq!(status["uncoveredCommits"][branch], count);
    }
}

#[cfg(unix)]
#[test]
#[ignore = "Referenzvergleich benötigt Python 3 mit curses"]
fn classic_reference_matches_local_changes() {
    let f = Fixture::new();
    f.commit();
    fs::write(f.repo.join("first file"), "staged\n").unwrap();
    f.git(&["add", "--", "first file"]);
    fs::write(f.repo.join("first file"), "working tree\n").unwrap();
    fs::write(f.repo.join("neue Datei ä"), "new\n").unwrap();
    let row = f.scan();
    let classic = f
        .command(env!("CARGO_BIN_EXE_gmf-rs"))
        .args(["--classic", "--json"])
        .arg(&f.root)
        .output()
        .unwrap();
    // Schema 1 meldet offene Arbeit mit Code 1, der Rust-Scan nur Messfehler.
    assert_eq!(classic.status.code(), Some(1));
    let value: Value = serde_json::from_slice(&classic.stdout).unwrap();
    assert_eq!(value["schema_version"], 1);
    let reference = &value["repos"][0];
    assert_eq!(row["oid"], reference["head_oid"]);
    for key in [
        "branch",
        "modified",
        "deleted",
        "untracked",
        "conflicts",
        "stashes",
    ] {
        assert_eq!(row[key], reference[key], "{key}");
    }
}

#[test]
fn native_topology_distinguishes_locked_and_missing_worktrees() {
    let f = Fixture::new();
    f.commit();
    let dir = f.root.join("peer");
    f.git(&[
        "worktree",
        "add",
        "-q",
        "--detach",
        dir.to_str().unwrap(),
        "HEAD",
    ]);
    let file = f.home.path().join("before.json");
    fs::write(&file, f.run(&f.repo, &["--json"], 0).stdout).unwrap();
    f.git(&[
        "worktree",
        "lock",
        "--reason",
        "test lock",
        dir.to_str().unwrap(),
    ]);
    let rows: Value = serde_json::from_slice(
        &f.run(&f.repo, &["--against", file.to_str().unwrap(), "--json"], 1)
            .stdout,
    )
    .unwrap();
    assert_eq!(rows["findings"][0]["reasons"][0], "worktrees");
    f.git(&["worktree", "unlock", dir.to_str().unwrap()]);
    fs::remove_dir_all(&dir).unwrap();
    let after = f.run(&f.repo, &["--topology", "--json"], 0).stdout;
    let data: Value = serde_json::from_slice(&after).unwrap();
    let trees = data["repos"][0]["topology"]["worktrees"]
        .as_array()
        .unwrap();
    assert!(
        trees
            .iter()
            .any(|w| w["detached"] == true && w["present"] == false && w["prunable"] == true)
    );
    let second = f.home.path().join("after.json");
    fs::write(&second, after).unwrap();
    f.run(
        &f.repo,
        &[
            "--compare",
            file.to_str().unwrap(),
            second.to_str().unwrap(),
        ],
        1,
    );
}

#[test]
fn native_topology_keeps_deleted_gitlink_and_records_child_changes() {
    let f = Fixture::new();
    f.commit();
    let child = f.repo.join("lib");
    let child_git = |args: &[&str]| {
        assert!(
            f.command("git")
                .current_dir(&child)
                .args(args)
                .status()
                .unwrap()
                .success()
        );
    };
    fs::create_dir(&child).unwrap();
    child_git(&["init", "-q", "-b", "main"]);
    child_git(&[
        "-c",
        "user.email=test@example.org",
        "-c",
        "user.name=Test",
        "commit",
        "-qm",
        "module",
        "--allow-empty",
    ]);
    f.git(&["add", "lib"]);
    f.git(&["commit", "-qm", "link"]);
    fs::write(child.join("new"), "test").unwrap();
    let first = f.scan()["topology"]["submodules"][0].clone();
    assert_eq!(first["headOid"], first["checkedOutOid"]);
    assert_eq!(first["untracked"], 1);
    f.git(&["rm", "--cached", "lib"]);
    let last = f.scan()["topology"]["submodules"][0].clone();
    assert!(last["indexOid"].is_null());
    assert_eq!(first["headOid"], last["headOid"]);
}

#[test]
fn native_reports_are_read_only_and_limit_paths() {
    let f = Fixture::new();
    f.commit();
    let report = |args: &[&str], code| -> Value {
        serde_json::from_slice(&f.run(&f.repo, args, code).stdout).unwrap()
    };
    assert_eq!(
        report(&["--file-diff", "first file", "--json"], 0)["diff"],
        ""
    );
    fs::write(f.repo.join("first file"), "staged text\n").unwrap();
    f.git(&["add", "first file"]);
    fs::write(f.repo.join("first file"), "working text\n").unwrap();
    let staged = report(
        &[
            "--file-diff",
            "first file",
            "--diff-mode",
            "staged",
            "--json",
        ],
        1,
    );
    assert!(staged["diff"].as_str().unwrap().contains("+staged text"));
    assert!(!staged["diff"].as_str().unwrap().contains("+working text"));
    for path in [
        ".git/config",
        "../other",
        "./first file",
        "first file/../first file",
    ] {
        f.run(&f.repo, &["--file-diff", path], 2);
    }
    f.run(&f.repo, &["--file-diff", "first file", "--stashes"], 2);
    f.git(&["stash", "push", "-q", "-m", "example"]);
    let stashes = report(&["--stashes", "--json"], 0);
    let entry = &stashes["stashes"][0];
    assert_eq!(entry["selector"], "stash@{0}");
    assert_eq!(entry["files"][0]["staged"], "M");
    assert!(
        entry["files"][0]["diff"]
            .to_string()
            .contains("+working text")
    );
    assert_eq!(stashes, report(&["--stashes", "--json"], 0));
}

#[cfg(unix)]
#[test]
fn ssh_invokes_fixed_reader_and_transmits_literal_path_on_stdin() {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new();
    f.commit();
    let alias = f.home.path().join("projects ' ; $HOME");
    std::os::unix::fs::symlink(&f.root, &alias).unwrap();
    let script = f.home.path().join("ssh");
    fs::write(&script,r#"#!/bin/sh
set -eu
[ "$1" = -T ]
shift
while [ "$1" = -o ]; do shift 2; done
[ "$#" = 3 ] && [ "$1" = -- ] && [ "$2" = user@host ] && [ "$3" = "gmf-rs --inventory-stdin" ] || exit 3
exec "$GMF_PROBE" --inventory-stdin
"#).unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).unwrap();
    let run = |target: &str| {
        f.command(env!("CARGO_BIN_EXE_gmf-rs"))
            .arg(&f.root)
            .args(["--diff", target, "--json"])
            .env("GMF_PROBE", env!("CARGO_BIN_EXE_gmf-rs"))
            .env(
                "PATH",
                format!(
                    "{}:{}",
                    f.home.path().display(),
                    std::env::var("PATH").unwrap()
                ),
            )
            .output()
            .unwrap()
    };
    for target in ["user@host", "user@host:~/projects ' ; $HOME"] {
        let result = run(target);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&result.stdout).unwrap()["findings"],
            serde_json::json!([])
        );
    }
    for bad in ["-V", "a@-V", "a b", "a@b@c", "host:", "host:\nabc"] {
        assert_eq!(run(bad).status.code(), Some(2));
    }
}

#[test]
fn compares_target_identity_and_marks_older_or_uninspected_data() {
    let f = Fixture::new();
    f.commit();
    let file = f.home.path().join("before.json");
    let target = |status| {
        serde_json::from_slice::<Value>(
            &f.run(
                &f.repo,
                &["--against", file.to_str().unwrap(), "--json"],
                status,
            )
            .stdout,
        )
        .unwrap()
    };
    f.git(&["remote", "add", "origin", "ssh://git@example.org/Case"]);
    let bytes = f.run(&f.repo, &["--json"], 0).stdout;
    assert!(!String::from_utf8_lossy(&bytes).contains("example.org"));
    fs::write(&file, &bytes).unwrap();
    assert_eq!(target(0)["findings"], serde_json::json!([]));
    f.git(&["remote", "set-url", "origin", "ssh://git@example.org/case"]);
    assert_eq!(target(1)["findings"][0]["reasons"][0], "remotes");
    let mut old: Value = serde_json::from_slice(&bytes).unwrap();
    old["repos"][0]["remotes"][0]
        .as_object_mut()
        .unwrap()
        .remove("endpoint_identity_version");
    fs::write(&file, old.to_string()).unwrap();
    assert_eq!(
        target(1)["findings"][0]["reasons"],
        serde_json::json!(["endpoint_incomparable"])
    );
    old["repos"][0]["remotes"][0]["ahead"] = serde_json::json!(3);
    fs::write(&file, old.to_string()).unwrap();
    assert_eq!(
        target(1)["findings"][0]["reasons"],
        serde_json::json!(["endpoint_incomparable", "remotes"])
    );
    old["repos"][0].as_object_mut().unwrap().remove("topology");
    fs::write(&file, old.to_string()).unwrap();
    assert_eq!(target(1)["findings"][0]["reasons"][0], "unknown");
    f.git(&["remote", "remove", "origin"]);
    f.git(&["worktree", "add", "-q", "--detach", "../outside", "HEAD"]);
    fs::write(&file, f.run(&f.repo, &["--json"], 0).stdout).unwrap();
    assert_eq!(target(1)["findings"][0]["reasons"][0], "worktrees");
}

#[test]
fn shared_grafts_hide_remote_conclusions_in_a_linked_worktree() {
    let f = Fixture::new();
    f.commit();
    let work = f.root.join("linked");
    f.git(&[
        "worktree",
        "add",
        "-q",
        "-b",
        "extra",
        work.to_str().unwrap(),
    ]);
    fs::create_dir_all(f.repo.join(".git/info")).unwrap();
    fs::write(f.repo.join(".git/info/grafts"), "# altered ancestry\n").unwrap();
    let json: Value = serde_json::from_slice(&f.run(&work, &["--json"], 1).stdout).unwrap();
    let row = &json["repos"][0];
    assert_eq!(row["access"], true);
    assert_eq!(row["review"], true);
    assert_eq!(row["otherBranches"], 0);
    assert_eq!(row["uncoveredCommits"], serde_json::json!({}));
    let list = String::from_utf8(f.run(&work, &["--list", "--table"], 1).stdout).unwrap();
    assert!(list.contains('?'), "{list}");
}

#[test]
fn shallow_side_branch_stays_visible_when_main_is_synced() {
    let f = Fixture::new();
    f.commit();
    f.git(&[
        "remote",
        "add",
        "origin",
        "https://example.org/team/project",
    ]);
    f.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    f.git(&["checkout", "-qb", "side"]);
    f.git(&["commit", "--allow-empty", "-qm", "side"]);
    f.git(&["checkout", "-q", "main"]);
    let head = f
        .command("git")
        .arg("-C")
        .arg(&f.repo)
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    assert!(head.status.success());
    fs::write(f.repo.join(".git/shallow"), head.stdout).unwrap();
    let report = f.run(&f.repo, &["--json"], 0).stdout;
    let snapshot: Value = serde_json::from_slice(&report).unwrap();
    assert!(
        snapshot["repos"][0]["branches"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row[0] == "side" && row[3] == "unknown")
    );
    let file = f.root.join("snapshot.json");
    fs::write(&file, report).unwrap();
    let comparison = f.run(&f.repo, &["--against", file.to_str().unwrap(), "--json"], 1);
    assert!(
        String::from_utf8(comparison.stdout)
            .unwrap()
            .contains("unknown")
    );
    let compact = String::from_utf8(f.run(&f.repo, &["--list", "--compact"], 0).stdout).unwrap();
    assert!(
        compact.contains("⑂1") && !compact.contains("✔"),
        "{compact}"
    );
}
