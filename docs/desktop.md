# Desktop and Rust CLI

[English](desktop.md) · [Deutsch](desktop.de.md) · [Overview](../README.md)

The desktop app and terminal share one Rust core. Scans stay local.
Git transfers require a user action. The bundled Python modules
remain available for existing SSH workflows and scripts.

## Run the Rust version

The Tauri app and `gmf-rs` use the same scanner in
[`gmf-core`](../crates/gmf-core/src/lib.rs). Both run independently of Python.
Development requires Git, Rust with Cargo and, for the desktop window, the
[Tauri system dependencies](https://v2.tauri.app/start/prerequisites/).
On Linux system confirmation dialogs require `zenity`. Without confirmation
the app cancels commits, publication and changes to partial staging.
The frontend loads local assets and has no Node build step.

Run these in the project directory. Replace `.` with a folder of projects as needed.

```sh
cargo run --locked -p gitmaster-flash -- .
cargo run --locked -p gmf-cli -- .
cargo run --locked -p gmf-cli -- --list --view publish .
cargo run --locked -p gmf-cli -- --json --filter example .
```

**Desktop.** Choose a project folder on first launch. On subsequent launches
the app opens the first accessible tab. An explicit startup path takes
precedence. Names appear first, followed by local status and finally stored
remote data. **N** rescans the folder,
keeping search, favorites and the current repository where possible.
Refreshing clears the GitHub batch selection. Cancelling discards the new
scan. The app remembers language and theme locally.
Edit both palettes in [theme.css](../desktop/theme.css). The application
and window icons use the [original artwork](gitmaster-flash.png).

On Windows and Linux, the folder tabs, search and window buttons share a
title bar. Drag the app icon or an empty area of the bar to move the window.
Double-click there to maximize the window or restore its previous size.

### App updates

Open **App updates** at the bottom of the sidebar or through the action palette.
The installed app checks GitHub Releases at startup and while running, at most
once every 24 hours. No repository names, folder lists or Git credentials
are sent. Clear **Check for updates daily** to disable automatic checks.
**Check now** stays available. You can keep working offline.

Select **Update available** to see the version. **Install update** and a
confirmation in the system dialog start the download. The app verifies the
signature and version, installs the package and restarts. On Linux, installing a
DEB may require administrator privileges. Supported packages are the Mac app
on Apple Silicon, Windows NSIS installations on x64 and ARM64, and Linux x64
AppImage and DEB installations. Update portable archives, the terminal and the
HTML preview separately. App updates leave your repositories untouched.

### Folder tabs

- Use **+**, ⌘O or Ctrl+O, or drop a single folder onto the window. A successful
  scan adds a tab on the right. Opening the same folder again activates its
  existing tab without moving it.
- Drag tabs to reorder them. The first tab sets the startup folder. If space
  runs out, use the trackpad, mouse wheel or arrows beside the strip. Hover
  over a tab or open its context menu to see the full path.
- Right-click or press Shift+F10 for the menu. **Remove tab** removes only
  the entry. Closing the last tab returns to the folder picker. When a tab
  has focus, press ← or → to switch folders or Alt+← or Alt+→ to move it.

The app stores absolute folder paths in its local `folders.json` file.
Temporarily unavailable folders stay in the list. Switching tabs immediately
restores the last workspace and complete scan for that tab. If the scan
is at least five minutes old, the app rescans the folder in the background.
Press **N** to refresh locally at any time. Each tab remembers its search,
selected repository and scroll position for the session. Switching clears GitHub selections and
approvals.

### Customize the overview

Open **Actions** with ⌘K, Ctrl+K,
Space or a right-click on a repository. Search by effect. “Save” finds
**Changes & commit**, “GitHub upload” finds pending publications and
“fetch all” finds the folder-wide fetch review. The same searches work
in the terminal after pressing Space. **]** selects the
next visible repository needing attention. The footer counts hidden issues.

Use the sliders next to Refresh to open **Customize view**. Choose and
reorder columns, sort by priority, date or outgoing commits and optionally
rescan when the app regains focus. **Outgoing** is the largest measured lead
over any single remote. Drag the dividers or focus one and use ← and →.
Double-click to restore the default width.

Window placement, density, columns, pane widths and appearance are saved
locally. Selections and approvals are never saved. Favorites, sort order and
view are specific to the folder. **Since start** compares current repositories
with the first scan of that folder. It compares Git state and path lists.
Further edits within an already modified file may look the same. Press
⌘J or Ctrl+J for session activity.

### Compare files and commit locally

Open **Changes & commit**, click a filename in the inspector or press **C**.
The comparison replaces the table. Working files and staged versions appear
on the right. A file with further edits appears in both groups. Click a row
or use ↑ and ↓ to move through changes. Arrow keys still move the cursor
in the message field. Use **Esc** or **Overview** to return to the table.

The toolbar above the diff acts on the current **working file**. Reveal it
in Finder, Explorer or the Linux file manager or open it in Fastra or
VSCodium. Use the sliders to choose or reset either application.
**Quick Look** or Space in the comparison toggles the working file preview.
It shows the first 512 KiB of UTF-8 text or PNG, JPEG, GIF and WebP files up
to 8 MiB. Deleted files and symbolic links cannot be opened externally.

1. Select a file. **Total** compares the last commit with the working tree.
   **Staged** shows what would go into a commit. **Unstaged** compares that
   version with the working file. **Side by side** switches between columns
   and a unified list.
2. Under **Unstaged**, **Stage file** stages the entire file. Under
   **Staged**, **Unstage file** removes it from staging and preserves the
   working file. For a partially staged file the app asks before replacing
   or removing the existing staged version.
3. Check the files to commit under **Staged**. Existing staged files start
   unchecked. Newly staged files are checked automatically. Checkboxes
   control only the commit selection. For a rename, review and select both
   paths to include the full move.
4. Enter a message and choose **Create commit…** or press ⌘Enter or
   Ctrl+Enter in the text field. Review the repo, branch, paths and message
   in the system dialog. The app shows the commit ID after confirmation.
   Other staged changes and subsequent edits remain intact. The commit is
   local. GitHub publication is a separate action.

Switching files or views preserves the selection and message. Reloading
clears the selection. Closing drops the draft and keeps staging changes.
Previews include new files. Binary files show a notice. Each comparison is
limited to 512 KiB and 4,000 lines. See the [local safeguards](security.md#local-changes-in-the-desktop-app)
if an action is blocked.

### Terminal

Compact view starts automatically with 21 or more repositories.
`compact_from` sets the largest collection that starts in table view.
Press **M** to switch at any time. Use `-m` or `--compact` to start with
columns, or `--table` to start with the table. The line above the footer
summarizes the selected repo in compact view. **⑂1** indicates one additional
branch. **?** opens the symbol key.

| Key | Action |
|---|---|
| ↑ ↓, ← → | Select a repo, change columns in compact view |
| Page Up / Down, Home, End | Turn pages, jump to the first or last repo |
| Enter, Esc | Open details, go back or clear filters |
| Space, `/` | Search actions with explanations, filter by repo or branch |
| `A` | Compare files, use ← → to switch files |
| `1`, `2`, `3` | Compare total, staged and unstaged changes |
| `h`, `l` | Scroll left or right in the comparison |
| `G`, `V` | Show pending GitHub repos, preview the selected repo locally |
| `C` | Edit local changes. ← and → change files, 1 to 3 change layers |
| `+`, `-` | Stage or unstage a whole file. Review, repeat the sign and press Enter |
| Space, `C` in edit mode | Select a staged version, enter a message and confirm with `commit` |
| `S`, `Z` | Filter repositories with stashes, open stashes of the selected repository |
| `X`, `B` | Mark a GitHub repository, review all marks including hidden ones |
| `N`, `U`, `R` | Rescan locally, choose a remote, review all eligible targets in the folder |
| `L`, `P` | Review a fast-forward or push to the private sync remote |
| Tab, `Q` | Show activity, quit |

Space in the overview searches commands with brief explanations.
Page Up and Page Down scroll through longer changes. For optional shell
directory changes, source `gmf-rs.zsh` and run `gmfr`. Enter then changes to
the selected repository on exit and **I** opens details. The existing `gmf`
function remains unchanged.

`--interactive` requires a terminal. `--list` or redirected output prints a
table. `--list --compact` prints columns. In the table M, D, U and C mean
modified, deleted, untracked and conflict. An exclamation mark indicates an
incomplete check. Arrows count outgoing and incoming commits.

### Inspect and restore stashes

**S** filters the list of repositories. **Z** or **Manage stashes** opens
saved changes for the current repository. Switch files with ↑ and ↓. Use
Page Up and Page Down to scroll a patch in the terminal. In the app, click
a file on the right. The preview distinguishes working files, staged
versions and new files where present.

A checkbox or Space in the terminal selects **an entire stash**. Nothing
is selected initially. Review the branch, entries and paths before accepting.
In the terminal, type the word shown and press Enter.

| Action | Terminal | Effect |
|---|---|---|
| Apply & keep | **A**, `apply` | Restore files and staging. Keep the stash. |
| Apply & delete | **P**, `pop` | Remove the checked stash only after successfully applying it. |
| Delete only | **D**, `drop` | Permanently remove the stash without restoring files. |

Apply to a clean local branch. The oldest selected stash comes first.
Errors and restored staged changes stop the batch. Completed steps remain
in effect. After conflicts, review the working tree, index and stash list
first. See [safeguards](security.md#rust-version).

### Publish several repositories to GitHub

In the desktop app select
repositories under **GitHub → Pending** and open **Preview**. The first
check is local. Expand the commits and paths per repo. The preview includes
selections hidden by filters. Clear any unwanted checkboxes.

1. **Check on GitHub** fetches only selected, eligible target branches.
   **Cancel check** discards the entire check. Nothing is sent.
2. Review the results and select **Confirm publication…**. The system
   dialog lists the approved targets, branches and commit IDs. Only a
   positive answer starts the transfer.
3. Read the result for each repo. Some transfers may succeed while others
   fail. Check the server before retrying an uncertain outcome.
   [Requirements and limitations](security.md#rust-version).

In the terminal, `gmf-rs --github-preview .` previews all pending repos
locally. Add `--json` for `gmf.publication.v1`. Each item in `entries` includes
a blocking `reason` or `null`, target, branch, stored and local commit IDs,
plus available commits and paths. `checked` is always `false` offline. A
blocked entry results in exit code 1. In the interactive terminal press **X** to mark repositories and **B** to
review all marks. Type `fetch` and press Enter to check eligible targets online.
Review the second list including skipped entries. Type `push` and press Enter
to publish only the verified branches. Esc cancels before confirmation.

### Remotes and private sync

**N** reads local data. **U** lists remotes for the current repository.
In the app, the arrow next to a remote opens its preview. **R** covers the
whole folder, including hidden repositories. Select targets in the app or
review the full list in the terminal. Fetch updates only existing direct
tracking branches and leaves working files unchanged.

**L** fast-forwards to the reviewed private sync branch. **P** sends outgoing
commits to the configured private target. Both actions require the server or
SSH alias in `sync_remote_hosts`. A remote name alone is insufficient.
Review the commits and paths first. For SSH check the login and whether the
target path is absolute or relative. Pull locks HEAD and the target branch
before applying changes. Use Esc or Ctrl+C to stop a batch fetch between repos.
The terminal requires `fetch`, `pull` or `push` followed by Enter. The desktop
app uses a system dialog. If the server tip changes, fetch with **U** and
review again. Inspect actual Git state before retrying an uncertain operation.

### Compare scans

Save a full JSON file under **Compare scans** or run
`gmf-rs --json . > scan.json`. Use **Compare with file** in a second folder or
run `gmf-rs --against scan.json .`. Add `--json` for `gmf.compare.v1`.
Exit 0 means no findings, 1 indicates findings and 2 an error. Use complete
`gmf.local.v1` scans up to 32 MiB. The file contains private relative names
and Git states.

The current scan compares HEAD, full local branch IDs, tracking refs,
remote identifiers, registered worktrees and direct submodules. Local edits,
existing stashes and incomplete inspections remain findings. This includes
older exports missing full branch IDs or worktree and submodule data, remote
targets without identifiers and worktrees outside the scanned repositories.
The comparison does not check file contents or contact the Git servers.

Under **Compare scans**, enter an SSH target and review the system prompt.
Without a path, directories inside your home use the same home-relative path
on the other machine. Other paths are absolute. The peer needs Git and
`gmf-rs` on the non-interactive login PATH. SSH requires a known host key and
a login without prompts. SSH aliases also work on Windows.

```sh
gmf-rs --compare here.json there.json --json
gmf-rs ~/projects --diff example-host
gmf-rs ~/projects --diff example-host:~/code --json
gmf-rs --topology .
gmf-rs --stashes .
gmf-rs --file-diff src/main.rs --diff-mode staged --json
```

For `--stashes` and `--file-diff`, specify the repository root. File paths
are relative to this root. `--diff-mode` selects `combined`, `staged` or
`unstaged`. Both commands read local state and support `--json`. A file
difference returns 1, a successful stash report returns 0 and errors return 2.

For existing schema 1 scripts and SSH targets with Python and Git, use the
original entry point on macOS and Linux.

```sh
gmf-rs --classic --json .
gmf-rs --classic --diff example-host .
gmf-rs --classic --compare here.json there.json --json
```

### Scripts and checks

`--json` provides the separate `gmf.local.v1` format with relative
display names, local status, branches and remote comparisons. `localMs`
and `elapsedMs` measure time since the start of the scan. `--filter`
matches relative paths. Supported views are `all`, `changes`, `access`,
`github`, `publish` and `stash`. Use `--lang de` or `--lang en` to choose
the output language. For lists and JSON, exit code 0 means the displayed
repositories were checked successfully, 1 indicates an inspection issue
and 2 an argument, configuration, folder or output error. Python retains
the existing [JSON schema](json-format.md) and shell function.

**Limits.** Only open trusted working copies. Installed Git can run configured
file filters. Scans and previews read local data. Comparisons run no external
diff or textconv drivers. The scanner compares same-name local tracking refs with standard mappings. Missing local data says nothing about
server availability. Branch coverage uses direct local remote-tracking refs.
Symbolic refs provide no evidence. Results can remain unknown for shallow
clones. Details load up to six commits, 80 stashes, worktrees and registered
submodules. The startup scan skips these detail queries.
On Windows the scanner assigns Git
to a job immediately after startup. Children started before assignment may
escape cancellation.

The core reads `compact_from`, `skip_dirs`, `sync_remote_names`, `sync_remote_hosts`,
`publication_excludes` and `git_timeout` (1–120 seconds) from
`~/.config/gitmaster_flash/config.json`. Defaults apply when the file is absent.
The Rust version never writes this file.

**Checks.** `cargo test --locked` tests the scanner and CLI against temporary
Git repositories. `cargo test --workspace --locked` and
`cargo build --workspace --locked` include Tauri. On macOS and Linux,
`cargo test --locked -p gmf-cli --test scan classic_reference_matches_local_changes -- --ignored`
uses Python and curses to compare both JSON outputs for partially staged
changes. In a desktop session,
`cargo run --locked -p gitmaster-flash -- --smoke-test .` checks the embedded
frontend in a hidden window with at least one readable repository. With a
single modified test repository containing a stash it also checks the file
and stash comparisons. Write actions are disabled during the test. Run it on
each target platform. To test a WebView2 first launch on Windows, set
`WEBVIEW2_USER_DATA_FOLDER` to a new, empty directory for the test process
only. Development builds are intended for local testing and do not include
an installer. See the [installation guide](installation.md) for packaging.

## Try the preview

Open `desktop/index.html` from the checkout or source archive in a browser.
The preview uses offline HTML, CSS, JavaScript and local fonts. The examples
leave repositories and settings untouched. No extra packages are needed.
Use **Sprache** in the sidebar to switch to English.

1. Select **atlas-web** and click a file in the inspector. Three sample diffs
   illustrate modified and new lines. **Branches** lists local branches.
2. Open **Actions** with the mouse, Space in the list, ⌘K or Ctrl+K. Search
   for “upload”, “fetch” or “stash”. Entries marked “Guide” explain terminal
   commands and their effects.
3. Choose **GitHub → Pending**, check several repos and open **Preview**.
   The current row and checked rows are independent. Filtering may hide
   checked rows. The preview includes the entire selection.
4. Star favorites, click column headings to sort, and try different row heights,
   light and dark themes, languages and side panels. Details overlay the list
   in narrow windows. Press `?` for shortcuts. Reload to reset the view.

To make a **private standalone HTML file** with your own data, use the
existing Python program on macOS or Linux. Choose a new output file outside
the project.

```sh
python3 -B desktop/preview.py ~/projects ~/gmf-preview.html
```

The exporter runs the complete local scan with existing configuration and no
fetch. To update the snapshot, repeat with a new filename. Switch between
this snapshot and the demo using the folder menu or timestamp. The file is
private. It contains relative project and file names, branches, abbreviated
commit IDs, dates, remote names and counts. Local file contents, commit
messages, remote URLs and raw Git errors are omitted. At most 80 changed
file paths are embedded per repository. Real diffs remain in the running app.

**The preview cannot run Git actions.** Remote values reflect local knowledge.
Unverified targets receive no push approval. The demo has no system actions. The native app uses the same fonts, colors
and controls.

## Architecture and migration

| Component | Goal |
|---|---|
| Rust core | UI-independent library for scans, comparisons, jobs, cancellation, action plans, approvals and Git calls |
| Desktop | Tauri 2 with shared JavaScript, HTML and CSS. Isolate platform integration |
| Terminal | Ratatui and Crossterm for interactive use, Clap for the CLI, Serde for JSON |
| Git | Installed Git via a noninteractive adapter with deadlines, process ownership and redacted logs |
| Transition | Python as test reference and optional SSH helper for `--classic` |

Desktop and terminal share one core. Provide display text and stable identities
to the UI. Never assemble Git commands from displayed paths. Test raw Unix
bytes, Unicode normalization, Windows paths and control characters separately.
Cancellation must also stop owned child processes on Windows. Keep credentials
out of the UI.

Tauri uses [different system webviews](https://v2.tauri.app/reference/webview-versions/).
Test large lists and diffs early on all three platforms with keyboard control,
scaling, screen readers and native file dialogs. Investigate platform-specific
failures before committing to the full interface. Other frontends can use the
same core if needed.

### Startup and measurement

- Show the window and repository names immediately. Query local status and
  branch first. Keep unknown distances such as `+? -?` unknown. Prioritize the
  selected repository. Complete branch inventories, stashes, remotes, worktrees,
  submodules and content comparisons in the background.
- Check reachable branches in groups with `git for-each-ref --merged` using
  direct remote commit IDs from the same measurement. Count remaining tips
  individually. Share results only for identical commit IDs within a single
  measurement. Keep before/after checks, shallow clone handling, symbolic refs
  and concurrency tests. Compare the fast path against the reference.
- Keep the list stable during scans. Older results must never overwrite newer
  local actions. Indicate incomplete and failed scans. Add a full local
  reread without fetch, selective fetch and eventually automatic updates
  after external changes.
- Measure each phase on a local reference set of about 60 repositories. Aim
  for under 0.5 s to the first window, under 1 s to the local overview,
  under 3 s to complete local results and under 50 ms for search and view
  changes. In preliminary tests with 63 repos and 795 branches, isolated
  local status calls took 0.56–0.63 s. Experimental grouping reduced two
  full scans from 13.23–13.26 s to 7.98–8.72 s with identical branch coverage
  and remaining commit counts. These measurements predate the Rust port.

### Verification and distribution

- Test real entry points with special characters, partial staging, changed
  branches and local bare repositories. The tests contact no public target.
  Live GitHub verification requires an approved test project.
- Check folder selection, keyboard navigation, zoom, focus, previews,
  system dialogs and external apps on Windows x64 and ARM64, Linux x64 and
  macOS on Apple Silicon.
- Use `cargo build --release --workspace --locked` to build both programs.
  Use `cargo tauri build` with the Tauri CLI to produce platform packages.
  Before distribution verify signatures, installation, upgrades and removal.
  Check notarization and Gatekeeper on macOS. Portable development builds
  are not signed releases.
- The Python version remains available for existing scripts, SSH and actions
  not yet fully ported to Rust. The [interface guide](interface.md) covers
  its keyboard controls.

Optional additions include custom groups, menu bar integration, extra
contrast palettes and checks for releases or tags.

### Verify update packages

Use the workspace version that matches the actual applications. The update
source is `latest.json` on the latest GitHub release. The tag is `v<version>`.
Use the following names in the local package directory.

| Package | Filename |
|---|---|
| Notarized Mac app as a single .app in the archive | `Gitmaster-Flash-macos-arm64.app.tar.gz` |
| Windows installers for x64 and ARM64 | `Gitmaster-Flash-windows-x64-setup.exe` and `Gitmaster-Flash-windows-arm64-setup.exe` |
| Linux x64 | `Gitmaster-Flash-linux-x64.AppImage` and `Gitmaster-Flash-linux-x64.deb` |

Package Windows with `tauri build --bundles nsis` and Linux with
`tauri build --bundles deb,appimage`. On newer distributions set `NO_STRIP=1`
if the bundled strip tool cannot read system libraries. The bundler embeds
the package format in the executable. For Mac updates, archive the notarized
app with its stapled ticket and verify it again after extraction. Keep the DMG
separate.

On each build host, create a record for each final package after packaging.
The tool requires Python 3.11 or newer and reads the checked-out workspace
version. Run the matching line for each new package in a fresh directory.

```sh
export GMF_UPDATE_DIR="$PWD/dist/native"
python3 tools/update_manifest.py "$GMF_UPDATE_DIR" darwin-aarch64-app
python3 tools/update_manifest.py "$GMF_UPDATE_DIR" linux-x86_64-appimage
python3 tools/update_manifest.py "$GMF_UPDATE_DIR" linux-x86_64-deb
python3 tools/update_manifest.py "$GMF_UPDATE_DIR" windows-aarch64-nsis
python3 tools/update_manifest.py "$GMF_UPDATE_DIR" windows-x86_64-nsis
```

Transfer the five JSON records from their respective builds along with
the packages to a fresh signing directory over a trusted channel. The
`merge` step checks the packages against those records. If a mismatch occurs,
inspect the build and regenerate the affected record at its source.

The standalone tool in `tools/sign-update` reads `TAURI_SIGNING_PRIVATE_KEY`
and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` from the protected process environment
when signing. Before signing, it verifies all five packages against
`build-manifest.json` (version, architecture, format, size, and SHA-256) and
then writes one signature per package and a shared `latest.json`. Use only
final artifacts in the same directory. The signature covers the
version number. Windows code signing is independent. These steps do not
publish anything.

```sh
export GMF_UPDATE_DIR="$PWD/dist/native"
python3 tools/update_manifest.py "$GMF_UPDATE_DIR" merge
cargo run --locked --release --manifest-path tools/sign-update/Cargo.toml -- sign "$GMF_UPDATE_DIR"
cargo run --locked --release --manifest-path tools/sign-update/Cargo.toml -- verify "$GMF_UPDATE_DIR"
cargo test --locked --release -p gitmaster-flash verify_release_packages -- --ignored
node --test tests/desktop-updates.mjs
```

The last Rust test verifies all five packages offline using Tauri and rejects
altered bytes and version numbers. Run the interactive check with
`cargo run --release -p gitmaster-flash --features system-test -- --system-test`.
Choose No, then Yes, cancel both pickers, check the test file in Fastra and
VSCodium, then close the test tabs.
