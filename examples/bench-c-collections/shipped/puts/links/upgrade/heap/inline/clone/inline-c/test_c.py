"""Regression cases for identical builds, the linked paths and the read stop rule."""
from contextlib import redirect_stdout
from copy import deepcopy
from io import StringIO
import json
from pathlib import Path
import shutil
import tempfile
import unittest

from build_c import HINT, candidate
from replay_c import (HERE, check_counts, load, reader, run, same_build, stop, writer,
                      writer_body)


class InlineTest(unittest.TestCase):
    reads = HERE / "archive/reads/106"
    writes = HERE / "archive/results/106"

    def test_one_attribute(self):
        with tempfile.TemporaryDirectory() as root:
            self.assertEqual(candidate(Path(root)), HINT)

    def test_same_library(self):
        read = load(self.reads / "links.json")["trial"]
        write = load(self.writes / "links.json")["trial"]
        same_build(read, write)
        for group in ("sha256", "55", "7"):
            other = deepcopy(read)
            other[group][run.LIB] = "0" * 64
            with self.assertRaises(AssertionError):
                same_build(other, write)

    def test_layout_and_counts(self):
        build = load(self.writes / "links.json")["trial"]
        checks = load(self.writes / "checks.json")["trial"]
        check_counts(checks, build)
        checks["heap"]["sanitized"][2][2] = 1232
        with self.assertRaises(AssertionError):
            check_counts(checks, build)
        checks["heap"]["sanitized"][2][2] = 1248
        checks["layout"][-1] = 24
        with self.assertRaises(AssertionError):
            check_counts(checks, build)

    def test_no_helper(self):
        symbols = load(self.reads / "links.json")["trial"]["symbols"]
        for loop, drop, total in (("single", 13, 54), ("conditional", 0, 41), ("run", 0, 40)):
            path = (self.reads / f"trial-{loop}-0.txt").read_text().splitlines()
            counts = reader.verify_loop(path, "develop", symbols, loop, 0)
            self.assertEqual(counts[2:], (0, drop, total))
            with self.assertRaises(AssertionError):
                reader.verify_loop(path, "develop", symbols, loop, 1)
        old = load(HERE.parent / "reads/results/106/links.json")["trial"]["symbols"]
        with self.assertRaises(AssertionError):
            reader.verify_loop(path, "develop", old, loop, 0)

    def test_writer(self):
        listing = (self.writes / "trial.txt").read_text()
        prior = (HERE.parent / "results/106/trial.txt").read_text()
        self.assertEqual(list(writer_body(listing)), list(writer_body(prior)))
        for changed in (listing.replace("___rust_alloc", "___rust_dealloc", 1),
                        listing.replace("4983c428", "4983c420", 1)):
            self.assertNotEqual(list(writer_body(listing)), list(writer_body(changed)))
        steps = (self.writes / "trial-0.txt").read_text()
        path = list(writer.walk(writer.decode(listing), steps))
        self.assertEqual(writer.costs(path)[:2], (495, 43))

    def test_only_new_losses_stop_writes(self):
        def row(pair, result):
            return ("119", "7", "get", "text", pair, "loss", result, result)
        controls = [row("legacy → develop", "loss"), row("develop → trial", "inconclusive")]
        self.assertFalse(stop(controls))
        for base in ("legacy", "develop"):
            self.assertTrue(stop([*controls, row(f"{base} → trial", "loss")]))

    def test_frozen_launches(self):
        with tempfile.TemporaryDirectory() as tmp, redirect_stdout(StringIO()):
            folder = Path(tmp) / "106"
            shutil.copytree(self.reads / "7", folder / "7")
            shutil.copyfile(self.reads / "links.json", folder / "links.json")
            info = load(folder / "links.json")

            def replay():
                return list(reader.audit_group(folder, info, "7", {}, []))

            self.assertEqual(len(replay()), 6)
            path = folder / "7/provenance.json"
            meta = load(path)
            # At exactly 10% busy the whole attempt must be excluded.
            window = meta["windows"][0]
            sibling, = set(window["start"]["ticks"]) - {f'cpu{meta["cpu"]}'}
            ticks, idle = window["start"]["ticks"][sibling]
            window["end"]["ticks"][sibling] = [ticks + 100, idle + 90]
            path.write_text(json.dumps(meta))
            with self.assertRaises(AssertionError):
                replay()
            shutil.copyfile(self.reads / "7/provenance.json", path)
            samples = folder / "7/1/samples.csv"
            samples.write_text(samples.read_text().replace(",legacy,", ",trial,", 1))
            with self.assertRaises(AssertionError):
                replay()

    def test_strict_boundary(self):
        for signs, noise, expected in ((13, 0, "inconclusive"), (14, 2, "inconclusive"),
                                       (14, 1.9999, "loss"), (16, 0, "loss")):
            changes = [2] * signs + [-2] * (16 - signs)
            self.assertEqual(writer.direction(changes, [noise] * 32), expected)


if __name__ == "__main__":
    unittest.main()
