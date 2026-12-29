# Installation

[English](installation.md) · [Deutsch](installation.de.md) · [Overview](../README.md)

## Desktop app and Rust terminal

The [startup guide](desktop.md) covers building from source. For a portable
package, extract the entire folder and ensure Git is on the search path.
Open `Gitmaster Flash.app` on macOS, `gitmaster-flash` on Linux or
`gitmaster-flash.exe` on Windows. Run `gmf-rs` or `gmf-rs.exe` with the project
directory in a terminal. The Linux app requires GTK 3, WebKitGTK 4.1 and
Zenity. Windows uses WebView2. Optional `--classic` mode requires Python with
curses. The installation scripts below leave the Rust version untouched.

### Install and update

On macOS open the DMG and drag **Gitmaster Flash.app** to **Applications**.
For terminal use, optionally copy `gmf-rs` and `gmf-rs.zsh` into the same
folder. Run `source /path/to/folder/gmf-rs.zsh` in Zsh to enable the `gmfr`
function with directory switching.

To update, quit the app and replace the app bundle or extracted folder.
To uninstall, remove the app and any separately copied programs. This
preserves locally saved folder tabs and settings. If you installed a Linux
package through a package manager, use it for updates and removal.

### Build a macOS package from source

This requires Rust, the Tauri CLI and Xcode tools. Adjust the release path
if you set a custom `CARGO_TARGET_DIR`.

```sh
cargo build --release --locked --workspace
cargo tauri build --bundles app
./package-macos.sh --check target/release check-output
```

The check uses a copy and a local test repository. Each run needs a fresh
output directory. For signing, set `SIGN_IDENTITY` to your Developer ID
and `NOTARY_PROFILE` to the name of the keychain profile.
`./package-macos.sh --notarize target/release signed-output` submits the
signed app and CLI to Apple, followed by the signed DMG. The script verifies
the tickets and Gatekeeper assessment and saves `Gitmaster-Flash.dmg` in
the output directory.

## Python terminal

The Python version requires Python 3.9+, Git 2.36+ and a UTF-8 terminal with curses.
The program uses the standard library. Keep the checkout or unpacked source
archive at a stable path.

Run directly from that directory with `python3 gitmaster_flash.py ~/projects`.
Enter prints the selected repository path. The optional `gmf` shell function
starts the same program and uses that path to change the calling shell's
directory.

## Register the shell function

Run the appropriate command as your own user.

```sh
./install.sh          # Zsh by default on macOS
./install-linux.sh    # Bash, Fish or Zsh from $SHELL on Linux
```

The entry points share an installer. On Linux, `./install.sh` also selects
the shell from `$SHELL`. Override the selection with `--shell bash`,
`--shell fish` or `--shell zsh`. `--shell auto` selects via `$SHELL` on
macOS as well.

Both entry points accept `--check` to run runtime checks and self-tests alone.
A normal install runs these checks before writing any registration files.
Install any missing system packages through your system's package manager.

| Shell | Files used |
|---|---|
| Zsh | A marked block in `${ZDOTDIR:-$HOME}/.zshrc` sources the project's `gmf.zsh`. |
| Bash | A marked block in `$HOME/.bashrc` sources `${XDG_CONFIG_HOME:-$HOME/.config}/gitmaster_flash/shell/gmf.bash`. |
| Fish | Autoloads `${XDG_CONFIG_HOME:-$HOME/.config}/fish/functions/gmf.fish`. |

Start a new shell to load the function. Verify the registration with
`gmf --version`, then try `gmf ~/projects`. The wrapper preserves the
program's exit status for scripts.

Bash reads `.bashrc` in interactive non-login shells. A login profile needs
to source `.bashrc` for `gmf` to be available in login shells.

## Existing installations and moved checkouts

The installer keeps working registrations for the same checkout, including
recognized direct Zsh source lines and managed Linux Zsh wrappers from
previous versions. Repeating installation leaves identical files untouched.
A startup file changed by the installer gets a dated `.gmf-backup-*` copy.
Use absolute paths for the home and configuration directories.

The installer reads startup files without running their commands. It stops
when it finds an alias for `gmf`, a foreign registration, a conflicting
wrapper or a position where it cannot establish that its new block will run. If registration depends
on dynamically sourced files, check availability with `gmf --version` in a new
shell. Read the diagnostic and inspect the named file before editing it. For a moved checkout, update a
direct Zsh source line to the new path. For a managed installation, remove
the corresponding installer block and its generated wrapper, if present,
before running the installer from the new path. Fish uses just the autoload
file. Keep any unrelated shell configuration intact.

## Desktop app shortcuts

App shortcuts use macOS `open -a` or an absolute path to a Linux executable
launcher. The selected repository is passed as one folder argument. The
shortcut reports the launcher exit status and a bounded diagnostic.
A successful exit describes the launcher process. App shortcuts require a
local desktop session. See [configuration](configuration.md) for the
`apps` setting.
