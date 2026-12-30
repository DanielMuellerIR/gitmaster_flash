<p align="center">
  <img src="docs/gitmaster-flash.png" width="88" alt="Gitmaster Flash project icon">
</p>

<h1 align="center">Gitmaster Flash</h1>

**🌐 Sprache / Language:** [English](README.md) · [Deutsch](README.de.md)

Gitmaster Flash brings the Git repositories in a folder into one window on
**macOS, Windows and Linux**. See which projects have uncommitted changes,
which branches are ahead and where you left a stash. Select a repository
to inspect its files without leaving the overview.

[Releases](https://github.com/DanielMuellerIR/gitmaster_flash/releases) ·
[Installation](docs/installation.md) · [Desktop guide](docs/desktop.md)

![macOS overview with three folder tabs, branch and remote status for 16 repositories, and changes in atlas-shop](docs/screenshots/macos.png)

## Get started

Install Git and choose the package for your system from the release assets.
The desktop app runs without Python.

| Platform | Package | How to start |
| --- | --- | --- |
| macOS · Apple Silicon | DMG | Drag **Gitmaster Flash.app** to **Applications**. |
| Windows · x64 or ARM64 | Setup EXE or portable ZIP | Run the installer or extract the ZIP and open `gitmaster-flash.exe`. Requires WebView2. |
| Linux · x64 | DEB or AppImage | Install the DEB or make the AppImage executable and run it. The app uses GTK 3, WebKitGTK 4.1 and Zenity. |

You can also [build from source](docs/desktop.md#run-the-rust-version).
To explore the interface with sample data, open [desktop/index.html](desktop/index.html)
locally in a browser. The preview cannot run Git commands.

## Find the repositories that need attention

Open a folder containing several repositories. In the **macOS** screenshot
above, **Changes** narrows 16 repositories down to seven with local changes
or stashes. Select **atlas-shop** to see its three changed files, two
stashes and outgoing commits.

Use **+** to open another folder. Each tab remembers its view, search and
scroll position. Switching back shows the last scan immediately. After
five minutes, switching back also starts a fresh local scan in the background.

- **N** rescans local files and stored Git references. **U** lets you fetch from a remote.
- **⌘K** on macOS or **Ctrl+K** on Windows and Linux opens the action palette.
- **Compare scans** compares the current folder with a saved snapshot or another computer over SSH.

## Review a change and commit selected files

Press **C** or click a file to open **Changes & commit**. In this **Windows**
example, the checkout now waives shipping on orders of 50 or more.
**Side by side** shows the old and new code. Only the test file is staged
and checked for the commit. The change to `checkout.js` is still unstaged.

![Windows side-by-side diff of checkout.js with checkout.test.js selected for the commit](docs/screenshots/windows.png)

Use **↑** and **↓** to switch files and **Space** to preview the working
file. Stage the files you want, check the selection under **Staged**, then
enter a message and confirm the local commit.

## Inspect a stash before restoring it

Press **Z** to open **Manage stashes**. In this **Linux** example, two
stashes belong to the same branch. Click a file to preview its changes.
The checkbox selects the entire stash. **Apply & keep** restores the
changes and keeps the stash available.

![Linux in dark mode showing the shipping change in one of two stashes on feature/shipping](docs/screenshots/linux.png)

## Publish and update

Under **GitHub → Pending**, select repositories and open **Preview**.
Review the commits and paths for each branch before checking the targets
on GitHub and confirming publication. See the [transfer and safety guide](docs/security.md).

**App updates** lets you check manually, disable daily checks and install
signed updates on [supported installations](docs/desktop.md#app-updates).

## Terminal

The Rust terminal `gmf-rs` shares the desktop scanner on all three platforms.
Run it interactively or use it in scripts.

```sh
gmf-rs .
gmf-rs --list --view publish .
gmf-rs --json . > scan.json
```

[Desktop and Rust CLI reference](docs/desktop.md) · [Python CLI reference](docs/cli.md)

<details>
<summary>Python terminal on macOS and Linux · installation, keys and examples</summary>

![Compact Python terminal view with the command log underneath](docs/compact.svg)

### Python quick start

Requires Python 3.9+, Git 2.36+ and a UTF-8 terminal with curses on macOS or
Linux. From a checkout or an unpacked source archive, try the demo first.

```sh
python3 gitmaster_flash.py --demo
```

The demo uses temporary example repositories. The picture above comes from a
real demo session in a pseudo-terminal.

Install the shell function from the project directory as your own user.

```sh
./install.sh          # macOS, Zsh
./install-linux.sh    # Linux, Bash, Fish or Zsh
```

Open a new shell, then run `gmf ~/projects` or `gmf` for the current directory.
With the shell function loaded, Enter exits the overview and changes to the
selected repository. To run directly, use `python3 gitmaster_flash.py ~/projects`.
See the [installation guide](docs/installation.md) for shell selection,
existing registrations and the startup files involved.

### Repository overview

Repositories needing attention appear first. The detail layout shows file
counts, branch and remotes. Above 20 repositories the default is a compact
column layout. `M` changes layout, `/` filters by repository path and `B`
selects a work view such as local changes, incoming commits or pending
publication.

![Detail view with file counts, branches and remotes](docs/overview.svg)

Use `A` to inspect a file in the working tree, index or combined diff and `C`
to prepare a commit from selected paths. `S` organizes stashes by file. `W`
and `O` show related worktrees and submodule state. `R` refreshes remote status
in the background while the list stays usable. The command log records the
Git actions taken in the session. The [interface guide](docs/interface.md)
shows how the views work.

Pull, push and GitHub publication use previews or confirmations bound to the
reviewed repository state. See the [transfer and safety guide](docs/security.md)
for their conditions and what a fetch updates.

### Keys

The footer shows common shortcuts. `H` opens the Git action guide and
command log. Letter keys work in either case.

| Key | Action |
|---|---|
| ↑ / ↓ | select a repository |
| → / ← | expand / collapse (files with M/D/U/C, stashes) |
| / | filter by repository path |
| , | view or edit settings |
| B | choose a work view independently of path search |
| M | switch between compact and detail view |
| Tab | move the focus to the command log and back |
| ⏎ | quit and `cd` into the repository (needs the `gmf` wrapper) |
| E | open the repository in a configured app (add your own in `config.json`) |
| A | inspect changes file by file in a read-only diff viewer |
| C | commit helper with selection suggestions |
| L | choose a pull remote (or fetch all first), preview and confirm a fast-forward |
| P | safely push the current branch to the private sync remote |
| G | preview outgoing GitHub commits and files, then confirm with Y ⏎ |
| H | show the command log of this session plus the Git safety rules |
| W | inspect the worktree family, including registered paths outside the scan root |
| O | inspect submodule references, contents and initialization state |
| I | repository, remote and branch details, where `T` tests a remote, `X` removes one (cannot be undone) |
| S | browse stashes by file or apply, pop or delete selected/all stashes |
| R | fetch safe remotes in the background while the list stays usable |
| N | reread the selected repo locally, without fetching |
| U | fetch one remote of the selected repo |
| X | stop the background fetch and retain completed results |
| Q | quit |

### Command line

```sh
gmf ~/projects --list --view changes
gmf ~/projects --json > snapshot.json
gmf ~/projects --diff buildbox:~/projects
gmf --compare before.json after.json
```

Local scans and reports can run without curses interaction. SSH comparisons
send the program to the other host, where it needs Python and Git. The
comparison reads repository status from that host. Snapshots can include
local paths, branch names and remote names.
The [CLI guide](docs/cli.md) covers flags, exit codes, file diffs and stashes.
The [JSON format](docs/json-format.md) describes snapshots and findings.

</details>

## Configuration and development

- [Desktop and Rust CLI](docs/desktop.md) covers startup, available features and the development plan. Open `desktop/index.html` for the offline demo.
- [Configuration](docs/configuration.md) lists all settings and explains the remote and app selectors.
- [Runtime support](docs/runtime-support.md) records tested Python and Git combinations and shows how to repeat the checks.
- [Architecture and development](docs/architecture.md) covers tests, demo images and source releases.
- [Changelog](CHANGELOG.md) lists release changes.

## Name

A nod to Grandmaster Flash and the quick cuts between records.

## License

Gitmaster Flash uses the [WTFPL](LICENSE). The source archive includes
its own code, tests and documentation. Git, Python and curses come from
the system. The desktop app includes Geist and Geist Mono under the
[SIL Open Font License 1.1](desktop/fonts/Geist-OFL.txt).
