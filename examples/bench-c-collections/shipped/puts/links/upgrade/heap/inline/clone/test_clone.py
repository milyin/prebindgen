"""Protect the work gate, call accounting, and paired comparisons."""
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
import tempfile
import unittest

from audit_clone import (HERE, PINS, check_calls, costs, decode, entry_path, load,
                         outcome, paths, split, study, walk)
from build_clone import candidate


class CloneTest(unittest.TestCase):
    folder = HERE / "results/106"

    def test_trial_tree(self):
        with tempfile.TemporaryDirectory() as root:
            self.assertEqual(candidate(Path(root)), PINS["trial"])

    def test_costs(self):
        for name in PINS:
            text = (self.folder / f"{name}.txt").read_text()
            code = decode(text)
            entry = entry_path(text, code)
            for label in (0, 1):
                steps = (self.folder / f"{name}-{label}.txt").read_text()
                path = list(walk(code, steps))
                check_calls(text, path, label)
                fixed, clone, drop = split(path, name)
                self.assertEqual(costs(fixed), (63, 27, 4, 4, 3, 1))
                self.assertEqual(len(drop), 17 if label else 6)
                work = {"develop": [(26, 6), (43, 11)], "trial": [(21, 1), (35, 3)]}
                self.assertEqual(costs(clone)[:2], work[name][label])
                self.assertEqual(costs(entry + path)[4], 84 if label else 4)
                start = path.index(drop[0])
                del path[start:start + len(drop)]
                with self.assertRaises(AssertionError):
                    split(path, name)

    def test_unaccounted_helper(self):
        text = (self.folder / "trial.txt").read_text()
        steps = (self.folder / "trial-1.txt").read_text()
        path = list(walk(decode(text), steps))
        changed = text.replace("alloc..string..String", "unexpected", 1)
        with self.assertRaises(AssertionError):
            check_calls(changed, path, 1)

    def test_missing_symbol(self):
        with tempfile.TemporaryDirectory() as tmp:
            for file in self.folder.glob("*.txt"):
                if file.name != "trial-clone.txt":
                    (Path(tmp) / file.name).symlink_to(file)
            with self.assertRaises(AssertionError), redirect_stdout(StringIO()):
                paths(Path(tmp), load(self.folder / "links.json"))

    def test_three_pairs(self):
        case = study.CASES[0]
        samples = {}
        for r in range(16):
            for side, value in (("legacy", 50), ("develop", 54), ("trial", 48)):
                samples[case, r, side] = [(value, value)] * 2
        self.assertEqual(outcome(samples, case, "legacy", "develop"), "loss")
        self.assertEqual(outcome(samples, case, "develop", "trial"), "gain")
        self.assertEqual(outcome(samples, case, "legacy", "trial"), "gain")
        for r in range(3):
            samples[case, r, "trial"] = [(51, 51)] * 2
        self.assertEqual(outcome(samples, case, "legacy", "trial"), "inconclusive")
        self.assertEqual(outcome(samples, case, "develop", "trial"), "gain")


if __name__ == "__main__":
    unittest.main()
