"""Regression checks for the extra workload, identity and whole-run filters."""
import csv
from pathlib import Path
import tempfile
import unittest

from tables import HERE, check_loads, quiet, read_writes


class ArchiveTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        (self.root / "sha256.txt").write_bytes((HERE / "sha256.txt").read_bytes())
        self.run_dir = self.root / "results/B-writes-1"
        self.run_dir.mkdir(parents=True)
        self.source = HERE / "results" / self.run_dir.name

    def test_unbalanced_or_short_writes(self):
        path = self.run_dir / "writes.csv"
        with (self.source / path.name).open() as f:
            rows = list(csv.reader(f))
        for column, value in ((3, "B"), (4, "read-null"), (5, "0"), (-1, "-1")):
            with self.subTest(column=column):
                bad = rows[1].copy()
                bad[column] = value
                with path.open("w") as f:
                    csv.writer(f).writerows([rows[0], bad, *rows[2:]])
                with self.assertRaises(AssertionError):
                    read_writes(path, True)
        with path.open("w") as f:
            csv.writer(f).writerows(rows[:-1])
        with self.assertRaises(StopIteration):
            read_writes(path, False)

    def test_wrong_library(self):
        path = self.run_dir / "loaded.csv"
        text = (self.source / path.name).read_text()
        path.write_text(text)
        check_loads(self.run_dir)
        wrong_hash = text.splitlines()[1].split(",")[-1]
        digest = text.splitlines()[2].split(",")[-1]
        for wrong in (f"B,65,{digest}", f"D,64,{digest}", f"D,65,{wrong_hash}"):
            with self.subTest(wrong=wrong):
                path.write_text(text[:text.index("D,65,")] + wrong + "\n")
                with self.assertRaises(AssertionError):
                    check_loads(self.run_dir)

    def test_host_gate(self):
        path = self.run_dir / "load.csv"
        header = "java,compilers,cpu0_idle,cpu0_total\n0,0,20,110\n"
        for row, expected in (("1,0,100,210", True), ("1,0,99,210", False),
                              ("2,0,110,210", False), ("0,1,110,210", False)):
            with self.subTest(row=row):
                path.write_text(header + row + "\n")
                self.assertEqual(quiet(path), expected)
