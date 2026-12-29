"""Aus gespeicherten oder frisch gemessenen Git-Zuständen Befunde ableiten."""

from __future__ import annotations

import re
from functools import partial
from typing import Callable

from gmf_text import display_git_path, terminal_text
from gmf_translations import TR, operation_label


def snapshot_path_key(path) -> str:
    return str(path).encode("utf-8", "surrogateescape").hex()


def snapshot_path_identity(entry: dict) -> str | None:
    if "path_key" in entry:
        return entry["path_key"]
    path = entry["path"]
    if "\\" in path or any(0xD800 <= ord(char) <= 0xDFFF for char in path):
        return None
    return snapshot_path_key(path)


def snapshot_path_label(entry: dict) -> str:
    if "path_key" in entry:
        return display_git_path(bytes.fromhex(entry["path_key"]).decode("utf-8", "surrogateescape"))
    return entry["path"]


def status_value(status, name: str, default=None):
    return status.get(name, default) if isinstance(status, dict) else getattr(status, name, default)


def remote_access_problem(remote, named_branch: bool) -> bool:
    return bool(
        status_value(remote, "content_error")
        or status_value(remote, "fetch_failed")
        or status_value(remote, "mixed_public")
        or status_value(remote, "target_mismatch")
        or status_value(remote, "multiple_pushurls")
        or (
            status_value(remote, "fetch_refspec_fingerprint")
            and (
                not status_value(remote, "fetch_refspecs_safe", True)
                or not status_value(remote, "fetch_url_safe", True)
                or not status_value(remote, "push_url_safe", True)
                or (named_branch and not status_value(remote, "branch_mapping_safe", True))
            )
        )
    )


def publication_content_current(remote) -> bool:
    return (
        bool(status_value(remote, "public"))
        and bool(status_value(remote, "branch_exists"))
        and status_value(remote, "content_equal") is True
        and not remote_access_problem(remote, True)
    )


def _remotes_by_name(repo: dict) -> dict:
    return {x["name"]: x for x in (repo.get("remotes") or [])}


def _loc(translate: Callable[..., str], name: str) -> str:
    """Ortsangabe fuer die Diff-Zeilen: Hostnamen bekommen eine Praeposition
    ("auf mymac"/"on mymac"), die eigene Maschine bleibt nackt — "auf hier" ist
    kein Deutsch, "hier" schon."""
    return name if name == translate("diff_here") else translate("diff_on", m=name)


FINDING_CATEGORIES = {
    "version": "warning",
    "ambiguous_repo": "drift",
    "only_on": "drift",
    "remote_missing": "drift",
    "remote_security": "drift",
    "endpoint_incomparable": "warning",
    "remote_branch": "drift",
    "remote_state": "drift",
    "sync_even": "sync",
    "branch": "local",
    "head": "drift",
    "local_branch_missing": "drift",
    "branch_coverage": "local",
    "branch_pending": "sync",
    "repo_field": "drift",
    "branch_inventory_failed": "local",
    "branch_coverage_unknown": "local",
    "operation": "local",
    "dirty": "local",
    "fetch_failed_side": "local",
    "publication_inspection_failed": "local",
    "worktree_inventory_failed": "local",
    "submodule_inventory_failed": "local",
    "submodule_inspection_failed": "local",
    "submodule_state": "local",
}


def json_safe_value(value):
    if isinstance(value, str):
        return terminal_text(value)
    if isinstance(value, (tuple, list)):
        return [json_safe_value(item) for item in value]
    if isinstance(value, dict):
        return {key: json_safe_value(item) for key, item in value.items()}
    return value


_FINDING_FORMAT_FIELDS = {
    "version": {"here_version": "va", "there_version": "vb"},
    "branch": {"here_branch": "ba", "there_branch": "bb"},
    "head": {"here_oid": "oa", "there_oid": "ob"},
    "repo_field": {"here_value": "va", "there_value": "vb"},
    "remote_state": {
        "here_ahead": "aa",
        "here_behind": "ab",
        "there_ahead": "ba",
        "there_behind": "bb",
    },
    "sync_even": {"ahead": "aa", "behind": "ab"},
}


_DIFF_FIELD_KEYS = {
    "error": "diff_field_error",
    "conflicts": "diff_field_conflicts",
    "stashes": "diff_field_stashes",
    "remote_state": "diff_field_remote_state",
}

_DIFF_REMOTE_STATE_KEYS = {
    "ok": "diff_rstate_ok",
    "no-remote": "diff_rstate_no_remote",
    "no-branch": "diff_rstate_no_branch",
    "detached": "diff_rstate_detached",
    "error": "diff_rstate_error",
}

_TRANSLATABLE_ERROR_KEYS = tuple(
    key
    for key, entry in TR.items()
    if (
        key
        in (
            "git_timeout",
            "scan_head_changed",
            "scan_refs_changed",
            "publication_target_ambiguous",
            "publication_excludes_invalid",
        )
        or key.startswith("err_")
        or key.startswith("config_err_")
    )
    and "{" not in entry["en"]
    and "{" not in entry["de"]
)
_DE_TO_EN_ERROR = {TR[key]["de"]: TR[key]["en"] for key in _TRANSLATABLE_ERROR_KEYS}
_EN_TO_KEY_ERROR = {TR[key]["en"]: key for key in _TRANSLATABLE_ERROR_KEYS}


def _compile_tr_regex(
    template: str, field_patterns: dict[str, str], flags: int = 0
) -> re.Pattern[str]:
    """Baut aus einem TR-Vorlagentext einen vollständig verankerten Regex (\\A…\\Z)."""
    parts: list[str] = []
    pos = 0
    for match in re.finditer(r"\{([A-Za-z_][A-Za-z0-9_]*)\}", template):
        parts.append(re.escape(template[pos : match.start()]))
        field = match.group(1)
        parts.append(f"(?P<{field}>{field_patterns[field]})")
        pos = match.end()
    parts.append(re.escape(template[pos:]))
    return re.compile(r"\A" + "".join(parts) + r"\Z", flags)


# Erkennung und kanonische Darstellung werden gemeinsam aus TR abgeleitet, damit
# neue oder geänderte Fehlertexte nicht still gegen feste Regexes driften.
# Bei späteren Textänderungen in TR müssten historische Snapshot-Texte bei Bedarf
# als zusätzliche Lesemuster ergänzt werden.
_LEAF_ERROR_SPECS: tuple[tuple[str, dict[str, str], int], ...] = (
    ("err_git_cmd_failed", {"cmd": r".+", "code": r"-?\d+"}, 0),
    ("config_err_json", {"line": r"\d+", "col": r"\d+"}, 0),
    ("config_err_os", {"code": r"[^)]+"}, 0),
    ("transfer_timeout", {"cmd": r".+", "s": r"\d+"}, 0),
    ("action_timeout", {"cmd": r".+", "s": r"\d+"}, 0),
    ("err_invalid_target_scheme", {"scheme": r"[A-Za-z][A-Za-z0-9+.-]*"}, 0),
)
_LEAF_ERROR_PATTERNS: tuple[tuple[str, re.Pattern[str], re.Pattern[str]], ...] = tuple(
    (
        key,
        _compile_tr_regex(TR[key]["de"], fields, flags),
        _compile_tr_regex(TR[key]["en"], fields, flags),
    )
    for key, fields, flags in _LEAF_ERROR_SPECS
)

# Wrapper-Fehler betten einen inneren Fehlertext ({err}) ein; re.DOTALL erhält
# mehrzeilige Details oder Dateipfade mit Umbrüchen symmetrisch in DE und EN,
# während \A…\Z verhindert, dass ein abschließendes LF still abgeschnitten wird.
_WRAPPER_ERROR_SPECS: tuple[tuple[str, dict[str, str], int], ...] = (
    ("err_topology_path", {"path": r".+?", "err": r".+"}, re.DOTALL),
    ("err_commit_read_index", {"err": r".+"}, re.DOTALL),
    ("err_commit_cannot_lock", {"name": r".+?", "err": r".+"}, re.DOTALL),
)
_WRAPPER_ERROR_PATTERNS: tuple[tuple[str, re.Pattern[str], re.Pattern[str]], ...] = tuple(
    (
        key,
        _compile_tr_regex(TR[key]["de"], fields, flags),
        _compile_tr_regex(TR[key]["en"], fields, flags),
    )
    for key, fields, flags in _WRAPPER_ERROR_SPECS
)

_PUB_EXCLUDES_PREFIX = "publication_excludes: "


def _is_known_leaf_error(text: str) -> bool:
    if text in _DE_TO_EN_ERROR or text in _EN_TO_KEY_ERROR:
        return True
    return any(
        de_re.match(text) is not None or en_re.match(text) is not None
        for _, de_re, en_re in _LEAF_ERROR_PATTERNS
    )


def _normalize_leaf_error(text: str) -> str:
    if text in _DE_TO_EN_ERROR:
        return _DE_TO_EN_ERROR[text]
    for key, de_re, _ in _LEAF_ERROR_PATTERNS:
        match = de_re.match(text)
        if match is not None:
            return TR[key]["en"].format(**match.groupdict())
    return text


def _localize_leaf_error(canonical: str, translate: Callable[..., str]) -> str:
    key = _EN_TO_KEY_ERROR.get(canonical)
    if key is not None:
        return translate(key)
    for key, _, en_re in _LEAF_ERROR_PATTERNS:
        match = en_re.match(canonical)
        if match is not None:
            return translate(key, **match.groupdict())
    return canonical


def _split_pub_excludes_prefix(text: str) -> tuple[str, str]:
    count = 0
    step = len(_PUB_EXCLUDES_PREFIX)
    offset = 0
    while text.startswith(_PUB_EXCLUDES_PREFIX, offset):
        count += 1
        offset += step
    return _PUB_EXCLUDES_PREFIX * count, text[offset:]


def _match_wrapper(template: str, pattern: re.Pattern[str], text: str) -> dict[str, str] | None:
    """Zerlegt Wrapper-Fehler mit zwei Feldern und beliebigem Trenner möglichst eindeutig.

    Kommt der Trenner (z.B. ': ' oder ' kann nicht aufgelöst werden: ') im Pfad
    oder Locknamen mehrfach vor, hat ein bekanntes inneres Fehler-Muster Vorrang.
    Bleibt die Trennstelle ohne bekanntes Leaf-Muster mehrdeutig, bleibt der
    Originaltext unverändert.
    """
    if template.endswith("{err}"):
        prefix, _, rest = template.partition("{")
        field_name, close_brace, middle = rest.partition("}")
        separator = middle.removesuffix("{err}")
        if close_brace == "}" and field_name != "err" and separator and text.startswith(prefix):
            body = text[len(prefix) :]
            separators = body.count(separator)
            # Nur tatsächlich geprüfte Endstücke zählen. Ein eindeutiger
            # Fehler ganz rechts bleibt auch bei langen Pfaden erkennbar.
            remaining = 1024 * 1024
            search_end = len(body)
            for _ in range(32):
                idx = body.rfind(separator, 0, search_end)
                if idx <= 0:
                    break
                remaining -= len(body) - idx - len(separator)
                if remaining < 0:
                    return None
                candidate_err = body[idx + len(separator) :]
                if candidate_err and _is_known_leaf_error(candidate_err):
                    return {field_name: body[:idx], "err": candidate_err}
                search_end = idx
            if separators > 1:
                return None
    match = pattern.match(text)
    return match.groupdict() if match is not None else None


def _parse_repo_error(text: str) -> tuple[str, str | None, dict[str, str] | None, str]:
    """Trennt Präfix sowie erkannte Wrapper-Fehler einmalig in (prefix, key, fields, inner)."""
    prefix, inner = _split_pub_excludes_prefix(text)
    for key, de_re, en_re in _WRAPPER_ERROR_PATTERNS:
        fields = _match_wrapper(TR[key]["de"], de_re, inner)
        if fields is not None:
            return prefix, key, fields, inner
        fields = _match_wrapper(TR[key]["en"], en_re, inner)
        if fields is not None:
            return prefix, key, fields, inner
    return prefix, None, None, inner


def _normalize_repo_error(value: object) -> object:
    """Vereinheitlicht sprachabhängige selbst erzeugte Fehlertexte älterer und neuer Snapshots."""
    if not isinstance(value, str):
        return value
    prefix, wrapper_key, fields, inner = _parse_repo_error(value)
    if wrapper_key is not None and fields is not None:
        normalized = {**fields, "err": _normalize_leaf_error(fields["err"])}
        return prefix + TR[wrapper_key]["en"].format(**normalized)
    return f"{prefix}{_normalize_leaf_error(inner)}"


def localize_repo_error(value: object, translate: Callable[..., str]) -> object:
    """Stellt einen erkannten selbst erzeugten Fehler in der aktiven Anzeigesprache dar."""
    if not isinstance(value, str):
        return value
    prefix, wrapper_key, fields, inner = _parse_repo_error(value)
    if wrapper_key is not None and fields is not None:
        canonical_err = _normalize_leaf_error(fields["err"])
        localized_err = _localize_leaf_error(canonical_err, translate)
        localized = {**fields, "err": localized_err}
        return prefix + translate(wrapper_key, **localized)
    canonical_inner = _normalize_leaf_error(inner)
    localized_inner = _localize_leaf_error(canonical_inner, translate)
    if localized_inner != canonical_inner or canonical_inner != inner:
        return f"{prefix}{localized_inner}"
    return value


def _comparison_finding(
    translate: Callable[..., str],
    kind: str,
    *,
    repo: str | None = None,
    remote: str | None = None,
    branch: str | None = None,
    field: str | None = None,
    side: str | None = None,
    here_label: str = "",
    there_label: str = "",
    location: str = "",
    **values,
) -> dict:
    aliases = _FINDING_FORMAT_FIELDS.get(kind, {})
    display = {aliases.get(name, name): value for name, value in values.items()}
    display.update(
        rel=repo, r=remote, br=branch, field=field, a=here_label, b=there_label, m=location
    )
    if "count" in values:
        display["n"] = values["count"]
    if "error" in values:
        display["e"] = localize_repo_error(values["error"], translate)
    if kind == "head":
        for key in ("oa", "ob"):
            display[key] = display[key] or translate("info_no_commits")
    elif kind == "operation":
        display["op"] = operation_label(values["operation"], translate)
    elif kind == "repo_field":
        if field in _DIFF_FIELD_KEYS:
            display["field"] = translate(_DIFF_FIELD_KEYS[field])
        if field == "remote_state":
            for key in ("va", "vb"):
                if display[key] is None:
                    display[key] = translate("err_unknown_short")
                    continue
                state_key = _DIFF_REMOTE_STATE_KEYS.get(display[key])
                if state_key:
                    display[key] = translate(state_key)
        elif field in ("conflicts", "stashes"):
            for key in ("va", "vb"):
                if display[key] is None:
                    display[key] = translate("err_unknown_short")
        elif field == "error":
            for key in ("va", "vb"):
                display[key] = localize_repo_error(display[key], translate)
    return {
        "type": kind,
        "category": FINDING_CATEGORIES[kind],
        "repo": json_safe_value(repo),
        "remote": json_safe_value(remote),
        "branch": json_safe_value(branch),
        "field": field,
        "side": side,
        "values": json_safe_value(values),
        "message": terminal_text(translate("diff_" + kind, **display)),
    }


_REMOTE_SECURITY_FIELDS = (
    "public",
    "mixed_public",
    "sync",
    "fetch_fingerprints",
    "push_fingerprints",
    "target_mismatch",
    "multiple_pushurls",
    "fetch_refspecs_safe",
    "fetch_refspec_fingerprint",
    "fetch_url_safe",
    "push_url_safe",
)


def _remote_security_changes(here: dict, there: dict, same_branch: bool) -> list[str]:
    def value(remote: dict, key: str):
        # Alte Snapshots speichern den Fingerprint einer einzelnen URL im Singular.
        if key == "fetch_fingerprints" and key not in remote:
            return [remote.get("fetch_fingerprint")]
        return remote.get(key)

    changed = [key for key in _REMOTE_SECURITY_FIELDS if value(here, key) != value(there, key)]
    if same_branch and here.get("branch_mapping_safe") != there.get("branch_mapping_safe"):
        changed.append("branch_mapping_safe")
    return changed


def _compare_remotes(
    make_finding: Callable[..., dict],
    here: dict,
    there: dict,
    rel: str,
    here_at: str,
    there_at: str,
    *,
    same_branch: bool,
    head_differs: bool,
    comparable_endpoints: bool,
) -> list[dict]:
    findings = []
    here_remotes, there_remotes = _remotes_by_name(here), _remotes_by_name(there)
    for side, location, mine, other in (
        ("here", here_at, here_remotes, there_remotes),
        ("there", there_at, there_remotes, here_remotes),
    ):
        for name in sorted(set(mine) - set(other)):
            findings.append(
                make_finding("remote_missing", repo=rel, remote=name, location=location, side=side)
            )

    # Das Sync-Remote zuerst, danach die übrigen Remotes nach Name.
    common = sorted(
        set(here_remotes) & set(there_remotes),
        key=lambda name: (
            not (here_remotes[name].get("sync") or there_remotes[name].get("sync")),
            name,
        ),
    )
    for name in common:
        here_remote, there_remote = here_remotes[name], there_remotes[name]
        changed_fields = _remote_security_changes(here_remote, there_remote, same_branch)
        if not comparable_endpoints:
            comparable = [
                k for k in changed_fields if k not in ("fetch_fingerprints", "push_fingerprints")
            ]
            if comparable != changed_fields:
                findings.append(make_finding("endpoint_incomparable", repo=rel, remote=name))
            changed_fields = comparable
        if changed_fields:
            findings.append(
                make_finding(
                    "remote_security", repo=rel, remote=name, changed_fields=changed_fields
                )
            )
        # Konfiguration bleibt vergleichbar, Tracking-Refs nach einem Fetch-Fehler nicht.
        if not same_branch or here_remote.get("fetch_failed") or there_remote.get("fetch_failed"):
            continue
        here_ahead, here_behind = here_remote.get("ahead"), here_remote.get("behind")
        there_ahead, there_behind = there_remote.get("ahead"), there_remote.get("behind")
        here_exists = bool(here_remote.get("branch_exists"))
        if here_exists != bool(there_remote.get("branch_exists")):
            findings.append(
                make_finding(
                    "remote_branch",
                    repo=rel,
                    remote=name,
                    branch=here.get("branch"),
                    location=here_at if here_exists else there_at,
                    side="here" if here_exists else "there",
                )
            )
        elif (here_ahead, here_behind) != (there_ahead, there_behind):
            findings.append(
                make_finding(
                    "remote_state",
                    repo=rel,
                    remote=name,
                    here_label=here_at,
                    there_label=there_at,
                    here_ahead=here_ahead,
                    here_behind=here_behind,
                    there_ahead=there_ahead,
                    there_behind=there_behind,
                )
            )
        elif (
            not head_differs
            and (here_remote.get("sync") or there_remote.get("sync"))
            and not (
                publication_content_current(here_remote)
                and publication_content_current(there_remote)
            )
            and (here_ahead or here_behind)
        ):
            findings.append(
                make_finding(
                    "sync_even", repo=rel, remote=name, ahead=here_ahead, behind=here_behind
                )
            )
    return findings


def _compare_branches(
    make_finding: Callable[..., dict],
    here: dict,
    there: dict,
    rel: str,
    here_at: str,
    there_at: str,
    *,
    head_differs: bool,
) -> list[dict]:
    findings = []
    here_branch, there_branch = here.get("branch"), there.get("branch")
    if here_branch != there_branch:
        findings.append(
            make_finding(
                "branch",
                repo=rel,
                here_label=here_at,
                there_label=there_at,
                here_branch=here_branch,
                there_branch=there_branch,
            )
        )
    if (
        "branches" not in here
        or "branches" not in there
        or here.get("branches_error")
        or there.get("branches_error")
    ):
        return findings
    here_branches = {branch["name"]: branch for branch in here["branches"]}
    there_branches = {branch["name"]: branch for branch in there["branches"]}
    for side, location, mine, other in (
        ("here", here_at, here_branches, there_branches),
        ("there", there_at, there_branches, here_branches),
    ):
        for name in sorted(set(mine) - set(other)):
            findings.append(
                make_finding(
                    "local_branch_missing", repo=rel, branch=name, location=location, side=side
                )
            )
    for name in sorted(set(here_branches) & set(there_branches)):
        here_entry, there_entry = here_branches[name], there_branches[name]
        if here_entry["oid"] != there_entry["oid"]:
            # Der aktuelle Branch hat bereits einen Befund aus den HEAD-Feldern.
            if not (head_differs and name == here_branch):
                findings.append(
                    make_finding(
                        "head",
                        repo=rel,
                        branch=name,
                        here_label=here_at,
                        there_label=there_at,
                        here_oid=here_entry["oid"],
                        there_oid=there_entry["oid"],
                    )
                )
        elif not here_entry["current"] and not there_entry["current"]:
            here_coverage = {
                "state": here_entry["coverage"],
                "uncovered_commits": here_entry.get("uncovered_commits"),
            }
            there_coverage = {
                "state": there_entry["coverage"],
                "uncovered_commits": there_entry.get("uncovered_commits"),
            }
            if here_coverage != there_coverage:
                findings.append(
                    make_finding(
                        "branch_coverage",
                        repo=rel,
                        branch=name,
                        here_coverage=here_coverage,
                        there_coverage=there_coverage,
                    )
                )
            elif here_entry["coverage"] == "uncovered":
                findings.append(
                    make_finding(
                        "branch_pending",
                        repo=rel,
                        branch=name,
                        count=here_entry["uncovered_commits"],
                    )
                )
    return findings


def _compare_submodules(
    make_finding: Callable[..., dict], here: dict, there: dict, rel: str
) -> list[dict]:
    if (
        "submodules" not in here
        or "submodules" not in there
        or here.get("submodules_error")
        or there.get("submodules_error")
    ):
        return []
    here_modules = [(snapshot_path_identity(module), module) for module in here["submodules"]]
    there_modules = [(snapshot_path_identity(module), module) for module in there["submodules"]]
    # Ein mehrdeutiger alter Anzeigename verhindert auch die Zuordnung auf der Gegenseite.
    unknown_labels = {
        module["path"] for identity, module in here_modules + there_modules if identity is None
    }
    here_by_path = {
        key: module
        for key, module in here_modules
        if key is not None and module["path"] not in unknown_labels
    }
    there_by_path = {
        key: module
        for key, module in there_modules
        if key is not None and module["path"] not in unknown_labels
    }
    fields = (
        "head_oid",
        "index_oid",
        "index_mode",
        "index_entries",
        "checked_out_oid",
        "initialized",
        "worktree_kind",
        "modified",
        "deleted",
        "untracked",
        "conflicts",
        "conflicted",
        "operation",
    )
    findings = []
    for path in sorted(set(here_by_path) | set(there_by_path)):
        here_module, there_module = here_by_path.get(path), there_by_path.get(path)
        if (here_module and here_module.get("error")) or (
            there_module and there_module.get("error")
        ):
            continue
        before = {key: here_module.get(key) for key in fields} if here_module else None
        after = {key: there_module.get(key) for key in fields} if there_module else None
        if before != after:
            findings.append(
                make_finding(
                    "submodule_state",
                    repo=rel,
                    path=snapshot_path_label(here_module or there_by_path[path]),
                    path_key=path,
                    here_state=before,
                    there_state=after,
                )
            )
    return findings


def _compare_repo_fields(
    make_finding: Callable[..., dict],
    here: dict,
    there: dict,
    rel: str,
    here_at: str,
    there_at: str,
) -> list[dict]:
    # Einen echten lokalen Fehler der anderen Seite auch bei einem Fetch-Fehler zeigen.
    here_error = "" if here.get("fetch_error") else (here.get("error") or "")
    there_error = "" if there.get("fetch_error") else (there.get("error") or "")
    fields = {
        "error": (here_error, there_error),
        "conflicts": (here.get("conflicts"), there.get("conflicts")),
        "stashes": (here.get("stashes"), there.get("stashes")),
    }
    if not (here.get("fetch_error") or there.get("fetch_error")):
        fields["remote_state"] = (here.get("remote_state"), there.get("remote_state"))
    result = []
    for name, (here_value, there_value) in fields.items():
        if name == "error":
            if _normalize_repo_error(here_value) == _normalize_repo_error(there_value):
                continue
        elif here_value == there_value:
            continue
        result.append(
            make_finding(
                "repo_field",
                repo=rel,
                field=name,
                here_label=here_at,
                there_label=there_at,
                here_value=here_value,
                there_value=there_value,
            )
        )
    return result


def _repo_local_findings(
    make_finding: Callable[..., dict], repo: dict, rel: str, side: str, location: str
) -> list[dict]:
    findings = []
    for remote in repo.get("remotes", []):
        if remote.get("content_error"):
            findings.append(
                make_finding(
                    "publication_inspection_failed",
                    repo=rel,
                    remote=remote["name"],
                    location=location,
                    error=remote["content_error"],
                    side=side,
                )
            )
    for key, kind in (
        ("worktrees_error", "worktree_inventory_failed"),
        ("submodules_error", "submodule_inventory_failed"),
    ):
        if repo.get(key):
            findings.append(
                make_finding(kind, repo=rel, location=location, error=repo[key], side=side)
            )
    for module in repo.get("submodules", []):
        if module.get("error"):
            findings.append(
                make_finding(
                    "submodule_inspection_failed",
                    repo=rel,
                    path=snapshot_path_label(module),
                    path_key=snapshot_path_identity(module),
                    location=location,
                    error=module["error"],
                    side=side,
                )
            )
    if repo.get("branches_error"):
        findings.append(
            make_finding(
                "branch_inventory_failed",
                repo=rel,
                location=location,
                error=repo["branches_error"],
                side=side,
            )
        )
    unknown_branches = sum(
        not branch["current"] and branch["coverage"] == "unknown"
        for branch in repo.get("branches", [])
    )
    if unknown_branches:
        findings.append(
            make_finding(
                "branch_coverage_unknown",
                repo=rel,
                location=location,
                count=unknown_branches,
                side=side,
            )
        )
    if repo.get("operation"):
        findings.append(
            make_finding(
                "operation", repo=rel, location=location, operation=repo["operation"], side=side
            )
        )
    dirty = sum(repo.get(key) or 0 for key in ("modified", "untracked", "deleted"))
    if dirty:
        findings.append(make_finding("dirty", repo=rel, location=location, count=dirty, side=side))
    return findings


def _group_snapshot_repos(repos: list[dict]) -> dict[str, list[dict]]:
    groups: dict[str, list[dict]] = {}
    for repo in repos:
        groups.setdefault(repo["rel"], []).append(repo)
    return groups


def _graph_measurement_valid(repo: object) -> bool:
    # Der Scan verwirft die HEAD-Identität und das Inventar, wenn sich Refs
    # während der Messung bewegt haben. Die bis dahin gezählten Deltas sind
    # kein Befund. Unbekannte HEADs älterer Snapshots bleiben vergleichbar.
    return not (
        status_value(repo, "head_oid") == ""
        and status_value(repo, "error")
        and status_value(repo, "branches_error")
    )


def _endpoint_version(snapshot: dict) -> object:
    # Die erste Änderung der SSH-Identität war nur an der Produktversion erkennbar.
    return snapshot.get(
        "endpoint_identity_version", 2 if snapshot.get("version") == "0.34.7" else 1
    )


def diff_findings(
    here: dict, there: dict, here_name: str, there_name: str, *, translate: Callable[..., str]
) -> list[dict]:
    """Zwei Zustandsobjekte in stabile Befunde und lokalisierte Anzeigetexte vergleichen."""
    make_finding = partial(_comparison_finding, translate)
    findings = []
    if here.get("version") != there.get("version"):
        findings.append(
            make_finding(
                "version",
                here_label=here_name,
                there_label=there_name,
                here_version=here.get("version"),
                there_version=there.get("version"),
            )
        )
    here_at, there_at = _loc(translate, here_name), _loc(translate, there_name)
    here_groups = _group_snapshot_repos(here.get("repos", []))
    there_groups = _group_snapshot_repos(there.get("repos", []))
    ambiguous = {
        rel
        for rel in set(here_groups) | set(there_groups)
        if len(here_groups.get(rel, [])) > 1 or len(there_groups.get(rel, [])) > 1
    }
    for rel in sorted(ambiguous):
        findings.append(make_finding("ambiguous_repo", repo=terminal_text(rel)))
    for side, location, mine, other in (
        ("here", here_at, here_groups, there_groups),
        ("there", there_at, there_groups, here_groups),
    ):
        for rel in sorted(set(mine) - set(other) - ambiguous):
            findings.append(make_finding("only_on", repo=rel, location=location, side=side))

    failed_fetches = {"here": 0, "there": 0}
    comparable = (set(here_groups) & set(there_groups)) - ambiguous
    for rel in sorted(comparable):
        here_repo, there_repo = here_groups[rel][0], there_groups[rel][0]
        graph_valid = _graph_measurement_valid(here_repo) and _graph_measurement_valid(there_repo)
        branch = here_repo.get("branch")
        same_branch = (
            graph_valid
            and branch == there_repo.get("branch")
            and branch
            not in (
                None,
                "?",
                "(detached)",
            )
        )
        here_oid, there_oid = here_repo.get("head_oid", ""), there_repo.get("head_oid", "")
        head_differs = same_branch and here_oid != "" and there_oid != "" and here_oid != there_oid
        if head_differs:
            findings.append(
                make_finding(
                    "head",
                    repo=rel,
                    branch=branch,
                    here_label=here_at,
                    there_label=there_at,
                    here_oid=here_oid,
                    there_oid=there_oid,
                )
            )
        findings.extend(
            _compare_remotes(
                make_finding,
                here_repo,
                there_repo,
                rel,
                here_at,
                there_at,
                same_branch=same_branch,
                head_differs=head_differs,
                comparable_endpoints=_endpoint_version(here) == _endpoint_version(there),
            )
        )
        if graph_valid:
            findings.extend(
                _compare_branches(
                    make_finding,
                    here_repo,
                    there_repo,
                    rel,
                    here_at,
                    there_at,
                    head_differs=head_differs,
                )
            )
        findings.extend(_compare_submodules(make_finding, here_repo, there_repo, rel))
        findings.extend(
            _compare_repo_fields(make_finding, here_repo, there_repo, rel, here_at, there_at)
        )
        for side, location, repo in (("here", here_at, here_repo), ("there", there_at, there_repo)):
            if repo.get("fetch_error"):
                failed_fetches[side] += 1
            findings.extend(_repo_local_findings(make_finding, repo, rel, side, location))
    for side, location in (("here", here_at), ("there", there_at)):
        if failed_fetches[side]:
            findings.append(
                make_finding(
                    "fetch_failed_side", location=location, count=failed_fetches[side], side=side
                )
            )
    return findings
