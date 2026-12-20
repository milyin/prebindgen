"""Run from the repository root with python3 -B docs/test_migration.py."""
import re
import unittest

from extract_migration import GUIDE, OWNED_RECORDS, extract


class MigrationExamples(unittest.TestCase):
    guide = GUIDE.read_text()
    owned_records = OWNED_RECORDS.read_text()

    def test_examples_by_destination(self):
        files = extract(self.guide, self.owned_records)
        expected = {
            "examples/example-cbindgen/build.rs": "Cbindgen::builder()",
            "read.c": "assert(id == UINT64_MAX)",
            "examples/perftest-kotlin/build.rs": "JniGen::builder()",
            "Read.kt": "check(storageGet(s) == next)",
        }
        self.assertEqual(files.keys(), expected.keys())
        for name, code in expected.items():
            self.assertIn(code, files[name])

        # Move the marked examples, leaving the Summary fragments in place.
        pattern = re.compile(r"^<!-- migration: .*?^```$", re.M | re.S)
        blocks = pattern.findall(self.guide)
        reordered = pattern.sub(lambda _: blocks.pop(), self.guide)
        extra = "\n```kotlin\nprintln(42)\n```\n"
        self.assertEqual(extract(extra + reordered + extra, self.owned_records), files)

    def test_missing_and_duplicate_inputs(self):
        for name in ("foo-build", "foo-client", "storage-build", "storage-client", "cleanup"):
            marker = f"<!-- migration: {name} -->"
            for replacement in ("", marker + "\n" + marker):
                with self.subTest(name=name, replacement=replacement):
                    with self.assertRaisesRegex(ValueError, name):
                        extract(self.guide.replace(marker, replacement), self.owned_records)

    def test_marker_without_example(self):
        changed = self.guide.replace("<!-- migration: foo-build -->\n```rust",
                                     "<!-- migration: foo-build -->\n```c")
        with self.assertRaisesRegex(ValueError, "foo-build"):
            extract(changed, self.owned_records)

    def test_cleanup_must_match(self):
        changed = self.owned_records.replace("bundle.tail.use", "bundle.tail.close")
        with self.assertRaisesRegex(ValueError, "OwnedRecords.kt"):
            extract(self.guide, changed)


if __name__ == "__main__":
    unittest.main()
