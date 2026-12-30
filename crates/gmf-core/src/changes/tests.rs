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

impl Fixture {
    fn shelf(&self) -> crate::stash::Shelf {
        crate::scan(&self.repo, &Config::default(), |_| {})
            .unwrap()
            .stashes(0)
            .unwrap()
    }
    fn save_stash(&self) {
        self.file("first", "index\n");
        self.git(&["add", "first"]);
        self.file("first", "working\n");
        self.file("new file", "untracked\n");
        self.git(&["stash", "push", "-q", "-u", "-m", "example"]);
    }
}

#[test]
fn stash_layers_pop_and_drop_preserve_edits() {
    let f = Fixture::new();
    f.initial();
    f.save_stash();
    let data = f.shelf();
    let entry = &data.entries[0];
    assert_eq!(entry.files.len(), 2);
    assert_eq!(entry.files[0].staged, "M");
    assert!(entry.files[1].untracked);
    let diff = data.diff(0, 0, false).unwrap();
    assert!(diff.iter().any(|l| l == "+working"));
    assert!(diff.iter().any(|l| l == "+index"));
    assert!(
        data.diff(0, 1, false)
            .unwrap()
            .iter()
            .any(|l| l == "+untracked")
    );
    let out = data.prepare("pop", &[0]).unwrap().execute();
    assert_eq!(out.status, "done");
    assert_eq!(out.completed, 1);
    assert_eq!(f.git(&["show", ":first"]), "index");
    assert_eq!(
        fs::read_to_string(f.repo.join("first")).unwrap(),
        "working\n"
    );
    assert_eq!(
        fs::read_to_string(f.repo.join("new file")).unwrap(),
        "untracked\n"
    );
    assert_eq!(f.git(&["stash", "list"]), "");
}

#[test]
fn changed_stash_numbering_and_ignored_collisions_revoke_approval() {
    let f = Fixture::new();
    f.initial();
    f.save_stash();
    let data = f.shelf();
    let apply = data.prepare("apply", &[0]).unwrap();
    fs::create_dir_all(f.repo.join(".git/info")).unwrap();
    f.file(".git/info/exclude", "new file\n");
    f.file("new file", "keep");
    assert_eq!(apply.execute().status, "collision");
    assert_eq!(fs::read_to_string(f.repo.join("new file")).unwrap(), "keep");
    let drop = data.prepare("drop", &[0]).unwrap();
    f.file("first", "new stash");
    f.git(&["stash", "push", "-q"]);
    assert_eq!(drop.execute().status, "changed");
    assert_eq!(f.shelf().entries.len(), 2);
    f.file("first", "other staged");
    f.git(&["add", "first"]);
    assert!(matches!(f.shelf().prepare("apply", &[0]), Err("dirty")));
    assert_eq!(
        f.shelf()
            .prepare("drop", &[0, 1])
            .unwrap()
            .execute()
            .completed,
        2
    );
    assert_eq!(f.git(&["show", ":first"]), "other staged");
}

#[test]
fn stash_conflict_keeps_entry_and_staged_batch_stops() {
    let f = Fixture::new();
    f.initial();
    f.save_stash();
    f.file("second", "new");
    f.git(&["stash", "push", "-q", "-u"]);
    let result = f.shelf().prepare("apply", &[0, 1]).unwrap().execute();
    assert_eq!(result.status, "staged");
    assert_eq!(result.completed, 1);
    assert_eq!(f.git(&["show", ":first"]), "index");
    assert_eq!(f.shelf().entries.len(), 2);
    let g = Fixture::new();
    g.initial();
    g.file("first", "conflict\n");
    g.git(&["stash", "push", "-q"]);
    g.file("first", "diverged\n");
    g.git(&["commit", "-am", "diverged", "-q"]);
    let result = g.shelf().prepare("pop", &[0]).unwrap().execute();
    assert_eq!(result.status, "conflict");
    assert_eq!(g.shelf().entries.len(), 1);
}

#[test]
fn topology_tracks_locked_checkout_and_removed_gitlink() {
    let f = Fixture::new();
    f.initial();
    let id = f.git(&["rev-parse", "HEAD"]);
    f.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        "160000",
        &id,
        "lib ext",
    ]);
    f.git(&["commit", "-qm", "module"]);
    f.git(&["worktree", "add", "--quiet", "--detach", "linked"]);
    f.git(&["worktree", "lock", "--reason", "in use", "linked"]);
    f.git(&["rm", "--cached", "--", "lib ext"]);
    let mut snap = crate::scan(&f.repo, &Config::default(), |_| {}).unwrap();
    snap.inspect_topology(&Config::default());
    let t = snap.repos[0].topology.as_ref().unwrap();
    assert!(!t.incomplete());
    assert!(
        t.worktrees
            .iter()
            .any(|w| w.locked && w.detached && w.lock_reason == "in use" && w.in_scan_root)
    );
    assert_eq!(t.submodules[0].head_oid, Some(id));
    assert!(t.submodules[0].index_oid.is_none());
}

#[test]
fn stash_overlap_is_blocked_before_pop_and_reordered_stack_cannot_drop() {
    let f = Fixture::new();
    f.initial();
    f.file("first", "first edit");
    f.git(&["stash", "push", "-q"]);
    let one = f.shelf();
    let pending = one.prepare("drop", &[0]).unwrap();
    f.file("first", "second edit");
    f.git(&["stash", "push", "-q"]);
    assert_eq!(pending.execute().status, "changed");
    let entries = f.shelf();
    for mode in ["pop", "apply"] {
        assert!(matches!(entries.prepare(mode, &[1, 0]), Err("overlap")));
    }
    assert_eq!(f.shelf().entries.len(), 2);
    assert_eq!(f.git(&["status", "--porcelain"]), "");
    let result = entries.prepare("drop", &[1]).unwrap().execute();
    assert_eq!(result.status, "done");
    assert_eq!(f.shelf().entries[0].oid, entries.entries[0].oid);
    assert_eq!(
        f.shelf().prepare("drop", &[0]).unwrap().execute().status,
        "done"
    );
    assert!(f.shelf().entries.is_empty());
}

#[test]
fn changed_branch_invalidates_prior_worktree_measurement() {
    let f = Fixture::new();
    f.initial();
    let mut snap = crate::scan(&f.repo, &Config::default(), |_| {}).unwrap();
    f.git(&["checkout", "-qb", "new"]);
    snap.inspect_topology(&Config::default());
    assert!(snap.repos[0].topology.as_ref().unwrap().worktrees_error);
    assert!(snap.repos[0].access);
}

#[test]
fn literal_dash_previews_the_staged_content() {
    let f = Fixture::new();
    f.initial();
    f.file("-", "literal dash\n");
    let changes = f.changes();
    let i = find(&changes, "-");
    let p = changes.preview(i, "unstaged").unwrap();
    assert!(p.text.contains("+literal dash"));
    changes.set_staged(i, &p, true).unwrap();
    assert_eq!(f.git(&["show", ":-"]), "literal dash");
}

#[test]
fn cached_removal_does_not_hide_the_working_copy() {
    let f = Fixture::new();
    f.initial();
    f.git(&["rm", "--cached", "first"]);
    let c = f.changes();
    let i = find(&c, "first");
    assert_eq!(c.preview(i, "total").unwrap().text, "");
    f.file("first", "recreated\n");
    let c = f.changes();
    let p = c.preview(i, "total").unwrap().text;
    assert!(p.contains("-initial") && p.contains("+recreated"), "{p}");
    assert!(!c.preview(i, "staged").unwrap().text.contains("+recreated"));
    assert!(
        c.preview(i, "unstaged")
            .unwrap()
            .text
            .contains("+recreated")
    );
}

#[test]
fn file_directory_replacements_have_separate_previews() {
    let f = Fixture::new();
    f.initial();
    f.git(&["rm", "first"]);
    fs::create_dir(f.repo.join("first")).unwrap();
    f.file("first/child", "inside\n");
    f.git(&["add", "first"]);
    for reverse in [false, true] {
        let c = f.changes();
        for layer in ["total", "staged"] {
            let outer = c.preview(find(&c, "first"), layer).unwrap().text;
            let inner = c.preview(find(&c, "first/child"), layer).unwrap().text;
            assert!(
                outer.contains("initial") && !outer.contains("inside"),
                "{outer}"
            );
            assert!(
                inner.contains("inside") && !inner.contains("initial"),
                "{inner}"
            );
        }
        let (_, _, cli_inner) =
            crate::changes::file_report(&f.repo, Path::new("first/child"), "staged").unwrap();
        assert!(
            cli_inner.contains("inside") && !cli_inner.contains("initial"),
            "{cli_inner}"
        );
        let (_, _, cli_outer) =
            crate::changes::file_report(&f.repo, Path::new("first"), "staged").unwrap();
        assert!(
            cli_outer.contains("initial") && !cli_outer.contains("inside"),
            "{cli_outer}"
        );
        if !reverse {
            f.git(&["commit", "-qm", "folder"]);
            f.git(&["rm", "-r", "first"]);
            f.file("first", "initial\n");
            f.git(&["add", "first"]);
        }
    }
}

#[test]
fn file_report_rejects_directory_paths() {
    let f = Fixture::new();
    f.initial();
    fs::create_dir(f.repo.join("sub")).unwrap();
    f.file("sub/file.txt", "hello\n");
    f.git(&["add", "sub/file.txt"]);
    f.git(&["commit", "-qm", "sub"]);
    assert_eq!(
        crate::changes::file_report(&f.repo, Path::new("sub"), "combined"),
        Err("path")
    );
    assert!(crate::changes::file_report(&f.repo, Path::new("sub/file.txt"), "combined").is_ok());
}

#[test]
fn removing_a_special_head_entry_is_not_a_regular_commit() {
    let f = Fixture::new();
    f.initial();
    let oid = f.git(&["rev-parse", "HEAD:first"]);
    f.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        &format!("120000,{oid},link"),
    ]);
    f.git(&["commit", "-qm", "link"]);
    f.git(&["rm", "--cached", "link"]);
    let before = f.git(&["rev-parse", "HEAD"]);
    let c = f.changes();
    assert_eq!(c.commit(&[find(&c, "link")], "remove"), Err("path"));
    assert_eq!(f.git(&["rev-parse", "HEAD"]), before);
}

#[test]
fn invalid_nested_git_marker_never_selects_the_parent() {
    let f = Fixture::new();
    f.initial();
    let child = f.repo.join("child");
    fs::create_dir_all(child.join(".git")).unwrap();
    let data = crate::scan(&child, &Config::default(), |_| {}).unwrap();
    assert!(data.repos[0].unknown && data.changes(0).is_err());
    assert!(Changes::read(&child, "nested").is_err());
}
