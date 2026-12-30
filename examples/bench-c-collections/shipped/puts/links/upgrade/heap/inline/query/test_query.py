"""Regression cases for lock drift, relocation checks and the paired evidence."""
import csv
from hashlib import sha256
from pathlib import Path
import tempfile
import tomllib
import unittest
from unittest.mock import patch

from audit_query import callback_code, read, slice_code
from clients import CLIENTS, batches, counts, idle, load, schedule, study
from release import DIGEST, HERE, QUERY, integrated, lockfile


class QueryTest(unittest.TestCase):
    def test_only_query(self):
        new = lockfile()
        self.assertEqual(sha256(new.encode()).hexdigest(), DIGEST)
        parsed = tomllib.loads(new)
        parsed["package"].remove(QUERY)
        self.assertEqual(parsed, tomllib.loads(integrated.lockfile()))

    def test_drift(self):
        old = integrated.lockfile()
        for field in ('version = "1.0.47"', ' "syn 2.0.119",', 'checksum = "'):
            changed = old.replace(field, field.replace('"', '"x', 1), 1)
            self.assertNotEqual(tomllib.loads(old), tomllib.loads(changed))
            with self.subTest(field=field), patch.object(integrated, "lockfile", return_value=changed):
                with self.assertRaises(ValueError):
                    lockfile()

    def test_writer(self):
        root = HERE.parent / "integrated/results"
        text = (root / "106/develop.txt").read_text()
        body = slice_code(text)[-1]
        self.assertEqual(body, slice_code((root / "119/legacy.txt").read_text())[-1])
        self.assertNotEqual(body, slice_code(text.replace("+000  55", "+000  54", 1))[-1])
        with self.assertRaises(AssertionError):
            slice_code(text.replace(" -> 0x8a730 ", " -> 0x8a731 "))

    def test_batch(self):
        linked = load(batches.HERE / "results/provenance.json")["develop"]["linked"]
        callback_code(linked, linked)
        for key in ("entry", "weighted", "ids", "dispatch"):
            lines = linked[key].copy()
            lines[1] = lines[1].replace("\t", "\t90 ", 1)
            with self.subTest(key=key), self.assertRaises(AssertionError):
                callback_code(dict(linked, **{key: lines}), linked)
        with self.assertRaises(AssertionError):
            callback_code(dict(linked, got="0x1"), linked)

    def test_balance(self):
        for client in CLIENTS:
            rows = list(schedule(client))
            self.assertEqual(len(rows), 128)
            for i in range(16):
                group = rows[8*i:8*i+8]
                self.assertEqual(sorted(case[2] for case, _ in group), [0]*4 + [1]*4)
                order = "lddl" if i % 2 == 0 else "dlld"
                self.assertEqual("".join(fields[3][0] for _, fields in group), order * 2)

    def test_strict_idle(self):
        start = {"cpu3": [100, 50], "cpu7": [100, 50]}
        self.assertTrue(idle(start, {"cpu3": [200, 141], "cpu7": [200, 141]}))
        self.assertFalse(idle(start, {"cpu3": [200, 140], "cpu7": [200, 141]}))

    def test_callback_samples(self):
        for client in batches.CLIENTS:
            with tempfile.TemporaryDirectory() as tmp:
                folder = Path(tmp)
                checks = [study.COUNTS] + [[*case[1:], side, repeat, 0, 0, 0, 0]
                                           for case, side, repeat in counts(client)]
                rows = [study.HEADER]
                for case, fields in schedule(client):
                    total = 120 if client == "ids" else (2312, 4080)[case[2]]
                    rows.append([*fields, 2, 40, 39, total * 2])

                def save():
                    for name, data in (("counts", checks), ("samples", rows)):
                        with (folder / f"{name}.csv").open("w") as f:
                            csv.writer(f).writerows(data)

                save()
                self.assertEqual(len(read(folder, client)), 64)
                for data, index in ((rows, -1), (rows, 3), (rows, 6), (checks, -1)):
                    before = data[1][index]
                    data[1][index] = 3
                    save()
                    with self.assertRaises(AssertionError):
                        read(folder, client)
                    data[1][index] = before


if __name__ == "__main__":
    unittest.main()
