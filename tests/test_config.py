import contextlib
import io
import json
import shutil
import string
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from gmf_test_support import FakeScreen

import gitmaster_flash as gmf_module
from gitmaster_flash import (
    DEFAULT_CONFIG,
    TUI,
    RepoStatus,
)


class TranslationContractTests(unittest.TestCase):
    def test_every_user_text_has_matching_english_and_german_placeholders(self):
        formatter = string.Formatter()

        def placeholders(text):
            return {field for _, field, _, _ in formatter.parse(text) if field is not None}

        for key, translations in gmf_module.TR.items():
            with self.subTest(key=key):
                self.assertEqual(set(translations), {"en", "de"})
                self.assertEqual(placeholders(translations["en"]), placeholders(translations["de"]))


class AppEntryTests(unittest.TestCase):
    """Ein von Hand ergänzter `apps`-Eintrag darf die TUI nie beenden.

    Die App-Tasten trägt man selbst in die config.json ein. Ein vergessenes
    `name` warf bis 2026-09-03 schon im ersten `draw()` einen KeyError — und
    den fängt niemand ab: `_loop()` kennt nur Timeouts. gmf endete mit einem
    Traceback, bevor überhaupt eine Repo-Zeile stand.
    """

    class Screen(FakeScreen):
        def __init__(self):
            self.drawn = []

        def getmaxyx(self):
            return (24, 100)

        def addstr(self, y, x, text, *a):
            self.drawn.append((y, text))

    def test_a_missing_name_becomes_a_visible_placeholder(self):
        self.assertEqual(gmf_module.app_label({"path": "/A.app"}), "?")
        self.assertEqual(gmf_module.app_label({"name": "Editor"}), "Editor")
        self.assertEqual(gmf_module.app_label(None), "?")
        self.assertEqual(gmf_module.app_path({"name": "Editor"}), "")
        self.assertEqual(gmf_module.app_path({"path": "/A.app"}), "/A.app")

    def test_the_footer_draws_instead_of_raising(self):
        cfg = {**DEFAULT_CONFIG, "apps": {"Z": {"path": "/A.app"}}}
        ui = TUI(self.Screen(), Path("/tmp"), cfg, None)
        ui.all_statuses = [RepoStatus(path=Path("/tmp/x"), rel="x")]
        ui.statuses = list(ui.all_statuses)
        with mock.patch("gitmaster_flash.curses.color_pair", return_value=0):
            ui.draw()
        self.assertTrue(any("Z ?" in text for _, text in ui.scr.drawn))

    def test_an_entry_without_a_path_reports_it_instead_of_raising(self):
        cfg = {**DEFAULT_CONFIG, "apps": {"Z": {"name": "Zed"}}}
        ui = TUI(self.Screen(), Path("/tmp"), cfg, None)
        ui.all_statuses = [RepoStatus(path=Path("/tmp/x"), rel="x")]
        ui.statuses = list(ui.all_statuses)

        ui.action_open_app("Z")

        self.assertEqual(ui.message, gmf_module.t("app_not_found", p="?"))

    def test_the_settings_page_shows_the_same_placeholder(self):
        cfg = {**DEFAULT_CONFIG, "apps": {"Z": {"path": "/A.app"}}}
        self.assertEqual(gmf_module.setting_display(cfg, "apps"), "Z ?")

    def test_an_entry_that_is_not_an_object_at_all_stays_a_placeholder(self):
        """`"Z": 5` statt `"Z": {…}` ist derselbe Tippfehler eine Stufe hoeher."""
        self.assertEqual(gmf_module.app_label(5), "?")
        self.assertEqual(gmf_module.app_path(5), "")
        self.assertEqual(gmf_module.app_label("Zed"), "?")
        cfg = {**DEFAULT_CONFIG, "apps": {"Z": 5}}
        ui = TUI(self.Screen(), Path("/tmp"), cfg, None)
        ui.all_statuses = [RepoStatus(path=Path("/tmp/x"), rel="x")]
        ui.statuses = list(ui.all_statuses)
        with mock.patch("gitmaster_flash.curses.color_pair", return_value=0):
            ui.draw()
        self.assertTrue(any("Z ?" in text for _, text in ui.scr.drawn))
        ui.action_open_app("Z")
        self.assertEqual(ui.message, gmf_module.t("app_not_found", p="?"))
        self.assertEqual(gmf_module.setting_display(cfg, "apps"), "Z ?")


class LoadConfigShapeTests(unittest.TestCase):
    """Eine von Hand geschriebene config.json kann gueltiges JSON und trotzdem
    krumm sein. `load_config()` versprach dafuer die Rueckfallebene auf die
    Defaults, endete aber mit einem Traceback: `dict.update(None)` bei einer
    Datei aus `null`, `[…]` oder `"text"`, und `.items()` bei einem
    `"apps": null`. Ein `"skip_dirs": null` riss spaeter den ganzen Scan mit
    (`find_repos` -> `set(None)`), ein `"sync_remote_names": null` jedes
    einzelne Repo. Form und Werte werden an der Eingabegrenze geprueft.
    """

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.path = Path(self.tmp.name) / "config.json"
        self._real = gmf_module.CONFIG_PATH
        gmf_module.CONFIG_PATH = self.path

    def tearDown(self):
        gmf_module.CONFIG_PATH = self._real
        self.tmp.cleanup()

    def _load(self, content: str) -> tuple[dict, str]:
        self.path.write_text(content)
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            cfg = gmf_module.load_config()
        return cfg, err.getvalue()

    def test_a_file_that_is_no_object_falls_back_and_says_so(self):
        for content in ("null", "[]", "[1, 2]", '"text"', "42"):
            with self.subTest(inhalt=content):
                cfg, err = self._load(content)
                self.assertEqual(cfg["apps"], DEFAULT_CONFIG["apps"])
                self.assertEqual(cfg["skip_dirs"], DEFAULT_CONFIG["skip_dirs"])
                self.assertIn("not a JSON object", err)

    def test_a_single_entry_of_the_wrong_type_falls_back_and_names_itself(self):
        for content, key in (
            ('{"apps": null}', "apps"),
            ('{"apps": [1]}', "apps"),
            ('{"skip_dirs": null}', "skip_dirs"),
            ('{"sync_remote_names": null}', "sync_remote_names"),
            ('{"git_timeout": "20"}', "git_timeout"),
        ):
            with self.subTest(inhalt=content):
                cfg, err = self._load(content)
                self.assertEqual(cfg[key], DEFAULT_CONFIG[key])
                self.assertIn(f'"{key}"', err)

    def test_a_correct_entry_still_wins_over_the_default(self):
        """Gegenprobe: Die Formpruefung darf keine gueltige Config verwerfen."""
        cfg, err = self._load(
            '{"lang": "de", "git_timeout": 42, "skip_dirs": ["x"],'
            ' "apps": {"z": {"name": "Zed", "path": "/Z.app"}},'
            ' "eigener_schluessel": 1}'
        )
        self.assertEqual(err, "")
        self.assertEqual(cfg["lang"], "de")
        self.assertEqual(cfg["git_timeout"], 42)
        self.assertEqual(cfg["skip_dirs"], ["x"])
        # App-Tasten intern immer gross.
        self.assertEqual(cfg["apps"], {"Z": {"name": "Zed", "path": "/Z.app"}})
        self.assertEqual(cfg["eigener_schluessel"], 1)

    def test_lang_may_carry_null_because_that_means_auto(self):
        cfg, err = self._load('{"lang": null}')
        self.assertEqual(err, "")
        self.assertIsNone(cfg["lang"])
        self.assertIn(gmf_module.resolve_lang(cfg), ("en", "de"))

    def test_lang_with_a_wrong_type_falls_back_like_every_other_entry(self):
        """Ein Default `None` ist kein Freibrief fuer jeden Typ.

        Die Formpruefung sprang bisher ueber jeden Eintrag mit Default `None`,
        damit `lang: null` als "automatisch" durchkommt. Damit landete aber
        auch `lang: ["de"]` ungeprueft in der Config, und `resolve_lang()`
        rief darauf `.lower()` auf — AttributeError statt Rueckfallebene, auch
        auf der Gegenseite von `--diff` (Review-Fund 2026-09-10).
        """
        for content in ('{"lang": 5}', '{"lang": true}', '{"lang": ["de"]}', '{"lang": {"a": 1}}'):
            with self.subTest(inhalt=content):
                cfg, err = self._load(content)
                self.assertIsNone(cfg["lang"])
                self.assertIn('"lang"', err)
                self.assertIn(gmf_module.resolve_lang(cfg), ("en", "de"))

    def test_a_config_that_cannot_be_created_still_yields_the_defaults(self):
        """Die Erstanlage ist Komfort, keine Voraussetzung.

        Ein read-only $HOME oder eine Datei an der Stelle von ~/.config
        beendete gmf mit einem Traceback — bei `--diff` auf der befragten
        Gegenseite, wo der lokale Lauf nur "keine Ausgabe" sieht.
        """
        blocker = Path(self.tmp.name) / "datei"
        blocker.write_text("x")
        gmf_module.CONFIG_PATH = blocker / "gitmaster_flash" / "config.json"
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            cfg = gmf_module.load_config()
        self.assertEqual(cfg["skip_dirs"], DEFAULT_CONFIG["skip_dirs"])
        self.assertIn("cannot create", err.getvalue())

    def test_a_broken_json_file_still_reports_the_read_error(self):
        cfg, err = self._load("{nope")
        self.assertEqual(cfg["skip_dirs"], DEFAULT_CONFIG["skip_dirs"])
        self.assertIn("cannot read", err)

    def test_non_utf8_config_falls_back_without_rewriting_the_file(self):
        content = b'{"lang": "\xff"}'
        self.path.write_bytes(content)
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            cfg = gmf_module.load_config()
        self.assertEqual(cfg["skip_dirs"], DEFAULT_CONFIG["skip_dirs"])
        self.assertIn("cannot read", err.getvalue())
        self.assertEqual(self.path.read_bytes(), content)

    def test_a_missing_file_is_created_with_the_defaults(self):
        self.assertFalse(self.path.exists())
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            cfg = gmf_module.load_config()
        self.assertEqual(err.getvalue(), "")
        self.assertTrue(self.path.exists())
        self.assertEqual(json.loads(self.path.read_text()), DEFAULT_CONFIG)
        self.assertEqual(cfg["apps"], DEFAULT_CONFIG["apps"])


class SettingsLogicTests(unittest.TestCase):
    """Prüfregeln der Einstellungen — reine Logik, ohne curses."""

    def _setting(self, key):
        return next(s for s in gmf_module.EDITABLE_SETTINGS if s.key == key)

    def test_language_accepts_its_three_options_in_any_case(self):
        lang = self._setting("lang")
        self.assertEqual(gmf_module.parse_setting(lang, "de"), ("de", None))
        self.assertEqual(gmf_module.parse_setting(lang, "  EN "), ("en", None))
        # "auto" bedeutet in der Datei `null`: dann entscheidet $LANG.
        self.assertEqual(gmf_module.parse_setting(lang, "Auto"), (None, None))

    def test_an_unknown_language_is_refused_with_the_options(self):
        value, error = gmf_module.parse_setting(self._setting("lang"), "klingon")
        self.assertIsNone(value)
        self.assertIn("auto", error)
        self.assertIn("de", error)

    def test_numbers_must_be_plain_digits(self):
        setting = self._setting("git_timeout")
        self.assertEqual(gmf_module.parse_setting(setting, " 42 "), (42, None))
        for bad in ("", "abc", "1.5", "-3", "1e3", "10 20"):
            with self.subTest(bad=bad):
                value, error = gmf_module.parse_setting(setting, bad)
                self.assertIsNone(value)
                self.assertTrue(error)

    def test_a_superscript_digit_is_refused_although_str_isdigit_likes_it(self):
        # "²".isdigit() ist True, int("²") wirft aber — eine Prüfung mit isdigit()
        # ließe den Wert durch und der nächste Git-Aufruf scheiterte.
        self.assertTrue("²".isdigit())
        value, error = gmf_module.parse_setting(self._setting("git_timeout"), "²")
        self.assertIsNone(value)
        self.assertTrue(error)

    def test_numbers_outside_their_range_are_refused(self):
        setting = self._setting("git_timeout")
        self.assertEqual(gmf_module.parse_setting(setting, "0")[0], None)
        self.assertEqual(gmf_module.parse_setting(setting, "3600"), (3600, None))
        self.assertIsNone(gmf_module.parse_setting(setting, "3601")[0])

    def test_compact_from_may_be_zero_so_the_compact_view_is_always_on(self):
        self.assertEqual(gmf_module.parse_setting(self._setting("compact_from"), "0"), (0, None))

    def test_skip_dirs_splits_on_commas_and_drops_blanks(self):
        setting = self._setting("skip_dirs")
        self.assertEqual(gmf_module.parse_setting(setting, " a , ,b,, c "), (["a", "b", "c"], None))
        self.assertEqual(gmf_module.parse_setting(setting, "   "), ([], None))

    def test_skip_dirs_refuses_a_path_because_it_could_never_match(self):
        # find_repos() vergleicht mit einzelnen Pfadsegmenten — "a/b" träfe nie
        # zu, und der Anwender suchte den Fehler woanders.
        setting = self._setting("skip_dirs")
        for bad in ("a/b", ".", ".."):
            with self.subTest(bad=bad):
                value, error = gmf_module.parse_setting(setting, bad)
                self.assertIsNone(value)
                self.assertIn(bad, error)

    def test_folder_names_with_spaces_stay_allowed(self):
        self.assertEqual(
            gmf_module.parse_setting(self._setting("skip_dirs"), "My Folder"), (["My Folder"], None)
        )

    def test_display_shows_auto_empty_lists_and_apps_readably(self):
        cfg = {
            "lang": None,
            "skip_dirs": [],
            "sync_remote_names": ["origin"],
            "apps": {"E": {"name": "Editor", "path": "/x"}},
        }
        self.assertEqual(gmf_module.setting_display(cfg, "lang"), "auto")
        self.assertEqual(
            gmf_module.setting_display(cfg, "skip_dirs"), gmf_module.TR["set_value_none"]["en"]
        )
        self.assertEqual(gmf_module.setting_display(cfg, "sync_remote_names"), "origin")
        self.assertEqual(gmf_module.setting_display(cfg, "apps"), "E Editor")

    def test_remote_identity_and_apps_are_never_editable_in_the_ui(self):
        editable = {s.key for s in gmf_module.EDITABLE_SETTINGS}
        for key in ("sync_remote_names", "sync_remote_hosts", "apps"):
            with self.subTest(key=key):
                self.assertNotIn(key, editable)
                self.assertIn(key, gmf_module.READ_ONLY_SETTINGS)

    def test_every_editable_setting_has_a_label_and_a_hint_in_both_languages(self):
        for setting in gmf_module.EDITABLE_SETTINGS:
            for key in (f"set_{setting.key}", f"set_{setting.key}_hint"):
                with self.subTest(key=key):
                    self.assertEqual(set(gmf_module.TR[key]), {"en", "de"})


class SaveConfigTests(unittest.TestCase):
    """Schreiben der Config: atomar und verlustfrei."""

    def setUp(self):
        self.dir = Path(tempfile.mkdtemp(prefix="gmf-cfg-"))
        self.addCleanup(shutil.rmtree, self.dir, ignore_errors=True)
        self.path = self.dir / "nested" / "config.json"

    def test_it_creates_the_folder_and_writes_readable_json(self):
        gmf_module.save_config({"lang": "de", "git_timeout": 11}, self.path)
        self.assertEqual(json.loads(self.path.read_text()), {"lang": "de", "git_timeout": 11})

    def test_unpaired_surrogate_round_trips_as_json_escape(self):
        self.path.parent.mkdir(parents=True)
        self.path.write_text('{"lang":"en","future":"\\ud800"}')
        with mock.patch.object(gmf_module, "CONFIG_PATH", self.path):
            cfg = gmf_module.load_config()
        cfg["git_timeout"] = 11
        gmf_module.save_config(cfg, self.path)
        saved = json.loads(self.path.read_text())
        self.assertEqual(saved["future"], "\ud800")
        self.assertEqual(saved["git_timeout"], 11)

    def test_unknown_keys_survive_a_save(self):
        # Eine Config kann Schlüssel enthalten, die diese Fassung nicht kennt —
        # etwa von einer neueren Version auf einem anderen Mac.
        cfg = {"lang": "de", "zukunft": {"a": 1}}
        gmf_module.save_config(cfg, self.path)
        self.assertEqual(json.loads(self.path.read_text())["zukunft"], {"a": 1})

    def test_a_failed_write_leaves_neither_a_temp_file_nor_a_broken_config(self):
        self.path.parent.mkdir(parents=True)
        self.path.write_text('{"lang": "en"}\n')
        with mock.patch("gitmaster_flash.os.replace", side_effect=OSError("voll")):
            with self.assertRaises(OSError):
                gmf_module.save_config({"lang": "de"}, self.path)
        # Die alte Datei steht unveraendert, und daneben liegt kein Rest.
        self.assertEqual(json.loads(self.path.read_text()), {"lang": "en"})
        self.assertEqual(list(self.path.parent.glob("*.tmp*")), [])

    def test_non_ascii_stays_readable_instead_of_being_escaped(self):
        gmf_module.save_config({"skip_dirs": ["Bücher"]}, self.path)
        self.assertIn("Bücher", self.path.read_text())


class LocalizedCliAndConfigWarningTests(unittest.TestCase):
    """CLI-Hilfe, Fehler und Konfigurationswarnungen folgen konsequent der UI-Sprache."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.cfg_path = Path(self.tmp.name) / "config.json"

    @staticmethod
    def _plain(text: str) -> str:
        import re

        return " ".join(re.sub(r"\x1b\[[0-9;]*m", "", text).split())

    def test_cli_help_respects_lang_flag_env_config_columns_and_color(self):
        with (
            mock.patch.object(gmf_module, "CONFIG_PATH", self.cfg_path),
            mock.patch.object(gmf_module, "UI_LANG", "en"),
        ):
            for env in (
                {"COLUMNS": "80", "NO_COLOR": "1", "FORCE_COLOR": ""},
                {"COLUMNS": "48", "NO_COLOR": "", "FORCE_COLOR": "1"},
            ):
                with self.subTest(env=env), mock.patch.dict("os.environ", env, clear=False):
                    buf_de = io.StringIO()
                    with contextlib.redirect_stdout(buf_de):
                        with self.assertRaises(SystemExit) as ctx:
                            gmf_module.main(["--lang", "de", "--help"])
                    self.assertEqual(ctx.exception.code, 0)
                    out_de = self._plain(buf_de.getvalue())
                    self.assertIn("Aufruf:", out_de)
                    self.assertNotIn("usage:", out_de)
                    self.assertIn("Positionsargumente:", out_de)
                    self.assertIn("Optionen:", out_de)
                    self.assertIn("Schnelle Terminal-Übersicht", out_de)
                    self.assertIn("diese Hilfe anzeigen und beenden", out_de)

                    buf_en = io.StringIO()
                    with contextlib.redirect_stdout(buf_en):
                        with self.assertRaises(SystemExit) as ctx:
                            gmf_module.main(["--lang", "en", "--help"])
                    self.assertEqual(ctx.exception.code, 0)
                    out_en = self._plain(buf_en.getvalue())
                    self.assertIn("usage:", out_en)
                    self.assertIn("Fast TUI overview", out_en)
                    self.assertIn("show this help message and exit", out_en)

            self.cfg_path.write_text('{"lang": "de"}\n', encoding="utf-8")
            buf_cfg = io.StringIO()
            with mock.patch.dict("os.environ", {"LANG": "en_US.UTF-8", "LC_ALL": ""}, clear=False):
                with contextlib.redirect_stdout(buf_cfg):
                    with self.assertRaises(SystemExit):
                        gmf_module.main(["--help"])
            self.assertIn("Aufruf:", self._plain(buf_cfg.getvalue()))

            # --demo ignoriert die persönliche Config auch bei --help.
            buf_demo = io.StringIO()
            with mock.patch.dict("os.environ", {"LANG": "en_US.UTF-8", "LC_ALL": ""}, clear=False):
                with contextlib.redirect_stdout(buf_demo):
                    with self.assertRaises(SystemExit):
                        gmf_module.main(["--demo", "--help"])
            self.assertIn("usage:", self._plain(buf_demo.getvalue()))

    def test_preparse_matches_argparse_abbreviations_and_double_dash(self):
        # Fehlendes Argument nach --filter: nachfolgendes bekanntes --lang bleibt wirksam.
        self.assertEqual(gmf_module.preparse_cli_flags(["--filter", "--lang", "de"]), ("de", False))
        self.assertEqual(
            gmf_module.preparse_cli_flags(["--filter", "foo", "--lang=de", "--demo"]), ("de", True)
        )
        self.assertEqual(gmf_module.preparse_cli_flags(["--", "--lang", "de"]), (None, False))
        self.assertEqual(
            gmf_module.preparse_cli_flags(["--compare", "a.json", "--", "--lang", "de"]),
            (None, True),
        )
        self.assertEqual(gmf_module.preparse_cli_flags(["--lan", "de", "--help"]), ("de", False))
        self.assertEqual(gmf_module.preparse_cli_flags(["--dem", "--help"]), (None, True))

    def test_compare_and_file_diff_do_not_read_personal_config(self):
        with (
            mock.patch.object(gmf_module, "CONFIG_PATH", self.cfg_path),
            mock.patch.object(
                gmf_module, "peek_config_lang", side_effect=AssertionError("read config")
            ),
            mock.patch.object(gmf_module, "UI_LANG", "en"),
        ):
            for argv in (["--compare", "a", "b", "--help"], ["--file-diff", "x", "--help"]):
                with self.subTest(argv=argv), contextlib.redirect_stdout(io.StringIO()):
                    with self.assertRaises(SystemExit):
                        gmf_module.main(argv)

    def test_validation_and_argparse_errors_localize_and_restore_ui_lang(self):
        with mock.patch.object(gmf_module, "UI_LANG", "en"):
            err_val = io.StringIO()
            with contextlib.redirect_stderr(err_val):
                with self.assertRaises(SystemExit) as ctx:
                    gmf_module.main(["--lang", "de", "--diff-mode", "staged"])
            self.assertEqual(ctx.exception.code, 2)
            self.assertEqual(gmf_module.UI_LANG, "en")
            self.assertIn("Fehler:", err_val.getvalue())

            err_arg = io.StringIO()
            with contextlib.redirect_stderr(err_arg):
                with self.assertRaises(SystemExit) as ctx:
                    gmf_module.main(["--lang", "de", "--xyz"])
            self.assertEqual(ctx.exception.code, 2)
            self.assertEqual(gmf_module.UI_LANG, "en")
            self.assertIn("unbekannte Argumente: --xyz", err_arg.getvalue())

            err_choice = io.StringIO()
            with contextlib.redirect_stderr(err_choice):
                with self.assertRaises(SystemExit) as ctx:
                    gmf_module.main(["--lang", "de", "--view", "al"])
            self.assertEqual(ctx.exception.code, 2)
            self.assertIn("ungültige Auswahl:", err_choice.getvalue())
            self.assertNotIn("maybe you meant", err_choice.getvalue())

    def test_peek_and_load_config_survive_hostile_json_and_localize_warnings(self):
        self.cfg_path.write_text("HOSTILE", encoding="utf-8")
        real_loads = json.loads
        with (
            mock.patch.object(gmf_module, "CONFIG_PATH", self.cfg_path),
            mock.patch.object(gmf_module, "UI_LANG", "de"),
        ):
            for exc, expected in (
                (ValueError("int limit"), "ungültiger JSON-Wert"),
                (RecursionError("depth"), "JSON zu tief verschachtelt"),
            ):
                def _failing_loads(text, *args, _exc=exc, **kwargs):
                    if text == "HOSTILE":
                        raise _exc
                    return real_loads(text, *args, **kwargs)

                with self.subTest(exc=type(exc).__name__):
                    with mock.patch("gitmaster_flash.json.loads", side_effect=_failing_loads):
                        self.assertIsNone(gmf_module.peek_config_lang())
                        err_hostile = io.StringIO()
                        with contextlib.redirect_stderr(err_hostile):
                            gmf_module.load_config(create=False)
                    self.assertIn(expected, err_hostile.getvalue())

        self.cfg_path.write_text("{broken", encoding="utf-8")
        err_json = io.StringIO()
        with (
            mock.patch.object(gmf_module, "CONFIG_PATH", self.cfg_path),
            mock.patch.object(gmf_module, "UI_LANG", "de"),
            contextlib.redirect_stderr(err_json),
        ):
            gmf_module.load_config(create=False)
        self.assertIn("ungültiges JSON in Zeile 1", err_json.getvalue())
        self.assertNotIn("Expecting", err_json.getvalue())

        self.cfg_path.write_text(
            json.dumps(
                {
                    "lang": 5,
                    "git_timeout": "20",
                    "sync_remote_names": [1],
                    "publication_excludes": {"bad": 1},
                }
            ),
            encoding="utf-8",
        )
        err = io.StringIO()
        with (
            mock.patch.object(gmf_module, "CONFIG_PATH", self.cfg_path),
            mock.patch.object(gmf_module, "UI_LANG", "de"),
            contextlib.redirect_stderr(err),
        ):
            gmf_module.load_config(create=False)
        output = err.getvalue()
        self.assertIn("Warnung:", output)
        self.assertIn("Standardwert wird verwendet.", output)
        self.assertIn('Eintrag "lang"', output)
        self.assertIn("str oder null", output)
        self.assertIn('Eintrag "sync_remote_names"', output)
        self.assertNotIn("Warning:", output)
        self.assertNotIn("using the default", output)
        self.assertNotIn('entry "', output)

        self.cfg_path.write_text("[]", encoding="utf-8")
        err_obj = io.StringIO()
        with (
            mock.patch.object(gmf_module, "CONFIG_PATH", self.cfg_path),
            mock.patch.object(gmf_module, "UI_LANG", "de"),
            contextlib.redirect_stderr(err_obj),
        ):
            gmf_module.load_config(create=False)
        self.assertIn("kein JSON-Objekt", err_obj.getvalue())
        self.assertNotIn("not a JSON object", err_obj.getvalue())

    def test_comparison_normalizes_timeout_languages_and_localizes_field_messages(self):
        here = {
            "version": gmf_module.__version__,
            "repos": [
                {
                    "rel": "a",
                    "branch": "main",
                    "head_oid": "1" * 40,
                    "error": "git timeout",
                    "conflicts": 2,
                    "stashes": 0,
                    "remote_state": "no-remote",
                    "fetch_error": False,
                    "remotes": [],
                },
                {
                    "rel": "b",
                    "branch": "main",
                    "head_oid": "2" * 40,
                    "error": "git status failed (exit 128)",
                    "conflicts": 0,
                    "stashes": 0,
                    "remote_state": "error",
                    "fetch_error": False,
                    "remotes": [],
                },
            ],
        }
        there = {
            "version": gmf_module.__version__,
            "repos": [
                {
                    "rel": "a",
                    "branch": "main",
                    "head_oid": "1" * 40,
                    "error": "git-Timeout",
                    "conflicts": 0,
                    "stashes": 0,
                    "remote_state": "ok",
                    "fetch_error": False,
                    "remotes": [],
                },
                {
                    "rel": "b",
                    "branch": "main",
                    "head_oid": "2" * 40,
                    "error": "git status fehlgeschlagen (Exit 128)",
                    "conflicts": 0,
                    "stashes": 0,
                    "remote_state": "error",
                    "fetch_error": False,
                    "remotes": [],
                },
            ],
        }
        with mock.patch.object(gmf_module, "UI_LANG", "de"):
            findings = gmf_module.diff_findings(here, there, "hier", "pc")
        by_field = {
            (f["repo"], f["field"]): f for f in findings if f["type"] == "repo_field"
        }
        self.assertNotIn(("a", "error"), by_field)
        self.assertNotIn(("b", "error"), by_field)
        self.assertIn("Konflikte", by_field[("a", "conflicts")]["message"])
        self.assertIn("Remote-Stand", by_field[("a", "remote_state")]["message"])
        self.assertIn("kein Remote", by_field[("a", "remote_state")]["message"])
        self.assertIn("OK", by_field[("a", "remote_state")]["message"])

    def test_installer_help_respects_lang_flag_and_config(self):
        import importlib.util

        spec = importlib.util.spec_from_file_location(
            "gmf_install_tool", Path(gmf_module.__file__).resolve().parent / "tools" / "install.py"
        )
        assert spec is not None and spec.loader is not None
        install_mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(install_mod)

        self.cfg_path.write_text('{"lang": "de"}\n', encoding="utf-8")
        with (
            mock.patch.object(gmf_module, "CONFIG_PATH", self.cfg_path),
            mock.patch.object(gmf_module, "UI_LANG", "en"),
            mock.patch.dict(
                "os.environ", {"LANG": "en_US.UTF-8", "LC_ALL": "", "COLUMNS": "48"}, clear=False
            ),
        ):
            buf_cfg = io.StringIO()
            with contextlib.redirect_stdout(buf_cfg):
                with self.assertRaises(SystemExit) as ctx:
                    install_mod.main(["--help"])
            self.assertEqual(ctx.exception.code, 0)
            out_cfg = self._plain(buf_cfg.getvalue())
            self.assertIn("Aufruf:", out_cfg)
            self.assertIn("UI-Sprache", out_cfg)

            buf_flag = io.StringIO()
            with contextlib.redirect_stdout(buf_flag):
                with self.assertRaises(SystemExit) as ctx_flag:
                    install_mod.main(["--lang", "en", "--help"])
            self.assertEqual(ctx_flag.exception.code, 0)
            out_flag = self._plain(buf_flag.getvalue())
            self.assertIn("usage:", out_flag)
            self.assertIn("UI language", out_flag)

    def test_relocalize_repo_status_is_idempotent_with_combined_fetch_and_scan_errors(self):
        with mock.patch.object(gmf_module, "UI_LANG", "en"):
            remote = gmf_module.RemoteStatus(
                name="origin",
                fetch_failed=True,
                fetch_outcome="unknown",
                fetch_error_long=gmf_module.remote_check_message(
                    "origin", "unknown", 0, gmf_module.t("err_fetch_invalid_oid"), 15
                ),
                fetch_error_detail=gmf_module.t("err_fetch_invalid_oid"),
                fetch_timeout_seconds=15,
            )
            status = RepoStatus(
                path=Path("/tmp/r"),
                rel="r",
                remotes=[remote],
                removed_fetch_remotes=["old"],
                worktrees_error=gmf_module.t(
                    "err_topology_path", path="loop", err=gmf_module.t("config_err_loop")
                ),
            )
            gmf_module.summarize_fetch_failures(status)
            status.scan_verify_error = gmf_module.t("scan_head_changed")
            status.error = status.scan_verify_error
            status.error_long = " ".join(
                dict.fromkeys(filter(None, [status.error, status.error_long]))
            )
            status.fetch_error = False

        snapshots: dict[str, tuple[str, str, str, str, str]] = {}
        for lang in ("de", "en", "de", "en"):
            with mock.patch.object(gmf_module, "UI_LANG", lang):
                gmf_module.relocalize_repo_status(status, 20)
                state = (
                    status.error,
                    status.error_long,
                    status.error_detail,
                    remote.fetch_error_detail,
                    status.worktrees_error,
                )
                if lang == "de":
                    self.assertIn("ungültige Remote-Objekt-ID", status.error_detail)
                    self.assertNotIn("invalid remote object ID", status.error_detail)
                    self.assertIn("Topologie-Pfad loop", status.worktrees_error)
                    self.assertIn("zu viele symbolische Links", status.worktrees_error)
                else:
                    self.assertIn("invalid remote object ID", status.error_detail)
                    self.assertIn("cannot resolve topology path loop", status.worktrees_error)
                if lang in snapshots:
                    self.assertEqual(state, snapshots[lang])
                snapshots[lang] = state

    def test_comparison_error_normalization_handles_deep_prefixes_dynamic_errors_and_none(self):
        import gmf_comparison as cmp_mod

        deep_prefix = "publication_excludes: " * 1500
        err_de = deep_prefix + gmf_module.TR["publication_excludes_invalid"]["de"]
        err_en = deep_prefix + gmf_module.TR["publication_excludes_invalid"]["en"]
        self.assertEqual(cmp_mod._normalize_repo_error(err_de), err_en)
        with mock.patch.object(gmf_module, "UI_LANG", "de"):
            self.assertEqual(cmp_mod.localize_repo_error(err_en, gmf_module.t), err_de)

        topo_en = "cannot resolve topology path a: b\nc: too many levels of symbolic links"
        topo_de = "Topologie-Pfad a: b\nc kann nicht aufgelöst werden: zu viele symbolische Links"
        self.assertEqual(cmp_mod._normalize_repo_error(topo_de), topo_en)
        with mock.patch.object(gmf_module, "UI_LANG", "de"):
            self.assertEqual(cmp_mod.localize_repo_error(topo_en, gmf_module.t), topo_de)

        # Mehrere ': ' im inneren Fehlertext dürfen weder Pfad noch Lockname verzerren:
        # Deutsche Wrapper bleiben direkt trennbar, mehrdeutige englische bleiben unverändert.
        topo_colon_de = (
            "Topologie-Pfad /tmp/a: b/repo kann nicht aufgelöst werden: OSError: broken: pipe"
        )
        topo_de_sep_in_path = (
            "Topologie-Pfad ./a kann nicht aufgelöst werden: b/repo "
            "kann nicht aufgelöst werden: Ein-/Ausgabefehler (EACCES)"
        )
        topo_de_sep_in_path_en = (
            "cannot resolve topology path ./a kann nicht aufgelöst werden: b/repo: "
            "I/O error (EACCES)"
        )
        topo_colon_en = "cannot resolve topology path /tmp/repo: OSError: broken: pipe"
        topo_path_colon_en = "cannot resolve topology path ./a: b/repo: broken pipe"
        lock_known_en = "cannot lock index.lock: I/O error (EACCES)"
        lock_known_de = "index.lock kann nicht gesperrt werden: Ein-/Ausgabefehler (EACCES)"
        lock_colon_en = "cannot lock index.lock: OSError: broken: pipe"
        lock_colon_de = "index.lock kann nicht gesperrt werden: OSError: broken: pipe"
        with mock.patch.object(gmf_module, "UI_LANG", "de"):
            self.assertEqual(
                cmp_mod.localize_repo_error(topo_colon_de, gmf_module.t), topo_colon_de
            )
            self.assertEqual(
                cmp_mod.localize_repo_error(topo_colon_en, gmf_module.t), topo_colon_en
            )
            self.assertEqual(
                cmp_mod.localize_repo_error(topo_path_colon_en, gmf_module.t),
                topo_path_colon_en,
            )
            self.assertEqual(
                cmp_mod.localize_repo_error(lock_known_en, gmf_module.t), lock_known_de
            )
            self.assertEqual(
                cmp_mod.localize_repo_error(lock_colon_de, gmf_module.t), lock_colon_de
            )
        self.assertEqual(cmp_mod._normalize_repo_error(lock_colon_de), lock_colon_en)
        self.assertEqual(
            cmp_mod._normalize_repo_error(topo_de_sep_in_path), topo_de_sep_in_path_en
        )

        # Abschließende Zeilenumbrüche dürfen nicht asymmetrisch in DE verschluckt werden.
        trailing_de = "git status fehlgeschlagen (Exit 128)\n"
        trailing_en = "git status failed (exit 128)\n"
        self.assertEqual(cmp_mod._normalize_repo_error(trailing_de), trailing_de)
        self.assertEqual(cmp_mod._normalize_repo_error(trailing_en), trailing_en)

        json_en = gmf_module.TR["config_err_json"]["en"].format(line=2, col=5)
        json_de = gmf_module.TR["config_err_json"]["de"].format(line=2, col=5)
        self.assertEqual(cmp_mod._normalize_repo_error(json_de), json_en)
        with mock.patch.object(gmf_module, "UI_LANG", "de"):
            self.assertEqual(cmp_mod.localize_repo_error(json_en, gmf_module.t), json_de)

        here = {
            "schema_version": 1,
            "version": gmf_module.__version__,
            "root": "/tmp",
            "repos": [
                {
                    "rel": "a",
                    "branch": "main",
                    "head_oid": "1" * 40,
                    "error": json_de,
                    "fetch_error": False,
                    "remotes": [],
                }
            ],
        }
        there = {
            "schema_version": 1,
            "version": gmf_module.__version__,
            "root": "/tmp",
            "repos": [
                {
                    "rel": "a",
                    "branch": "main",
                    "head_oid": "1" * 40,
                    "remote_state": "ok",
                    "error": json_en,
                    "fetch_error": False,
                    "remotes": [],
                }
            ],
        }
        here_path = Path(self.tmp.name) / "older.json"
        there_path = Path(self.tmp.name) / "newer.json"
        here_path.write_text(json.dumps(here), encoding="utf-8")
        there_path.write_text(json.dumps(there), encoding="utf-8")
        out_cmp = io.StringIO()
        with (
            mock.patch.object(gmf_module, "UI_LANG", "de"),
            contextlib.redirect_stdout(out_cmp),
        ):
            code = gmf_module.run_offline_comparison(
                [str(here_path), str(there_path)], as_json=False, query="", view="all"
            )
        self.assertEqual(code, 1)
        rendered = out_cmp.getvalue()
        self.assertIn("Remote-Stand", rendered)
        self.assertIn("unbekannt", rendered)
        self.assertNotIn("None", rendered)
        self.assertNotIn("Fehler", rendered)

    def test_compare_stashes_file_diff_and_scan_error_localize_python_errors(self):
        bad_json = Path(self.tmp.name) / "bad.json"
        bad_json.write_text("{", encoding="utf-8")
        missing_json = Path(self.tmp.name) / "missing-after.json"
        err_cmp = io.StringIO()
        with (
            mock.patch.object(gmf_module, "UI_LANG", "de"),
            contextlib.redirect_stderr(err_cmp),
        ):
            code = gmf_module.run_offline_comparison(
                [str(bad_json), str(bad_json)], as_json=False, query="", view="all"
            )
        self.assertEqual(code, 2)
        self.assertIn("bad.json", err_cmp.getvalue())
        self.assertIn("ungültiges JSON", err_cmp.getvalue())
        self.assertNotIn("Expecting", err_cmp.getvalue())

        err_missing = io.StringIO()
        with (
            mock.patch.object(gmf_module, "UI_LANG", "de"),
            contextlib.redirect_stderr(err_missing),
        ):
            code_missing = gmf_module.run_offline_comparison(
                [str(bad_json), str(missing_json)], as_json=False, query="", view="all"
            )
        self.assertEqual(code_missing, 2)
        self.assertIn("bad.json", err_missing.getvalue())

        ok_snap = Path(self.tmp.name) / "ok.json"
        ok_snap.write_text(
            json.dumps(
                {
                    "schema_version": gmf_module.JSON_SCHEMA_VERSION,
                    "version": gmf_module.__version__,
                    "root": "/tmp",
                    "repos": [],
                }
            ),
            encoding="utf-8",
        )
        err_missing_second = io.StringIO()
        with (
            mock.patch.object(gmf_module, "UI_LANG", "de"),
            contextlib.redirect_stderr(err_missing_second),
        ):
            code_missing_second = gmf_module.run_offline_comparison(
                [str(ok_snap), str(missing_json)], as_json=False, query="", view="all"
            )
        self.assertEqual(code_missing_second, 2)
        self.assertIn("missing-after.json", err_missing_second.getvalue())
        self.assertIn("Datei oder Ordner nicht gefunden", err_missing_second.getvalue())

        self.cfg_path.write_bytes(b'{"lang": "\xff"}')
        err_utf8 = io.StringIO()
        with (
            mock.patch.object(gmf_module, "CONFIG_PATH", self.cfg_path),
            mock.patch.object(gmf_module, "UI_LANG", "de"),
            contextlib.redirect_stderr(err_utf8),
        ):
            gmf_module.load_config(create=False)
        self.assertIn("ungültiges UTF-8", err_utf8.getvalue())
        self.assertNotIn("ungültiger JSON-Wert", err_utf8.getvalue())

        bad_home = "~gmf_nonexistent_user_9f8e7d/repo"
        for label, call in (
            (
                "compare",
                lambda: gmf_module.run_offline_comparison(
                    [bad_home, str(ok_snap)], as_json=False, query="", view="all"
                ),
            ),
            ("stashes", lambda: gmf_module.print_stashes(Path(bad_home), as_json=False)),
            (
                "file_diff",
                lambda: gmf_module.print_file_diff(bad_home, "a.py", "combined", as_json=False),
            ),
        ):
            err_home = io.StringIO()
            with (
                self.subTest(mode=label),
                mock.patch.object(gmf_module, "UI_LANG", "de"),
                contextlib.redirect_stderr(err_home),
            ):
                self.assertEqual(call(), 2)
                self.assertIn("Home-Verzeichnis nicht bestimmbar", err_home.getvalue())
                self.assertNotIn("Could not determine home directory", err_home.getvalue())

        timeout_exc = gmf_module.subprocess.TimeoutExpired(["git", "stash", "list"], 5)
        err_stash = io.StringIO()
        with (
            mock.patch.object(gmf_module, "UI_LANG", "de"),
            mock.patch.object(gmf_module, "read_stashes", side_effect=timeout_exc),
            contextlib.redirect_stderr(err_stash),
        ):
            self.assertEqual(gmf_module.print_stashes(Path(self.tmp.name), as_json=False), 2)
        self.assertIn("git stash brauchte länger als 5s", err_stash.getvalue())
        self.assertNotIn("timed out", err_stash.getvalue())

        err_fdiff = io.StringIO()
        with (
            mock.patch.object(gmf_module, "UI_LANG", "de"),
            mock.patch.object(gmf_module, "run_git", side_effect=timeout_exc),
            contextlib.redirect_stderr(err_fdiff),
        ):
            self.assertEqual(
                gmf_module.print_file_diff(self.tmp.name, "a.py", "combined", as_json=False), 2
            )
        self.assertIn("git stash brauchte länger als 5s", err_fdiff.getvalue())
        self.assertNotIn("timed out", err_fdiff.getvalue())

        scan_err = gmf_module.RepositoryScanError(
            Path("/tmp/denied"), PermissionError(13, "Permission denied")
        )
        with mock.patch.object(gmf_module, "UI_LANG", "de"):
            self.assertIn("Zugriff verweigert", scan_err.message())
        with mock.patch.object(gmf_module, "UI_LANG", "en"):
            self.assertIn("permission denied", scan_err.message())

    def test_invalid_apps_path_is_rejected_by_load_config_and_safe_in_tui(self):
        self.cfg_path.write_text('{"apps": {"Z": {"path": 5}}}\n', encoding="utf-8")
        err = io.StringIO()
        with (
            mock.patch.object(gmf_module, "CONFIG_PATH", self.cfg_path),
            mock.patch.object(gmf_module, "UI_LANG", "de"),
            contextlib.redirect_stderr(err),
        ):
            cfg = gmf_module.load_config(create=False)
        self.assertEqual(cfg["apps"], DEFAULT_CONFIG["apps"])
        self.assertIn('"apps"', err.getvalue())
        self.assertEqual(gmf_module.app_path({"path": 5}), "")
        self.assertEqual(gmf_module.app_label({"name": 5}), "?")

    def test_empty_diff_flag_and_multiline_or_ansi_unknown_args(self):
        for argv in (
            ["--lang", "de", "--diff=", "--compare", "a", "b"],
            ["--lang", "de", "--diff=", "--file-diff", "a.py"],
            ["--lang", "de", "--diff=", "--stashes"],
        ):
            err = io.StringIO()
            with contextlib.redirect_stderr(err):
                with self.assertRaises(SystemExit) as ctx:
                    gmf_module.main(argv)
            self.assertEqual(ctx.exception.code, 2)

        err_list = io.StringIO()
        with (
            mock.patch.object(gmf_module, "CONFIG_PATH", self.cfg_path),
            mock.patch.object(gmf_module, "UI_LANG", "en"),
            contextlib.redirect_stderr(err_list),
        ):
            code = gmf_module.main(["--lang", "de", "--diff=", "--list", self.tmp.name])
        self.assertEqual(code, 2)
        self.assertIn("Host", err_list.getvalue())

        for bad_arg in ("", "line1\nline2", "\x1b[31mred\x1b[0m"):
            err_arg = io.StringIO()
            with contextlib.redirect_stderr(err_arg):
                with self.assertRaises(SystemExit) as ctx:
                    gmf_module.main(["--lang", "de", "root_a", bad_arg])
            self.assertEqual(ctx.exception.code, 2)
            out = err_arg.getvalue()
            self.assertIn("unbekannte Argumente:", out)
            self.assertNotIn("unrecognized arguments:", out)
            self.assertNotIn("\x1b[31m", out)

    def test_scan_collectors_remote_info_symlink_loop_and_missing_home_localize(self):
        perm = PermissionError(13, "Permission denied")
        with mock.patch.object(gmf_module, "UI_LANG", "de"):
            self.assertEqual(
                gmf_module._format_runtime_error(RuntimeError("Symlink loop from 'loop'")),
                "zu viele symbolische Links",
            )
            with mock.patch.object(Path, "home", side_effect=KeyError("uid")):
                self.assertIsNone(gmf_module._default_config_path())
            with (
                mock.patch.object(gmf_module, "CONFIG_PATH", None),
                mock.patch.object(Path, "exists", side_effect=AssertionError("must not touch cwd")),
            ):
                self.assertIsNone(gmf_module.peek_config_lang())
                self.assertEqual(gmf_module.load_config(create=True), DEFAULT_CONFIG)

            for exc_home in (KeyError("uid"), RuntimeError("Could not determine home directory.")):
                err_diff = io.StringIO()
                with (
                    mock.patch.object(Path, "home", side_effect=exc_home),
                    contextlib.redirect_stderr(err_diff),
                ):
                    code = gmf_module.run_diff(
                        "example", Path(self.tmp.name), DEFAULT_CONFIG, fetch=False, as_json=False
                    )
                self.assertEqual(code, 2)
                self.assertIn("Home-Verzeichnis nicht bestimmbar", err_diff.getvalue())

            ssh_timeout = gmf_module.subprocess.TimeoutExpired(["ssh", "example"], 3600)
            with mock.patch.object(gmf_module, "_run_process_group", side_effect=ssh_timeout):
                with self.assertRaises(RuntimeError) as ctx_ssh:
                    gmf_module.fetch_remote_status(
                        "example", "~", fetch=False, process_timeout=3600
                    )
            self.assertIn("SSH hat nach 3600s das Zeitlimit erreicht", str(ctx_ssh.exception))
            self.assertNotIn("git ssh", str(ctx_ssh.exception))
            self.assertNotIn("pre-commit", str(ctx_ssh.exception))

            with mock.patch.object(gmf_module, "run_git", side_effect=perm):
                status = gmf_module.collect_status(
                    Path(self.tmp.name), Path(self.tmp.name), DEFAULT_CONFIG, fetch=False
                )
            self.assertEqual(status.error, "Zugriff verweigert")

            ok_proc = gmf_module.subprocess.CompletedProcess(["git"], 0, "", "")
            with (
                mock.patch.object(
                    gmf_module,
                    "remote_status_from_config",
                    return_value=gmf_module.RemoteStatus(name="github", public=True),
                ),
                mock.patch.object(gmf_module, "run_git", return_value=ok_proc),
                mock.patch.object(gmf_module, "branch_delta", return_value=(0, 0)),
                mock.patch.object(gmf_module, "compare_publication_content", side_effect=perm),
            ):
                remotes = gmf_module.collect_remote_statuses(
                    Path(self.tmp.name),
                    "main",
                    None,
                    DEFAULT_CONFIG,
                    configs={"github": mock.Mock()},
                    head_oid="1" * 40,
                )
            self.assertEqual(remotes[0].content_error, "Zugriff verweigert")

            st_sub = RepoStatus(
                path=Path(self.tmp.name), rel="r", branch="main", head_oid="1" * 40
            )
            with (
                mock.patch.object(
                    gmf_module,
                    "read_index_entries",
                    return_value={"sub": [("160000", "2" * 40, 0)]},
                ),
                mock.patch.object(
                    gmf_module,
                    "read_head_gitlinks",
                    return_value={"sub": "2" * 40},
                ),
                mock.patch.object(gmf_module, "path_in_root", side_effect=perm),
                mock.patch.object(gmf_module, "current_head", return_value="1" * 40),
                mock.patch.object(
                    gmf_module, "current_symbolic_head_ref", return_value="refs/heads/main"
                ),
            ):
                gmf_module.collect_submodules(st_sub, DEFAULT_CONFIG)
            self.assertEqual(st_sub.submodules[0].error, "Zugriff verweigert")

            with mock.patch.object(gmf_module, "read_remote_configs", side_effect=perm):
                _, note = gmf_module._remote_info_specs(st_sub, DEFAULT_CONFIG)
            self.assertIn("Zugriff verweigert", note)
            self.assertNotIn("Permission denied", note)

            for demo_mode, expect_demo in ((False, False), (True, True)):
                scr = AppEntryTests.Screen()
                ui = TUI(
                    scr,
                    Path(self.tmp.name),
                    json.loads(json.dumps(DEFAULT_CONFIG)),
                    None,
                    config_path=None,
                    demo_mode=demo_mode,
                )
                with (
                    mock.patch("gitmaster_flash.curses.color_pair", return_value=0),
                    mock.patch.object(scr, "getch", return_value=ord("q"), create=True),
                ):
                    ui.action_settings()
                drawn = "\n".join(text for _, text in scr.drawn)
                if expect_demo:
                    self.assertIn("Demo-Modus", drawn)
                else:
                    self.assertIn("nur für diese Sitzung", drawn)
                    self.assertNotIn("Demo-Modus", drawn)
