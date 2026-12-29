"""Regression checks for the helper-inclusive step replay."""
from pathlib import Path
import unittest

from trace import costs, decode, walk


class TraceTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        folder = Path(__file__).parent / "results/106"
        cls.code = decode((folder / "first.txt").read_text())
        cls.steps = (folder / "first-0.txt").read_text()

    def test_includes_both_helpers(self):
        path = list(walk(self.code, self.steps))
        self.assertEqual(costs(path), (500, 71, 54, 70, 5, 3))
        self.assertEqual([sum(row[0] == name for row in path)
                          for name in ("writer", "from_iter", "fold")], [135, 53, 312])

    def test_skipping_fold_fails(self):
        lines = self.steps.splitlines()
        del lines[2]
        with self.assertRaises(AssertionError):
            list(walk(self.code, "\n".join(lines)))

    def test_missing_cleanup_fails(self):
        steps = self.steps.replace("58 5c 5f", "58 5f", 1)
        with self.assertRaises(AssertionError):
            list(walk(self.code, steps))


if __name__ == "__main__":
    unittest.main()
