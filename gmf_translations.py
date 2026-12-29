"""Englische und deutsche Benutzertexte von Gitmaster Flash."""

from typing import Callable


def operation_label(operation: str, translate: Callable[..., str]) -> str:
    return translate("operation_" + operation.replace("-", "_"))


TR = {
    "install_description": {
        "en": "Install the shell wrapper in your user account.",
        "de": "Shell-Wrapper im Benutzerkonto einrichten.",
    },
    "install_unsafe_rc": {
        "en": "cannot prove a top-level registration in the {shell} startup file. Configure it manually.",
        "de": "Registrierung auf oberster Ebene der {shell}-Startdatei nicht nachweisbar. Bitte von Hand einrichten.",
    },
    "install_different_path": {
        "en": "The startup file sources gmf.zsh from a different path. Resolve it manually first.",
        "de": "Die Startdatei lädt gmf.zsh von einem anderen Pfad. Bitte zuerst von Hand klären.",
    },
    "install_check_ok": {
        "en": "CHECK OK: {shell}; no files installed.",
        "de": "CHECK OK: {shell}; keine Dateien installiert.",
    },
    "install_registered": {
        "en": "Registered wrapper for {shell}: {p}",
        "de": "Wrapper für {shell} registriert: {p}",
    },
    "install_existing": {
        "en": "Already installed for {shell}: {p}",
        "de": "Für {shell} bereits installiert: {p}",
    },
    "remove_refspec_unsupported": {
        "en": "Remote removal requires separate standard fetch refspecs; custom or shared mappings cannot be previewed safely.",
        "de": "Remote-Entfernung braucht getrennte Standard-Fetch-Abbildungen; eigene oder geteilte Abbildungen lassen sich nicht sicher vorab anzeigen.",
    },
    # Fortschritt / Kopf
    "reading": {"en": "Reading repos", "de": "Lese Repos"},
    "fetching": {"en": "Fetching from remote", "de": "Hole Stand vom Remote (fetch)"},
    "fetch_busy": {"en": "Fetching {r} …", "de": "Hole Stand von {r} (fetch) …"},
    "hdr_repos": {"en": "repos", "de": "Repos"},
    # --diff (two machines)
    "diff_here": {"en": "here", "de": "hier"},
    "diff_same": {"en": "No differences to {h}.", "de": "Kein Unterschied zu {h}."},
    "diff_need_host": {
        "en": "--diff needs a host, e.g. --diff mymac",
        "de": "--diff braucht einen Host, z.B. --diff meinmac",
    },
    "diff_bad_host": {
        "en": "--diff host is not a safe SSH destination",
        "de": "Der --diff-Host ist kein sicheres SSH-Ziel",
    },
    "diff_ssh_failed": {"en": "Cannot reach {h}: {e}", "de": "{h} nicht erreichbar: {e}"},
    "diff_remote_no_snapshot": {
        "en": "No repository snapshot from {h}: {e}",
        "de": "Kein Repo-Snapshot von {h}: {e}",
    },
    "diff_ssh_exit": {"en": "ssh exited with code {code}", "de": "ssh endete mit Code {code}"},
    "diff_ssh_timeout": {
        "en": "ssh timed out after {s}s",
        "de": "SSH hat nach {s}s das Zeitlimit erreicht",
    },
    "diff_ssh_no_output": {"en": "no output", "de": "keine Ausgabe"},
    "diff_ssh_bad_json": {"en": "unreadable JSON", "de": "unlesbares JSON"},
    "diff_ssh_bad_schema": {
        "en": "incompatible JSON structure",
        "de": "inkompatible JSON-Struktur",
    },
    "snapshot_error": {
        "en": "Cannot compare snapshots: {e}",
        "de": "Snapshots nicht vergleichbar: {e}",
    },
    "snapshot_too_large": {"en": "snapshot exceeds 64 MiB", "de": "Snapshot überschreitet 64 MiB"},
    "snapshot_duplicate_key": {
        "en": "duplicate JSON key: {name}",
        "de": "Doppelter JSON-Schlüssel: {name}",
    },
    "snapshot_nonfinite": {
        "en": "non-finite JSON number: {value}",
        "de": "Nicht endliche JSON-Zahl: {value}",
    },
    "scan_head_changed": {
        "en": "HEAD changed during repository scan; refresh and retry",
        "de": "HEAD hat sich während des Repo-Scans geändert; bitte neu einlesen",
    },
    "scan_refs_changed": {
        "en": "Branch or remote refs changed during repository scan; refresh and retry",
        "de": "Branch- oder Remote-Refs haben sich während des Repo-Scans geändert; bitte neu einlesen",
    },
    "snapshot_depth": {"en": "JSON nesting is too deep", "de": "JSON-Verschachtelung ist zu tief"},
    "cli_compare_options": {
        "en": "--compare cannot be combined with --diff, --demo or fetch options",
        "de": "--compare ist nicht mit --diff, --demo oder Fetch-Optionen kombinierbar",
    },
    "cli_fetch_remote_output": {
        "en": "--fetch-remote requires non-interactive --list/--json output",
        "de": "--fetch-remote benötigt eine nicht interaktive --list/--json-Ausgabe",
    },
    "cli_fetch_remote_name": {
        "en": "--fetch-remote requires a remote name",
        "de": "--fetch-remote benötigt einen Remote-Namen",
    },
    "snapshot_filtered_view": {
        "en": "Saved work views can omit a counterpart. Save complete --json snapshots and apply --view when comparing.",
        "de": "Gespeicherte Arbeitsansichten können ein Gegenstück auslassen. Vollständige --json-Snapshots speichern und --view erst beim Vergleich anwenden.",
    },
    "snapshot_filter_mismatch": {
        "en": "Saved path filters differ; save both snapshots with the same filter or without a filter.",
        "de": "Gespeicherte Pfadfilter unterscheiden sich; beide Snapshots mit demselben oder ohne Filter speichern.",
    },
    "snapshot_source": {
        "en": "{name}: snapshot {at} ({age}), {n} recorded repo(s)",
        "de": "{name}: Snapshot {at} ({age}), {n} erfasste Repos",
    },
    "snapshot_measurements": {
        "en": "  Local measurements: {first} … {last}; unknown: {n}",
        "de": "  Lokale Messungen: {first} … {last}; unbekannt: {n}",
    },
    "snapshot_limit": {"en": "  Limit: {detail}", "de": "  Grenze: {detail}"},
    "snapshot_legacy_schema": {
        "en": "legacy JSON without schema version",
        "de": "älteres JSON ohne Formatversion",
    },
    "snapshot_head_identity_unknown": {
        "en": "HEAD identity unknown in {n} repo(s)",
        "de": "HEAD-Identität in {n} Repos unbekannt",
    },
    "snapshot_branch_inventory_unknown": {
        "en": "branch inventory absent in {n} repo(s)",
        "de": "Branch-Inventar in {n} Repos fehlt",
    },
    "snapshot_local_measurement_unknown": {
        "en": "local measurement time unknown in {n} repo(s)",
        "de": "lokale Messzeit in {n} Repos unbekannt",
    },
    "snapshot_fetch_age_unknown": {
        "en": "successful fetch time unknown for {n} remote(s)",
        "de": "erfolgreiche Fetch-Zeit für {n} Remotes unbekannt",
    },
    "snapshot_empty": {
        "en": "No repositories recorded on either side; nothing was compared.",
        "de": "Auf keiner Seite Repos erfasst; es wurde nichts verglichen.",
    },
    "diff_version": {
        "en": "! version differs: {a} {va} vs {b} {vb} — compare with care",
        "de": "! Version verschieden: {a} {va} vs. {b} {vb} — Vergleich mit Vorsicht lesen",
    },
    # {m}/{a}/{b} kommen vorformatiert aus _loc(): "hier" bleibt nackt,
    # Hostnamen bekommen "auf"/"on" — deshalb steht die Praeposition NICHT im Text.
    "diff_on": {"en": "on {m}", "de": "auf {m}"},
    "diff_only_on": {"en": "only {m}: {rel}", "de": "nur {m}: {rel}"},
    "diff_ambiguous_repo": {
        "en": "DRIFT  {rel}: duplicate normalized repository name; comparison is ambiguous",
        "de": "DRIFT  {rel}: normalisierter Repo-Name doppelt; Vergleich ist mehrdeutig",
    },
    "diff_remote_missing": {
        "en": "DRIFT  {rel}: remote '{r}' only {m} (git never transfers remotes)",
        "de": "DRIFT  {rel}: Remote '{r}' nur {m} (Git überträgt Remotes nie)",
    },
    "diff_remote_state": {
        "en": "DRIFT  {rel}: {r} is {aa} ahead/{ab} behind {a}, {ba}/{bb} {b}",
        "de": "DRIFT  {rel}: {r} {a} {aa} voraus/{ab} zurück, {b} {ba}/{bb}",
    },
    "diff_publication_inspection_failed": {
        "en": "local  {rel}: GitHub content for {r} not inspected {m}: {e}",
        "de": "lokal  {rel}: GitHub-Inhalt für {r} nicht geprüft {m}: {e}",
    },
    "diff_sync_even": {
        "en": "SYNC   {rel}: {r} {aa} ahead/{ab} behind on both machines",
        "de": "SYNC   {rel}: {r} auf beiden Rechnern {aa} voraus/{ab} zurück",
    },
    "diff_branch": {
        "en": "local  {rel}: [{ba}] {a}, [{bb}] {b}",
        "de": "lokal  {rel}: [{ba}] {a}, [{bb}] {b}",
    },
    "diff_head": {
        "en": "DRIFT  {rel}: commit on '{br}' differs: {oa} {a}, {ob} {b}",
        "de": "DRIFT  {rel}: Commit auf '{br}' verschieden: {oa} {a}, {ob} {b}",
    },
    "diff_operation": {
        "en": "local  {rel}: {op} in progress {m}",
        "de": "lokal  {rel}: {op} läuft {m}",
    },
    "diff_worktree_inventory_failed": {
        "en": "local  {rel}: worktree inventory unavailable {m}: {e}",
        "de": "lokal  {rel}: Worktree-Inventar nicht lesbar {m}: {e}",
    },
    "diff_submodule_inventory_failed": {
        "en": "local  {rel}: submodule inventory unavailable {m}: {e}",
        "de": "lokal  {rel}: Submodule-Inventar nicht lesbar {m}: {e}",
    },
    "diff_submodule_inspection_failed": {
        "en": "local  {rel}: submodule '{path}' not inspected {m}: {e}",
        "de": "lokal  {rel}: Submodul '{path}' nicht geprüft {m}: {e}",
    },
    "diff_submodule_state": {
        "en": "local  {rel}: submodule '{path}' reference/content state differs",
        "de": "lokal  {rel}: Verweis-/Inhaltszustand von Submodul '{path}' verschieden",
    },
    "snapshot_submodule_path_identity_unknown": {
        "en": "ambiguous legacy path identity in {n} submodule(s)",
        "de": "mehrdeutige alte Pfadidentität bei {n} Submodulen",
    },
    "snapshot_same_limited": {
        "en": "No differences established in the comparable measurements; see the capability limits above.",
        "de": "Keine Unterschiede in den vergleichbaren Messungen belegt; die Fähigkeitsgrenzen stehen oben.",
    },
    "snapshot_submodule_inventory_unknown": {
        "en": "submodule inventory absent in {n} compared repo(s)",
        "de": "Submodule-Inventar in {n} verglichenen Repos fehlt",
    },
    "operation_merge": {"en": "Merge", "de": "Merge"},
    "operation_rebase": {"en": "Rebase", "de": "Rebase"},
    "operation_cherry_pick": {"en": "Cherry-pick", "de": "Cherry-Pick"},
    "operation_revert": {"en": "Revert", "de": "Revert"},
    "operation_sequencer": {"en": "Git sequence", "de": "Git-Sequenz"},
    "operation_bisect": {"en": "Bisect", "de": "Bisect"},
    "operation_active": {"en": "{op} in progress", "de": "{op} läuft"},
    "info_operation": {"en": "Git operation", "de": "Git-Vorgang"},
    "config_string_list": {
        "en": "expected a list of strings",
        "de": "eine Liste von Zeichenketten erwartet",
    },
    "set_err_names": {
        "en": "Enter a list of folder names.",
        "de": "Eine Liste von Ordnernamen eingeben.",
    },
    "other_branches_review": {
        "en": "Other branches to review: {n}",
        "de": "Weitere Branches prüfen: {n}",
    },
    "branch_inventory_failed": {
        "en": "Branch inventory unavailable: {e}",
        "de": "Branch-Inventar nicht lesbar: {e}",
    },
    "info_branch_coverage": {"en": "Known remote refs", "de": "Bekannte Remote-Refs"},
    "branch_covered": {
        "en": "commit contained in locally known remote refs",
        "de": "Commit in lokal bekannten Remote-Refs enthalten",
    },
    "branch_uncovered": {
        "en": "commits outside locally known remote refs: {n}",
        "de": "Commits außerhalb lokal bekannter Remote-Refs: {n}",
    },
    "branch_coverage_unknown": {
        "en": "coverage not provable from shallow history",
        "de": "Abdeckung mit flacher Historie nicht belegbar",
    },
    "branch_needs_review": {"en": "review", "de": "prüfen"},
    "diff_local_branch_missing": {
        "en": "DRIFT  {rel}: local branch '{br}' only {m}",
        "de": "DRIFT  {rel}: lokaler Branch '{br}' nur {m}",
    },
    "diff_branch_pending": {
        "en": "SYNC   {rel}: branch '{br}' has {n} commit(s) outside known remote refs on both machines",
        "de": "SYNC   {rel}: Branch '{br}' auf beiden Rechnern mit {n} Commits außerhalb bekannter Remote-Refs",
    },
    "diff_branch_coverage": {
        "en": "local  {rel}: cached remote coverage of branch '{br}' differs",
        "de": "lokal  {rel}: gespeicherte Remote-Abdeckung von Branch '{br}' verschieden",
    },
    "diff_branch_inventory_failed": {
        "en": "local  {rel}: branch inventory unavailable {m}: {e}",
        "de": "lokal  {rel}: Branch-Inventar nicht lesbar {m}: {e}",
    },
    "diff_branch_coverage_unknown": {
        "en": "local  {rel}: remote coverage unknown for other branches {m}: {n}",
        "de": "lokal  {rel}: Remote-Abdeckung weiterer Branches {m} unbekannt: {n}",
    },
    "diff_dirty": {
        "en": "local  {rel}: {n} changed/new file(s) {m}",
        "de": "lokal  {rel}: {n} geänderte/neue Datei(en) {m}",
    },
    # Einmal je Lauf, nicht je Repo: sonst wiederholt ein einziger fehlgeschlagener
    # Fetch dieselbe Zeile fuer jedes Repo des Rechners.
    "diff_fetch_failed_side": {
        "en": (
            "local  fetch failed {m} for {n} repo(s) — remote state not measurable "
            "there, not a difference between the machines"
        ),
        "de": (
            "lokal  Fetch scheiterte {m} bei {n} Repo(s) — der Remote-Stand ist dort "
            "nicht messbar, das ist kein Unterschied zwischen den Rechnern"
        ),
    },
    "diff_repo_field": {
        "en": "DRIFT  {rel}: {field} is {va} {a}, {vb} {b}",
        "de": "DRIFT  {rel}: {field} {a}={va}, {b}={vb}",
    },
    "diff_endpoint_incomparable": {
        "en": "! {rel}: endpoint fingerprints for {r} use different formats",
        "de": "! {rel}: Ziel-Fingerprints für {r} verwenden unterschiedliche Formate",
    },
    "diff_remote_security": {
        "en": "DRIFT  {rel}: security/endpoint identity for {r} differs",
        "de": "DRIFT  {rel}: Sicherheit/Ziel-Identität für {r} unterscheidet sich",
    },
    "diff_remote_branch": {
        "en": "DRIFT  {rel}: branch '{br}' exists on {r} only {m}",
        "de": "DRIFT  {rel}: Branch '{br}' existiert auf {r} nur {m}",
    },
    "hdr_review": {"en": "{n} to review", "de": "{n} zu prüfen"},
    "hdr_clean": {"en": "all clean ✔", "de": "alles sauber ✔"},
    # Filter über die Repo-Liste (Taste /)
    "hdr_filtered": {
        "en": "{n}/{total} repos · filter “{q}”",
        "de": "{n}/{total} Repos · Filter „{q}“",
    },
    # Wie viele der ausgeblendeten Repos Aufmerksamkeit bräuchten. Muss in die
    # Kopfzeile, sonst versteckt ein Filter genau die Repos, deretwegen man gmf
    # startet.
    "hdr_hidden_dirty": {"en": "(+{n} hidden)", "de": "(+{n} ausgeblendet)"},
    "filter_no_match": {"en": "no match", "de": "kein Treffer"},
    "filter_prompt": {"en": "Filter (empty = all repos): ", "de": "Filter (leer = alle Repos): "},
    "filter_empty_hint": {
        "en": "No repo matches “{q}”.  /  change filter · Esc show all again",
        "de": "Kein Repo passt auf „{q}“.  /  Filter ändern · Esc wieder alle zeigen",
    },
    "no_repos_found": {
        "en": "No Git repo below this directory.",
        "de": "Kein Git-Repo unterhalb dieses Ordners.",
    },
    "filter_cleared": {
        "en": "Filter cleared — all repos visible again.",
        "de": "Filter aufgehoben — wieder alle Repos sichtbar.",
    },
    "filter_no_hit": {
        "en": "No repo matches “{q}”. Esc shows all again.",
        "de": "Kein Repo passt auf „{q}“. Esc zeigt wieder alle.",
    },
    "filter_active": {
        "en": "Filter “{q}”: {n} of {total} repos.",
        "de": "Filter „{q}“: {n} von {total} Repos.",
    },
    "hdr_filter_note": {"en": "filter “{q}”", "de": "Filter „{q}“"},
    "view_all": {"en": "All repositories", "de": "Alle Repos"},
    "view_changes": {
        "en": "Local changes / stashes / operations",
        "de": "Lokale Änderungen / Stashes / Vorgänge",
    },
    "view_incoming": {"en": "Incoming commits", "de": "Eingehende Commits"},
    "view_outgoing": {
        "en": "Outgoing commits / missing remote branches",
        "de": "Ausgehende Commits / fehlende Remote-Branches",
    },
    "view_access": {"en": "Access / inspection problems", "de": "Zugriffs- / Prüfprobleme"},
    "view_publish": {"en": "GitHub publication pending", "de": "GitHub-Veröffentlichung offen"},
    "view_short_all": {"en": "all", "de": "alle"},
    "view_short_changes": {"en": "changes", "de": "Änderungen"},
    "view_short_incoming": {"en": "incoming", "de": "eingehend"},
    "view_short_outgoing": {"en": "outgoing", "de": "ausgehend"},
    "view_short_access": {"en": "access", "de": "Zugriff"},
    "view_short_publish": {"en": "GitHub", "de": "GitHub"},
    "view_header": {
        "en": "{v} · {n}/{total} · {review} review · {hidden} hidden",
        "de": "{v} · {n}/{total} · {review} offen · {hidden} verdeckt",
    },
    "view_hidden": {"en": "{n} hidden", "de": "{n} verdeckt"},
    "view_title": {
        "en": "Work view · path filter stays unchanged",
        "de": "Arbeitsansicht · Pfadfilter bleibt erhalten",
    },
    "view_active": {"en": "view: {v}", "de": "Ansicht: {v}"},
    "view_empty": {
        "en": "No repo in this view. B choose view · / path filter · Esc reset",
        "de": "Kein Repo in dieser Ansicht. B Ansicht wählen · / Pfadfilter · Esc zurücksetzen",
    },
    "view_cli_empty": {
        "en": "Note: no repo matches the work view — nothing was checked.",
        "de": "Hinweis: Kein Repo passt zur Arbeitsansicht — es wurde nichts geprüft.",
    },
    "sync_clean": {"en": "sync clean", "de": "Sync sauber"},
    "sync_open": {"en": "sync needs attention", "de": "Sync prüfen"},
    "publication_pending": {
        "en": "GitHub publication pending",
        "de": "GitHub-Veröffentlichung offen",
    },
    "github_current": {"en": "GitHub ✓", "de": "GitHub ✓"},
    "github_different": {"en": "GitHub ≠", "de": "GitHub ≠"},
    "history_different": {"en": "History ≠", "de": "Historie ≠"},
    "selected_context_short": {
        "en": "{rel} [{branch}] · {remotes} · {actions}",
        "de": "{rel} [{branch}] · {remotes} · {actions}",
    },
    "info_publication_excludes": {
        "en": "Excluded from content comparison",
        "de": "Vom Inhaltsvergleich ausgenommen",
    },
    "info_content_error": {
        "en": "Content comparison failed",
        "de": "Inhaltsvergleich fehlgeschlagen",
    },
    "publication_excludes_invalid": {
        "en": "expected owner/repo keys and relative literal paths",
        "de": "owner/repo-Schlüssel und relative wörtliche Pfade erwartet",
    },
    "publication_target_ambiguous": {
        "en": "GitHub fetch target is not unique",
        "de": "GitHub-Fetch-Ziel ist nicht eindeutig",
    },
    "context_sync_clean": {"en": "Sync ✔", "de": "Sync ✔"},
    "context_sync_open": {"en": "Sync !", "de": "Sync !"},
    "context_publish": {"en": "G pending", "de": "G offen"},
    "info_sync_state": {"en": "Sync state", "de": "Sync-Stand"},
    "info_publication": {"en": "GitHub publication", "de": "GitHub-Veröffentlichung"},
    "worktrees_title": {"en": "Worktree family · {rel}", "de": "Worktree-Familie · {rel}"},
    "submodules_title": {"en": "Submodules · {rel}", "de": "Submodule · {rel}"},
    "worktrees_summary": {
        "en": "W {n} worktree(s), {outside} outside scan root",
        "de": "W {n} Worktrees, {outside} außerhalb der Scan-Wurzel",
    },
    "submodules_summary": {"en": "O {n} submodule(s)", "de": "O {n} Submodule"},
    "modules_review": {"en": "O {n} to review", "de": "O {n} prüfen"},
    "family_common": {"en": "Shared Git directory", "de": "Gemeinsames Git-Verzeichnis"},
    "info_family": {"en": "Worktrees", "de": "Worktrees"},
    "info_modules": {"en": "Submodules", "de": "Submodule"},
    "family_measured": {"en": "Registry measured", "de": "Registrierung gemessen"},
    "family_current": {"en": "selected worktree", "de": "gewählter Worktree"},
    "family_outside": {
        "en": "outside scan root; working state not inspected",
        "de": "außerhalb der Scan-Wurzel; Arbeitszustand nicht geprüft",
    },
    "family_unmeasured": {
        "en": "inside scan root; no repository measurement available",
        "de": "innerhalb der Scan-Wurzel; keine Repo-Messung vorhanden",
    },
    "family_missing": {"en": "working directory missing", "de": "Arbeitsverzeichnis fehlt"},
    "family_unknown_presence": {
        "en": "path availability unknown",
        "de": "Verfügbarkeit des Pfads unbekannt",
    },
    "family_bare": {"en": "bare repository", "de": "Bare-Repository"},
    "family_locked": {"en": "locked: {reason}", "de": "gesperrt: {reason}"},
    "family_prunable": {"en": "prunable: {reason}", "de": "bereinigbar: {reason}"},
    "family_unknown": {
        "en": "No worktree measurement available. N rereads the repository.",
        "de": "Keine Worktree-Messung vorhanden. N liest das Repo neu.",
    },
    "family_error": {
        "en": "Worktree inventory unavailable: {e}",
        "de": "Worktree-Inventar nicht lesbar: {e}",
    },
    "inspection_unavailable": {"en": "unavailable", "de": "nicht lesbar"},
    "submodule_error": {
        "en": "Submodule inventory unavailable: {e}",
        "de": "Submodule-Inventar nicht lesbar: {e}",
    },
    "submodule_unknown": {
        "en": "No submodule measurement available. N rereads the repository.",
        "de": "Keine Submodule-Messung vorhanden. N liest das Repo neu.",
    },
    "submodule_none": {
        "en": "No submodules in this repository.",
        "de": "Keine Submodule in diesem Repo.",
    },
    "submodule_note": {
        "en": "A parent commit records Gitlink references. Uncommitted files inside a module stay in that module. This view does not initialize, update or fetch modules.",
        "de": "Ein Commit im Eltern-Repo speichert Gitlink-Verweise. Uncommittete Dateien im Modul bleiben dort. Diese Ansicht initialisiert, aktualisiert oder fetcht keine Module.",
    },
    "submodule_head": {"en": "Parent HEAD", "de": "Eltern-HEAD"},
    "submodule_index": {"en": "Parent index", "de": "Eltern-Index"},
    "submodule_checkout": {"en": "Module checkout", "de": "Modul-Checkout"},
    "submodule_contents": {"en": "Module contents", "de": "Modul-Inhalt"},
    "submodule_not_recorded": {"en": "not recorded", "de": "nicht eingetragen"},
    "submodule_uninitialized": {"en": "not initialized", "de": "nicht initialisiert"},
    "submodule_replaced": {"en": "replaced by a file", "de": "durch Datei ersetzt"},
    "submodule_staged": {"en": "reference changed in index", "de": "Verweis im Index geändert"},
    "submodule_checkout_changed": {
        "en": "checkout differs from index",
        "de": "Checkout weicht vom Index ab",
    },
    "submodule_stages": {"en": "Index stages", "de": "Index-Stufen"},
    "submodule_only_contents": {
        "en": "Only module contents changed. Commit inside the module first; O shows details.",
        "de": "Nur Modul-Inhalte geändert. Zuerst im Modul committen; O zeigt die Details.",
    },
    "submodule_commit_unavailable": {
        "en": "The module reference cannot be committed from this state. O shows content and staging details.",
        "de": "Der Modul-Verweis lässt sich in diesem Zustand nicht committen. O zeigt Inhalts- und Staging-Details.",
    },
    "file_submodule": {"en": "submodule", "de": "Submodul"},
    "do_submodule_content": {
        "en": "(module contents; O details)",
        "de": "(Modul-Inhalt; O Details)",
    },
    "do_submodule_skip": {"en": "(module state; O details)", "de": "(Modul-Zustand; O Details)"},
    "do_commit_reference": {"en": "commit reference", "de": "Verweis committen"},
    "access_attention": {"en": "Inspect remote configuration", "de": "Remote-Konfiguration prüfen"},
    "selected_context": {
        "en": "Selected: {rel} [{branch}] · {state} · {actions} · {remotes}",
        "de": "Gewählt: {rel} [{branch}] · {state} · {actions} · {remotes}",
    },
    "filter_cli_no_hit": {
        "en": "Note: no repo matches the filter “{q}” — nothing was checked.",
        "de": "Hinweis: Kein Repo passt auf den Filter „{q}“ — es wurde nichts geprüft.",
    },
    # Der Rechnervergleich braucht dieselbe Angabe: Seine Ausgabe wird gelesen
    # und aufgehoben wie eine Liste, und ohne den Filter im Text hielte man
    # einen ausgeblendeten Bestand für Übereinstimmung.
    "diff_filter_note": {
        "en": "Filter “{q}”: comparing {n} of {total} repos here, {m} of {mt} on {h}.",
        "de": "Filter „{q}“: verglichen werden {n} von {total} Repos hier, {m} von {mt} auf {h}.",
    },
    # Repo-Zeile
    "clean_synced": {"en": "✔ clean & synced", "de": "✔ sauber & synchron"},
    "no_sync_remote": {"en": "no sync remote", "de": "kein Sync-Remote"},
    "branch_not_on": {"en": "branch '{b}' not on {r}", "de": "Branch '{b}' nicht auf {r}"},
    "detached": {"en": "detached HEAD", "de": "detached HEAD"},
    "error_prefix": {"en": "ERROR: {e}", "de": "FEHLER: {e}"},
    "conflict_n": {"en": "conflict:{n}", "de": "Konflikt:{n}"},
    # Detailzeilen
    "conflict_label": {"en": "C=conflict ", "de": "C=Konflikt "},
    "stash_row_hint": {"en": "(S browse)", "de": "(S öffnen)"},
    "no_changes": {"en": "(no changes)", "de": "(keine Änderungen)"},
    # Änderungen ansehen (A)
    "changes_title": {"en": "Changes · {rel}", "de": "Änderungen · {rel}"},
    "changes_modes": {
        "en": "1 all · 2 staged · 3 unstaged + new",
        "de": "1 gesamt · 2 Index · 3 übrig + neu",
    },
    "diff_mode_combined": {"en": "all changes", "de": "gesamt"},
    "diff_mode_staged": {"en": "staged", "de": "vorgemerkt"},
    "diff_mode_unstaged": {"en": "unstaged + new", "de": "übrig + neu"},
    "diff_mode_empty": {
        "en": "No changed files in this mode. Use 1/2/3 to switch.",
        "de": "Keine geänderten Dateien in dieser Ansicht. Mit 1/2/3 wechseln.",
    },
    "diff_title_mode": {"en": "Diff · {mode} · {p}", "de": "Diff · {mode} · {p}"},
    "cli_file_diff_options": {
        "en": "--file-diff cannot be combined with scans, fetches, comparisons, filters or list colors.",
        "de": "--file-diff lässt sich nicht mit Scans, Fetches, Vergleichen, Filtern oder Listenfarben verbinden.",
    },
    "cli_file_diff_mode": {
        "en": "--diff-mode requires --file-diff.",
        "de": "--diff-mode benötigt --file-diff.",
    },
    "cli_file_diff_path": {
        "en": "Use a relative Git path inside the repository root.",
        "de": "Einen relativen Git-Pfad innerhalb der Repo-Wurzel verwenden.",
    },
    "cli_file_diff_root": {
        "en": "The root argument must be the repository's working-tree root.",
        "de": "Das root-Argument muss die Arbeitsbaum-Wurzel des Repos sein.",
    },
    "changes_footer": {
        "en": " ↑/↓ or Tab select file · ⏎ show diff · Q/Esc back",
        "de": " ↑/↓ oder Tab Datei wählen · ⏎ Diff ansehen · Q/Esc zurück",
    },
    "changes_footer_short": {
        "en": " ↑↓/Tab file · ⏎ diff · Q/Esc back",
        "de": " ↑↓/Tab Datei · ⏎ Diff · Q/Esc zurück",
    },
    "no_changes_to_show": {
        "en": "Nothing changed in this repository.",
        "de": "In diesem Repo hat sich nichts geändert.",
    },
    "diff_empty": {
        "en": "(no differences in this mode)",
        "de": "(keine Unterschiede in dieser Ansicht)",
    },
    "diff_failed": {"en": "Diff for {p} failed: {e}", "de": "Diff für {p} fehlgeschlagen: {e}"},
    "diff_failed_exit": {
        "en": "Git diff failed (exit {c}, no error message).",
        "de": "Git-Diff fehlgeschlagen (Exit {c}, keine Fehlermeldung).",
    },
    # Footer
    "f1": {
        "en": " ↑↓←→ select · ⏎ cd/quit · / search · M layout · B work view · Tab log · Q quit",
        "de": " ↑↓←→ wählen · ⏎ cd/Exit · / Suche · M Layout · B Arbeitsansicht · Tab Log · Q Ende",
    },
    "f2": {
        "en": " {apps} · A changes · C commit · L pull · S stashes · I info · W worktrees · O modules · H help",
        "de": " {apps} · A Änderungen · C Commit · L Pull · S Stashes · I Info · W Worktrees · O Module · H Hilfe",
    },
    "f3": {
        "en": " N reread · R fetch all · U fetch one · X stop · P sync push · G GitHub · , settings",
        "de": " N neu lesen · R Fetch alle · U Fetch einzeln · X Stopp · P Sync-Push · G GitHub · , Einst.",
    },
    "f1_short": {
        "en": " ↑↓←→ · ⏎ cd · / find · M layout · B work · W/O · Tab log · Q",
        "de": " ↑↓←→ · ⏎ cd · / Suche · M Layout · B Ansicht · W/O · Tab · Q",
    },
    "f2_short": {
        "en": " {apps} · A diff · C commit · L pull · S stash · I info · H ?",
        "de": " {apps} · A Diff · C Commit · L Pull · S Stash · I Info · H ?",
    },
    "f3_short": {
        "en": " N read · R all · U fetch · X stop · P sync · G GitHub · , setup",
        "de": " N neu · R alle · U Fetch · X Stop · P Sync · G GitHub · , Setup",
    },
    "f1_tiny": {
        "en": " ↑↓ · ⏎ cd · B view · / find · Q",
        "de": " ↑↓ · ⏎ cd · B Ansicht · / Suche · Q",
    },
    "f2_tiny": {
        "en": " A diff · C commit · L pull · P/G push",
        "de": " A Diff · C Commit · L Pull · P/G Push",
    },
    "f3_tiny": {
        "en": " M layout · I info · W/O · H help",
        "de": " M Layout · I Info · W/O · H Hilfe",
    },
    "pull_choose": {
        "en": "Pull source · {rel} · local branch {b}",
        "de": "Pull-Quelle · {rel} · lokaler Branch {b}",
    },
    "pull_all": {
        "en": "Fetch all remotes, then choose one pull source",
        "de": "Alle Remotes abrufen, danach eine Pull-Quelle wählen",
    },
    "pull_choose_footer": {
        "en": " ↑/↓ select · ⏎ continue · Q/Esc cancel",
        "de": " ↑/↓ wählen · ⏎ weiter · Q/Esc abbrechen",
    },
    "pull_title": {"en": "Pull {r}/{b} → {rel}", "de": "Pull {r}/{b} → {rel}"},
    "pull_effect": {
        "en": "Fast-forward: {n} incoming commit(s). Upstream stays unchanged.",
        "de": "Fast-Forward: {n} eingehende Commit(s). Der Upstream bleibt erhalten.",
    },
    "pull_caution": {
        "en": "Do not edit or switch this repository in another program during the pull.",
        "de": "Während des Pulls dieses Repo nicht in einem anderen Programm bearbeiten oder wechseln.",
    },
    "pull_confirm": {
        "en": "Apply this fast-forward? Type Y then ⏎; anything else cancels.",
        "de": "Diesen Fast-Forward anwenden? J tippen, dann ⏎; alles andere bricht ab.",
    },
    "pull_done": {"en": "Pulled {r}/{b}: {n} commit(s).", "de": "Pull von {r}/{b}: {n} Commit(s)."},
    "pull_nothing": {
        "en": "No incoming commits from {r}.",
        "de": "Keine eingehenden Commits von {r}.",
    },
    "pull_operation": {
        "en": "A Git operation is already in progress; finish it before pulling.",
        "de": "Ein Git-Vorgang läuft bereits; vor dem Pull abschließen.",
    },
    "pull_changed": {
        "en": "Repository or pull source changed after approval; review and retry.",
        "de": "Repo oder Pull-Quelle haben sich nach der Freigabe geändert; prüfen und erneut starten.",
    },
    "pull_failed": {
        "en": "Pull failed (exit {code}): {e}",
        "de": "Pull fehlgeschlagen (Exit {code}): {e}",
    },
    "pull_local_collision": {
        "en": "Pull stopped: incoming files would overwrite local untracked or ignored files. Move those files before retrying.",
        "de": "Pull gestoppt: Eingehende Dateien würden lokale unversionierte oder ignorierte Dateien überschreiben. Diese Dateien vor dem nächsten Versuch verschieben.",
    },
    "pull_unknown": {
        "en": "Pull outcome is unclear; repository refreshed. Inspect it before retrying.",
        "de": "Pull-Ausgang unklar; Repo neu eingelesen. Vor erneutem Versuch prüfen.",
    },
    "pull_no_remotes": {"en": "No remotes configured.", "de": "Keine Remotes konfiguriert."},
    "pull_fetch_failures": {
        "en": "Some remotes could not be fetched; no pull applied: {r}",
        "de": "Einige Remotes konnten nicht abgerufen werden; kein Pull angewendet: {r}",
    },
    # Hintergrund-Fetch (Taste R)
    "scan_started": {
        "en": "Fetching in the background — the list stays usable.",
        "de": "Fetch läuft im Hintergrund — die Liste bleibt bedienbar.",
    },
    "scan_already_running": {
        "en": "A background fetch is already running.",
        "de": "Ein Hintergrund-Fetch läuft bereits.",
    },
    "scan_progress": {"en": "fetching {done}/{total}", "de": "fetche {done}/{total}"},
    "scan_incomplete": {
        "en": "Repository scan incomplete. Cannot read directory {p}: {e}",
        "de": "Repo-Suche unvollständig. Ordner nicht lesbar: {p}: {e}",
    },
    "scan_incomplete_short": {"en": "Scan incomplete", "de": "Suche unvollständig"},
    "scan_no_inventory": {
        "en": "No complete repository list available.",
        "de": "Keine vollständige Repo-Liste verfügbar.",
    },
    "scan_done": {
        "en": "Fetch finished — {n} repos read again.",
        "de": "Fetch fertig — {n} Repos neu eingelesen.",
    },
    "scan_failed": {
        "en": "Background fetch stopped: {e}",
        "de": "Hintergrund-Fetch abgebrochen: {e}",
    },
    "scan_stopped": {
        "en": "Background fetch stopped; completed results retained.",
        "de": "Hintergrund-Fetch gestoppt; fertige Ergebnisse erhalten.",
    },
    "scan_not_running": {
        "en": "No background fetch is running.",
        "de": "Kein Hintergrund-Fetch läuft.",
    },
    "local_refreshed": {
        "en": "{rel}: local state read again; no fetch.",
        "de": "{rel}: lokalen Stand neu gelesen; kein Fetch.",
    },
    "fetch_one_title": {"en": "Fetch remote · {rel} · {b}", "de": "Remote abrufen · {rel} · {b}"},
    "fetch_one_done": {
        "en": "{r}: fetched; local state read again.",
        "de": "{r}: abgerufen; lokalen Stand neu gelesen.",
    },
    "age_unknown": {"en": "unknown", "de": "unbekannt"},
    "age_clock": {"en": "clock changed", "de": "Uhr geändert"},
    "measurement_summary": {
        "en": "Local: {local} · Successful fetch: {remote} · I details",
        "de": "Lokal: {local} · Erfolgreicher Fetch: {remote} · I Details",
    },
    "info_measured": {"en": "Local measurement", "de": "Lokale Messung"},
    "info_fetched": {"en": "Successful fetch", "de": "Erfolgreicher Fetch"},
    # Einstellungen (Taste ,)
    "set_title": {"en": "Settings · {p}", "de": "Einstellungen · {p}"},
    "set_footer": {
        "en": " ↑/↓ select · ⏎ change · Q/Esc back",
        "de": " ↑/↓ wählen · ⏎ ändern · Q/Esc zurück",
    },
    "set_prompt": {"en": "{name}: ", "de": "{name}: "},
    "set_locked_head": {
        "en": "Only in the file — they decide where gmf writes or what it starts:",
        "de": "Nur in der Datei — sie entscheiden, wohin gmf schreibt oder was es startet:",
    },
    "set_value_none": {"en": "(none)", "de": "(keine)"},
    "set_not_saved": {
        "en": "session only — nothing is saved",
        "de": "nur für diese Sitzung — es wird nichts gespeichert",
    },
    "set_not_saved_hint": {
        "en": "No config file: a change applies to this session only.",
        "de": "Keine Konfigurationsdatei: Eine Änderung gilt nur für diese Sitzung.",
    },
    "set_demo_not_saved": {
        "en": "demo mode — nothing is saved",
        "de": "Demo-Modus — es wird nichts gespeichert",
    },
    "set_demo_not_saved_hint": {
        "en": "Demo mode: a change applies to this session only.",
        "de": "Demo-Modus: Eine Änderung gilt nur für diese Sitzung.",
    },
    "set_saved": {"en": "Saved.", "de": "Gespeichert."},
    "set_saved_rescan": {
        "en": "Saved — R reads again with the new list.",
        "de": "Gespeichert — R liest mit der neuen Liste neu ein.",
    },
    "set_save_failed": {
        "en": "Applied for this session, but saving failed: {e}",
        "de": "Für diese Sitzung übernommen, aber das Speichern schlug fehl: {e}",
    },
    "set_err_choice": {
        "en": "Please enter one of: {opts}",
        "de": "Bitte eines davon eingeben: {opts}",
    },
    "set_err_number": {
        "en": "Please enter a whole number.",
        "de": "Bitte eine ganze Zahl eingeben.",
    },
    "set_err_range": {
        "en": "Please enter a number between {lo} and {hi}.",
        "de": "Bitte eine Zahl zwischen {lo} und {hi} eingeben.",
    },
    "set_err_dirname": {
        "en": "“{n}” is a folder name, not a path — a “/” can never match.",
        "de": "„{n}“ ist ein Ordnername, kein Pfad — ein „/“ kann nie zutreffen.",
    },
    "set_lang": {"en": "Language", "de": "Sprache"},
    "set_lang_hint": {
        "en": "auto follows $LC_ALL / $LANG",
        "de": "auto folgt $LC_ALL / $LANG",
    },
    "set_compact_from": {"en": "Compact view from", "de": "Kompaktansicht ab"},
    "set_compact_from_hint": {
        "en": "above this count gmf starts compact; M switches anytime",
        "de": "darüber startet gmf kompakt; M schaltet jederzeit um",
    },
    "set_git_timeout": {"en": "Git timeout (s)", "de": "Git-Timeout (s)"},
    "set_git_timeout_hint": {"en": "per single git call", "de": "je einzelnem Git-Aufruf"},
    "set_fetch_timeout": {"en": "Fetch timeout (s)", "de": "Fetch-Timeout (s)"},
    "set_fetch_timeout_hint": {
        "en": "per fetch — the network is slower",
        "de": "je Fetch — das Netz ist langsamer",
    },
    "set_commit_timeout": {"en": "Commit timeout (s)", "de": "Commit-Timeout (s)"},
    "set_commit_timeout_hint": {
        "en": "the pre-commit hook often needs minutes",
        "de": "der pre-commit-Hook braucht oft Minuten",
    },
    "set_diff_timeout": {"en": "Diff timeout (s)", "de": "Diff-Timeout (s)"},
    "set_diff_timeout_hint": {
        "en": "whole --diff run over ssh",
        "de": "ganzer --diff-Lauf über ssh",
    },
    "set_skip_dirs": {"en": "Skip folders", "de": "Ordner überspringen"},
    "set_skip_dirs_hint": {
        "en": "names, comma-separated; the scan skips them",
        "de": "Namen, mit Komma getrennt; der Scan lässt sie aus",
    },
    # Kompakte Ansicht und Protokollbereich
    "compact_more": {"en": "columns {a}-{b}/{n}", "de": "Spalten {a}-{b}/{n}"},
    "log_pane_title": {"en": " Commands", "de": " Befehle"},
    "log_pane_hint": {"en": "  (Tab to scroll)", "de": "  (Tab zum Scrollen)"},
    "log_pane_focus": {
        "en": "  ↑/↓ scroll · Tab back to the list",
        "de": "  ↑/↓ scrollen · Tab zurück zur Liste",
    },
    "yesno": {"en": "  (Y/N)", "de": "  (J/N)"},
    # Rot hervorgehobene Ja-Taste in den beiden Rückfragen (draw_question);
    # muss wörtlich in "yesno" bzw. "github_confirm" vorkommen.
    "yes_key": {"en": "Y", "de": "J"},
    "yes_accent": {"en": "Y ⏎ = yes", "de": "J ⏎ = ja"},
    "cancelled": {"en": "Cancelled.", "de": "Abgebrochen."},
    # Apps
    "app_not_found": {
        "en": "App not found: {p} (edit config.json)",
        "de": "App nicht gefunden: {p} (config.json anpassen)",
    },
    "app_starting": {"en": "Started {name}: {rel}", "de": "{name} gestartet: {rel}"},
    "app_opened": {"en": "Opened {name}: {rel}", "de": "{name} geöffnet: {rel}"},
    "app_diagnostics_failed": {
        "en": "Launcher diagnostics unavailable: {e}",
        "de": "Starterdiagnose nicht verfügbar: {e}",
    },
    "app_open_timeout": {
        "en": "Could not confirm {name} opened within {s}s.",
        "de": "Der Start von {name} ist nach {s} s noch unbestätigt.",
    },
    "app_open_failed": {
        "en": "Failed to open {name}: {e}",
        "de": "{name} öffnen fehlgeschlagen: {e}",
    },
    "app_mac_only": {
        "en": "Configured app shortcuts require macOS or a Linux desktop session.",
        "de": "Konfigurierte App-Tasten benötigen macOS oder eine Linux-Desktopsitzung.",
    },
    "app_no_desktop": {
        "en": "No Linux desktop session found. Open gmf in a desktop terminal.",
        "de": "Keine Linux-Desktopsitzung gefunden. gmf in einem Desktop-Terminal öffnen.",
    },
    "app_over_ssh": {
        "en": "This is an SSH session — {name} can only open in your local desktop session.",
        "de": "Das ist eine SSH-Sitzung — {name} öffnet nur in deiner lokalen Desktopsitzung.",
    },
    "cd_hint": {
        "en": "(Tip: install the `gmf` shell wrapper from gmf.zsh, "
        "then you land there automatically.)",
        "de": "(Tipp: Shell-Wrapper `gmf` aus gmf.zsh installieren, "
        "dann landet man automatisch dort.)",
    },
    "linux_shell_help": {
        "en": "target shell; auto uses $SHELL",
        "de": "Ziel-Shell; auto verwendet $SHELL",
    },
    "linux_check_help": {
        "en": "check dependencies and run self-tests without installing",
        "de": "Abhängigkeiten und Selbsttests prüfen, ohne zu installieren",
    },
    "linux_only": {
        "en": "This installer requires Linux. Use install.sh on macOS.",
        "de": "Dieser Installer benötigt Linux. Unter macOS install.sh verwenden.",
    },
    "linux_shell": {
        "en": "Choose bash, fish or zsh with --shell.",
        "de": "Mit --shell bash, fish oder zsh wählen.",
    },
    "linux_absolute": {
        "en": "Installation paths must be absolute.",
        "de": "Installationspfade müssen absolut sein.",
    },
    "linux_dependencies": {
        "en": "Requires Python 3.9+ with curses, Git 2.36+ and {shell}.",
        "de": "Benötigt Python 3.9+ mit curses, Git 2.36+ und {shell}.",
    },
    "install_unclosed_substitution": {
        "en": "Unclosed shell substitution in startup file. Registration refused.",
        "de": "Nicht abgeschlossene Ersetzung in der Startdatei. Registrierung abgelehnt.",
    },
    "linux_complex_rc": {
        "en": "Startup file contains << syntax; automatic registration refused. Keep it unchanged and configure the wrapper manually.",
        "de": "Startdatei enthält <<-Syntax; automatische Registrierung abgelehnt. Unverändert lassen und den Wrapper von Hand einrichten.",
    },
    "linux_syntax": {
        "en": "Invalid or incomplete {shell} startup file/wrapper; nothing registered.",
        "de": "Ungültige oder unvollständige {shell}-Startdatei/Wrapper; nichts registriert.",
    },
    "linux_file_conflict": {
        "en": "Existing, linked or changed file protected: {p}",
        "de": "Vorhandene, verlinkte oder geänderte Datei geschützt: {p}",
    },
    "linux_registration_conflict": {
        "en": "Existing gmf definition or damaged registration; resolve it manually first.",
        "de": "Vorhandene gmf-Definition oder beschädigte Registrierung; zuerst von Hand klären.",
    },
    "linux_testing": {
        "en": "Running self-tests before installation ...",
        "de": "Selbsttests vor der Installation laufen ...",
    },
    "linux_tests_failed": {
        "en": "Self-tests failed; not installing.",
        "de": "Selbsttests fehlgeschlagen; keine Installation.",
    },
    "linux_activate": {
        "en": "Open a new terminal, or run: {command}",
        "de": "Neues Terminal öffnen oder ausführen: {command}",
    },
    "linux_failed": {"en": "Installation failed: {e}", "de": "Installation fehlgeschlagen: {e}"},
    # Stash
    "stash_title": {"en": "Stashes · {rel}", "de": "Stashes · {rel}"},
    "stash_keys": {
        "en": "↑↓ select · →/← expand/collapse · A apply · P pop · D delete · * all/one · Q back",
        "de": "↑↓ wählen · →/← auf/zu · A Apply · P Pop · D löschen · * alle/einzeln · Q zurück",
    },
    "stash_scope": {"en": "Scope: {scope}", "de": "Ziel: {scope}"},
    "stash_all": {"en": "ALL stashes", "de": "ALLE Stashes"},
    "stash_apply": {"en": "Apply (keep stash)", "de": "Apply (Stash behalten)"},
    "stash_pop": {"en": "Pop (apply, then delete)", "de": "Pop (anwenden, dann löschen)"},
    "stash_drop": {"en": "Delete stash permanently", "de": "Stash endgültig löschen"},
    "stash_worktree": {"en": "Working tree", "de": "Arbeitsbaum"},
    "stash_index": {"en": "Staged changes", "de": "Vorgemerkte Änderungen"},
    "stash_untracked": {
        "en": "Untracked / ignored file",
        "de": "Unversionierte / ignorierte Datei",
    },
    "stash_guard": {
        "en": "Stash list or target changed. Reopen the view and review again.",
        "de": "Stash-Liste oder Ziel geändert. Ansicht neu öffnen und erneut prüfen.",
    },
    "stash_clean": {
        "en": "Apply/pop requires a clean index and working tree, without an ongoing Git operation.",
        "de": "Apply/Pop braucht einen sauberen Index und Arbeitsbaum ohne laufenden Git-Vorgang.",
    },
    "stash_warning": {
        "en": "Close other Git operations/editors for this repo. Git cannot atomically protect the target or stash numbering against parallel changes.",
        "de": "Andere Git-Aktionen/Editoren für dieses Repo schließen. Git kann Ziel und Stash-Nummern nicht atomar gegen parallele Änderungen schützen.",
    },
    "stash_order": {
        "en": "Apply keeps stashes; pop deletes each only after success. Stop at first error/conflict; earlier successes remain. No automatic rollback.",
        "de": "Apply behält Stashes; Pop löscht jeden erst nach Erfolg. Stopp beim ersten Fehler/Konflikt; vorherige Erfolge bleiben. Kein automatisches Zurücksetzen.",
    },
    "stash_delete_warning": {
        "en": "Deletion removes these stash entries, including their saved files. There is no undo in gmf.",
        "de": "Löschen entfernt diese Stash-Einträge samt gespeicherten Dateien. In gmf gibt es kein Rückgängig.",
    },
    "stash_question": {"en": "{yes} · {action} × {n}? ", "de": "{yes} · {action} × {n}? "},
    "stash_done": {
        "en": "{action}: {n} stash(es) completed.",
        "de": "{action}: {n} Stash(es) erledigt.",
    },
    "stash_stopped": {
        "en": "Stopped after {n} completed stash(es): {e}",
        "de": "Nach {n} erledigten Stash(es) gestoppt: {e}",
    },
    "stash_apply_failed": {
        "en": "Apply failed; the stash was kept. Files may already be changed; inspect conflicts before continuing.",
        "de": "Anwenden fehlgeschlagen; der Stash bleibt erhalten. Dateien können bereits geändert sein; vor dem Fortsetzen Konflikte prüfen.",
    },
    "stash_index_failed": {
        "en": "Saved staging could not be restored; the stash was kept. Inspect file contents and staging before continuing.",
        "de": "Gespeicherte Vormerkung nicht wiederhergestellt; der Stash bleibt erhalten. Vor dem Fortsetzen Dateiinhalte und Vormerkung prüfen.",
    },
    "stash_batch_hint": {
        "en": "Batch: if a stash restores staged changes, review and commit them before applying the next stash.",
        "de": "Sammelaktion: Stellt ein Stash vorgemerkte Änderungen wieder her, diese vor dem nächsten Stash prüfen und committen.",
    },
    "stash_batch_staged": {
        "en": "An earlier stash restored staged changes. Stopped before applying the next stash to preserve that staging; remaining stashes were kept. Review and commit the restored changes before continuing.",
        "de": "Ein früherer Stash hat vorgemerkte Änderungen wiederhergestellt. Vor dem nächsten Stash gestoppt, damit diese Vormerkung erhalten bleibt; übrige Stashes behalten. Wiederhergestellte Änderungen vor dem Fortsetzen prüfen und committen.",
    },
    "stash_unknown": {
        "en": "Result uncertain; no further action. Inspect files and stash list before retrying.",
        "de": "Ergebnis unklar; keine weitere Aktion. Vor erneutem Versuch Dateien und Stash-Liste prüfen.",
    },
    "stash_applied_kept": {
        "en": "Applied, but deletion was not confirmed; stash kept where still present. Do not apply again without checking.",
        "de": "Angewendet, aber Löschen nicht bestätigt; Stash soweit vorhanden behalten. Vor erneutem Anwenden prüfen.",
    },
    "stash_cli_options": {
        "en": "--stashes is read-only and only accepts a repository root, --json and --lang.",
        "de": "--stashes ist rein lesend und erlaubt nur einen Repo-Ordner, --json und --lang.",
    },
    "no_stash": {"en": "No stash in this repo.", "de": "Kein Stash in diesem Repo."},
    "stash_preview_failed": {
        "en": "Stash preview failed: {e}",
        "de": "Stash-Vorschau fehlgeschlagen: {e}",
    },
    "stash_preview_empty": {
        "en": "(stash exists, but Git produced no displayable patch)",
        "de": "(Stash vorhanden, aber Git erzeugte keinen darstellbaren Patch)",
    },
    # Pager
    "pager_footer": {
        "en": " ↑/↓ scroll · Q/Esc close · line {a}-{b} / {n}",
        "de": " ↑/↓ scrollen · Q/Esc schließen · Zeile {a}-{b} / {n}",
    },
    "pager_footer_confirm": {
        "en": " ↑/↓ scroll · Esc cancel · line {a}-{b} / {n}",
        "de": " ↑/↓ scrollen · Esc abbrechen · Zeile {a}-{b} / {n}",
    },
    # Commit-Hilfe
    "commit_title": {
        "en": "Commit helper · {rel} — {n}/{total} selected, review then ⏎",
        "de": "Commit-Hilfe · {rel} — {n}/{total} gewählt, prüfen, dann ⏎",
    },
    "do_commit": {"en": "✔ commit", "de": "✔ committen"},
    "do_skip": {"en": "✘ skip", "de": "✘ auslassen"},
    "do_nothing_vs_head": {
        "en": "— staged then deleted: nothing to commit",
        "de": "— gestaget und gelöscht: nichts zu committen",
    },
    "do_embedded_repo": {
        "en": "— foreign repository: use the terminal",
        "de": "— fremdes Repo: im Terminal erledigen",
    },
    "commit_footer": {
        "en": " ␣ commit on/off · G suggestions · A all · N none · ⏎ next · Esc cancel",
        "de": (" ␣ committen an/aus · G Vorschläge · A alle · N keine · ⏎ weiter · Esc abbrechen"),
    },
    # Vorschlaege fuer die Dateiauswahl (Taste G in der Commit-Hilfe)
    "group_title": {
        "en": "Suggestions — pick one, it replaces the current selection",
        "de": "Vorschläge — einer davon ersetzt die aktuelle Auswahl",
    },
    "group_footer": {
        "en": " ↑/↓ select · ⏎ take it · Q/Esc back",
        "de": " ↑/↓ wählen · ⏎ übernehmen · Q/Esc zurück",
    },
    "group_none": {
        "en": "No sensible subset here — the changes do not fall apart.",
        "de": "Keine sinnvolle Teilmenge — die Änderungen zerfallen nicht.",
    },
    "group_code": {"en": "{what} ({n})", "de": "{what} ({n})"},
    "group_code_M": {"en": "changed files", "de": "geänderte Dateien"},
    "group_code_U": {"en": "new files", "de": "neue Dateien"},
    "group_code_D": {"en": "deleted files", "de": "gelöschte Dateien"},
    "group_code_C": {"en": "conflicted files", "de": "Dateien mit Konflikt"},
    # Platzhalter heisst NICHT "key": t(key, **kw) hat selbst einen Parameter
    # dieses Namens, und der Aufruf schluege mit "multiple values" fehl.
    "group_dir": {"en": "folder {name}/ ({n})", "de": "Ordner {name}/ ({n})"},
    "group_ext": {"en": "type {name} ({n})", "de": "Typ {name} ({n})"},
    "group_with_rename": {"en": "+ rename partner", "de": "+ Rename-Partner"},
    "group_applied": {"en": "Selection is now: {g}", "de": "Auswahl ist jetzt: {g}"},
    "commit_cancelled": {"en": "Commit helper cancelled.", "de": "Commit-Hilfe abgebrochen."},
    "nothing_selected": {"en": "Nothing selected.", "de": "Nichts ausgewählt."},
    "commit_in": {"en": "Commit in {rel}", "de": "Commit in {rel}"},
    "to_commit_n": {"en": "To commit: {n} file(s)", "de": "Zu committen: {n} Datei(en)"},
    "recent_msgs": {
        "en": "Recent commit messages (style reference):",
        "de": "Letzte Commit-Messages (Stil-Vorlage):",
    },
    "commit_msg_prompt": {"en": "Commit message: ", "de": "Commit-Message: "},
    "empty_msg": {"en": "Empty message — cancelled.", "de": "Leere Message — abgebrochen."},
    "commit_failed": {"en": "Commit failed: {e}", "de": "Commit fehlgeschlagen: {e}"},
    "commit_exists_index_failed": {
        "en": "Commit {oid} exists, but the real index was not updated — inspect git status before continuing.",
        "de": "Commit {oid} ist vorhanden, aber der echte Index wurde nicht übernommen — vor dem Weiterarbeiten git status prüfen.",
    },
    "commit_outcome_unknown": {
        "en": "The commit outcome could not be verified — a commit may exist; inspect git log and git status before continuing.",
        "de": "Der Commit-Ausgang konnte nicht sicher geprüft werden — ein Commit kann vorhanden sein; vor dem Weiterarbeiten git log und git status prüfen.",
    },
    # Ein Commit läuft nicht immer sofort durch: der pre-commit-Hook des Repos kann
    # Linter oder Tests starten. Ohne diese Zeile sähe die TUI so lange tot aus.
    "commit_running": {
        "en": "Committing … a pre-commit hook may run (up to {s}s).",
        "de": "Committe … ein pre-commit-Hook kann laufen (bis zu {s}s).",
    },
    "commit_timeout_none": {
        "en": "Commit cancelled after {s}s — nothing was committed. Raise commit_timeout "
        "in the config file if the hook needs longer.",
        "de": "Commit nach {s}s abgebrochen — es wurde nichts committet. Bei Bedarf "
        "commit_timeout in der config.json erhöhen.",
    },
    "commit_timeout_done": {
        "en": "Commit cancelled after {s}s, but the commit exists — check git log.",
        "de": "Commit nach {s}s abgebrochen, aber der Commit ist da — git log prüfen.",
    },
    "commit_conflicts": {
        "en": "Commit helper is blocked while merge conflicts exist.",
        "de": "Die Commit-Hilfe ist gesperrt, solange Merge-Konflikte bestehen.",
    },
    "commit_operation": {
        "en": "Commit helper is blocked while a merge, rebase, cherry-pick, or revert is active.",
        "de": "Die Commit-Hilfe ist während Merge, Rebase, Cherry-Pick oder Revert gesperrt.",
    },
    "commit_detached": {
        "en": "Commit helper is blocked on a detached HEAD; switch to a branch first.",
        "de": "Die Commit-Hilfe ist bei detached HEAD gesperrt; zuerst auf einen Branch wechseln.",
    },
    # Der Rückgängig-Befehl steht bewusst in der Meldung: Wer gerade committet hat,
    # soll nicht suchen müssen, wie er es zurücknimmt.
    "committed_in": {
        "en": "Committed in {rel}. Undo: {undo}",
        "de": "Committet in {rel}. Rückgängig: {undo}",
    },
    "push_outcome_unknown": {
        "en": "Push outcome is unknown (Git exit code {code}); fetch/check the remote before retrying.",
        "de": "Push-Ausgang unklar (Git-Exit-Code {code}); vor dem Wiederholen Remote fetchen/prüfen.",
    },
    "push_io_unknown": {
        "en": "Push outcome is unknown; the process result could not be read — fetch/check the remote before retrying.",
        "de": "Push-Ausgang unklar; das Prozessergebnis konnte nicht gelesen werden — vor dem Wiederholen Remote fetchen/prüfen.",
    },
    "push_tracking_changed": {
        "en": "Push succeeded, but the local tracking ref changed concurrently; reload before another push.",
        "de": "Push erfolgreich, aber der lokale Tracking-Ref änderte sich parallel; vor einem weiteren Push neu laden.",
    },
    "push_config_changed": {
        "en": "Push succeeded, but the remote configuration changed meanwhile; the tracking ref was left as it was — reload before another push.",
        "de": "Push erfolgreich, aber die Remote-Konfiguration änderte sich inzwischen; der Tracking-Ref blieb, wie er war — vor einem weiteren Push neu laden.",
    },
    "push_tracking_unknown": {
        "en": "Push succeeded, but whether the local tracking ref was updated is unknown; reload before another push.",
        "de": "Push erfolgreich, aber ob der lokale Tracking-Ref nachgezogen wurde, ist unklar; vor einem weiteren Push neu laden.",
    },
    "nothing_to_commit": {
        "en": "Nothing to commit in this repo.",
        "de": "Nichts zu committen in diesem Repo.",
    },
    # Sichere Push-Hilfe
    "no_sync_for_action": {
        "en": "No sync remote is configured for this repository.",
        "de": "Für dieses Repo ist kein Sync-Remote konfiguriert.",
    },
    "public_simple_block": {
        "en": "The sync remote is public. Use G for the guarded GitHub preview.",
        "de": "Der Sync-Remote ist öffentlich. Nutze G für die geschützte GitHub-Vorschau.",
    },
    "transfer_fetch_failed": {
        "en": "Fetch from {r} failed (Git exit code {code}).",
        "de": "Fetch von {r} fehlgeschlagen (Git-Exit-Code {code}).",
    },
    "fetch_outcome_unknown": {
        "en": "Fetch outcome for {r} is unknown; its tracking ref may have changed — reload before retrying.",
        "de": "Fetch-Ausgang für {r} unklar; sein Tracking-Ref kann geändert sein — vor dem Wiederholen neu laden.",
    },
    # Kurz halten: diese Meldung erscheint auch als Badge in der Repo-Zeile und
    # wird dort auf die Terminalbreite abgeschnitten. Die Langfassung steht im README.
    "transfer_auth_missing": {
        "en": "{r} needs a login (no credential helper or SSH key).",
        "de": "{r} braucht einen Login (kein Credential-Helper/SSH-Key).",
    },
    "transfer_inspect_failed": {
        "en": "Git could not inspect the branch safely; no transfer was attempted.",
        "de": "Git konnte den Branch nicht sicher prüfen; es wurde nichts übertragen.",
    },
    "remote_url_mismatch": {
        "en": "{r} has multiple or differing fetch/push targets; transfer is blocked.",
        "de": "{r} hat mehrere oder abweichende Fetch-/Push-Ziele; Transfer ist gesperrt.",
    },
    "transfer_changed": {
        "en": "Branch, files, index, remote, or target changed after approval; review again.",
        "de": "Branch, Dateien, Index, Remote oder Ziel änderten sich nach der Freigabe; erneut prüfen.",
    },
    "transfer_dirty": {
        "en": "Working tree is not clean — commit, ignore, or stash first.",
        "de": "Arbeitsbaum ist nicht sauber — erst committen, ignorieren oder stashen.",
    },
    "transfer_unsafe_transport": {
        "en": (
            "Transfer blocked: this repository's own config sets {k}. That can "
            "send the push somewhere other than the checked address; move it to "
            "your global Git config."
        ),
        "de": (
            "Übertragung gesperrt: Die Config dieses Repos setzt {k}. Damit kann "
            "der Push woanders landen als bei der geprüften Adresse; gehört in "
            "die globale Git-Config."
        ),
    },
    "transfer_detached": {
        "en": "Detached HEAD — use the terminal for this special case.",
        "de": "Detached HEAD — diesen Sonderfall im Terminal bearbeiten.",
    },
    "transfer_missing": {
        "en": "Branch '{b}' does not exist on {r}; creating remote branches is blocked here.",
        "de": "Branch '{b}' existiert nicht auf {r}; neue Remote-Branches sind hier gesperrt.",
    },
    "transfer_divergent": {
        "en": "Local and {r} have diverged ({a} ahead, {b} behind); no automatic reconciliation.",
        "de": "Lokal und {r} sind divergiert ({a} voraus, {b} zurück); kein automatischer Abgleich.",
    },
    "transfer_behind": {
        "en": "Local branch is {n} commit(s) behind {r}; pull first.",
        "de": "Der lokale Branch ist {n} Commit(s) hinter {r}; zuerst pullen.",
    },
    "nothing_to_push": {"en": "Nothing to push to {r}.", "de": "Nichts zu {r} zu pushen."},
    "confirm_sync_push": {
        "en": "Push {n} commit(s) to the private sync remote {r}?",
        "de": "{n} Commit(s) zum privaten Sync-Remote {r} pushen?",
    },
    "sync_pushed": {
        "en": "Pushed current branch to {r} (no tags).",
        "de": "Aktuellen Branch zu {r} gepusht (keine Tags).",
    },
    "no_github": {
        "en": "No GitHub remote in this repository.",
        "de": "Dieses Repo hat keinen GitHub-Remote.",
    },
    "many_github": {
        "en": "Several GitHub remotes ({names}); use the terminal to choose deliberately.",
        "de": "Mehrere GitHub-Remotes ({names}); bitte im Terminal bewusst auswählen.",
    },
    "github_preview": {
        "en": "GitHub push preview · {rel} → {r}/{b}",
        "de": "GitHub-Push-Vorschau · {rel} → {r}/{b}",
    },
    "github_confirm": {
        "en": "Publish this branch to {r}? Y ⏎ = yes, anything else cancels: ",
        "de": "Diesen Branch zu {r} veröffentlichen? J ⏎ = ja, sonst Abbruch: ",
    },
    "github_cancelled": {
        "en": "GitHub push cancelled — nothing was published.",
        "de": "GitHub-Push abgebrochen — nichts wurde veröffentlicht.",
    },
    "github_pushed": {
        "en": "Published current branch to {r}; no tags were sent.",
        "de": "Aktuellen Branch zu {r} veröffentlicht; keine Tags übertragen.",
    },
    "github_changed": {
        "en": "Remote or outgoing files changed after the preview; review again.",
        "de": "Remote oder ausgehende Dateien änderten sich nach der Vorschau; bitte erneut prüfen.",
    },
    "preview_branch_only": {
        "en": "Branch only: approved OID + target lease, no tags or new remote branch.",
        "de": "Nur Branch: freigegebene OID + Ziel-Lease, keine Tags/neuen Remote-Branches.",
    },
    "preview_privacy": {
        "en": "Review every outgoing commit and file name; this is not an automatic privacy approval.",
        "de": "Jeden ausgehenden Commit und Dateinamen prüfen; dies ist keine automatische Privacy-Freigabe.",
    },
    "outgoing_commits": {"en": "Outgoing commits:", "de": "Ausgehende Commits:"},
    "changed_files": {"en": "Changed files:", "de": "Geänderte Dateien:"},
    "none_label": {"en": "(none)", "de": "(keine)"},
    "git_help_title": {
        "en": "Safe Git actions & command log",
        "de": "Sichere Git-Aktionen & Befehlsprotokoll",
    },
    "git_help_body": {
        "en": "W  Read the selected repository's worktree family. External paths stay unscanned.\n"
        "O  Read submodule references and contents; no initialization, update or fetch.\n\n"
        "B  Choose a work view; / adds a path filter, M changes the layout.\n"
        "N  Reread the selected repo locally. U fetches one chosen remote.\n"
        "X  Stop the background scan and retain completed results.\n\n"
        "P  Push only the current branch to the private sync remote.\n"
        "   Requires a clean tree, fetches first, and rejects behind/divergent history.\n\n"
        "G  Guarded GitHub push. Shows outgoing commits and file names first.\n"
        "   Confirm with Y ⏎ in that preview; pins source and target OIDs, sends no tags.\n"
        "   New or unrelated GitHub branches remain terminal-only special cases.\n\n"
        "L  Choose a remote, or fetch all first and then choose a pull source.\n"
        "   Preview incoming commits/files, confirm with Y ⏎; clean tree, fast-forward only.\n"
        "   Keep other programs from editing/checking out this repo during the pull.\n\n"
        "R  Fetches each safe remote separately; working trees stay unchanged.\n\n"
        "I  Repository, remote and branch details. T tests the selected remote.\n"
        "   X removes it after a warning: its tracking refs and reflogs are gone for good.\n\n"
        "A  Shows every changed file and its diff without modifying the repository.\n"
        "   Discarding or unstaging remains an explicit terminal operation.\n\n"
        "S  Browse all stashes by file; arrows expand/collapse.\n"
        "   A applies, P pops, D deletes; * switches selected/all. Confirm with Y ⏎.\n"
        "   Apply/pop starts clean; all runs oldest first and stops at the first error.\n"
        "   Keep other programs from changing this repo during the action.",
        "de": "W  Worktree-Familie des gewählten Repos lesen. Externe Pfade bleiben ungeprüft.\n"
        "O  Submodule-Verweise und Inhalte lesen; kein Initialisieren, Update oder Fetch.\n\n"
        "B  Arbeitsansicht wählen; / ergänzt den Pfadfilter, M wechselt das Layout.\n"
        "N  Gewähltes Repo lokal neu lesen. U ruft ein gewähltes Remote ab.\n"
        "X  Hintergrundscan stoppen und fertige Ergebnisse behalten.\n\n"
        "P  Nur den aktuellen Branch zum privaten Sync-Remote pushen.\n"
        "   Verlangt einen sauberen Tree, fetcht zuerst und blockiert Rückstand/Divergenz.\n\n"
        "G  Geschützter GitHub-Push mit Vorschau von Commits und Dateinamen.\n"
        "   Bestätigung mit J ⏎ in der Vorschau; pinnt Quell-/Ziel-OID, sendet keine Tags.\n"
        "   Neue oder unverbundene GitHub-Branches bleiben Terminal-Sonderfälle.\n\n"
        "L  Remote wählen, oder alle abrufen und danach eine Pull-Quelle wählen.\n"
        "   Vorschau von Commits/Dateien, J ⏎ bestätigt; sauberer Tree, nur Fast-Forward.\n"
        "   Währenddessen das Repo nicht in anderen Programmen bearbeiten/wechseln.\n\n"
        "R  Fetcht jedes sichere Remote einzeln; Working Trees bleiben unverändert.\n\n"
        "I  Repo-, Remote- und Branch-Details. T prüft das gewählte Remote.\n"
        "   X entfernt es nach Warnung: Tracking-Refs und Reflogs sind danach endgültig weg.\n\n"
        "A  Zeigt jede geänderte Datei und ihren Diff, ohne das Repo zu verändern.\n"
        "   Verwerfen oder aus der Vormerkung nehmen bleibt eine Terminal-Aktion.\n\n"
        "S  Alle Stashes nach Dateien ansehen; Pfeile klappen auf/zu.\n"
        "   A wendet an, P poppt, D löscht; * wechselt einzeln/alle. J ⏎ bestätigt.\n"
        "   Apply/Pop beginnt sauber; alle laufen ältester zuerst bis zum ersten Fehler.\n"
        "   Währenddessen das Repo nicht in anderen Programmen ändern.",
    },
    # Repo-Info
    "repo_info_title": {"en": "Repository info · {rel}", "de": "Repo-Info · {rel}"},
    "info_path": {"en": "Path", "de": "Pfad"},
    "info_branch": {"en": "Branch", "de": "Branch"},
    "info_head": {"en": "HEAD", "de": "HEAD"},
    "info_last_commit": {"en": "Last commit", "de": "Letzter Commit"},
    "info_history": {"en": "History", "de": "Historie"},
    "info_history_value": {"en": "{n} commit(s) · {kind}", "de": "{n} Commit(s) · {kind}"},
    "info_full_clone": {"en": "full clone", "de": "vollständiger Clone"},
    "info_shallow_clone": {"en": "shallow clone", "de": "flacher Clone"},
    "info_no_commits": {"en": "(no commits)", "de": "(keine Commits)"},
    "info_upstream": {"en": "Upstream", "de": "Upstream"},
    "info_delta": {"en": "{a} ahead / {b} behind", "de": "{a} voraus / {b} zurück"},
    "info_worktree": {"en": "Working tree", "de": "Arbeitsbaum"},
    "info_clean": {"en": "clean", "de": "sauber"},
    "info_changes": {
        "en": "M:{m} · D:{d} · U:{u} · conflicts:{c}",
        "de": "M:{m} · D:{d} · U:{u} · Konflikte:{c}",
    },
    "info_stashes": {"en": "Stashes", "de": "Stashes"},
    "info_tags": {"en": "Tags at HEAD", "de": "Tags an HEAD"},
    "info_remotes": {"en": "Remotes", "de": "Remotes"},
    "info_sync": {"en": "sync", "de": "Sync"},
    "info_github": {"en": "GitHub", "de": "GitHub"},
    "info_unsafe_remote": {"en": "fetch/push targets differ", "de": "Fetch-/Push-Ziele weichen ab"},
    "info_fetch_url": {"en": "fetch", "de": "Fetch"},
    "info_push_url": {"en": "push", "de": "Push"},
    "info_fetch_push_url": {"en": "fetch+push", "de": "Fetch+Push"},
    "info_web_url": {"en": "web", "de": "Web"},
    "info_branch_label": {"en": "branch {b}", "de": "Branch {b}"},
    "info_branch_missing_value": {"en": "not on this remote", "de": "nicht auf diesem Remote"},
    "info_last_error": {"en": "Last error", "de": "Letzter Fehler"},
    "info_git_said": {"en": "Git said", "de": "Git sagte"},
    # Branch-Abschnitt der Info-Seite
    "info_branches": {"en": "Local branches", "de": "Lokale Branches"},
    "info_branch_current": {"en": "current", "de": "aktuell"},
    "info_branch_merged": {"en": "merged", "de": "gemergt"},
    "info_branch_upstream_gone": {"en": "upstream gone", "de": "Upstream weg"},
    "info_branch_commit": {"en": "commit", "de": "Commit"},
    "info_remote_error": {
        "en": "Remote details unavailable: {e}",
        "de": "Remote-Details nicht verfügbar: {e}",
    },
    "info_fetch_failed": {"en": "last fetch failed", "de": "letzter Fetch fehlgeschlagen"},
    # Info-Ansicht: Navigation und Remote-Aktionen
    "info_footer_nav": {
        "en": " ↑/↓ or Tab select remote/branch · PgUp/PgDn scroll · Q/Esc close",
        "de": " ↑/↓ oder Tab Remote/Branch wählen · Bild↑/Bild↓ scrollen · Q/Esc schließen",
    },
    "info_footer_actions": {
        "en": " T test selected remote (read-only) · X remove remote (no undo)",
        "de": " T gewähltes Remote prüfen (rein lesend) · X Remote entfernen (kein Rückgängig)",
    },
    "info_footer_actions_branch": {
        "en": " Branch details are read-only · X removes remotes only",
        "de": " Branch-Details sind rein lesend · X entfernt nur Remotes",
    },
    "info_no_remotes": {
        "en": "This repository has no remote.",
        "de": "Dieses Repo hat kein Remote.",
    },
    "info_check_remote_only": {
        "en": "T tests remotes; a branch is local anyway.",
        "de": "T prüft Remotes; ein Branch ist ohnehin lokal.",
    },
    "info_nothing_selected": {"en": "Nothing selected.", "de": "Nichts ausgewählt."},
    "info_remove_remote_only": {
        "en": "X removes remotes only; deleting a branch remains a terminal task.",
        "de": "X entfernt nur Remotes; einen Branch löschen bleibt eine Terminal-Aufgabe.",
    },
    # Remote entfernen (X). Die Texte mit Zeilenumbruch werden im Dialog per
    # splitlines() zu einzelnen Pager-Zeilen.
    "remove_title": {"en": "Remove remote · {rel} · {r}", "de": "Remote entfernen · {rel} · {r}"},
    "remove_what_happens": {"en": "What this does:", "de": "Was dabei passiert:"},
    "remove_effect_config": {
        "en": '· the [remote "{r}"] section disappears from .git/config',
        "de": '· der Abschnitt [remote "{r}"] verschwindet aus .git/config',
    },
    "remove_effect_refs": {
        "en": "· {n} remote-tracking branch(es) refs/remotes/{r}/* are deleted, together with their reflogs",
        "de": "· {n} Remote-Tracking-Branch(es) refs/remotes/{r}/* werden gelöscht, samt ihren Reflogs",
    },
    "remove_effect_upstream": {
        "en": "· local branch(es) tracking {r} lose that upstream: {b}",
        "de": "· lokale Branch(es) mit Upstream auf {r} verlieren diese Verknüpfung: {b}",
    },
    "remove_effect_safe": {
        "en": "· commits, files, local branches and stashes stay untouched — nothing is sent",
        "de": "· Commits, Dateien, lokale Branches und Stashes bleiben unberührt — nichts wird gesendet",
    },
    "remove_effect_server": {
        "en": "· nothing changes on the server; this is purely local",
        "de": "· auf dem Server ändert sich nichts; das ist rein lokal",
    },
    "remove_orphans": {
        "en": "{n} commit(s) on those tracking branches exist in no local branch, tag or other remote.\n"
        "After removal only Git's garbage collector still knows them.",
        "de": "{n} Commit(s) dieser Tracking-Branches stehen in keinem lokalen Branch, Tag oder anderen Remote.\n"
        "Nach dem Entfernen kennt sie nur noch Gits Müllsammler.",
    },
    "remove_no_orphans": {
        "en": "Every commit on those tracking branches is also reachable from a local branch, tag or another remote.",
        "de": "Jeder Commit dieser Tracking-Branches ist auch über einen lokalen Branch, Tag oder ein anderes Remote erreichbar.",
    },
    "remove_irreversible": {
        "en": "WARNING: this cannot be undone. gmf cannot restore the deleted tracking refs or their reflogs.\n"
        "`git remote add` only re-creates the address; the refs come back only if the server still has them.",
        "de": "ACHTUNG: Das lässt sich nicht rückgängig machen. gmf kann die gelöschten Tracking-Refs und ihre Reflogs nicht wiederherstellen.\n"
        "`git remote add` legt nur die Adresse neu an; die Refs kommen nur zurück, wenn der Server sie noch hat.",
    },
    "remove_sync_warning": {
        "en": "Careful: {r} is the sync remote of this repository — P stops working here afterwards.",
        "de": "Achtung: {r} ist der Sync-Remote dieses Repos — P funktioniert hier danach nicht mehr.",
    },
    "remove_command": {"en": "Command:", "de": "Befehl:"},
    "remove_confirm": {
        "en": "Remove remote {r} for good? Y ⏎ = yes, anything else cancels: ",
        "de": "Remote {r} endgültig entfernen? J ⏎ = ja, sonst Abbruch: ",
    },
    "remove_done": {
        "en": "Removed remote {r}; this cannot be undone.",
        "de": "Remote {r} entfernt; das lässt sich nicht rückgängig machen.",
    },
    "remove_failed": {
        "en": "Removing {r} failed (Git exit code {code}).",
        "de": "Entfernen von {r} fehlgeschlagen (Git-Exit-Code {code}).",
    },
    "remove_cancelled": {"en": "Nothing was removed.", "de": "Es wurde nichts entfernt."},
    "remove_changed": {
        "en": "The remote or its tracking refs changed after the preview — nothing was removed.",
        "de": "Remote oder Tracking-Refs haben sich nach der Vorschau geändert — nichts wurde entfernt.",
    },
    # Remote prüfen (T)
    "check_running": {"en": "Testing {r} …", "de": "Prüfe {r} …"},
    "check_ok": {
        "en": "{r} exists and answers ({n} branch(es) there).",
        "de": "{r} existiert und antwortet ({n} Branch(es) dort).",
    },
    "check_empty": {
        "en": "{r} answers but has no branches yet (empty repository).",
        "de": "{r} antwortet, hat aber noch keine Branches (leeres Repo).",
    },
    "check_gone": {
        "en": "{r}: reachable, but no repository there (or no access).",
        "de": "{r}: erreichbar, aber dort kein Repo (oder kein Zugriff).",
    },
    "check_auth": {
        "en": "{r}: server wants a login (credential helper or SSH key missing).",
        "de": "{r}: Server verlangt einen Login (Credential-Helper/SSH-Key fehlt).",
    },
    "check_nokeychain": {
        "en": (
            "{r}: not measurable from this session — the credential helper reads the "
            "login keychain, which only the GUI session can open. The login itself is "
            "fine; check it with the GUI session of that machine."
        ),
        "de": (
            "{r}: aus dieser Sitzung nicht messbar — der Credential-Helper liest den "
            "Login-Schlüsselbund, und den öffnet nur die GUI-Sitzung. Der Login selbst "
            "ist in Ordnung; prüfen in der GUI-Sitzung des Rechners."
        ),
    },
    "check_hostkey": {
        "en": "{r}: host key unknown or changed — connect once in a terminal.",
        "de": "{r}: Hostschlüssel unbekannt/geändert — einmal im Terminal verbinden.",
    },
    "check_dns": {
        "en": "{r}: host name does not resolve (no network or DNS).",
        "de": "{r}: Hostname nicht auflösbar (kein Netz oder DNS).",
    },
    "check_unreachable": {
        "en": "{r}: no connection — offline, firewall, or server down.",
        "de": "{r}: keine Verbindung — offline, Firewall oder Server aus.",
    },
    "check_server": {
        "en": "{r}: server error there — their problem, not your repository.",
        "de": "{r}: Serverfehler dort — deren Problem, nicht dein Repo.",
    },
    "check_timeout": {
        "en": "{r}: no answer within {s}s — network or server too slow.",
        "de": "{r}: keine Antwort in {s}s — Netz oder Server zu langsam.",
    },
    "check_unsafe_transport": {
        "en": (
            "{r}: transfer blocked — this repository's own config sets {k}. That "
            "can send the transfer somewhere other than the checked address; "
            "move it to your global Git config."
        ),
        "de": (
            "{r}: Übertragung gesperrt — die Config dieses Repos setzt {k}. Damit "
            "kann die Übertragung woanders landen als bei der geprüften Adresse; "
            "gehört in die globale Git-Config."
        ),
    },
    "check_detached": {
        "en": "{r}: no branch is checked out (detached HEAD) — there is nothing to fetch for it.",
        "de": "{r}: kein Branch ausgecheckt (detached HEAD) — dafür gibt es nichts zu holen.",
    },
    "check_unsafe_refspec": {
        "en": "{r}: fetch blocked — its refspec can change refs outside refs/remotes/{r}/.",
        "de": "{r}: Fetch gesperrt — seine Refspec kann Refs außerhalb refs/remotes/{r}/ ändern.",
    },
    "check_unsafe_url": {
        "en": "{r}: check blocked — its fetch address is ambiguous, secret-bearing, or uses an external remote helper.",
        "de": "{r}: Prüfung gesperrt — die Fetch-Adresse ist mehrdeutig, enthält Zugangsdaten oder nutzt einen externen Remote-Helper.",
    },
    "check_changed": {
        "en": "{r}: remote configuration changed during fetch — the result is not trusted; tracking refs may already have changed.",
        "de": "{r}: Remote-Konfiguration änderte sich während des Fetchs — dem Ergebnis wird nicht vertraut; Tracking-Refs können bereits geändert sein.",
    },
    "check_outcome_unknown": {
        "en": "{r}: fetch outcome unknown — tracking refs may already have changed; refresh before retrying.",
        "de": "{r}: Fetch-Ausgang unklar — Tracking-Refs können bereits geändert sein; vor dem Wiederholen neu einlesen.",
    },
    "check_unknown": {"en": "{r}: unclear result — {e}", "de": "{r}: unklares Ergebnis — {e}"},
    # Stichworte für die Repo-Zeile (der ganze Satz steht auf der Info-Seite)
    "short_gone": {"en": "repository gone", "de": "Repo weg"},
    "short_auth": {"en": "login missing", "de": "Login fehlt"},
    "short_nokeychain": {"en": "keychain unavailable", "de": "Schlüsselbund unerreichbar"},
    "short_hostkey": {"en": "host key unknown", "de": "Hostschlüssel unbekannt"},
    "short_dns": {"en": "host not found", "de": "Host nicht gefunden"},
    "short_unreachable": {"en": "no connection", "de": "keine Verbindung"},
    "short_server": {"en": "server error", "de": "Serverfehler"},
    "short_timeout": {"en": "no answer", "de": "keine Antwort"},
    "short_unsafe_refspec": {"en": "unsafe fetch refspec", "de": "unsichere Fetch-Refspec"},
    "short_unsafe_transport": {
        "en": "repo config controls the transport",
        "de": "Repo-Config bestimmt den Weg",
    },
    "short_unsafe_url": {"en": "unsafe remote address", "de": "unsichere Remote-Adresse"},
    "short_changed": {"en": "remote changed", "de": "Remote geändert"},
    "short_outcome_unknown": {"en": "fetch outcome unknown", "de": "Fetch-Ausgang unklar"},
    "short_unknown": {"en": "fetch failed", "de": "Fetch fehlgeschlagen"},
    # Befehlsprotokoll
    "cmdlog_title": {
        "en": "Commands this session ran",
        "de": "In dieser Sitzung ausgeführte Befehle",
    },
    "cmdlog_stopped": {"en": "execution cancelled", "de": "Ausführung abgebrochen"},
    "cmdlog_cancelled": {"en": "not run — cancelled", "de": "nicht ausgeführt — abgebrochen"},
    "cmdlog_empty": {
        "en": "(none yet — actions like C, P, G and R are listed here)",
        "de": "(noch keine — Aktionen wie C, P, G und R stehen hier)",
    },
    "cmdlog_hint": {
        "en": "Every line is a real Git command; you can run it in a terminal yourself.",
        "de": "Jede Zeile ist ein echter Git-Befehl; genauso im Terminal ausführbar.",
    },
    # main
    "not_a_dir": {"en": "Not a directory: {p}", "de": "Kein Ordner: {p}"},
    "git_timeout": {"en": "git timeout", "de": "git-Timeout"},
    "action_timeout": {
        "en": "git {cmd} took longer than {s}s and was cancelled "
        "(slow pre-commit hook or slow network?).",
        "de": "git {cmd} brauchte länger als {s}s und wurde abgebrochen "
        "(langsamer pre-commit-Hook oder langsames Netz?).",
    },
    "transfer_timeout": {
        "en": "git {cmd} took longer than {s}s; the outcome is unknown. Remote or "
        "tracking refs may have changed — fetch/check before retrying.",
        "de": "git {cmd} brauchte länger als {s}s; der Ausgang ist unklar. Remote- "
        "oder Tracking-Refs können geändert sein — vor dem Wiederholen fetchen/prüfen.",
    },
    "demo_built": {
        "en": "Demo sandbox: {p}\n(fake repos; delete the folder when done)",
        "de": "Demo-Sandbox: {p}\n(Fake-Repos; Ordner danach löschen)",
    },
    # Konfigurationswarnungen (stderr)
    "config_warn_default": {
        "en": "Warning: {path}: {text} — using the default.",
        "de": "Warnung: {path}: {text} — Standardwert wird verwendet.",
    },
    "config_warn_read": {
        "en": "Warning: cannot read {path} ({err}) — using defaults.",
        "de": "Warnung: {path} kann nicht gelesen werden ({err}) — Standardwerte werden verwendet.",
    },
    "config_warn_create": {
        "en": "Warning: cannot create {path} ({err}) — using defaults.",
        "de": (
            "Warnung: {path} kann nicht angelegt werden ({err}) — Standardwerte werden verwendet."
        ),
    },
    "config_warn_not_object": {
        "en": "not a JSON object",
        "de": "kein JSON-Objekt",
    },
    "config_warn_type_or_null": {
        "en": "{typ} or null",
        "de": "{typ} oder null",
    },
    "config_warn_wrong_type": {
        "en": 'entry "{name}" has type {actual}, expected {wanted}',
        "de": 'Eintrag "{name}" ist vom Typ {actual}, erwartet {wanted}',
    },
    "config_warn_entry": {
        "en": 'entry "{name}": {err}',
        "de": 'Eintrag "{name}": {err}',
    },
    "config_err_json": {
        "en": "invalid JSON at line {line}, column {col}",
        "de": "ungültiges JSON in Zeile {line}, Spalte {col}",
    },
    "config_err_utf8": {"en": "invalid UTF-8", "de": "ungültiges UTF-8"},
    "config_err_depth": {"en": "JSON nested too deeply", "de": "JSON zu tief verschachtelt"},
    "config_err_value": {"en": "invalid JSON value", "de": "ungültiger JSON-Wert"},
    "config_err_perm": {"en": "permission denied", "de": "Zugriff verweigert"},
    "config_err_not_found": {
        "en": "file or folder not found",
        "de": "Datei oder Ordner nicht gefunden",
    },
    "config_err_is_dir": {"en": "path is a directory", "de": "Pfad ist ein Ordner"},
    "config_err_not_dir": {
        "en": "parent path is not a directory",
        "de": "übergeordneter Pfad ist kein Ordner",
    },
    "config_err_rofs": {"en": "read-only file system", "de": "schreibgeschütztes Dateisystem"},
    "config_err_nospc": {"en": "no space left on device", "de": "kein freier Speicherplatz"},
    "config_err_loop": {
        "en": "too many levels of symbolic links",
        "de": "zu viele symbolische Links",
    },
    "config_err_name_too_long": {"en": "file name too long", "de": "Dateiname zu lang"},
    "config_err_home": {
        "en": "cannot determine home directory",
        "de": "Home-Verzeichnis nicht bestimmbar",
    },
    "config_err_os": {"en": "I/O error ({code})", "de": "Ein-/Ausgabefehler ({code})"},
    "config_apps_invalid": {
        "en": 'must map keys to objects with string "name"/"path" fields',
        "de": "muss Tasten auf Objekte mit Textfeldern „name“/„path“ abbilden",
    },
    # Vergleichsfelder & Remote-Zustände (Anzeige in diff_repo_field)
    "diff_field_error": {"en": "error", "de": "Fehler"},
    "diff_field_conflicts": {"en": "conflicts", "de": "Konflikte"},
    "diff_field_stashes": {"en": "stashes", "de": "Stashes"},
    "diff_field_remote_state": {"en": "remote_state", "de": "Remote-Stand"},
    "diff_rstate_ok": {"en": "ok", "de": "OK"},
    "diff_rstate_no_remote": {"en": "no-remote", "de": "kein Remote"},
    "diff_rstate_no_branch": {"en": "no-branch", "de": "kein Branch"},
    "diff_rstate_detached": {"en": "detached", "de": "detached"},
    "diff_rstate_error": {"en": "error", "de": "Fehler"},
    # Selbst erzeugte Git-/Commit-/Inventar-/Fetch-Fehlermeldungen
    "err_unknown_short": {"en": "unknown", "de": "unbekannt"},
    "err_diag_reader_closed": {
        "en": "diagnostic reader closed",
        "de": "Diagnose-Leser geschlossen",
    },
    "err_diag_invalid_length": {
        "en": "invalid diagnostic length",
        "de": "ungültige Diagnoselänge",
    },
    "err_git_cmd_failed": {
        "en": "git {cmd} failed (exit {code})",
        "de": "git {cmd} fehlgeschlagen (Exit {code})",
    },
    "err_remote_invalid_target": {
        "en": "(invalid remote target)",
        "de": "(ungültiges Remote-Ziel)",
    },
    "err_remote_helper_hidden": {
        "en": "(remote helper hidden)",
        "de": "(Remote-Helper ausgeblendet)",
    },
    "err_invalid_target_scheme": {
        "en": "{scheme}://(invalid target)",
        "de": "{scheme}://(ungültiges Ziel)",
    },
    "err_fetch_ambiguous_branch": {
        "en": "ambiguous remote branch",
        "de": "mehrdeutiger Remote-Branch",
    },
    "err_fetch_invalid_oid": {
        "en": "invalid remote object ID",
        "de": "ungültige Remote-Objekt-ID",
    },
    "err_fetch_unsafe_config": {
        "en": "unsafe fetch configuration",
        "de": "unsichere Fetch-Konfiguration",
    },
    "err_fetch_object_unavailable": {
        "en": "fetched object is unavailable",
        "de": "geholtes Objekt ist nicht verfügbar",
    },
    "err_commit_no_paths": {"en": "no approved paths", "de": "keine freigegebenen Pfade"},
    "err_commit_conflicts": {"en": "merge conflicts exist", "de": "Merge-Konflikte vorhanden"},
    "err_commit_operation": {
        "en": "a merge or sequencer operation is active",
        "de": "ein Merge- oder Sequencer-Vorgang läuft",
    },
    "err_commit_detached": {"en": "detached HEAD", "de": "detached HEAD"},
    "err_commit_head_changed_ui": {
        "en": "HEAD changed after UI approval",
        "de": "HEAD hat sich nach der Freigabe geändert",
    },
    "err_commit_temp_index_differs": {
        "en": "temporary index differs from approved paths",
        "de": "temporärer Index weicht von freigegebenen Pfaden ab",
    },
    "err_commit_nothing_changed": {
        "en": "the selected paths change nothing against HEAD",
        "de": "die gewählten Pfade ändern nichts gegenüber HEAD",
    },
    "err_commit_conflicts_before": {
        "en": "merge conflicts appeared before commit",
        "de": "vor dem Commit sind Merge-Konflikte aufgetreten",
    },
    "err_commit_index_changed": {
        "en": "Git index changed during approval",
        "de": "Git-Index hat sich während der Freigabe geändert",
    },
    "err_commit_files_changed": {
        "en": "approved files changed during commit preparation",
        "de": "freigegebene Dateien haben sich vor dem Commit geändert",
    },
    "err_commit_operation_before": {
        "en": "a merge or sequencer operation appeared before commit",
        "de": "vor dem Commit wurde ein Merge- oder Sequencer-Vorgang gestartet",
    },
    "err_commit_head_changed_prep": {
        "en": "HEAD changed during commit preparation",
        "de": "HEAD hat sich während der Commit-Vorbereitung geändert",
    },
    "err_commit_branch_changed_prep": {
        "en": "HEAD branch changed during commit preparation",
        "de": "HEAD-Branch hat sich während der Commit-Vorbereitung geändert",
    },
    "err_commit_branch_unknown": {
        "en": "cannot identify the committed branch safely; check git log",
        "de": "der committete Branch lässt sich nicht sicher bestimmen; bitte git log prüfen",
    },
    "err_commit_other_branch_ambiguous": {
        "en": "commit landed on another branch with ambiguous parents",
        "de": "Commit landete auf einem anderen Branch mit mehrdeutigen Eltern",
    },
    "err_commit_other_branch_rolled_back": {
        "en": "commit landed on another branch and was rolled back",
        "de": "Commit landete auf einem anderen Branch und wurde zurückgerollt",
    },
    "err_commit_other_branch_rollback_failed": {
        "en": "commit landed on another branch and could not be rolled back",
        "de": "Commit landete auf einem anderen Branch und konnte nicht zurückgerollt werden",
    },
    "err_commit_ambiguous_parents": {
        "en": "the commit has ambiguous parents and was not rolled back",
        "de": "der Commit hat mehrdeutige Eltern und wurde nicht zurückgerollt",
    },
    "err_commit_unexpected_parents_rolled_back": {
        "en": "the commit has unexpected parents and was rolled back",
        "de": "der Commit hat unerwartete Eltern und wurde zurückgerollt",
    },
    "err_commit_unexpected_parents_rollback_failed": {
        "en": "the commit has unexpected parents and could not be rolled back",
        "de": "der Commit hat unerwartete Eltern und konnte nicht zurückgerollt werden",
    },
    "err_commit_hook_rolled_back": {
        "en": "a hook changed the approved files; the commit was rolled back",
        "de": "ein Hook hat die freigegebenen Dateien geändert; der Commit wurde zurückgerollt",
    },
    "err_commit_hook_rollback_failed": {
        "en": "a hook changed the committed tree and rollback failed",
        "de": "ein Hook hat den committeten Baum geändert und das Zurückrollen scheiterte",
    },
    "err_commit_head_changed_after": {
        "en": "HEAD branch changed after commit; commit remains on the approved branch",
        "de": (
            "HEAD-Branch änderte sich nach dem Commit; Commit bleibt auf dem freigegebenen Branch"
        ),
    },
    "err_commit_guard_changed": {
        "en": "commit guard identity changed",
        "de": "Identität der Commit-Sperre hat sich geändert",
    },
    "err_commit_lost_lock": {"en": "lost index lock", "de": "Index-Sperre verloren"},
    "err_commit_index_before_adopt": {
        "en": "Git index changed before real-index adoption",
        "de": "Git-Index änderte sich vor der Übernahme in den echten Index",
    },
    "err_commit_head_before_adopt": {
        "en": "HEAD changed before real-index adoption",
        "de": "HEAD änderte sich vor der Übernahme in den echten Index",
    },
    "err_commit_head_during_adopt": {
        "en": "HEAD changed during real-index adoption",
        "de": "HEAD änderte sich während der Übernahme in den echten Index",
    },
    "err_commit_read_index": {
        "en": "cannot read Git index: {err}",
        "de": "Git-Index kann nicht gelesen werden: {err}",
    },
    "err_commit_changed_after_failure": {
        "en": "repository changed although git commit reported failure",
        "de": "Repository hat sich geändert, obwohl git commit einen Fehler meldete",
    },
    "err_commit_real_index_changed": {
        "en": "Git changed the real index unexpectedly",
        "de": "Git hat den echten Index unerwartet geändert",
    },
    "err_commit_cannot_lock": {
        "en": "cannot lock {name}: {err}",
        "de": "{name} kann nicht gesperrt werden: {err}",
    },
    "err_head_outside_refs_heads": {
        "en": "HEAD points outside refs/heads",
        "de": "HEAD zeigt außerhalb von refs/heads",
    },
    "err_rev_list_malformed_parents": {
        "en": "git rev-list returned malformed parents",
        "de": "git rev-list lieferte ungültige Eltern-Commits",
    },
    "err_commit_hook_other_branch": {
        "en": "a hook commit exists on another branch; check git log",
        "de": "ein Hook-Commit liegt auf einem anderen Branch; bitte git log prüfen",
    },
    "err_commit_head_interrupted": {
        "en": "HEAD branch changed during interrupted commit; check git log",
        "de": "HEAD-Branch änderte sich während des abgebrochenen Commits; bitte git log prüfen",
    },
    "err_commit_new_unexpected_parents": {
        "en": "the new commit has unexpected parents; check git log",
        "de": "der neue Commit hat unerwartete Eltern; bitte git log prüfen",
    },
    "err_git_invalid_path": {
        "en": "Git returned an invalid path",
        "de": "Git lieferte einen ungültigen Pfad",
    },
    "err_stash_invalid_list": {"en": "invalid stash list", "de": "ungültige Stash-Liste"},
    "err_stash_invalid_id": {"en": "invalid stash identity", "de": "ungültige Stash-Identität"},
    "err_stash_invalid_oid": {"en": "invalid stash object ID", "de": "ungültige Stash-Objekt-ID"},
    "err_stash_invalid_parents": {"en": "invalid stash parents", "de": "ungültige Stash-Eltern"},
    "err_stash_invalid_file_list": {
        "en": "invalid stash file list",
        "de": "ungültige Stash-Dateiliste",
    },
    "err_stash_invalid_file": {"en": "invalid stash file", "de": "ungültige Stash-Datei"},
    "err_stash_invalid_file_id": {
        "en": "invalid stash file identity",
        "de": "ungültige Stash-Datei-Identität",
    },
    "err_remote_target_empty": {
        "en": "remote target is empty or incomplete",
        "de": "Remote-Ziel ist leer oder unvollständig",
    },
    "err_remote_config_malformed": {
        "en": "git config returned malformed remote settings",
        "de": "git config lieferte ungültige Remote-Einstellungen",
    },
    "err_remote_config_missing": {
        "en": "remote configuration missing",
        "de": "Remote-Konfiguration fehlt",
    },
    "err_rev_list_malformed": {
        "en": "git rev-list returned malformed output",
        "de": "git rev-list lieferte eine ungültige Ausgabe",
    },
    "err_branch_malformed": {
        "en": "git branch returned malformed output",
        "de": "git branch lieferte eine ungültige Ausgabe",
    },
    "err_diff_head_unknown": {
        "en": "HEAD identity unknown during diff",
        "de": "HEAD-Identität beim Diff unbekannt",
    },
    "err_diff_head_unborn_changed": {
        "en": "HEAD changed during unborn staged diff",
        "de": "HEAD änderte sich beim Diff vor dem ersten Commit",
    },
    "err_for_each_ref_incomplete": {
        "en": "git for-each-ref returned an incomplete record",
        "de": "git for-each-ref lieferte einen unvollständigen Eintrag",
    },
    "err_transfer_branch_changed": {
        "en": "current branch changed during transfer preflight",
        "de": "aktueller Branch änderte sich während der Übertragungsprüfung",
    },
    "err_commit_tree_mismatch": {
        "en": "the new commit does not match the approved tree; check git log",
        "de": "der neue Commit passt nicht zum freigegebenen Baum; bitte git log prüfen",
    },
    "err_topology_path": {
        "en": "cannot resolve topology path {path}: {err}",
        "de": "Topologie-Pfad {path} kann nicht aufgelöst werden: {err}",
    },
    "err_inv_for_each_ref_malformed": {
        "en": "git for-each-ref returned malformed inventory",
        "de": "git for-each-ref lieferte ein ungültiges Inventar",
    },
    "err_inv_for_each_ref_ambiguous": {
        "en": "git for-each-ref returned ambiguous inventory",
        "de": "git for-each-ref lieferte ein mehrdeutiges Inventar",
    },
    "err_inv_branches_changed": {
        "en": "local branches changed during inventory",
        "de": "lokale Branches haben sich während der Bestandsaufnahme geändert",
    },
    "err_inv_checked_out_changed": {
        "en": "checked-out branch changed during inventory",
        "de": "ausgecheckter Branch hat sich während der Bestandsaufnahme geändert",
    },
    "err_inv_shallow_malformed": {
        "en": "git rev-parse returned malformed shallow state",
        "de": "git rev-parse lieferte einen ungültigen Shallow-Status",
    },
    "err_inv_coverage_malformed": {
        "en": "git rev-list returned malformed branch coverage",
        "de": "git rev-list lieferte eine ungültige Branch-Abdeckung",
    },
    "err_inv_refs_changed": {
        "en": "refs changed during branch inventory",
        "de": "Refs haben sich während des Branch-Inventars geändert",
    },
    "err_inv_head_changed": {
        "en": "HEAD changed during branch inventory",
        "de": "HEAD hat sich während des Branch-Inventars geändert",
    },
    "err_wt_incomplete": {
        "en": "incomplete worktree record",
        "de": "unvollständiger Worktree-Eintrag",
    },
    "err_wt_no_path": {
        "en": "worktree record has no path",
        "de": "Worktree-Eintrag ohne Pfad",
    },
    "err_wt_dup_attr": {
        "en": "duplicate worktree attribute",
        "de": "doppeltes Worktree-Attribut",
    },
    "err_wt_invalid_path": {"en": "invalid worktree path", "de": "ungültiger Worktree-Pfad"},
    "err_wt_bare_conflict": {
        "en": "conflicting bare worktree state",
        "de": "widersprüchlicher Bare-Worktree-Zustand",
    },
    "err_wt_invalid_head": {"en": "invalid worktree HEAD", "de": "ungültiger Worktree-HEAD"},
    "err_wt_branch_conflict": {
        "en": "conflicting worktree branch state",
        "de": "widersprüchlicher Worktree-Branch-Zustand",
    },
    "err_wt_incomplete_or_dup": {
        "en": "incomplete or duplicate worktree record",
        "de": "unvollständiger oder doppelter Worktree-Eintrag",
    },
    "err_wt_empty": {"en": "worktree registry is empty", "de": "Worktree-Liste ist leer"},
    "err_wt_absent": {
        "en": "current worktree absent from registry",
        "de": "aktueller Worktree fehlt in der Liste",
    },
    "err_wt_ambiguous": {
        "en": "current worktree is ambiguous in registry",
        "de": "aktueller Worktree ist in der Liste mehrdeutig",
    },
    "err_sub_invalid_index": {"en": "invalid index entry", "de": "ungültiger Index-Eintrag"},
    "err_sub_dup_stage": {"en": "duplicate index stage", "de": "doppelte Index-Stufe"},
    "err_sub_head_unknown": {
        "en": "HEAD identity unknown during submodule inventory",
        "de": "HEAD-Identität beim Submodul-Inventar unbekannt",
    },
    "err_sub_invalid_tree": {"en": "invalid tree entry", "de": "ungültiger Baum-Eintrag"},
    "err_sub_invalid_sub_tree": {
        "en": "invalid submodule tree entry",
        "de": "ungültiger Submodul-Baum-Eintrag",
    },
    "err_sub_leaves_root": {
        "en": "submodule path leaves parent worktree",
        "de": "Submodul-Pfad verlässt den übergeordneten Arbeitsbaum",
    },
    "err_sub_symlink": {
        "en": "submodule path traverses a symlink",
        "de": "Submodul-Pfad durchläuft einen Symlink",
    },
    "err_sub_not_root": {
        "en": "submodule path is not its repository root",
        "de": "Submodul-Pfad ist nicht seine Repository-Wurzel",
    },
    "err_sub_head_changed": {
        "en": "submodule HEAD changed during inventory",
        "de": "Submodul-HEAD änderte sich während des Inventars",
    },
    "err_sub_parent_changed": {
        "en": "parent HEAD or submodule index changed during inventory",
        "de": "übergeordneter HEAD oder Submodul-Index änderte sich während des Inventars",
    },
    # Kommandozeilenhilfe (--help)
    "cli_usage_prefix": {"en": "usage: ", "de": "Aufruf: "},
    "cli_error_prefix": {"en": "error", "de": "Fehler"},
    "cli_section_positional": {"en": "positional arguments", "de": "Positionsargumente"},
    "cli_section_options": {"en": "options", "de": "Optionen"},
    "cli_description": {
        "en": "Fast TUI overview of every Git repo below the current directory.",
        "de": (
            "Schnelle Terminal-Übersicht über alle Git-Repositories unterhalb des aktuellen"
            " Ordners."
        ),
    },
    "cli_help_help": {
        "en": "show this help message and exit",
        "de": "diese Hilfe anzeigen und beenden",
    },
    "cli_version_help": {
        "en": "show program's version number and exit",
        "de": "Programmversion anzeigen und beenden",
    },
    "cli_root_help": {
        "en": "start directory for the repo scan (default: current dir)",
        "de": "Startordner für den Repo-Scan (Standard: aktueller Ordner)",
    },
    "cli_list_help": {
        "en": "non-interactive text list",
        "de": "nicht-interaktive Textliste",
    },
    "cli_json_help": {
        "en": "non-interactive JSON output (machine-readable)",
        "de": "nicht-interaktive JSON-Ausgabe (maschinenlesbar)",
    },
    "cli_file_diff_meta": {"en": "PATH", "de": "PFAD"},
    "cli_file_diff_help": {
        "en": "read one relative file diff; root must be its repository root",
        "de": "einen relativen Datei-Diff lesen; root muss dessen Repository-Wurzel sein",
    },
    "cli_stashes_help": {
        "en": "read all stashes grouped by file; optionally with --json",
        "de": "alle Stashes nach Dateien gruppiert lesen; optional mit --json",
    },
    "cli_diff_mode_help": {
        "en": "with --file-diff: combined (default), staged or unstaged",
        "de": "mit --file-diff: combined (Standard), staged oder unstaged",
    },
    "cli_compare_meta_here": {"en": "HERE_JSON", "de": "HIER_JSON"},
    "cli_compare_meta_there": {"en": "THERE_JSON", "de": "DORT_JSON"},
    "cli_compare_help": {
        "en": "compare two saved --json snapshots without scanning, SSH or fetch",
        "de": "zwei gespeicherte Snapshots (aus --json) ohne Scan, SSH oder Fetch vergleichen",
    },
    "cli_color_help": {
        "en": "colors for --list: auto uses a terminal unless NO_COLOR is set",
        "de": "Farben für --list: auto nutzt ein Terminal, sofern NO_COLOR nicht gesetzt ist",
    },
    "cli_fetch_help": {
        "en": "`git fetch` each repo before output (with --list/--json)",
        "de": "vor der Ausgabe in jedem Repo `git fetch` ausführen (mit --list/--json)",
    },
    "cli_fetch_remote_help": {
        "en": (
            "with --list/--json, fetch only this remote in each scanned repo; "
            "implies --fetch. Pass a repo as root to refresh one repo."
        ),
        "de": (
            "mit --list/--json nur dieses Remote in jedem gescannten Repo abrufen; "
            "impliziert --fetch. Ein einzelnes Repo als root aktualisiert nur dieses Repo."
        ),
    },
    "cli_diff_meta": {"en": "HOST[:PATH]", "de": "HOST[:PFAD]"},
    "cli_diff_help": {
        "en": (
            "compare this machine's repos with HOST over ssh and print "
            "only the differences. Branches, index, and working trees stay "
            "untouched; config.json may be created and --fetch updates safe "
            "remote-tracking refs. Needs `ssh HOST` to work; "
            "gitmaster_flash need NOT be installed there. PATH overrides "
            "the directory scanned on the other side."
        ),
        "de": (
            "die Repos dieses Rechners per SSH mit HOST vergleichen und nur "
            "die Unterschiede ausgeben. Branches, Index und Arbeitsbäume bleiben "
            "unberührt; config.json kann angelegt werden und --fetch aktualisiert "
            "sichere Remote-Tracking-Refs. Setzt funktionierendes `ssh HOST` "
            "voraus; gitmaster_flash muss dort NICHT installiert sein. PFAD "
            "überschreibt den gescannten Ordner auf der Gegenseite."
        ),
    },
    "cli_filter_help": {
        "en": (
            "only show repos whose path contains ALL whitespace-separated "
            "terms (case-insensitive, any order). Applies to --list, "
            "--json and --diff (there on both machines alike), and "
            "preselects the filter in the TUI, where / changes it."
        ),
        "de": (
            "nur Repos anzeigen, deren Pfad ALLE durch Leerzeichen getrennten "
            "Begriffe enthält (Groß-/Kleinschreibung egal, beliebige Reihenfolge). "
            "Gilt für --list, --json und --diff (dort auf beiden Rechnern gleich) "
            "und wählt den Filter in der TUI vor, wo / ihn ändert."
        ),
    },
    "cli_view_help": {
        "en": (
            "work view in addition to the path filter; comparisons keep "
            "a repo on both sides when either side matches"
        ),
        "de": (
            "Arbeitsansicht zusätzlich zum Pfadfilter; Vergleiche behalten "
            "ein Repo auf beiden Seiten, sobald eine Seite passt"
        ),
    },
    "cli_lang_help": {
        "en": "UI language (overrides config; default: auto from $LC_ALL / $LANG)",
        "de": "UI-Sprache (überschreibt Config; Standard: automatisch aus $LC_ALL / $LANG)",
    },
    "cli_demo_help": {
        "en": "build a throwaway sandbox of fake repos and run on it",
        "de": "eine Wegwerf-Sandbox aus Beispiel-Repos anlegen und darauf starten",
    },
    "cli_cd_file_meta": {"en": "FILE", "de": "DATEI"},
    "cli_cd_file_help": {
        "en": "(internal, for the gmf wrapper) write the ⏎ target path here",
        "de": "(intern, für den gmf-Wrapper) schreibt den ⏎-Zielpfad hierhin",
    },
}
