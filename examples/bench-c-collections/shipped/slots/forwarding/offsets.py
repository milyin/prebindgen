"""Cross-check the release offsets and their reversal in the diagnostic links."""
import json
from pathlib import Path
import sys

from compare_calls import ENTRIES, HERE, READ, read, recover, table


def compare(out):
    info = json.loads((out / "provenance.json").read_text())
    for side, offset in (("legacy", 0), ("develop", 32)):
        release = info["links"][side]["release"]
        assert release["generated"] % 64 == release["writer"] % 64 == offset
    print("# Diagnostic calls at opposite offsets")
    for i, window in enumerate(info["windows"], 1):
        folder = out / str(i)
        assert window["sha256"] == recover.run.hashes(folder.glob("*.csv"))
        samples = read(folder)
        table(f"Series {i}, offset 32 vs offset 0", probe=True)
        # Order is by offset first. A must start at zero for even rounds
        # to be ABBA, including when the release positions are reversed.
        for a, b in (("legacy", "develop"), ("develop", "legacy")):
            for entry in ENTRIES:
                left, right = (0, 0, a, entry), (32, 32, b, entry)
                print(f"| {entry}, {b} 32 vs {a} 0 ", end="")
                recover.report(samples, READ, left, right)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    compare(Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "results")
