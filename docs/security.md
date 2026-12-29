# Git transfers and safety

[English](security.md) · [Deutsch](security.de.md) · [Overview](../README.md)

Fetch, pull and push use checked target identities and explicit refs. The safeguards apply to actions started through Gitmaster Flash.

## Rust version

The [desktop app and Rust CLI](desktop.md) only read local Git data on
startup and in previews. Both separate checking a target on GitHub from
publishing. Native list and JSON output never send changes. The explicit
`--classic` entry point uses the Python rules including its fetch options.
Sections starting with
“Fetch and scan state” describe the Python version.

- The working copy needs a clean, named branch and one unambiguous GitHub
  destination. Standard mappings and matching fetch and push addresses are
  supported for `https://github.com/owner/repo.git`,
  `git@github.com:owner/repo.git` or `ssh://git@github.com/owner/repo.git`.
  The `.git` suffix is optional. The same-name branch must already have a
  local tracking ref.
- Linked worktrees, partial clones, submodules, detected Git LFS pointers
  and custom transport settings can block publication. The check includes
  a separate `config.worktree`. An outgoing history that touches a path in
  `publication_excludes` blocks publication. Inspect the content for
  confidential data before sending. The preview lists commits and paths.
- Fetch uses a temporary bare repository with access to local Git objects.
  The app skips Git hooks and URL rewrites. SSH requires a known host key and
  non-interactive authentication. For HTTPS the app accepts only the helper
  names `osxkeychain`, `manager`, `manager-core`, `wincred`, `libsecret`,
  `cache` and `store` without arguments from global or system configuration.
- The fetched branch must match the stored state. If they differ, fetch
  outside the Rust app, review the history and rescan with `N`. Only selected
  and verified entries reach the single-use system confirmation. Immediately
  before each push the app rechecks the target branch and working copy.
  Avoid concurrent changes during this step.
- The push sends the fixed commit ID to one branch. An ancestry check
  ensures a fast-forward and an explicit lease requires the expected target
  ID. No tags or new branches are sent. If updating the local tracking ref
  fails after a successful push, fetch again. Check the server before retrying
  an uncertain result. The app never retries a push automatically.

### Fetch and private sync

The preview pins the current local branch and an existing direct tracking
ref with the same name. Only unambiguous standard mappings with identical
fetch and push addresses qualify. Private destinations support simple SSH
and HTTPS addresses without credentials. Custom ports, URL rewriting and
special settings may block an operation. Pull and private push require an
entry in `sync_remote_hosts`. GitHub and its subdomains are excluded.
SSH aliases configured for sync must point to the intended private server.

- An approved fetch may add objects to the local object database. An
  isolated bare repository fetches only the displayed branch. The tracking
  ref can only move to a descendant with its expected previous ID and
  without following symbolic refs.
- Pull and private push require a clean working copy. The app checks the
  target, branch, HEAD and expected server tip again immediately before
  transfer. Pull fast-forwards to the exact reviewed commit without
  autostash or overwriting ignored files. Push pins the target ID with a
  lease. Public GitHub targets use the separate publication workflow.
- Cancelling remaining fetches preserves completed ones. Each repo is
  checked independently. Uncertain actions are never retried automatically.

### Local changes in the desktop app

Staging and commit rules also apply in the Rust terminal. Quick Look reads
the working file even when viewing a staged diff. Only existing regular
files inside the repository may be passed to the file manager or chosen
application. Choose trusted editors in the system dialog. The WebView
passes file indices and fixed actions. Editor paths are kept in local app
settings. The viewer treats HTML and SVG as plain text.

The [file comparison](desktop.md#compare-files-and-commit-locally)
shows the differences between the last commit, index and working file.
The index is Git’s staging area for the next commit. Edit regular files
in trusted working copies only. Git can run configured file filters.
Comparisons run no external diff or textconv drivers.

- Before staging, the core rechecks the branch, commit ID, index and
  selected working file. Git edits a copy of the index. The app replaces
  the index under Git’s lock only when the approved entry is the sole
  change. Staging covers the entire file. Use the terminal for partial staging.
- Commit selections include only staged versions. The app constructs
  the new tree in a temporary index from the previous commit and the
  selected entries. An initial commit starts from an empty tree. The app
  checks the complete set of affected paths, including deletions, and
  updates only the named branch with the expected previous ID. The real
  index stays intact during the commit.
- Conflicts, Git operations in progress, a detached HEAD, linked worktrees,
  split or sparse indexes and special index flags can block writes. Use your
  normal Git environment to commit when commit hooks or `commit.gpgSign`
  are active. The app does not disable these policies.
- Avoid concurrent changes during confirmation and execution. Working
  files, HEAD and the branch cannot all be locked atomically. If the
  outcome is uncertain, check `git status` and `git log -1` first. The app
  never retries a write automatically.

### Stashes and machine comparisons

- The application identifies stashes by full commit IDs. It checks the order
  before approval and each step. Git checks the final entry’s ID under lock
  when deleting it. With several entries, Git needs a number that another
  process can change between the check and deletion. Avoid concurrent stash
  operations. If Git reports an unexpected removal, the app stops, displays
  the ID and tries to preserve the object under `refs/gmf/recovery/<ID>`.
  Inspect `git show <ID>` and `git stash list` before making further changes.
- Applying uses `git stash apply --index`. Conflicts can change files. If
  application fails the entry is retained. Special index states, linked
  worktrees, submodules and path collisions can block application. Removal
  always requires confirmation.
- Native SSH comparison sends the folder request to the other machine.
  The fixed command `gmf-rs --inventory-stdin` reads a JSON path. Password
  prompts, agent forwarding and automatic acceptance of new host keys are
  disabled. Use trusted SSH destinations only. Each side uses its own scan
  configuration. The comparison transfers repository metadata, excluding
  working file contents and remote URLs. Remote identifiers are linkable.
  Keep exports private.

## Fetch and scan state

The initial scan reads local state and remote-tracking refs. `R` refreshes
safe remotes in the background and `U` refreshes one remote. Gitmaster Flash
fetches the advertised commit of the current branch with tags and submodule
recursion disabled, then updates only the corresponding tracking ref. The
ref update leaves symbolic refs undereferenced. Fetch and content-comparison
errors stay visible as measurement failures, with the last successful fetch
time where available.

## Commits and stashes

The commit helper uses a temporary index for the approved working-tree paths.
It verifies the branch and the committed tree before updating the real
index for just those paths. Stash actions preview the affected entries and
files. Apply and pop require a clean index and working tree, and delete asks
for separate confirmation. See the [interface guide](interface.md) for
scope, conflicts and what a partial batch can leave behind.

## Pull and push

`P` is intentionally limited to a non-public sync remote. It fetches first,
requires a clean working tree and rejects behind or divergent history. Fetch and push
URLs must identify one identical credential-free host/repository target; multiple
or differing push URLs are blocked.
On GitHub, `git@github.com:org/repo` and `https://github.com/org/repo` count as
the same repository. SSH addresses with an explicit port keep that port in their
identity, even for port 22, because SSH configuration can supply a different
port when the address omits one. On regular SSH servers, absolute paths and
paths relative to the account's home directory are distinct. Immediately before a confirmed mutation the
branch, HEAD, index, worktree, remote identity and target OID are checked again.
Push sends the approved commit OID through an explicit refspec. An exact target-OID lease prevents a
remote deletion or concurrent move from turning it into an unreviewed update;
tags and submodule commits are never sent. The one push also disables repository
hooks, so a pre-push hook cannot publish unreviewed tags or additional refs. The transfer uses the exact URL that was
checked, not a remote name that concurrent configuration could redirect. The way
to that address counts as well: for that one call an SSH wrapper from the
environment or from the repository's config is ignored, and three settings in
the repository's *own* config block the transfer outright — `core.gitProxy`,
`http.proxy` (including its address-bound form) and `http.sslVerify = false`.
Each of them can send a transfer somewhere other than the checked address, and
none can be switched off for a single call: the first is a multi-valued key, and
forcing the second empty would also disable a real corporate proxy. In your
global Git config all three stay allowed: there you wrote them yourself, and a
repository cannot slip them in. Its fetch
refspec must map `refs/heads/<branch>` to that remote's matching tracking ref.

Press `L` to choose a pull remote. “Fetch all remotes” first refreshes every safe
remote of this repository, then opens the source chooser again. Only the
**remote branch with the same name** is integrated into the current local branch;
the existing upstream stays unchanged. gmf previews incoming commits and file names
before **Y ⏎** confirmation. Only fast-forward with a clean working tree is allowed;
divergence, conflicts and active Git operations stop the pull. Local ignored files
are preserved if incoming files use the same paths; branch squash settings cannot
change the fast-forward. Immediately before
applying, gmf rechecks the approved state and integrates the fixed commit ID without
hooks, autostash or recursive submodules. Do not edit or switch this repository in
another program meanwhile: branch, index and working tree cannot be bound atomically
against a concurrent checkout. Merge and rebase remain terminal special cases.

GitHub uses the separate `G` path. It works only when the same branch already
exists on exactly one GitHub remote and the histories are related. Before
publishing it shows every outgoing commit and changed file name. The question
sits below that list as a white-on-black bar with the `Y ⏎ = yes` part in red, a
blank line above it and the terminal cursor visible behind it, so it still stands
out after a hundred file names; it is answered with `Y` + ⏎ (any other input, an
empty ⏎ or Esc cancels):

```text
 GitHub push preview · app → github/master
 …
 M	src/search.py
 A	docs/search.md

 Publish this branch to github? Y ⏎ = yes, anything else cancels: ▮      ← bar
 ↑/↓ scroll · Esc cancel · line 41-72 / 72
```

The `P` question for the private sync remote uses the same bar, one line above
the footer of the repo list. The final command still sends only the current
branch: approved source OID, exact target lease, no tags, no new branch. A remote
with multiple or differing fetch/push targets is blocked entirely, even if both
targets are on GitHub. Complex cases stay terminal-only.

Git never asks for credentials here. Every Git call runs with terminal prompts and
askpass disabled and in its own session, because Git writes such a question
(`Username for 'https://github.com':`) straight to the terminal rather than to the
captured output — inside the curses screen that destroys the display and then waits
for input that never arrives. A remote that needs a login therefore fails right away
with `<remote> needs a login (no credential helper or SSH key).` instead of asking.
Store HTTPS credentials in a credential helper (in a logged-in macOS GUI session:
`git config --global credential.helper osxkeychain`) or use SSH with a key in the
agent; both work without any prompt.
