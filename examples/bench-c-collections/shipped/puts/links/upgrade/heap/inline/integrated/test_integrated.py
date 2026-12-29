"""Protect historical locks and distinguish code changes from panic relocations."""
from hashlib import sha256
from pathlib import Path
import tempfile
import tomllib
import unittest
from unittest.mock import patch

from audit_integrated import HERE, check_callers, compare_code, direction
from integrated import NEW, load, lockfile, measure


class IntegratedTest(unittest.TestCase):
    def test_exact_delta(self):
        old = tomllib.loads(measure.lockfile())
        new = lockfile()
        self.assertEqual(sha256(new.encode()).hexdigest(), NEW)
        result = tomllib.loads(new)
        kotlin, = [p for p in result["package"] if p["name"] == "perftest-kotlin"]
        self.assertEqual(kotlin["dependencies"].pop(), "syn 2.0.119")
        self.assertEqual(result, old)

    def test_drift(self):
        old = measure.lockfile()
        for field, replacement in (('version = "2.0.119"', 'version = "2.0.120"'),
                                   ('checksum = "8728', 'checksum = "9728'),
                                   (' "konst",', ' "quote",')):
            changed = old.replace(field, replacement, 1)
            self.assertNotEqual(tomllib.loads(changed), tomllib.loads(old))
            with self.subTest(field=field), patch.object(measure, "lockfile", return_value=changed):
                with self.assertRaisesRegex(ValueError, "historical lock"):
                    lockfile()

    def test_thresholds(self):
        for sign, result in ((1, "loss"), (-1, "gain")):
            changes = [5 * sign] * 14 + [-sign] * 2
            self.assertEqual(direction(changes, [4.999] * 32), result)
            self.assertEqual(direction(changes, [5] * 32), "inconclusive")
            changes[0] = 0
            self.assertEqual(direction(changes, [1] * 32), "inconclusive")

    def test_heap_filename_length(self):
        # The archive used a 168-byte absolute heap.c name. Recompiling the
        # same source with a 167-byte name changed these two .text hashes.
        shorter = {
            "legacy": "350adb6eccbce976c6a952529b976ec2e958fdf27243f18747dae45ab190b88e",
            "develop": "79a648ea44dbb3fd8cc4f65e1de3d1334deb0061cd3f62e61361dda0bc8d37fb",
        }
        archive = load(HERE / "results/106/links.json")
        prior = load(HERE.parent / "extend/results/106/links.json")
        for side, digest in shorter.items():
            shared = {}
            check_callers(archive[side], prior[side], side, shared)
            archive[side]["heap_loop"]["caller_text"] = digest
            check_callers(archive[side], prior[side], side, {})
            with self.assertRaises(AssertionError):
                check_callers(archive[side], prior[side], side, shared)

    def test_changed_caller(self):
        before = load(HERE.parent / "extend/results/106/links.json")["develop"]
        for phase in ("calibration", "timed", "control"):
            for field in ("loop", "call", "slot"):
                with self.subTest(phase=phase, field=field):
                    record = load(HERE / "results/106/links.json")["develop"]
                    loop = record["control_loop"] if phase == "control" else record["heap_loop"][phase]
                    loop[field] = loop[field][:-1] + format(int(loop[field][-1], 16) ^ 1, "x")
                    with self.assertRaises(AssertionError):
                        check_callers(record, before, "develop", {})

    def test_changed_instruction(self):
        prior = HERE.parent / "extend/results/106"
        original = (prior / "develop.txt").read_text()
        with tempfile.TemporaryDirectory() as tmp:
            trace = Path(tmp) / "develop.txt"
            for offset in ("+000  55", "+018  ff15", "+0d2  488d3d"):
                with self.subTest(offset=offset):
                    changed = original.replace(offset, offset[:-1] + "0", 1)
                    self.assertNotEqual(original, changed)
                    trace.write_text(changed)
                    with self.assertRaises(AssertionError):
                        compare_code(trace, prior, "develop")


if __name__ == "__main__":
    unittest.main()
