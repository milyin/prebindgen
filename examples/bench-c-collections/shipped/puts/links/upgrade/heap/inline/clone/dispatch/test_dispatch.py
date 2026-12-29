"""Regression cases for the linked releases, raw samples and decision boundaries."""
from contextlib import redirect_stdout
from copy import deepcopy
from io import StringIO
from pathlib import Path
import shutil
import tempfile
import unittest

import replay_dispatch as audit
from audit_integrated import direction


class DispatchTest(unittest.TestCase):
    archive = audit.HERE / "archive"

    def test_tables(self):
        output = StringIO()
        with redirect_stdout(output):
            audit.audit(self.archive)
        self.assertEqual(output.getvalue(), (audit.HERE / "tables.md").read_text())

    def test_same_library_and_binding(self):
        record = audit.load(self.archive / "106/links.json")["trial"]
        for client in audit.CLIENTS:
            audit.check_client(record, client, "develop", {})
            for section, key in (("loaded", "sha256"), ("loaded", "symbol"),
                                 ("sha256", audit.run.LIB), ("sha256", "bindings.h")):
                changed = deepcopy(record)
                changed[client][section][key] = "0" * 64
                with self.assertRaises(AssertionError):
                    audit.check_client(changed, client, "develop", {})

    def test_entries(self):
        lines = audit.load(self.archive / "119/links.json")["trial"]["entries"]
        audit.locations(lines, "trial")
        with self.assertRaises(AssertionError):
            audit.locations([line.replace("-> rust.callback_vec", "-> rust.callback")
                             for line in lines], "trial")

    def test_raw(self):
        for client in audit.CLIENTS:
            audit.configure(client)
            with tempfile.TemporaryDirectory() as tmp:
                folder = Path(tmp) / "attempt"
                shutil.copytree(self.archive / "106" / client / "1", folder)
                audit.read(folder, client)
                for file, index in (("samples", 4), ("samples", 9), ("samples", 8), ("counts", 5)):
                    path = folder / (file + ".csv")
                    original = path.read_text()
                    rows = original.splitlines()
                    fields = rows[1].split(",")
                    fields[index] = "-1"
                    rows[1] = ",".join(fields)
                    path.write_text("\n".join(rows) + "\n")
                    with self.assertRaises(AssertionError):
                        audit.read(folder, client)
                    path.write_text(original)

    def test_interrupted_series(self):
        # The allocation file is valid. Its timings cannot qualify.
        audit.configure("ids")
        partial = self.archive / "119/ids-interrupted"
        audit.check_counts(partial, "ids")
        self.assertEqual((partial / "samples.csv").read_bytes(), b"")
        with self.assertRaises(StopIteration):
            audit.read(partial, "ids")

    def test_quiet(self):
        def stamp(t, main, sibling):
            return dict(utc=f"2026-01-01T00:00:{t // 20:02}Z", ticks={"cpu3": [t, main], "cpu7": [t, sibling]})

        pre = dict(start=stamp(0, 0, 0), end=stamp(100, 91, 91))
        window = dict(start=pre["end"], end=stamp(200, 91, 182))
        self.assertTrue(audit.check_activity(pre, window, 3))
        window["end"] = stamp(200, 91, 181)
        self.assertFalse(audit.check_activity(pre, window, 3))
        short = deepcopy(pre)
        short["end"]["utc"] = "2026-01-01T00:00:04Z"
        with self.assertRaises(AssertionError):
            audit.check_activity(short, window, 3)
        pre["end"] = stamp(100, 90, 91)
        with self.assertRaises(AssertionError):
            audit.check_activity(pre, window, 3)

    def test_direct_pairs(self):
        audit.configure("take")
        for a in audit.BASELINES:
            slots = {}
            for case, r, _, side in audit.recover.schedule():
                if side in (a, "trial"):
                    slots.setdefault((case, r), []).append("A" if side == a else "B")
            self.assertEqual(len(slots), 32)
            for (_, r), order in slots.items():
                self.assertEqual("".join(order), "BAAB" if r % 2 else "ABBA")

    def test_thresholds(self):
        for sign, outcome in ((-1, "gain"), (1, "loss")):
            for agree in (13, 14):
                changes = [sign * 10] * agree + [-sign] * (16 - agree)
                self.assertEqual(direction(changes, [10] * 32), "inconclusive")
                self.assertEqual(direction(changes, [9.9999] * 32),
                                 outcome if agree == 14 else "inconclusive")


if __name__ == "__main__":
    unittest.main()
