"""Run from the repository root with python3 -B docs/test_migration.py."""
from pathlib import Path
import re
from tempfile import TemporaryDirectory
from textwrap import indent
import unittest

from extract_migration import GUIDE, OWNED_RECORDS, extract, snippet
from migration_output import output_dir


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

    def test_c_query_examples_match_callback_fixture(self):
        client = Path("examples/query-c/c/smoke.c").read_text()
        for name in ("c-query-handler", "c-query-consume"):
            self.assertIn(snippet(self.guide, name, "c"), client)

    def test_query_examples_match_callback_fixture(self):
        fixture = Path("examples/covertest-kotlin")
        self.assertIn(indent(snippet(self.guide, "query-build", "rust"), " " * 8),
                      (fixture / "build.rs").read_text())
        client = (fixture / "kotlin/io/prebindgen/covertest/DelayedQueries.kt").read_text()
        self.assertIn(snippet(self.guide, "query-cleanup", "kotlin"), client)
        for name in ("query-read", "query-encoding"):
            self.assertIn(indent(snippet(self.guide, name, "kotlin"), " " * 4), client)

    def test_encoding_examples_match_smoke_fixture(self):
        fixture = Path("examples/perftest-kotlin")
        self.assertIn(snippet(self.guide, "encoding-build", "rust"),
                      (fixture / "build.rs").read_text())
        self.assertIn(snippet(self.guide, "encoding-client", "kotlin"),
                      (fixture / "kotlin/io/prebindgen/perftest/Smoke.kt").read_text())

    def test_reply_cleanup_matches_callback_fixture(self):
        self.assertIn(snippet(self.guide, "reply-cleanup", "kotlin"), self.owned_records)

    def test_held_reply_methods_match_fixture(self):
        methods = snippet(self.guide, "held-reply-methods", "rust")
        builder = Path("examples/covertest-kotlin/build.rs").read_text()
        # The callback examples already use the unprefixed type and getter names.
        self.assertIn(indent(methods, " " * 12), builder.replace("Held", "").replace("held_", ""))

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


class MigrationOutputs(unittest.TestCase):
    packages = [{"name": "example-cbindgen", "id": "c"},
                {"name": "perftest-kotlin", "id": "jni"}]

    def setUp(self):
        directory = TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        root = Path(directory.name)
        self.include = root / "current C"
        self.include.mkdir()
        (self.include / "bindings.h").touch()
        self.kotlin = root / "current JNI" / "kotlin"
        (self.kotlin / "storage").mkdir(parents=True)
        (self.kotlin / "storage/Functions.kt").touch()
        self.messages = [
            {"reason": "build-script-executed", "package_id": "jni", "out_dir": str(self.kotlin.parent)},
            {"reason": "build-script-executed", "package_id": "c", "out_dir": str(self.include)},
            {"reason": "compiler-artifact", "package_id": "c"},
            {"reason": "build-script-executed", "package_id": "other", "out_dir": str(root)},
        ]

    def test_only_reported_workspace_outputs(self):
        self.assertEqual(output_dir("example-cbindgen", self.packages, self.messages), self.include)
        self.assertEqual(output_dir("perftest-kotlin", self.packages, self.messages), self.kotlin)

    def test_missing_or_ambiguous_messages(self):
        for index, name in enumerate(("perftest-kotlin", "example-cbindgen")):
            with self.subTest(name=name):
                # Both outputs still exist on disk.
                missing = self.messages.copy()
                missing.pop(index)
                with self.assertRaisesRegex(ValueError, f"{name}, found 0"):
                    output_dir(name, self.packages, missing)
                extra = dict(self.messages[index], out_dir="another build")
                with self.assertRaisesRegex(ValueError, f"{name}, found 2"):
                    output_dir(name, self.packages, self.messages + [extra])

    def test_missing_generated_files(self):
        (self.include / "bindings.h").unlink()
        (self.kotlin / "storage/Functions.kt").unlink()
        with self.assertRaisesRegex(ValueError, "example-cbindgen: missing bindings.h"):
            output_dir("example-cbindgen", self.packages, self.messages)
        with self.assertRaisesRegex(ValueError, "perftest-kotlin: missing Kotlin sources"):
            output_dir("perftest-kotlin", self.packages, self.messages)


if __name__ == "__main__":
    unittest.main()
