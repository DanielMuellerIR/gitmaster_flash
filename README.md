<p align="center">
  <img src="docs/gitmaster-flash.png" width="128" alt="Gitmaster Flash project icon">
</p>

<h1 align="center">Gitmaster Flash</h1>

**🌐 Sprache / Language:** [English](README.md) · [Deutsch](README.de.md)

Gitmaster Flash lists the Git repositories under a directory. Review local
changes, stashes, branches and remote status, then work on the selected
repository directly.

The [Rust version for macOS, Linux and Windows](docs/desktop.md) includes
a desktop app and an interactive terminal. Click a file to compare it in the
main view. Use ↑ and ↓ to change files and Space to preview the working file.
**C** opens the commit workflow in both apps. **Z** opens stashes with file previews and selection.
Compare saved scans or read a second scan over SSH. In the terminal, **M** switches
between compact and table views. You can review several GitHub repositories
and publish the approved branches together. Open **App updates** to disable
daily checks, check manually or install a new version. The following instructions cover
the existing Python version.

![Compact repository list with the command log underneath](docs/compact.svg)

## Quick start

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

## Repository overview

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

## Keys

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

## Command line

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
the system. The desktop preview includes Geist and Geist Mono under the
[SIL Open Font License 1.1](desktop/fonts/Geist-OFL.txt).
