"""Regression tests for the two different routes to fold."""
from collections import Counter
import unittest

from audit_extend import HERE, costs, decode, split, walk


class ReplacementTest(unittest.TestCase):
    def trace(self, side, label=0):
        folder = HERE / "results/106"
        code = decode((folder / f"{side}.txt").read_text())
        steps = (folder / f"{side}-{label}.txt").read_text()
        return code, steps

    def test_savings_are_fixed(self):
        for label in (0, 1):
            collect = list(walk(*self.trace("first", label)))
            extend = list(walk(*self.trace("extend", label)))
            before, after = split(collect, "first"), split(extend, "extend")
            self.assertEqual([costs(row) for row in before[1:]], [costs(row) for row in after[1:]])
            self.assertEqual(costs(before[0]), (132, 55, 6, 6, 5, 3))
            self.assertEqual(costs(after[0]), (103, 45, 5, 5, 4, 2))

    def test_helper_work_included(self):
        for side, expected in (("first", dict(writer=135, from_iter=53, fold=312)),
                               ("extend", dict(writer=159, fold=312))):
            path = list(walk(*self.trace(side)))
            self.assertEqual(Counter(name for name, _, _ in path), expected)

    def test_wrong_fold_target(self):
        code, steps = self.trace("extend")
        start, instructions = code["fold"]
        code["fold"] = (start + 1, instructions)
        with self.assertRaises(KeyError):
            list(walk(code, steps))

    def test_omitted_old_owner(self):
        code, steps = self.trace("extend")
        path = list(walk(code, steps))
        drop = split(path, "extend")[2]
        start = path.index(drop[0])
        del path[start:start + len(drop)]
        with self.assertRaises(AssertionError):
            split(path, "extend")


if __name__ == "__main__":
    unittest.main()
