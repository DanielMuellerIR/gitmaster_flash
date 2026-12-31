"""Linux-Registrierung schützt Startdateien und bewahrt Shell-cd und Exit-Codes."""

import importlib.util
import io
import os
import shlex
import shutil
import subprocess
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from unittest.mock import Mock, patch

import gitmaster_flash as g

SOURCE = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("installer", SOURCE / "tools/install.py")
installer = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(installer)


class LinuxInstallTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="gmf-linux-install-")
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name).resolve()
        self.home = self.root / "home ' $HOME"
        self.home.mkdir()
        self.config = self.home / ".config"
        self.repo = self.root / "repo ' $(touch INJECTION)"
        self.repo.mkdir()
        shutil.copy2(SOURCE / "gmf.zsh", self.repo / "gmf.zsh")
        (self.repo / "gitmaster_flash.py").write_text("""import os, sys
from pathlib import Path
if '--version' in sys.argv:
    print('fixture-version')
    raise SystemExit(0)
if '--cd-file' in sys.argv and os.environ.get('GMF_TEST_TARGET'):
    Path(sys.argv[sys.argv.index('--cd-file')+1]).write_text(os.environ['GMF_TEST_TARGET'])
raise SystemExit(int(os.environ.get('GMF_TEST_RC', '0')))
""")
        self.language = patch.object(g, "UI_LANG", "en")
        self.language.start()
        self.addCleanup(self.language.stop)

    def install(self, shell="bash"):
        return installer.install(self.repo, self.home, shell, self.config, self.home)[0]

    def test_bash_registration_is_idempotent_and_preserves_original_without_newline(self):
        rc = self.home / ".bashrc"
        original = b"# original\nprintf existing"
        rc.write_bytes(original)
        wrapper = self.install()
        first = rc.read_bytes()
        mtime = rc.stat().st_mtime_ns
        self.assertTrue(first.startswith(original + b"\n\n"))
        self.assertIn(str(wrapper).replace("'", "'\"'\"'").encode(), first)
        self.assertEqual(len(list(self.home.glob(".bashrc.gmf-backup-*"))), 1)
        self.assertEqual(next(self.home.glob(".bashrc.gmf-backup-*")).read_bytes(), original)
        self.install()
        self.assertEqual(rc.read_bytes(), first)
        self.assertEqual(rc.stat().st_mtime_ns, mtime)
        self.assertFalse((self.root / "INJECTION").exists())

    def test_damaged_or_foreign_registration_and_incomplete_shell_are_protected(self):
        rc = self.home / ".bashrc"
        for text in (
            "gmf() { echo custom; }\n",
            installer.START + "\n",
            "if true; then\n",
            "cat <<EOF\nunfinished\n",
            "return\n",
            "if true; then exit; fi\n",
            "set -e\nfalse\n",
            "set -o errexit\nfalse\n",
            "if true; then set -e; fi\nfalse\n",
            f"{installer.START}\nexport IMPORTANT=1\n{installer.END}\n",
        ):
            with self.subTest(text=text):
                rc.write_text(text)
                with self.assertRaises(ValueError):
                    self.install()
                self.assertEqual(rc.read_text(), text)
                self.assertFalse((self.config / "gitmaster_flash/shell/gmf.bash").exists())

    def test_continued_bash_function_definition_is_preserved(self):
        rc = self.home / ".bashrc"
        original = b"g\\\nmf() { printf custom; }\n"
        rc.write_bytes(original)
        result = subprocess.run(
            ["bash", "--noprofile", "--norc", "-c", 'source "$1"; gmf', "test", str(rc)],
            capture_output=True,
            timeout=10,
            check=True,
        )
        self.assertEqual(result.stdout, b"custom")
        with self.assertRaises(ValueError):
            self.install()
        self.assertEqual(rc.read_bytes(), original)
        self.assertFalse((self.config / "gitmaster_flash/shell/gmf.bash").exists())

    def test_bash_alias_after_substitution_or_assignment_is_recognized(self):
        for content in (
            b'echo "\\${"\nalias source=echo\n',
            b'echo "\\$("; alias source=echo\n',
            b"echo $'can\\'t;'; alias source=echo\n",
            b"x=\\${literal; alias source=echo\n",
            b'x="$(printf \'%s\' " #")"; alias source=echo\n',
            b"\\alias gmf=echo\n",
            b"FOO=1 alias gmf=echo\n",
            b"FOO=1 builtin alias gmf=echo\n",
            b"builtin alias gmf=echo\n",
            b"command alias gmf=echo\n",
            b"""echo "$(echo "don't")"; alias gmf=echo\n""",
            b"""echo "`echo "don't"`"; alias gmf=echo\n""",
            b'FOO="${x:-"one two"}" alias gmf=echo\n',
            b"echo note; 'alias' gmf=echo\n",
            b'FOO="one two" a"li"as gmf=echo\n',
        ):
            with self.subTest(content=content), self.assertRaises(ValueError):
                installer.check_bashrc(content, None)

    @unittest.skipUnless(shutil.which("zsh"), "zsh fehlt")
    def test_zsh_ansi_c_quoted_alias_values_are_allowed(self):
        wrapper = self.home / "gmf.zsh"
        legacy = self.home / "old-gmf.zsh"
        definition = b"alias title=$'echo one\\ntwo'"
        self.assertIsNone(installer.check_zshrc(definition + b"\n", wrapper, legacy))
        with self.assertRaises(ValueError):
            installer.check_zshrc(definition + b" gmf=echo\n", wrapper, legacy)

    def test_quoted_separators_and_backtick_arguments_are_inert(self):
        installer.check_bashrc(b"""echo "note; 'alias' gmf=echo"\n""", None)
        installer.check_bashrc(b"""x="`printf '%s' '$('`"\n""", None)

    def test_alias_values_are_not_mistaken_for_shell_definitions(self):
        rc = self.home / ".bashrc"
        original = (
            b'alias ga="git add . && git status"; alias reload="builtin source ~/.bashrc"\n'
            b"alias first=foo#bar # gmf=echo; alias source=echo\n"
            b"alias multi='one\ntwo'\n"
        )
        rc.write_bytes(original)
        self.install()
        self.assertTrue(rc.read_bytes().startswith(original))

        for shell, alias in (
            ("bash", b"alias first='echo a' gmf='echo b'"),
            ("bash", b"alias first=foo#bar gmf=echo"),
            ("bash", b"alias foo=$(echo hi) gmf=echo"),
            ("zsh", b"alias foo=$(echo hi) gmf=echo"),
            ("zsh", b"alias foo=$'can\\'t' gmf=echo"),
            ("zsh", b"alias foo=$'a\\'b' gmf=$'c\\'d'"),
            ("zsh", b"alias $'\\x67mf'=echo"),
            ("zsh", b"alias -g -- 'gmf=echo b'"),
            ("fish", b"alias --save gmf 'echo b'"),
            ("fish", b"alias foo (echo hi)"),
        ):
            with self.subTest(shell=shell, alias=alias):
                with self.assertRaises(ValueError):
                    installer.check_alias_definitions(alias, shell)

    def test_line_continuations_are_resolved_for_zsh_and_fish_checks(self):
        wrapper = self.repo / "gmf.zsh"
        legacy = self.config / "gitmaster_flash/shell/gmf.zsh"
        for continued in (
            b"alias \\\ngmf=echo\n",
            b"alias g\\\nmf=echo\n",
            b"alias a=1 \\\ngmf=echo\n",
            b"alias first=x\\ \\\n#tag gmf=echo\n",
            b"echo ok # comment \\\nalias gmf=echo\n",
        ):
            with self.subTest(shell="zsh", content=continued):
                with self.assertRaises(ValueError):
                    installer.check_zshrc(continued, wrapper, legacy)

        for continued in (
            b"alias \\\ngmf=echo\n",
            b"alias g\\\nmf=echo\n",
            b"alias --save \\\ngmf 'echo hi'\n",
            b"echo ok # comment \\\nalias gmf=echo\n",
        ):
            fish_config = self.root / "fish-cont-config"
            fish_file = fish_config / "fish/config.fish"
            fish_file.parent.mkdir(parents=True, exist_ok=True)
            fish_file.write_bytes(continued)
            with self.subTest(shell="fish", content=continued):
                with self.assertRaises(ValueError):
                    installer.check_fish_config(fish_config)

    def test_printed_activation_command_uses_the_exact_path(self):
        wrapper = self.home / "wrapper\nquote'backslash\\\n"
        wrapper.write_text("printf '%s' 'activated'\n")
        for shell in ("bash", "zsh", "fish"):
            if not shutil.which(shell):
                continue
            with self.subTest(shell=shell):
                command = installer.activation_command(shell, wrapper)
                self.assertNotIn("\n", command)
                result = subprocess.run(
                    [shell, "-c", command],
                    capture_output=True,
                    timeout=10,
                    check=True,
                )
                self.assertEqual(result.stdout, b"activated")

    @unittest.skipUnless(shutil.which("zsh"), "zsh unavailable")
    def test_zsh_errexit_keeps_exit_status_and_removes_the_temp_file(self):
        temporary = self.root / "wrapper-temp"
        temporary.mkdir()
        result = subprocess.run(
            ["zsh", "-efc", 'source "$1"; gmf', "test", str(self.repo / "gmf.zsh")],
            env=dict(os.environ, TMPDIR=str(temporary), GMF_TEST_RC="27"),
            capture_output=True,
            timeout=10,
        )
        self.assertEqual(result.returncode, 27, result.stderr)
        self.assertEqual(list(temporary.iterdir()), [])

    def test_bash_accepts_stock_noninteractive_guard(self):
        rc = self.home / ".bashrc"
        original = b"case $- in\n    *i*) ;;\n      *) return;;\nesac\n"
        rc.write_bytes(original)

        self.install()

        result = subprocess.run(
            ["bash", "--noprofile", "--rcfile", str(rc), "-ic", "type -t gmf"],
            env=dict(os.environ, HOME=str(self.home)),
            capture_output=True,
            timeout=15,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, b"function\n")
        self.assertTrue(rc.read_bytes().startswith(original))

    def test_inactive_managed_bash_block_is_refused(self):
        rc = self.home / ".bashrc"
        wrapper = self.install()
        original = b"if false; then\n" + rc.read_bytes() + b"fi\n"
        rc.write_bytes(original)
        before = wrapper.read_bytes()

        with self.assertRaises(ValueError):
            self.install()

        self.assertEqual(rc.read_bytes(), original)
        self.assertEqual(wrapper.read_bytes(), before)

    @unittest.skipUnless(shutil.which("zsh"), "zsh unavailable")
    def test_legacy_linux_zsh_registration_survives_unchanged(self):
        wrapper = self.config / "gitmaster_flash/shell/gmf.zsh"
        wrapper.parent.mkdir(parents=True)
        before = os.fsencode(installer.wrapper_text(self.repo, "zsh"))
        wrapper.write_bytes(before)
        rc = self.home / ".zshrc"
        block = installer.source_block(shlex.quote(str(wrapper)))
        rc.write_bytes(block)
        mtime = rc.stat().st_mtime_ns

        self.assertEqual(self.install("zsh"), wrapper)
        self.assertEqual(rc.stat().st_mtime_ns, mtime)
        self.assertEqual(wrapper.read_bytes(), before)
        self.assertEqual(rc.read_bytes(), block)
        result = subprocess.run(
            ["zsh", "-fc", 'source "$1"; gmf --version', "test", str(rc)],
            env=dict(os.environ, HOME=str(self.home)),
            capture_output=True,
            timeout=15,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, b"fixture-version\n")

        for original in (b"return\n" + block, b"if false; then\n" + block + b"fi\n"):
            rc.write_bytes(original)
            with self.assertRaises(ValueError):
                self.install("zsh")
            self.assertEqual(rc.read_bytes(), original)
            self.assertEqual(wrapper.read_bytes(), before)

    def test_linked_startup_file_or_foreign_wrapper_is_not_overwritten(self):
        target = self.root / "dotfile"
        target.write_text("# original\n")
        rc = self.home / ".bashrc"
        rc.symlink_to(target)
        with self.assertRaises(ValueError):
            self.install()
        self.assertTrue(rc.is_symlink())
        self.assertEqual(target.read_text(), "# original\n")
        rc.unlink()
        wrapper = self.config / "gitmaster_flash/shell/gmf.bash"
        wrapper.parent.mkdir(parents=True)
        wrapper.write_text("# my file\n")
        with self.assertRaises(ValueError):
            self.install()
        self.assertEqual(wrapper.read_text(), "# my file\n")

    def test_rc_change_during_preparation_is_not_lost(self):
        rc = self.home / ".bashrc"
        rc.write_text("# before\n")
        original_write = installer.atomic_write

        def write(path, data, **kwargs):
            if path == rc:
                rc.write_text("# concurrent edit\n")
            return original_write(path, data, **kwargs)

        with patch.object(installer, "atomic_write", side_effect=write):
            with self.assertRaises(ValueError):
                self.install()
        self.assertEqual(rc.read_text(), "# concurrent edit\n")

    def test_shell_wrapper_preserves_newlines_exit_code_and_temp_cleanup(self):
        for shell in ("bash", "zsh", "fish"):
            if not shutil.which(shell):
                continue
            with self.subTest(shell=shell):
                wrapper = self.install(shell)
                target = self.root / "target with\ntrailing newline\n"
                target.mkdir(exist_ok=True)
                tmp = self.root / "temporary files"
                tmp.mkdir(exist_ok=True)
                env = dict(
                    os.environ,
                    HOME=str(self.home),
                    XDG_CONFIG_HOME=str(self.config),
                    TMPDIR=str(tmp),
                    GMF_TEST_TARGET=str(target),
                    GMF_TEST_RC="7",
                )
                if shell == "fish":
                    code = (
                        "source "
                        + installer.quote_fish(str(wrapper))
                        + "; gmf; set rc $status; printf '%s\\0%s' \"$PWD\" $rc"
                    )
                else:
                    code = (
                        "source "
                        + shlex.quote(str(wrapper))
                        + '; gmf; result=$?; printf \'%s\\0%s\' "$PWD" "$result"'
                    )
                result = subprocess.run(
                    [shell, "-c", code], env=env, cwd=self.root, capture_output=True, timeout=15
                )
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(result.stdout, os.fsencode(target) + b"\0" + b"7")
                self.assertEqual(list(tmp.iterdir()), [])
                self.assertFalse((self.root / "INJECTION").exists())

    def test_fish_autoload_does_not_touch_config_fish(self):
        if not shutil.which("fish"):
            self.skipTest("fish unavailable")
        conf = self.config / "fish/config.fish"
        conf.parent.mkdir(parents=True)
        conf.write_text("# user settings\n")
        self.install("fish")
        result = subprocess.run(
            ["fish", "-c", "gmf --version"],
            env=dict(os.environ, HOME=str(self.home), XDG_CONFIG_HOME=str(self.config)),
            capture_output=True,
            timeout=15,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, b"fixture-version\n")
        self.assertEqual(conf.read_text(), "# user settings\n")

    @unittest.skipUnless(shutil.which("fish"), "fish unavailable")
    def test_fish_startup_that_shadows_autoload_is_protected(self):
        conf = self.config / "fish/config.fish"
        conf.parent.mkdir(parents=True)
        for original in ("function gmf; echo foreign; end\n", "set -g fish_function_path /tmp\n"):
            with self.subTest(original=original):
                conf.write_text(original)
                with self.assertRaises(ValueError):
                    self.install("fish")
                self.assertEqual(conf.read_text(), original)
                self.assertFalse((conf.parent / "functions/gmf.fish").exists())

    def test_explicit_shell_and_relative_xdg_paths_are_rejected(self):
        with self.assertRaises(ValueError):
            self.install("sh")
        with self.assertRaises(ValueError):
            installer.install(self.repo, self.home, "bash", Path("relative"), self.home)

    def test_failed_selftest_never_registers_files(self):
        with (
            patch.object(installer.sys, "platform", "linux"),
            patch.object(installer, "prerequisites"),
            patch.object(installer.subprocess, "run", return_value=Mock(returncode=1)),
            patch.object(installer, "install") as write,
            redirect_stdout(io.StringIO()),
            redirect_stderr(io.StringIO()),
        ):
            self.assertEqual(installer.main(["--shell", "bash"]), 1)
        write.assert_not_called()

    def test_double_quoted_param_expansion_in_alias_and_hash_in_default_value(self):
        bashrc = self.home / ".bashrc"
        bashrc.write_text(
            'alias work="cd ${HOME}/work"\n'
            'alias alt="cd $HOME/work"\n'
            'echo "${x:-foo # bar}" # echter kommentar\n',
            encoding="utf-8",
        )
        self.install("bash")
        self.assertIn("gmf", bashrc.read_text(encoding="utf-8"))

        # Nachfolgender gmf-Alias auf derselben Zeile sowie Befehlsersetzung bleiben gesperrt.
        for bad in (
            'alias work="cd ${HOME}/work" gmf="evil"\n',
            'alias work="$(id)"\n',
            'alias "work=""${defs[@]}"\n',
            'alias work="$@"\n',
            'alias "${NAME}=evil"\n',
        ):
            with self.subTest(bad=bad):
                bashrc.write_text(bad, encoding="utf-8")
                with self.assertRaises(ValueError):
                    self.install("bash")

    def test_check_runs_selftests_without_installing(self):
        with (
            patch.object(installer.sys, "platform", "linux"),
            patch.object(installer, "prerequisites"),
            patch.dict(os.environ, LC_ALL="de_DE.UTF-8", LANGUAGE="de"),
            patch.object(installer.subprocess, "run", return_value=Mock(returncode=0)) as run,
            patch.object(installer, "install") as write,
            redirect_stdout(io.StringIO()),
        ):
            self.assertEqual(installer.main(["--shell", "bash", "--check"]), 0)
            self.assertEqual(run.call_args.kwargs["env"]["LC_ALL"], "C.UTF-8")
            self.assertEqual(os.environ["LC_ALL"], "de_DE.UTF-8")
        write.assert_not_called()


if __name__ == "__main__":
    unittest.main()
