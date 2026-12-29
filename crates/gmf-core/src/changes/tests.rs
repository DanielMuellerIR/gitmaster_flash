use super::*;
use std::process::Command;

struct Fixture {
    _work: tempfile::TempDir,
    repo: PathBuf,
}
impl Fixture {
    fn new() -> Self {
        let work = tempfile::tempdir().unwrap();
        let repo = work.path().canonicalize().unwrap();
        let f = Self { _work: work, repo };
        f.git(&["init", "--template=", "--quiet", "-b", "main"]);
        f.git(&["config", "user.name", "Test"]);
        f.git(&["config", "user.email", "developer@example.org"]);
        f.git(&["config", "commit.gpgSign", "false"]);
        f.git(&["config", "core.hooksPath", "disabled"]);
        f.git(&["config", "core.autocrlf", "false"]);
        f
    }
    fn git(&self, args: &[&str]) -> String {
        let r = Command::new("git")
            .arg("-C")
            .arg(&self.repo)
            .args(args)
            .env("GIT_ALLOW_PROTOCOL", "")
            .env("GIT_TERMINAL_PROMPT", "0")
            .output()
            .unwrap();
        assert!(r.status.success(), "git {} failed", args[0]);
        String::from_utf8_lossy(&r.stdout).trim_end().to_owned()
    }
    fn file(&self, name: &str, text: &str) {
        fs::write(self.repo.join(name), text).unwrap();
    }
    fn changes(&self) -> Changes {
        let data = crate::scan(&self.repo, &Config::default(), |_| {}).unwrap();
        data.changes(0).unwrap()
    }
    fn initial(&self) {
        self.file("first", "initial\n");
        self.git(&["add", "first"]);
        self.git(&["commit", "-qm", "initial"]);
    }
}
fn find(c: &Changes, name: &str) -> usize {
    c.files.iter().position(|v| v.name == name).unwrap()
}

#[test]
fn commit_only_selected_index_version_and_keep_the_real_index() {
    let f = Fixture::new();
    f.initial();
    f.file("other", "unrelated");
    f.file("first", "staged\n");
    f.git(&["add", "other", "first"]);
    f.file("first", "later\n");
    let c = f.changes();
    assert_eq!(c.blocked, None);
    let id = find(&c, "first");
    assert!(c.preview(id, "staged").unwrap().text.contains("+staged"));
    assert!(c.preview(id, "unstaged").unwrap().text.contains("-staged"));
    assert!(c.preview(id, "total").unwrap().text.contains("-initial"));
    let before = fs::read(f.repo.join(".git/index")).unwrap();
    let head = c.commit(&[id], "Selected\n\nOnly the index").unwrap();
    assert_eq!(f.git(&["rev-parse", "HEAD"]), head);
    assert_eq!(f.git(&["show", "HEAD:first"]), "staged");
    assert_eq!(
        f.git(&["show", "-s", "--format=%B"]),
        "Selected\n\nOnly the index"
    );
    assert_eq!(fs::read(f.repo.join(".git/index")).unwrap(), before);
    assert_eq!(f.git(&["diff", "--cached", "--name-only"]), "other");
    assert_eq!(f.git(&["diff", "--name-only"]), "first");
    assert!(c.commit(&[id], "again").is_err());
}

#[test]
fn stage_unstage_and_first_commit_use_literal_paths() {
    let f = Fixture::new();
    f.file("[abc] file", "new\n");
    f.file("unrelated", "leave staged\n");
    f.git(&["add", "unrelated"]);
    let mut c = f.changes();
    assert_eq!(c.blocked, None);
    for stage in [true, false, true] {
        let id = find(&c, "[abc] file");
        let p = c
            .preview(id, if stage { "unstaged" } else { "staged" })
            .unwrap();
        assert!(p.text.contains("+new"), "{}", p.text);
        c = c.set_staged(id, &p, stage).unwrap();
        assert_eq!(c.files[find(&c, "[abc] file")].staged, stage);
        assert!(c.files[find(&c, "unrelated")].staged);
    }
    c.commit(&[find(&c, "[abc] file")], "First").unwrap();
    assert_eq!(f.git(&["ls-tree", "--name-only", "HEAD"]), "[abc] file");
    assert_eq!(f.git(&["diff", "--cached", "--name-only"]), "unrelated");
}

#[test]
fn deletion_can_be_unstaged_without_restoring_the_file() {
    let f = Fixture::new();
    f.initial();
    fs::remove_file(f.repo.join("first")).unwrap();
    let mut c = f.changes();
    for stage in [true, false, true] {
        let p = c
            .preview(0, if stage { "unstaged" } else { "staged" })
            .unwrap();
        c = c.set_staged(0, &p, stage).unwrap();
        assert!(!f.repo.join("first").exists());
    }
    c.commit(&[0], "Remove").unwrap();
    assert!(f.git(&["ls-tree", "--name-only", "HEAD"]).is_empty());
}

#[test]
fn changed_content_or_index_and_foreign_locks_stop_writes() {
    let f = Fixture::new();
    f.initial();
    f.file("first", "reviewed");
    let c = f.changes();
    let p = c.preview(0, "unstaged").unwrap();
    f.file("first", "modified");
    assert!(matches!(c.set_staged(0, &p, true), Err("changed")));
    assert!(f.git(&["diff", "--cached", "--name-only"]).is_empty());
    let p = c.preview(0, "unstaged").unwrap();
    let lock = f.repo.join(".git/index.lock");
    fs::write(&lock, "foreign").unwrap();
    assert!(matches!(c.set_staged(0, &p, true), Err("locked")));
    assert_eq!(fs::read_to_string(&lock).unwrap(), "foreign");
    fs::remove_file(lock).unwrap();
    let c = c.set_staged(0, &p, true).unwrap();
    f.file("first", "changed again");
    f.git(&["add", "first"]);
    assert_eq!(c.commit(&[0], "stale"), Err("changed"));
    assert_eq!(f.git(&["show", "HEAD:first"]), "initial");
}

#[test]
fn reject_invalid_selection_branch_hooks_and_signing() {
    let f = Fixture::new();
    f.initial();
    f.file("first", "next");
    f.git(&["add", "first"]);
    let c = f.changes();
    assert_eq!(c.commit(&[0, 0], "bad"), Err("selection"));
    assert_eq!(c.commit(&[88], "bad"), Err("selection"));
    assert_eq!(c.commit(&[0], " \n "), Err("message"));
    f.git(&["config", "commit.gpgSign", "true"]);
    assert_eq!(c.commit(&[0], "bad"), Err("signing"));
    f.git(&["config", "commit.gpgSign", "false"]);
    fs::create_dir(f.repo.join("disabled")).unwrap();
    f.file("disabled/pre-commit", "#!/bin/sh\nexit 1\n");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(
            f.repo.join("disabled/pre-commit"),
            fs::Permissions::from_mode(0o755),
        )
        .unwrap();
    }
    assert_eq!(c.commit(&[0], "bad"), Err("hooks"));
    fs::remove_file(f.repo.join("disabled/pre-commit")).unwrap();
    f.git(&["switch", "-qc", "other"]);
    assert_eq!(c.commit(&[0], "bad"), Err("changed"));
    assert_eq!(f.git(&["rev-list", "--count", "HEAD"]), "1");
}

#[test]
fn first_file_without_an_index_and_binary_preview() {
    let f = Fixture::new();
    fs::write(f.repo.join("data.bin"), [1, 0, 9, 10]).unwrap();
    let c = f.changes();
    assert!(!f.repo.join(".git/index").exists());
    let diff = c.preview(0, "unstaged").unwrap();
    assert!(diff.binary);
    let next = c.set_staged(0, &diff, true).unwrap();
    assert!(next.files[0].staged);
    next.commit(&[0], "Binary").unwrap();
    assert_eq!(f.git(&["ls-tree", "--name-only", "HEAD"]), "data.bin");
}

#[test]
fn partial_staging_is_never_silently_removed_after_a_later_edit() {
    let f = Fixture::new();
    f.initial();
    f.file("first", "stage");
    f.git(&["add", "first"]);
    let c = f.changes();
    let p = c.preview(0, "staged").unwrap();
    f.file("first", "further edit");
    assert!(matches!(c.set_staged(0, &p, false), Err("changed")));
    assert_eq!(f.git(&["show", ":first"]), "stage");
    let c = c.refresh().unwrap();
    let p = c.preview(0, "staged").unwrap();
    c.set_staged(0, &p, false).unwrap();
    assert_eq!(f.git(&["show", ":first"]), "initial");
    assert_eq!(
        fs::read_to_string(f.repo.join("first")).unwrap(),
        "further edit"
    );
}

#[test]
fn staged_rename_and_another_change_keep_unselected_paths_out_of_commit() {
    let f = Fixture::new();
    f.initial();
    f.git(&["mv", "first", "renamed"]);
    f.file("separate", "separate");
    f.git(&["add", "separate"]);
    let c = f.changes();
    let files = [find(&c, "first"), find(&c, "renamed")];
    c.commit(&files, "Rename").unwrap();
    assert_eq!(f.git(&["ls-tree", "--name-only", "HEAD"]), "renamed");
    assert_eq!(f.git(&["diff", "--cached", "--name-only"]), "separate");
}

#[test]
fn operations_detached_head_and_hidden_index_entries_block_commits() {
    let f = Fixture::new();
    f.initial();
    f.file("other", "other");
    f.git(&["add", "other"]);
    let c = f.changes();
    f.file(".git/MERGE_HEAD", &format!("{}\n", c.head));
    assert_eq!(c.commit(&[0], "merge"), Err("operation"));
    fs::remove_file(f.repo.join(".git/MERGE_HEAD")).unwrap();
    f.git(&["update-index", "--skip-worktree", "first"]);
    assert_eq!(c.commit(&[0], "hidden"), Err("index"));
    f.git(&["update-index", "--no-skip-worktree", "first"]);
    f.git(&["switch", "-q", "--detach"]);
    assert_eq!(c.commit(&[0], "detached"), Err("branch"));
    assert_eq!(f.git(&["rev-parse", "HEAD"]), c.head);
}

#[test]
fn diff_drivers_are_ignored_and_a_stale_preview_cannot_target_another_file() {
    let f = Fixture::new();
    f.initial();
    f.file("first", "second\n");
    f.file("other", "other");
    f.file(".gitattributes", "first diff=test\n");
    f.git(&["config", "diff.external", "missing-external-diff"]);
    f.git(&["config", "diff.test.textconv", "missing-textconv"]);
    let c = f.changes();
    let preview = c.preview(find(&c, "first"), "unstaged").unwrap();
    assert!(preview.text.contains("+second"));
    assert!(matches!(
        c.set_staged(find(&c, "other"), &preview, true),
        Err("selection")
    ));
    assert!(!f.repo.join(".git/index.lock").exists());
}

#[test]
fn a_preview_only_authorizes_one_view_and_the_correct_layer() {
    let f = Fixture::new();
    f.initial();
    f.file("first", "revised\n");
    f.git(&["add", "first"]);
    f.file("first", "initial\n");
    let c = f.changes();
    let total = c.preview(0, "total").unwrap();
    assert!(total.text.is_empty());
    assert!(matches!(c.set_staged(0, &total, true), Err("selection")));
    let stage = c.preview(0, "staged").unwrap();
    let other = f.changes();
    assert!(matches!(
        other.set_staged(0, &stage, false),
        Err("selection")
    ));
    assert_eq!(f.git(&["show", ":first"]), "revised");
}

#[test]
fn an_intent_to_add_entry_is_not_an_approved_empty_file() {
    let f = Fixture::new();
    f.initial();
    f.file("empty", "");
    f.git(&["add", "empty"]);
    let c = f.changes();
    assert_eq!(c.blocked, None);
    f.git(&["reset", "-q", "HEAD", "--", "empty"]);
    f.git(&["add", "-N", "empty"]);
    assert_eq!(c.commit(&[0], "bad"), Err("intent"));
    assert_eq!(f.git(&["rev-parse", "HEAD"]), c.head);
}

#[test]
fn a_case_only_rename_needs_both_paths_on_case_insensitive_volumes() {
    let f = Fixture::new();
    f.initial();
    f.git(&["config", "core.ignoreCase", "true"]);
    f.git(&["mv", "first", "intermediate"]);
    f.git(&["mv", "intermediate", "FIRST"]);
    let c = f.changes();
    let added = find(&c, "FIRST");
    let removed = find(&c, "first");
    assert_eq!(c.commit(&[added], "bad"), Err("case"));
    c.commit(&[removed, added], "Change case").unwrap();
    assert_eq!(f.git(&["ls-tree", "--name-only", "HEAD"]), "FIRST");
}

// Git muss bei gleicher Größe und identischer Zeit von Datei und Index
// den Inhalt prüfen. Kopieren darf diese Erkennung nicht abschalten.
#[test]
fn same_timestamp_and_size_still_stage_the_reviewed_content() {
    let f = Fixture::new();
    f.git(&["config", "core.trustctime", "false"]);
    f.git(&["config", "core.checkStat", "minimal"]);
    let time = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1700000000);
    let touch = |name: &str| {
        fs::File::options()
            .write(true)
            .open(f.repo.join(name))
            .unwrap()
            .set_modified(time)
            .unwrap()
    };
    f.file("example", "first\n");
    touch("example");
    f.git(&["add", "example"]);
    f.git(&["commit", "-qm", "initial"]);
    f.file("example", "later\n");
    touch("example");
    touch(".git/index");
    let c = f.changes();
    let preview = c.preview(0, "unstaged").unwrap();
    assert!(preview.text.contains("+later"));
    c.set_staged(0, &preview, true).unwrap();
    assert_eq!(f.git(&["show", ":example"]), "later");
}

#[test]
fn editor_resolves_only_present_files_from_its_own_list() {
    let f = Fixture::new();
    f.initial();
    f.file("-ü & name.txt", "a");
    fs::remove_file(f.repo.join("first")).unwrap();
    let data = f.changes();
    let n = find(&data, "-ü & name.txt");
    assert_eq!(data.working_file(n).unwrap(), f.repo.join("-ü & name.txt"));
    assert_eq!(data.working_file(find(&data, "first")), Err("missing"));
    assert_eq!(data.working_file(99), Err("selection"));
    fs::remove_file(f.repo.join("-ü & name.txt")).unwrap();
    fs::create_dir(f.repo.join("-ü & name.txt")).unwrap();
    assert_eq!(data.working_file(n), Err("path"));
}

#[cfg(unix)]
#[test]
fn editor_rejects_replaced_parent_even_if_target_is_inside_repo() {
    let f = Fixture::new();
    fs::create_dir(f.repo.join("src")).unwrap();
    f.file("src/example", "data");
    let data = f.changes();
    fs::rename(f.repo.join("src"), f.repo.join("old")).unwrap();
    std::os::unix::fs::symlink("old", f.repo.join("src")).unwrap();
    assert_eq!(data.working_file(0), Err("path"));
}
