"""Replay the three comparisons and exercise read-specific failure cases."""
from contextlib import redirect_stdout
import csv
from io import StringIO
from pathlib import Path
import shutil
import tempfile
import unittest

from reads import COMPARISONS, HERE, attempts, hint, main, manifest, measure, quiet


class ReadTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        (self.root / "get").mkdir()
        for name in ("sha256.txt", "pins", "layout.csv", "entries.txt", "checks.txt", "get/checks.txt"):
            shutil.copyfile(HERE / name, self.root / name)

    def test_inputs(self):
        sums = manifest(self.root)
        path = self.root / "sha256.txt"
        original = path.read_text()
        for name in ("get/Get.kt", "get/B/Bench.kt", "get/D/bench.jar", "A/bench.jar", "entries.txt"):
            with self.subTest(name=name):
                path.write_text(original.replace(sums[name] + "  " + name, "0" * 64 + "  " + name))
                with self.assertRaises(AssertionError):
                    manifest(self.root)
        path.write_text(original)
        (self.root / "get/checks.txt").write_text("get/B/check.log:OK\n")
        with self.assertRaises(AssertionError):
            manifest(self.root)

    def test_isolated_rows(self):
        self.assertEqual(measure.workload("get"),
                         (("get",), {"get-null": 16000, "get-text": 16000}, 25536000))
        path = self.root / "get.csv"
        with (HERE / "results/B-get-1/get.csv").open() as f:
            rows = list(csv.reader(f))
        for column, value in ((3, "B"), (4, "take-null"), (5, "1000"), (6, "52288000"),
                              (7, "0"), (-1, "1.0")):
            with self.subTest(column=column):
                bad = rows[1].copy()
                bad[column] = value
                with path.open("w") as f:
                    csv.writer(f).writerows([rows[0], bad, *rows[2:]])
                with self.assertRaises(AssertionError):
                    hint.read(path, True, "get")

    def test_retry_and_load_order(self):
        sums = manifest(self.root)
        sample = "java,compilers,cpu0_idle,cpu0_total\n0,0,0,0\n1,0,80,100\n"
        for name in COMPARISONS:
            dest = self.root / f"{name}-1"
            dest.mkdir()
            shutil.copyfile(HERE / "results" / dest.name / "order.csv", dest / "order.csv")
            (dest / "load.csv").write_text(sample)
        first = self.root / "B-get-1"
        retry = self.root / "B-get-2"
        for busy in ("2,0,80", "1,1,80", "1,0,79"):
            (first / "load.csv").write_text(sample.replace("1,0,80", busy))
            self.assertFalse(quiet(first / "load.csv"))
            with self.assertRaises(FileNotFoundError):
                list(attempts(self.root, sums))
        shutil.copytree(first, retry)
        (retry / "load.csv").write_text(sample)
        self.assertEqual([ok for _, ok in attempts(self.root, sums)], [True, False, True, True])
        order = retry / "order.csv"
        order.write_text(order.read_text().replace(",B,", ",A,", 1))
        with self.assertRaises(AssertionError):
            list(attempts(self.root, sums))

    def test_direction(self):
        def result(ab, ba):
            rounds = {r: [("A", 100), ("B", ab), ("B", ba), ("A", 100)] for r in range(16)}
            return hint.summarize("get-null", 1, rounds, False)

        loss, gain = result(101, 102), result(98, 99)
        self.assertEqual(hint.verdict([loss] * 4), "loss")
        self.assertEqual(hint.verdict([gain] * 4), "gain")
        # A positive paired score cannot override one order or a late window.
        for other in (gain, result(103, 99), result(101, 100)):
            self.assertEqual(hint.verdict([loss] * 3 + [other]), "unresolved")

    def test_archive(self):
        output = StringIO()
        with redirect_stdout(output):
            main(HERE / "results")
        self.assertEqual(output.getvalue(), (HERE / "tables.md").read_text())
        runs = list(attempts(HERE / "results", manifest(HERE)))
        self.assertEqual([d.name.rsplit("-", 1)[0] for d, ok in runs if ok],
                         ["B-mixed", "B-get", "A-get"])
        self.assertEqual(output.getvalue().count("| get-null |"), 4 * len(runs))
