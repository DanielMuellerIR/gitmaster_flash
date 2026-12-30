"""Erstellt eine private, eigenständige HTML-Vorschau aus einem lokalen Scan."""

from __future__ import annotations

import argparse
import base64
import json
import os
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import gitmaster_flash as g  # noqa: E402


def row(st: g.RepoStatus) -> dict:
    """Nur sichtbare Metadaten exportieren, keine URLs, Dateiinhalte oder Git-Fehlertexte."""
    branches = sorted(st.branches, key=lambda b: not b.is_head)
    named_branch = st.branch not in ("", "?", "(detached)")
    remotes = []
    for remote in st.remotes:
        uncertain = bool(
            st.scan_verify_error
            or remote.content_error
            or g.remote_access_problem(remote, named_branch)
        )
        remotes.append(
            {
                "name": g.terminal_text(remote.name),
                "sync": remote.is_sync,
                "public": remote.public,
                "ahead": remote.ahead,
                "behind": remote.behind,
                "missing": named_branch and not uncertain and not remote.branch_exists,
                "error": uncertain,
                "equal": named_branch and not uncertain and g.publication_content_current(remote),
                "different": remote.content_equal is False,
                "history": remote.history_differs,
            }
        )
    return {
        "name": g.display_git_path(st.rel),
        "branch": g.terminal_text(st.branch),
        "namedBranch": named_branch,
        "oid": (st.head_oid or "")[:8],
        "modified": st.modified,
        "deleted": st.deleted,
        "untracked": st.untracked,
        "conflicts": st.conflicts,
        "operation": g.terminal_text(st.operation),
        "stashes": len(st.stashes),
        "modules": st.submodule_review_count,
        "otherBranches": st.branch_review_count,
        "access": g.repo_matches_view(st, "access"),
        "unknown": bool(st.error and not st.fetch_error),
        "publish": st.publication_pending,
        "review": not st.clean_and_synced,
        "files": [[f.code, g.display_git_path(f.path)] for f in st.files[:80]],
        "branches": [[g.terminal_text(b.name), b.oid[:8], b.date, b.coverage] for b in branches],
        "remotes": remotes,
    }


def document(data: dict) -> str:
    """Alle Ressourcen lokal einbetten. Auch Git-Pfade dürfen keine HTML-Tags öffnen."""
    html = (HERE / "index.html").read_text(encoding="utf-8")
    palette = (HERE / "theme.css").read_text(encoding="utf-8")
    html = html.replace('<link rel="stylesheet" href="theme.css">', f"<style>{palette}</style>")
    css = (HERE / "style.css").read_text(encoding="utf-8")
    for name in ("Geist", "GeistMono"):
        font = f"fonts/{name}.woff2"
        css = css.replace(
            font,
            "data:font/woff2;base64,"
            + base64.b64encode((HERE / font).read_bytes()).decode("ascii"),
        )
    html = html.replace('<link rel="stylesheet" href="style.css">', f"<style>{css}</style>")
    for script in (
        "actions.js",
        "demo.js",
        "publication.js",
        "editor.js",
        "stashes.js",
        "workspace.js",
        "folders.js",
        "updates.js",
        "app.js",
    ):
        code = (HERE / script).read_text(encoding="utf-8")
        html = html.replace(f'<script src="{script}"></script>', f"<script>{code}</script>")
    icon = base64.b64encode((HERE / "icon.png").read_bytes()).decode("ascii")
    html = html.replace('"icon.png"', f'"data:image/png;base64,{icon}"')
    license_text = (HERE / "fonts/Geist-OFL.txt").read_text(encoding="utf-8")
    html = html.replace("<!-- FONT-LICENSE -->", f"<!-- {license_text} -->")
    return html.replace("<!-- SNAPSHOT -->", json.dumps(data).replace("<", r"\u003c"))


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("output", type=Path, help="Neue private HTML-Datei außerhalb des Projekts")
    args = parser.parse_args()
    root = args.root.expanduser().resolve(strict=True)
    target = args.output.expanduser()
    if not root.is_dir() or target.suffix != ".html" or HERE.parent in target.resolve().parents:
        parser.error("Scan-Ordner und neue .html-Datei außerhalb des Projekts angeben.")
    if target.exists():
        parser.error("Die Ausgabedatei existiert bereits.")
    # Auch ein fehlendes Objekt in einem Teilklon soll keinen Netzabruf auslösen.
    os.environ["GIT_NO_LAZY_FETCH"] = "1"
    os.environ["GIT_ALLOW_PROTOCOL"] = ""
    statuses = g.collect_all(root, g.load_config(create=False), fetch=False)
    page = document(
        {
            "root": g.display_git_path(root.name or str(root)),
            "time": g.utc_now(),
            "repos": [row(st) for st in statuses],
        }
    )
    fd = os.open(target, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
    with os.fdopen(fd, "w", encoding="utf-8") as handle:
        handle.write(page)
    print(f"Private Vorschau mit {len(statuses)} Repositories erstellt.")


if __name__ == "__main__":
    main()
