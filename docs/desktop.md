# Desktop preview and development plan

[English](desktop.md) · [Deutsch](desktop.de.md) · [Overview](../README.md)

As of 2026-12-29, the goal is a shared desktop app for macOS, Linux and
Windows. The graphical overview will be the main entry point for everyday use.
The interactive terminal, shell function and scriptable CLI will remain
available. Priorities are fast orientation, discoverable actions and reviewing
several GitHub publications together.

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
Unverified targets receive no push approval. This is a design preview.
The following sections describe future development.

## Interaction and design

- **Navigation.** Show work views with counts, favorites and eventually custom
  groups in the sidebar. Views may overlap. Filter by path or branch while
  typing. Keep the existing CLI path filter contract. Indicate hidden items
  requiring attention.
- **Table.** Align repository, branch, local status, sync and GitHub columns.
  Add sorting by urgency, last commit and pending commits. Prioritize
  conflicts and operations over regular changes. Support reordering and
  toggling columns. Track selection by repository identity across updates
  and optionally jump to the next item requiring attention.
- **Details.** Show files, stashes, branches, last commit, remotes, measurement
  age, worktrees and submodules. Support unified and side-by-side diffs.
  Inspect a diff inside commit preparation without losing selected files.
  Switch between combined, staged and unstaged changes.
- **Actions.** One shared catalog supplies names, keywords, effects,
  prerequisites, reasons for unavailable actions, previews, shortcuts and
  confirmations in English and German. Use it for menus, context menus,
  hints, help and both command palettes. Explain consequences in one sentence
  and distinguish inspection, local changes and publication.
- **Typography.** Use Geist for UI text and Geist Mono for branches, commit
  IDs, diffs and commands. Start with 16–20 px headings, 13–14 px rows and
  12–13 px supporting text. Align digits. Convey status with text and symbols.
  Check contrast, focus, zoom and assistive technology on every platform.
- **Space.** Collapsible, resizable side panels. Remember window placement,
  columns, density and views locally. Open the log and running jobs below
  the list as needed. Accept dropped folders.

## GitHub and safety

Build on the `publish` view. Keep GitHub file content, commit history and
private synchronization independent. Identical files may have different
histories. Keep exclusions visible. A content comparison cannot confirm
a published release.

1. Refresh only requested GitHub targets. Explain the scope and affected
   repositories first. Distinguish missing, ambiguous or unverified targets,
   local changes and divergent branches.
2. Show outgoing commits and files, target and branch per repository. Reveal
   hidden selections and changes to the selection before approval.
3. Process only the displayed, explicitly approved items. Fetch again and
   check the reviewed state immediately before each push. Invalidate approval
   on change. Never create branches, send tags or force history changes.
4. Report successes, skipped items, failures and uncertain outcomes separately.
   Do not automatically retry uncertain outcomes. A batch is not atomic.

The [Git safety rules](security.md) also apply to single actions, pulls,
stashes and commits. Preserve unrelated staging. Keep external diff and
textconv drivers out of previews. Offer separate batch actions for local
rereads and targeted fetch. Releases and tags may receive their own
inspection view later.

## Architecture and migration

| Component | Goal |
|---|---|
| Rust core | UI-independent library for scans, comparisons, jobs, cancellation, action plans, approvals and Git calls |
| Desktop | Tauri 2 with shared TypeScript, HTML and CSS. Isolate platform integration |
| Terminal | Ratatui and Crossterm for interactive use, Clap for the CLI, Serde for JSON |
| Git | Installed Git via a noninteractive adapter with deadlines, process ownership and redacted logs |
| Transition | Python as reference for tests and initially as the transferable SSH helper |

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

### Terminal and documentation

Space for actions, `/` for repos, `?` for keyboard help. Keep direct shortcuts
and Enter to change directory. Add Home, End and page navigation. Reduce
the footer to navigation and relevant actions. Shorten paths in the middle to
preserve counts and progress. Choose compact layout by available space and
repo count. Keep the log small and open it with Tab. Prevent focus in hidden
panels. Keep errors visible. Calculate widths and status markers once per
change. Rewrap large diffs only on content or width changes.

In both languages, simplify the introduction with short workflows, a symbol
key and essential shortcuts. Move the full table to the interface guide.
Explain arrow keys per layout, diff layers 1/2/3 and the differences between
N, U and R together. Keep implementation details in the safety guide.

### Sequence and acceptance criteria

1. Preserve Python behavior, [JSON](json-format.md), exit codes, path identities
   and safety cases as language-independent comparison tests.
2. Test the first Rust scan through both CLI and desktop table on all three
   platforms. Include a local test remote, unusual paths, diffs, selection
   after a rescan and cancellation.
3. Expand full analysis, progressive results, inspector, actions and computer
   comparisons together. Show changes since startup. Render only visible
   portions of large tables.
4. Migrate writes after comparing against the reference. In a local test,
   changing the target after preview must prevent the push. With unchanged
   state, transfer only the approved branch.
5. Migrate the interactive terminal. Preserve SSH without additional remote
   installation, existing settings and shell functions.
6. Verify packages, signatures, updates and interaction on macOS, Linux and
   Windows. Initial targets are Apple Silicon, Linux x64 and Windows x64/ARM64.
   Evaluate Intel Macs and Linux ARM64 as needed.

Optional additions include a menu bar indicator, custom groups, high-contrast
themes and release checks. The terminal version remains usable during development.
