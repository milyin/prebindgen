"""Copy the marked migration examples into a fresh source archive."""
from pathlib import Path
import re
import sys

GUIDE = Path("docs/migration-0.6.md")
OWNED_RECORDS = Path("examples/covertest-kotlin/kotlin/io/prebindgen/covertest/OwnedRecords.kt")


def snippet(guide, name, language):
    markers = list(re.finditer(rf"^<!-- migration: {name} -->$", guide, re.M))
    if len(markers) != 1:
        raise ValueError(f"expected one migration marker for {name}, found {len(markers)}")
    following = guide[markers[0].end():]
    block = re.match(rf"\n```{language}\n((?:(?!```).*\n)*)```$", following, re.M)
    if not block or not block[1].strip():
        raise ValueError(f"expected a nonempty {language} block after the {name} marker")
    return block[1]


def extract(guide, owned_records):
    cleanup = snippet(guide, "cleanup", "kotlin")
    if cleanup not in owned_records:
        raise ValueError("cleanup example does not match OwnedRecords.kt")
    return {
        "examples/example-cbindgen/build.rs": snippet(guide, "foo-build", "rust"),
        "read.c": snippet(guide, "foo-client", "c"),
        "examples/perftest-kotlin/build.rs": snippet(guide, "storage-build", "rust"),
        "Read.kt": snippet(guide, "storage-client", "kotlin"),
    }


if __name__ == "__main__":
    destination = Path(sys.argv[1])
    try:
        files = extract(GUIDE.read_text(), OWNED_RECORDS.read_text())
    except ValueError as error:
        sys.exit(f"{GUIDE}: {error}")
    for name, code in files.items():
        (destination / name).write_text(code)
