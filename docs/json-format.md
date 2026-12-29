# JSON format, schema 1

[English](json-format.md) · [Deutsch](json-format.de.md)

This guide covers the Python version. The [Rust CLI](desktop.md) identifies
its local output using `format`. `gmf-rs --json` returns `gmf.local.v1` and
`gmf-rs --github-preview --json` returns `gmf.publication.v1`.
`gmf-rs --against scan.json --json` compares a complete, unfiltered
`gmf.local.v1` file with the current scan. The result uses `gmf.compare.v1`
and lists affected repositories and reasons. Exit code 1 indicates findings
and 2 an error. For Python machine comparison, use `gmf-rs --classic --json`
or the Python version.

`--diff HOST` and `--compare LEFT RIGHT` also return `gmf.compare.v1`
with `--json`. New Rust exports include full local commit IDs in `branchIds`
and `topology` with `worktrees` and `submodules`. A submodule has separate
`headOid`, `indexOid` and `checkedOutOid` fields. `endpointId` identifies
supported remote targets and `tip` the measured tracking commit.
The read-only reports `--stashes` and `--file-diff` use `kind` set to `stashes`
and `file_diff` respectively. Invocation errors go to standard error. These
reports cannot be used as inputs to `--compare`.

`schema_version` describes the JSON contract. `version` identifies the program
that measured the repositories. Adding optional fields does not change schema 1;
a future incompatible schema is rejected. Older object snapshots containing
`version` and `repos` are accepted with explicit capability limits. Bare arrays
from early versions are unsupported.

## Snapshots

Create a complete snapshot with `gmf --json > snapshot.json`. Add `--fetch` when
you want a fresh remote measurement; it updates safe remote-tracking refs.
If the directory walk fails, the command exits with 1 and reports the directory
and error on stderr. It leaves stdout empty. An empty inventory in a JSON
snapshot therefore means the scan completed and found no matching repositories.

| Field | Meaning |
|---|---|
| `schema_version` | Integer, currently `1` |
| `version` | Program version |
| `generated_at` | Snapshot creation time, ISO-8601 with timezone |
| `root` | Scan root; repositories match by relative `rel`, independently of this absolute path |
| `repos` | Repository states, including `head_oid`, operation, branches and remotes |
| `filter` | Optional path-search scope: `query`, `matches`, `total` |
| `view` | Optional work-view scope: `id`, `matches`, `total`, `hidden_attention` |

A repository's `measured_at` is its local measurement time. Each remote's
`fetched_at` is the last proven successful fetch for that branch and remote
configuration, known to this process. An empty string means unknown. A null
`head_oid` means a proven branch without its first commit; an empty or absent
identity is unknown. Branch coverage uses locally known remote-tracking refs,
as indicated by `branch_coverage_basis`.

If HEAD or branch/remote refs change during a scan, `error` and `branches_error`
report a local measurement failure. `head_oid` becomes unknown and the branch
inventory is discarded. The remaining counters are incomplete measurements,
not a successful synchronized snapshot; refresh before acting on them.

Text fields escape terminal controls and bytes that cannot be represented as
UTF-8. Configured remote URLs have no exported URL fields; endpoint identity is hashed.
Git error evidence retains redacted text.
Do not turn displayed text back into Git arguments.

## Saved comparisons

```sh
gmf --json > before.json
# ... later ...
gmf --json > after.json
gmf --compare before.json after.json
gmf --compare before.json after.json --json --view changes
```

`--compare` reads only the two UTF-8 JSON files. It performs no scan, SSH, fetch,
or config creation. Each file is limited to 64 MiB. Duplicate JSON keys,
non-finite numbers, invalid counts, incompatible schemas and nesting beyond 128 containers
are rejected with exit 2. UTF-8 with a byte-order mark is accepted.

Saved path filters must have the same effect: term order, case and repeated
terms do not matter. Saved work views are rejected because an excluded repo
could hide a counterpart. Save complete snapshots and apply `--view` to the
comparison instead. A repo is then compared on both sides when either side
matches the view. A different checked-out branch does not create remote-counter
drift. Duplicate normalized repo names produce an ambiguity finding and are
not arbitrarily paired.

Reports name snapshot creation times, the range of local measurement times and
unknown capabilities. Time differences alone are not drift. The source metadata
retains saved filter boundaries; an extra comparison filter only narrows that
recorded inventory. Unknown fetch times do not mean a failed fetch.

## Comparison output

SSH `--diff` and saved `--compare` share the same finding generation.

| Field | Meaning |
|---|---|
| `schema_version` | Comparison contract, currently `1` |
| `here`, `host` | Left program version and right comparison label; retained for compatibility |
| `differences` | Localized readable lines, retained for compatibility |
| `findings` | Stable structured findings |
| `sources` | Metadata for `here` and `there`: versions, timestamps, roots, recorded counts and saved scope |
| `limitations` | Non-drift limits: stable `side`, `code`, `count` |
| `filter` | Optional applied comparison filter, counts, and work-view selection information |

Every finding has `type`, `category`, `repo`, `remote`, `branch`, `field`, `side`,
`values` and `message`. Unused context fields are null. `side` is `here`, `there`
or null, independent of language or labels. `message` is the readable line;
scripts should use the other fields. `category` is `drift`, `sync`, `local` or
`warning`. Neither endpoint URLs nor fingerprint values are exposed in findings.

| `type` | Category | Important `values` fields |
|---|---|---|
| `version` | warning | `here_version`, `there_version` |
| `ambiguous_repo` | drift | — |
| `only_on` | drift | —; `side` identifies the observed side |
| `remote_missing` | drift | —; `remote` and `side` |
| `endpoint_incomparable` | warning | Different endpoint_identity_version values make changed endpoint fingerprints incomparable. Other security fields are still checked. |
| `remote_security` | drift | `changed_fields`, configuration field names only |
| `remote_branch` | drift | —; `branch`, `remote`, `side` |
| `remote_state` | drift | `here_ahead`, `here_behind`, `there_ahead`, `there_behind` |
| `sync_even` | sync | `ahead`, `behind`, shared by both sides |
| `branch` | local | `here_branch`, `there_branch` |
| `head` | drift | `here_oid`, `there_oid`; null is an unborn branch |
| `local_branch_missing` | drift | —; `branch`, `side` |
| `branch_coverage` | local | `here_coverage`, `there_coverage`, each with `state` and `uncovered_commits` |
| `branch_pending` | sync | `count`, shared uncovered commits |
| `repo_field` | drift | `here_value`, `there_value`; `field` identifies the property |
| `branch_inventory_failed` | local | `error` |
| `branch_coverage_unknown` | local | `count`, branches with unknown coverage |
| `operation` | local | `operation`, stable Git operation ID |
| `dirty` | local | `count`, changed/new files |
| `worktree_inventory_failed` | local | `error`; `side` identifies the side |
| `submodule_inventory_failed` | local | `error`; `side` identifies the side |
| `submodule_inspection_failed` | local | `path`, `path_key`, `error`; `side` identifies the side |
| `submodule_state` | local | `path`, `path_key`, `here_state`, `there_state` |
| `publication_inspection_failed` | local | `error`; `remote` and `side` identify the failed check |
| `fetch_failed_side` | local | `count`, repositories with failed fetches |

Limitation codes are `legacy_schema`, `head_identity_unknown`,
`branch_inventory_unknown`, `local_measurement_unknown`, `fetch_age_unknown`
and `submodule_inventory_unknown` (only when the counterpart has a module inventory),
plus `submodule_path_identity_unknown` for ambiguous legacy module paths.
Limits alone do not change the exit status. Comparison exits are 0 for no
findings, 1 for at least one finding, and 2 for an unreadable or incompatible
comparison. Local notices and version warnings retain the existing exit-1
behavior. Empty inventories explicitly say nothing was compared.

With a work-view filter, `here_matches` and `host_matches` count retained
counterparts; `here_view_matches` and `host_view_matches` count actual view
matches. `selection: "either-side"` records the union rule.

## Optional worktree and module inventories

`worktree_family` contains a local `id`, absolute `common_dir`, `measured_at`
and `members`. Each member has `path`, `head_oid`, `branch`, `bare`, `detached`,
`locked`, `lock_reason`, `prunable`, `prune_reason`, `present` (boolean or null
when unknown), `in_scan_root` and `is_current`. `worktrees_error` explains a
failed measurement. IDs and absolute paths group local working copies; they are
not compared across machines. Registered external paths receive no extra scan.

`submodules` contains direct modules with `path`, `head_oid` (parent HEAD),
`index_oid`, `checked_out_oid`, `index_mode`, `index_entries` (each with `mode`,
`oid`, `stage`), `initialized`, `conflicted`, `worktree_kind`, `modified`,
`deleted`, `untracked`, `conflicts`, `operation` and `error`. `worktree_kind` is
`repository`, `directory`, `missing`, `file` or `unavailable`.
`submodules_error` explains an unproven overall inventory;
`submodule_review_count` counts content changes, conflicts and operations.
A successfully measured empty array proves no direct modules; an absent field
proves no measurement. Errors take precedence over empty results. Module URLs
and update commands are not exported.

`submodule_state` compares references, initialization, file counters and operations
as local states. A read failure produces its own finding, rather than an
apparently missing module. Schema 1 may gain optional fields and finding types;
consumers should preserve or skip unfamiliar types instead of interpreting
them as known ones.

Since 0.30.1, worktree members and modules also carry `path_key`: lowercase hex
bytes of the original UTF-8/surrogateescape path. `path` retains the older escaped
display text. Validation checks that the key describes that path; different keys
may share the same old display text. Absolute worktree paths remain local
metadata. Module keys identify relative Git paths and are used for pairing.
File/repository selection and module views double literal backslashes.

Ordinary legacy module paths remain comparable. An ambiguous escaped legacy path
without a key produces the `submodule_path_identity_unknown` limit. Such modules
and their possible counterparts do not produce invented differences. New
`submodule_state` and `submodule_inspection_failed` findings include the key;
the key is null for an unknown legacy identity. With a known key, `path` is
the unambiguous display label.
