"""Regression checks for the matched releases and decisions."""
from contextlib import redirect_stdout
from copy import deepcopy
from io import StringIO
from pathlib import Path
import shutil
import tempfile
import unittest

from collect_batch import arguments, candidate, PINS, write
from replay_batch import (HERE, audit, audit_group, cases, interrupted, load, outcome, read,
                          run, verify_client, window_status)

ARCHIVE = HERE / "archive"
FIRST = ARCHIVE / "106"


class BatchTest(unittest.TestCase):
    def test_trial(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(candidate(Path(tmp)), PINS["trial"])

    def test_migrated_cleanup(self):
        for side in PINS:
            self.assertEqual(arguments(side, (9, 1, 0)), (0, 1, 0))
            vacant = 1 if side == "legacy" else 2
            self.assertEqual(arguments(side, (10, 1, 1)), (vacant, 1, 1))
            build = load(FIRST / "links.json")[side]
            for group, case in (("batch", 0), ("slots", 3), ("writes", 2)):
                verify_client(build, side, group, {})
                broken = deepcopy(build)
                broken[group]["hits"][case].pop(-2 if group == "batch" else -1)
                with self.assertRaises(AssertionError):
                    verify_client(broken, side, group, {})

    def test_mismatched_library_or_counter(self):
        build = load(FIRST / "links.json")["trial"]
        for group in ("batch", "writes", "slots"):
            for key in ("optimized", "sanitized", "sha256"):
                broken = deepcopy(build)
                if key == "sha256":
                    broken[group][key][run.LIB] = "0" * 64
                else:
                    broken[group][key][1][3] -= 1
                with self.assertRaises(AssertionError):
                    verify_client(broken, "trial", group, {})

    def test_order_and_sum(self):
        cases("batch")
        with tempfile.TemporaryDirectory() as tmp:
            dest = Path(tmp) / "1"
            shutil.copytree(FIRST / "batch/1", dest)
            read(dest)
            path = dest / "samples.csv"
            rows = path.read_text().splitlines()
            for column, value in ((5, "trial"), (9, "0"), (9, "55")):
                fields = rows[1].split(",")
                fields[column] = value
                path.write_text("\n".join([rows[0], ",".join(fields), *rows[2:]]) + "\n")
                with self.assertRaises(AssertionError):
                    read(dest)

    def test_quiet_boundaries(self):
        meta = load(FIRST / "batch/provenance.json")
        window = meta["windows"][0]
        cpu = meta["cpu"]
        sibling, = set(window["start"]["ticks"]) - {f"cpu{cpu}"}
        ticks, idle = window["start"]["ticks"][sibling]
        for delta, quiet in ((91, True), (90, False), (89, False)):
            window["end"]["ticks"][sibling] = [ticks + 100, idle + delta]
            self.assertEqual(window_status(window, cpu), quiet)
        check = window["preflight"][-1]
        ticks, idle = check["start"]["ticks"][sibling]
        check["end"]["ticks"][sibling] = [ticks + 100, idle + 90]
        with self.assertRaises(AssertionError):
            window_status(window, cpu)

    def test_repeat_and_sign_boundaries(self):
        case = (4, 16, 0)
        for signs, repeat, result in ((13, 0, "inconclusive"), (14, 0.125, "inconclusive"),
                                      (14, 0.1249, "loss")):
            samples = {}
            for r in range(16):
                for side, wall in (("legacy", 1), ("trial", 1.125 if r < signs else 0.875)):
                    samples[case, r, side] = [(wall, 1), (wall * (1 + repeat), 1)]
            self.assertEqual(outcome(samples, case, "legacy", "trial"), result)

    def test_raw_hash(self):
        with tempfile.TemporaryDirectory() as tmp, redirect_stdout(StringIO()):
            folder = Path(tmp) / "106"
            shutil.copytree(FIRST / "batch", folder / "batch")
            shutil.copyfile(FIRST / "links.json", folder / "links.json")
            self.assertEqual(len(list(audit_group(folder, "batch", {}, []))), 4)
            with (folder / "batch/1/samples.csv").open("a") as f:
                f.write("\n")
            with self.assertRaises(AssertionError):
                list(audit_group(folder, "batch", {}, []))

    def test_interruption(self):
        cases("batch")
        source = ARCHIVE / "119"
        attempts = load(source / "batch/provenance.json")["windows"]
        with tempfile.TemporaryDirectory() as tmp, redirect_stdout(StringIO()):
            folder = Path(tmp)
            partial = folder / "batch-interrupted"
            shutil.copytree(source / partial.name, partial)
            interrupted(folder, attempts)
            (partial / "samples.csv").write_text("unverified\n")
            with self.assertRaises(AssertionError):
                interrupted(folder, attempts)

    def test_two_quiet_series_required(self):
        with tempfile.TemporaryDirectory() as tmp, redirect_stdout(StringIO()):
            folder = Path(tmp) / "106"
            shutil.copytree(FIRST / "batch", folder / "batch")
            shutil.copyfile(FIRST / "links.json", folder / "links.json")
            meta = folder / "batch/provenance.json"
            data = load(meta)
            window = data["windows"][1]
            sibling, = set(window["start"]["ticks"]) - {f'cpu{data["cpu"]}'}
            ticks, idle = window["start"]["ticks"][sibling]
            window["end"]["ticks"][sibling] = [ticks + 100, idle + 90]
            write(meta, data)
            with self.assertRaises(AssertionError):
                list(audit_group(folder, "batch", {}, []))

    def test_tables(self):
        with redirect_stdout(StringIO()) as table:
            audit(ARCHIVE)
        self.assertEqual(table.getvalue(), (HERE / "tables.md").read_text())
