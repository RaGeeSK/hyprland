import tempfile
from pathlib import Path
import unittest

from tray import change_strategy, replace_strategy, strategies


class StrategyTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.base = Path(self.tmp.name)
        (self.base / "zapret-latest").mkdir()
        for name in ("general.bat", "general_alt.bat", "general_alt2.bat", "general_alt9.bat", "general_alt12.bat"):
            (self.base / "zapret-latest" / name).touch()
        self.path = self.base / "conf.env"
        self.original = "# keep settings\nstrategy=general_alt9.bat\ninterface=wlp2s0\ngamefiltertcp=true\nextra=value\n"
        self.path.write_text(self.original)

    def test_only_strategy_changes(self):
        calls = []
        change_strategy("general_alt2.bat", self.base, lambda: "active", calls.append)
        self.assertEqual(self.path.read_text(), self.original.replace("general_alt9.bat", "general_alt2.bat"))
        self.assertEqual(calls, ["try-restart"])

    def test_stopped_service_stays_stopped(self):
        calls = []
        change_strategy("general_alt2.bat", self.base, lambda: "inactive", calls.append)
        self.assertEqual(calls, [])

    def test_cancel_restores_original(self):
        def cancel(_action):
            raise RuntimeError("authentication cancelled")
        with self.assertRaises(RuntimeError):
            change_strategy("general_alt2.bat", self.base, lambda: "active", cancel)
        self.assertEqual(self.path.read_text(), self.original)

    def test_does_not_overwrite_external_edit_on_failure(self):
        def cancel(_action):
            self.path.write_text("external change\n")
            raise RuntimeError("cancelled")
        with self.assertRaises(RuntimeError):
            change_strategy("general_alt2.bat", self.base, lambda: "active", cancel)
        self.assertEqual(self.path.read_text(), "external change\n")

    def test_rejects_missing_and_ambiguous_strategy(self):
        for name in ("../other.bat", "missing.bat"):
            with self.assertRaises(ValueError):
                replace_strategy(self.original, name, strategies(self.base))
        with self.assertRaises(ValueError):
            replace_strategy(self.original + "strategy=other.bat\n", "general.bat", strategies(self.base))

    def test_alt_sorting(self):
        self.assertEqual(strategies(self.base), ["general.bat", "general_alt.bat", "general_alt2.bat", "general_alt9.bat", "general_alt12.bat"])


if __name__ == "__main__":
    unittest.main()
