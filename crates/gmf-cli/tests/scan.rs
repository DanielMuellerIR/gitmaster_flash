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
    let files = &data.repos[0].files;
    let selected = files.iter().position(|(_, p)| p == "[test]").unwrap();
    let diff = data.file_diff(0, selected).unwrap();
    assert!(diff.staged.contains("+staged"));
    assert!(diff.unstaged.contains("+unstaged"));
    assert!(!diff.staged.contains("not selected"));
    fs::write(&file, "x".repeat(600 * 1024)).unwrap();
    assert!(matches!(data.file_diff(0, selected), Err("large")));
    assert!(data.file_diff(0, files.len()).is_err());
    let new_file = files.iter().position(|(code, _)| *code == 'U').unwrap();
    assert!(data.file_diff(0, new_file).is_err());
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
