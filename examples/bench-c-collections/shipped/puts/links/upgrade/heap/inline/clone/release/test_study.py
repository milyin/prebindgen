"""Protect the two baselines, full attempt history and release-specific labels."""
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
import shutil
import tempfile
import unittest

from linked import storage_label, writers
from study import HERE, attempts, hint, main, manifest


class ReleaseTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        for name in ("sha256.txt", "pins", "layout.csv", "entries.txt", "checks.txt"):
            shutil.copyfile(HERE / name, self.root / name)

    def test_pins(self):
        old = (HERE.parent / "jni/pins").read_text().splitlines()
        trial = (HERE.parent / "hint/pins").read_text().splitlines()
        self.assertEqual((HERE / "pins").read_text().splitlines(), old[:2] + [trial[-1]])

    def test_legacy_and_modern_jars(self):
        manifest(self.root)
        path = self.root / "sha256.txt"
        original = path.read_text()
        for side in "ABD":
            for name in ("bench.jar", "writes.jar", "Cargo.lock", "dependencies.txt"):
                key = side + "/" + name
                digest = manifest(HERE)[key]
                path.write_text(original.replace(digest + "  " + key, "0" * 64 + "  " + key))
                with self.assertRaises(AssertionError):
                    manifest(self.root)

    def test_release_symbols(self):
        for name, expected in (("Java_io_prebindgen_perftest_JNINative_storagePutByTake", "jni.put_by_take"),
                               ("perftest_flat::storage_put_by_read", "rust.put_by_read"),
                               ("storage_put_slice", "c.put_slice")):
            self.assertEqual(storage_label(name), expected)
        code = {f"jni.{op}": (1, "", [f"+1 -> rust.{op}"])
                for op in ("put_by_take", "put_by_read", "put_slice")}
        code["rust.put_by_take"] = (273, "989b324f5c57", [])
        code["rust.put_by_read"] = (420, "75952424d07e", ["+69 -> String.clone"])
        writers(code, "D", "jni")
        with self.assertRaises(AssertionError):
            writers(code, "A", "jni")
        code["jni.put_by_read"] = (1, "", ["+1 -> rust.put_by_take"])
        with self.assertRaises(AssertionError):
            writers(code, "D", "jni")

    def test_exclusion_requires_next_attempt(self):
        accepted = "java,compilers,cpu0_idle,cpu0_total\n0,0,0,0\n1,0,81,100\n"
        for name in ("B-writes-1", "B-mixed-1", "A-slice-1", "A-writes-1", "A-mixed-1"):
            dest = self.root / name
            dest.mkdir()
            (dest / "load.csv").write_text(accepted)
        (self.root / "B-writes-1/load.csv").write_text(accepted.replace("81", "79"))
        with self.assertRaises(FileNotFoundError):
            list(attempts(self.root))
        retry = self.root / "B-writes-2"
        retry.mkdir()
        (retry / "load.csv").write_text(accepted)
        self.assertEqual([ok for _, ok in attempts(self.root)], [False] + [True] * 5)
        (self.root / "B-writes-3").mkdir()
        with self.assertRaises(AssertionError):
            list(attempts(self.root))

    def test_wrong_release_load(self):
        dest = self.root / "A-mixed-1"
        dest.mkdir()
        order = dest / "order.csv"
        shutil.copyfile(HERE / "results" / dest.name / order.name, order)
        sums = manifest(self.root)
        hint.order(dest, sums)
        order.write_text(order.read_text().replace(",A,", ",B,", 1))
        with self.assertRaises(AssertionError):
            hint.order(dest, sums)

    def test_archive(self):
        output = StringIO()
        with redirect_stdout(output):
            main(HERE / "results", False)
        text = output.getvalue()
        self.assertEqual(text, (HERE / "tables.md").read_text())
        self.assertEqual(text.count("## [Hint vs 0.5.1,"), 3 + sum(
            not accepted and dest.name.startswith("A-") for dest, accepted in attempts(HERE / "results")))
        self.assertNotIn("unhinted", text)
