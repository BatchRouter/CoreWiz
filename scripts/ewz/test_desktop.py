"""Check the launch contract without reaching the developer's desktop."""
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import desktop


class WindowChecks(unittest.TestCase):
    def exercise(self, observations):
        with TemporaryDirectory() as temp:
            root = Path(temp)
            installed = root / "apps" / "test.ewiz"
            env = {"EXEWIZ_HOME": str(root)}
            with patch.object(desktop, "observe", side_effect=observations) as probe, \
                    patch.object(subprocess, "run") as run:
                result = desktop.launch_twice("ewiz", installed, root, env)
                self.assertEqual(run.call_count, 2)
                for call in run.call_args_list:
                    self.assertEqual(call.args[0], ["ewiz", "run", installed])
                    self.assertIs(call.kwargs["env"], env)
                    self.assertTrue(call.kwargs["check"])
                self.assertEqual([call.args[0] for call in probe.call_args_list],
                                 [(root / "runtime").resolve()] * 2)
                return result

    def test_requires_two_visible_launches(self):
        rows = self.exercise([["app", 640, 480], ["app", 720, 600]])
        self.assertEqual([row["launch"] for row in rows], ["first", "repeat"])
        self.assertEqual([row["width"] for row in rows], [640, 720])

    def test_wrong_window_and_failed_reopen_do_not_count(self):
        for second in [["app", 20, 100], ["other", 640, 480], ["/bin/app", 640, 480],
                       RuntimeError("no second window")]:
            with self.subTest(second=second), self.assertRaises(RuntimeError):
                self.exercise([["app", 640, 480], second])
