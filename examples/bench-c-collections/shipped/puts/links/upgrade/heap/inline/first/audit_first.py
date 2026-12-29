"""Verify the frozen trial and replay all attempts with the writer study rules."""
from hashlib import sha256
from pathlib import Path
import sys

from campaign import HERE, LENGTHS, PINS, source
from audit_inline import audit_series, verify_builds
from trace import decode, recount


def audit(archive):
    assert set(archive.iterdir()) == {archive / str(n) for n in LENGTHS}
    recount(archive)
    print("\n## Paired writes\n\nPositive means slower on the right. Clears applies to one series.")
    windows = []
    shared = {}
    for n in LENGTHS:
        folder = archive / str(n)
        info = verify_builds(folder, n, shared, PINS)
        assert info["first_sha256"] == sha256(source()).hexdigest()
        print(f"\n### {n} source bytes\n")
        print("| Build | Heap call | Control call | Entry | Writer | from_iter | fold |")
        print("|---|---|---|---|---|---|---|")
        for side in PINS:
            text = (folder / f"{side}.txt").read_text()
            code = decode(text)
            assert "panic_cannot_unwind" in text
            if side != "legacy":
                assert "catch_unwind" in text
            assert f" -> {code['writer'][0]:#x} _ZN13perftest_flat" in text
            functions = ["entry", "writer", "from_iter", "fold"]
            assert set(code) == set(functions if side == "first" else functions[:2])
            positions = [hex(code[k][0]) if k in code else "—" for k in functions]
            print(f"| {side}", info[side]["heap_loop"]["timed"]["call"],
                  info[side]["control_loop"]["call"], *positions, sep=" | ", end=" |\n")
        audit_series(folder, n, info, shared, windows)
    windows.sort()
    assert all(a[1] <= b[0] for a, b in zip(windows, windows[1:]))


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    audit(Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "results")
