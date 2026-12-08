"""Remote-Konfiguration aus echten Git-Repos ohne Netz lesen."""

import os
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import gitmaster_flash as g


class RemoteConfigurationTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="gmf-remote-config-")
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.global_config = self.root / "global.cfg"
        env = {**g._demo_env(), "GIT_CONFIG_GLOBAL": str(self.global_config)}
        environment = patch.dict(os.environ, env, clear=True)
        environment.start()
        self.addCleanup(environment.stop)
        self.repo = self.root / "project"
        g._dgit(self.root, "init", "-q", "-b", "main", str(self.repo))

    def test_targeted_and_bulk_reads_keep_includes_order_and_effective_urls(self):
        self.global_config.write_text(
            '[url "https://example.invalid/general/"]\n insteadOf = alias:\n'
            '[url "https://example.invalid/specific/"]\n insteadOf = alias:deep/\n'
            '[url "ssh://example.invalid/"]\n pushInsteadOf = alias:\n'
        )
        included = self.root / "remotes.cfg"
        first_fetch = "+refs/heads/*:refs/remotes/Team.Core/*"
        second_fetch = "^refs/heads/ignored"
        included.write_text(
            f'[remote "Team.Core"]\n url = alias:deep/first.git\n fetch = {first_fetch}\n'
            f" url = alias:second.git\n fetch = {second_fetch}\n"
            '[remote "team.core"]\n url = alias:lowercase.git\n'
            '[remote "Team.Core.extra"]\n url = alias:neighbor.git\n'
        )
        g._dgit(self.repo, "config", "include.path", str(included))

        remote = g.read_remote_config_or_none(self.repo, g.DEFAULT_CONFIG, "Team.Core")
        self.assertIsNotNone(remote)
        self.assertEqual(remote, g.read_remote_configs(self.repo, g.DEFAULT_CONFIG)["Team.Core"])
        self.assertEqual(
            remote.settings,
            [
                ("url", "alias:deep/first.git"),
                ("fetch", first_fetch),
                ("url", "alias:second.git"),
                ("fetch", second_fetch),
            ],
        )
        self.assertEqual(
            remote.fetch_urls,
            [
                "https://example.invalid/specific/first.git",
                "https://example.invalid/general/second.git",
            ],
        )
        self.assertEqual(
            remote.push_urls,
            [
                "ssh://example.invalid/deep/first.git",
                "ssh://example.invalid/second.git",
            ],
        )

        g._dgit(self.repo, "config", "remote.Team.Core.pushurl", "alias:deep/explicit.git")
        remote = g.read_remote_config_or_none(self.repo, g.DEFAULT_CONFIG, "Team.Core")
        self.assertIsNotNone(remote)
        self.assertEqual(remote.push_urls, ["https://example.invalid/specific/explicit.git"])

    def test_local_remote_url_keeps_unicode_line_separator(self):
        target = self.root / "one\u2028folder.git"
        g._dgit(self.repo, "remote", "add", "origin", str(target))
        remote = g.read_remote_configs(self.repo, g.DEFAULT_CONFIG)["origin"]
        self.assertEqual(remote.fetch_urls, [str(target)])
        self.assertEqual(remote.push_urls, [str(target)])
        self.assertEqual(g.remote_fetch_url(remote), str(target.resolve()))

    def test_raw_line_feed_invalidates_only_the_affected_url_direction(self):
        target = self.root / "one\nfolder.git"
        g._dgit(self.repo, "remote", "add", "origin", str(target))
        push = self.root / "push.git"
        g._dgit(self.repo, "config", "remote.origin.pushurl", str(push))
        remote = g.read_remote_configs(self.repo, g.DEFAULT_CONFIG)["origin"]
        self.assertEqual(remote.fetch_invalid_reason, "unsafe_url")
        self.assertIsNone(g.remote_fetch_url(remote))
        self.assertEqual(g.remote_push_url(remote), str(push.resolve()))

    def test_unusable_neighbor_url_does_not_hide_requested_remote(self):
        g._dgit(self.repo, "remote", "add", "origin", "../remote.git")
        g._dgit(self.repo, "config", "remote.other.url", "\n")

        remotes = g.read_remote_configs(self.repo, g.DEFAULT_CONFIG)
        broken = remotes["other"]
        self.assertEqual(broken.fetch_invalid_reason, "unsafe_url")
        self.assertEqual(broken.fetch_urls, ["\n"])
        fingerprints = g.endpoint_fingerprints(broken.fetch_urls, broken.fetch_targets)
        self.assertNotEqual(fingerprints, g.endpoint_fingerprints(["other\n"], []))
        self.assertEqual(len(fingerprints), 1)
        remote = g.read_remote_config_or_none(self.repo, g.DEFAULT_CONFIG, "origin")
        self.assertIsNotNone(remote)
        self.assertEqual(remote.fetch_urls, ["../remote.git"])

    def test_an_empty_url_among_valid_urls_blocks_only_its_direction(self):
        g._dgit(self.repo, "remote", "add", "origin", "../fetch.git")
        g._dgit(self.repo, "remote", "add", "archive", "../archive.git")
        g._dgit(self.repo, "config", "--add", "remote.origin.pushurl", "")
        g._dgit(self.repo, "config", "--add", "remote.origin.pushurl", "../push.git")

        # Git kann mit einer leeren Mehrfach-Option die Liste zurücksetzen.
        # Gültige effektive Ausgabe darf dadurch nicht gesperrt werden.
        actual = g.read_remote_configs(self.repo, g.DEFAULT_CONFIG)["origin"]
        self.assertEqual(actual.push_urls, ["../push.git"])
        self.assertIsNotNone(g.remote_push_url(actual))

        git = g._required_git

        def malformed_push_output(repo, *args, **kwargs):
            if args == ("remote", "get-url", "--push", "--all", "--", "origin"):
                return subprocess.CompletedProcess(args, 0, "\n../push.git\n", "")
            return git(repo, *args, **kwargs)

        with patch.object(g, "_required_git", side_effect=malformed_push_output):
            remotes = g.read_remote_configs(self.repo, g.DEFAULT_CONFIG)
        origin = remotes["origin"]
        self.assertEqual(origin.push_invalid_reason, "unsafe_url")
        self.assertEqual(origin.push_urls, ["", "../push.git"])
        self.assertIsNone(g.remote_push_url(origin))
        self.assertIsNotNone(g.remote_fetch_url(origin))
        self.assertTrue(remotes["archive"].transfer_safe)
        self.assertEqual(len(g.endpoint_fingerprints(origin.push_urls, origin.push_targets)), 2)

    def test_dotted_neighbor_does_not_authorize_a_legacy_remote(self):
        g._dgit(self.repo, "remote", "add", "origin.extra", "../neighbor.git")
        legacy = self.repo / ".git" / "remotes"
        legacy.mkdir()
        (legacy / "origin").write_text("URL: ../legacy.git\n")

        self.assertIsNone(g.read_remote_config_or_none(self.repo, g.DEFAULT_CONFIG, "origin"))
        self.assertEqual(list(g.read_remote_configs(self.repo, g.DEFAULT_CONFIG)), ["origin.extra"])

    def test_transport_guard_prioritizes_git_proxy_over_earlier_http_proxy(self):
        g._dgit(self.repo, "config", "http.proxy", "http://proxy.example.invalid:9")
        g._dgit(self.repo, "config", "core.gitProxy", "none")

        self.assertEqual(g.repo_transport_override(self.repo, 10), "core.gitProxy")


if __name__ == "__main__":
    unittest.main()
