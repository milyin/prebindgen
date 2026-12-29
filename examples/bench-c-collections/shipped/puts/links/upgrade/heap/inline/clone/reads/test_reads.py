"""Regression cases for clone calls, cleanup and evidence from the separate control."""
from pathlib import Path
import tempfile
import unittest

from collect_reads import HERE, PINS, candidate, configure, load
from replay_reads import read_control, verify_loop


class ReadTest(unittest.TestCase):
    folder = HERE / "results/106"

    def test_trial(self):
        with tempfile.TemporaryDirectory() as root:
            self.assertEqual(candidate(Path(root)), PINS["trial"])

    def setUp(self):
        self.symbols = load(self.folder / "links.json")["trial"]["symbols"]
        self.full = (self.folder / "trial-single-0.txt").read_text().splitlines()

    def test_actual_cleanup(self):
        self.assertEqual(verify_loop(self.full, "trial", self.symbols, "single", 0),
                         (12, 35, 27, 13, 87))
        control = (self.folder / "trial-conditional-0.txt").read_text().splitlines()
        self.assertEqual(verify_loop(control, "trial", self.symbols, "conditional", 0),
                         (12, 35, 27, 0, 74))
        with self.assertRaises(AssertionError):
            verify_loop(control, "trial", self.symbols, "single", 0)

    def test_wrong_clone_target(self):
        i, = [i for i, line in enumerate(self.full) if " -> " in line]
        prefix, dest = self.full[i].split(" -> ")
        self.full[i] = prefix + " -> 0 " + dest.split()[1]
        with self.assertRaises(AssertionError):
            verify_loop(self.full, "trial", self.symbols, "single", 0)

    def test_missing_step(self):
        del self.full[1]
        with self.assertRaises(AssertionError):
            verify_loop(self.full, "trial", self.symbols, "single", 0)

    def test_text_must_free(self):
        text = (self.folder / "trial-run-1.txt").read_text().splitlines()
        self.assertEqual(verify_loop(text, "trial", self.symbols, "run", 1)[3], 22)
        other = [line.replace("___rust_dealloc", "___rust_alloc") for line in text]
        with self.assertRaises(AssertionError):
            verify_loop(other, "trial", self.symbols, "run", 1)

    def test_separate_control(self):
        configure("7")
        original = self.folder / "7/1"
        with tempfile.TemporaryDirectory() as root:
            dest = Path(root)
            for name in ("samples.csv", "counts.csv"):
                (dest / name).write_bytes((original / name).read_bytes())
            self.assertEqual(len(read_control(dest)), 2 * 16 * 3)
            counts = dest / "counts.csv"
            counts.write_text(counts.read_text().replace(",37,", ",38,", 1))
            with self.assertRaises(AssertionError):
                read_control(dest)
            counts.write_bytes((original / "counts.csv").read_bytes())
            raw = dest / "samples.csv"
            lines = raw.read_text().splitlines()
            lines[1] = lines[1].rsplit(",", 1)[0] + ",0"
            raw.write_text("\n".join(lines) + "\n")
            with self.assertRaises(AssertionError):
                read_control(dest)


if __name__ == "__main__":
    unittest.main()
