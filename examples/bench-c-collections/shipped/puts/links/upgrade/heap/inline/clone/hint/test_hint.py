"""Protect the hint-only delta, direct comparisons and acceptance rules."""
import csv
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from replay import HERE, manifest, order, verdict
from entries import check


class HintTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)

    def test_exact_trees(self):
        # The C and JNI studies have distinct modules named measure.
        pins = subprocess.check_output([sys.executable, "-B", HERE / "trees.py", self.root])
        self.assertEqual((HERE / "pins").read_bytes(), pins)

    def test_shared_build_inputs(self):
        for file in ("layout.csv", "pins", "sha256.txt"):
            (self.root / file).write_bytes((HERE / file).read_bytes())
        sums = manifest(self.root)
        path = self.root / "sha256.txt"
        original = path.read_text()
        for side in "ABD":
            for name in ("writes.jar", "bench.jar", "Cargo.lock", "dependencies.txt"):
                key = side + "/" + name
                path.write_text(original.replace(sums[key] + "  " + key, "0" * 64 + "  " + key))
                with self.assertRaises(AssertionError):
                    manifest(self.root)

    def test_library_order(self):
        sums = manifest(HERE)
        for side in "AB":
            dest = self.root / f"{side}-mixed-1"
            dest.mkdir()
            path = dest / "order.csv"
            with (HERE / "results" / dest.name / path.name).open() as f:
                rows = list(csv.reader(f))
            for i, j in ((1, 2), (3, 4), (34, 35)):
                wrong = [row.copy() for row in rows]
                wrong[i][-2:], wrong[j][-2:] = wrong[j][-2:], wrong[i][-2:]
                with path.open("w") as f:
                    csv.writer(f).writerows(wrong)
                with self.assertRaises(AssertionError):
                    order(dest, sums)

    def test_both_windows(self):
        for sign in ("gain", "loss"):
            rows = [(sign, [])] * 4
            self.assertEqual(verdict(rows), sign)
            for other in ("?", "loss" if sign == "gain" else "gain"):
                self.assertEqual(verdict(rows[:3] + [(other, [])]), "unresolved")

    def test_stop_conditions(self):
        code = {"jni.get": (0, "", ["+1 -> String.clone"]),
                "jni.get_vec": (0, "", ["+4b -> Vec.clone"]),
                "Vec.clone": (440, "", ["+1 -> String.clone"]),
                "jni.put_slice": (0, "", ["+68b -> rust.put_slice"]),
                "rust.put_slice": (556, "bebb93ecd767", ["+f1 -> String.clone"])}
        check(code, "D", "jni")
        for symbol, change in (("row.clone", (187, "", [])),
                               ("Vec.clone", (279, "", ["+8e -> row.clone"])),
                               ("rust.put_slice", (556, "wrong", ["+f1 -> String.clone"]))):
            with self.assertRaises(AssertionError):
                check({**code, symbol: change}, "D", "jni")
