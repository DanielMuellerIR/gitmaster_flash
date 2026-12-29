"""Offline-Entwurf mit echter Arbeitskopie und bösartigen Anzeigetexten prüfen."""

import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from gmf_test_support import create_repo, isolated_git_environment

import gitmaster_flash as g
from desktop import preview


def snapshot(html):
    return json.loads(html.split('id="snapshot">', 1)[1].split("</script>", 1)[0])


class PreviewTests(unittest.TestCase):
    def test_native_version_matches_the_product(self):
        manifest = (preview.HERE.parent / "Cargo.toml").read_text(encoding="utf-8")
        package = manifest.split("[workspace.package]", 1)[1].split("[", 1)[0]
        self.assertIn(f'version = "{g.__version__}"', package.splitlines())

    def test_incomplete_measurement_is_not_evidence_of_a_missing_branch(self):
        repo = g.RepoStatus(Path("demo"), "demo", branch="(detached)")
        repo.remotes = [g.RemoteStatus("example", public=True)]
        self.assertFalse(preview.row(repo)["remotes"][0]["missing"])
        repo.branch = "main"
        self.assertTrue(preview.row(repo)["remotes"][0]["missing"])
        repo.scan_verify_error = "changed"
        data = preview.row(repo)["remotes"][0]
        self.assertTrue(data["error"])
        self.assertFalse(data["missing"])

    def test_metadata_cannot_inject_html(self):
        value = "</script><img src=x onerror=alert(1)>"
        repo = g.RepoStatus(Path("demo"), value, branch="main")
        repo.files = [g.ChangedFile("U", value, "??")]
        repo.error = "private diagnostic"
        html = preview.document({"repos": [preview.row(repo)]})
        self.assertNotIn(value, html)
        self.assertNotIn("private diagnostic", html)
        self.assertEqual(snapshot(html)["repos"][0]["files"], [["U", value]])

    def test_local_export_does_not_replace_an_existing_file_or_read_file_contents_into_html(self):
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            env = isolated_git_environment(folder)
            env["PYTHONDONTWRITEBYTECODE"] = "1"

            with patch.dict(os.environ, env, clear=True):
                repo = create_repo(folder)
            (repo / "README.md").write_text("private body", encoding="utf-8")
            output = folder / "preview.html"
            command = [
                sys.executable,
                "-B",
                str(preview.HERE / "preview.py"),
                str(repo),
                str(output),
            ]
            subprocess.run(command, env=env, check=True, timeout=30, capture_output=True)
            html = output.read_text(encoding="utf-8")
            self.assertNotIn("private body", html)
            self.assertNotIn(str(repo), html)
            self.assertNotIn("<script src=", html)
            self.assertNotIn('href="style.css"', html)
            self.assertNotIn('href="theme.css"', html)
            self.assertNotIn('"icon.png"', html)
            self.assertIn("data:image/png;base64,", html)
            self.assertIn("--action-hover:", html)
            self.assertEqual(html.count("data:font/woff2;base64,"), 2)
            self.assertIn("SIL OPEN FONT LICENSE", html)
            (record,) = snapshot(html)["repos"]
            self.assertEqual(record["files"], [["M", "README.md"]])
            self.assertEqual(record["branch"], "main")
            self.assertEqual(output.stat().st_mode & 0o077, 0)
            again = subprocess.run(command, env=env, capture_output=True, timeout=30)
            self.assertNotEqual(again.returncode, 0)
            self.assertEqual(output.read_text(encoding="utf-8"), html)
            self.assertEqual((repo / "README.md").read_text(encoding="utf-8"), "private body")
