"""Protect historical locks and distinguish code changes from panic relocations."""
from hashlib import sha256
from pathlib import Path
import tempfile
import tomllib
import unittest
from unittest.mock import patch

from audit_integrated import HERE, compare_code, direction
from integrated import NEW, lockfile, measure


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
