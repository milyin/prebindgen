"""Regression checks for the code gate and the three-way projection."""
from pathlib import Path
import tempfile
import unittest

from audit_cold import HERE, PINS, study, verdict, verify


class ColdTest(unittest.TestCase):
    def test_gate(self):
        for n in (106, 119):
            folder = HERE / "results" / str(n)
            self.assertEqual(verify(folder, n, "develop")[3:], (14, 72, 0x18))
            self.assertEqual(verify(folder, n, "cold")[3:], (10, 56, 0x14))

    def test_changed_code(self):
        folder = HERE / "results/106"
        trace = (folder / "cold.txt").read_text()
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "develop.txt").write_bytes((folder / "develop.txt").read_bytes())
            for original, changed in (("+005  4889d0", "+005  4889d1"),
                                      ("+014  ff157e", "+014  ff157f"),
                                      ("+034  ff15", "+034  ff14"),
                                      ("+000  55", "+000  54"),
                                      ("___rust_alloc", "other_alloc"),
                                      ("panic_message", "other_helper")):
                with self.subTest(original=original):
                    self.assertIn(original, trace)
                    (root / "cold.txt").write_text(trace.replace(original, changed, 1))
                    with self.assertRaises(AssertionError):
                        verify(root, 106, "cold")

    def test_pairs(self):
        case = study.CASES[0]
        samples = {}
        for r in range(16):
            for name, value in zip(PINS, (100, 110, 90)):
                samples[case, r, name] = [(value, value)] * 2
        self.assertEqual(verdict(samples, case, ("legacy", "develop")), "loss")
        for left in ("legacy", "develop"):
            self.assertEqual(verdict(samples, case, (left, "cold")), "gain")
        for r in range(3):
            samples[case, r, "cold"] = [(105, 105)] * 2
        self.assertEqual(verdict(samples, case, ("legacy", "cold")), "inconclusive")
        self.assertEqual(verdict(samples, case, ("develop", "cold")), "gain")


if __name__ == "__main__":
    unittest.main()
