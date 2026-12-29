"""Recount clone, drop and fixed work from recorded offsets and instruction bytes."""
import argparse
from hashlib import sha256
from pathlib import Path

from record_extend import HERE, LENGTHS, PINS, load, measure, run, study
from trace import costs, decode, repeated
from time_extend import TIMED, verify_builds
from audit_inline import audit_series

# First and last executed instruction of each row, relative to its function.
LOOPS = {
    "develop": (("writer", 0xaf, 0xa9), ("writer", 0x1a9, 0x1a7)),
    "extend": (("fold", 0xb2, 0xb0), ("writer", 0xd8, 0xd6)),
    "first": (("fold", 0xb2, 0xb0), ("writer", 0x58, 0x56)),
}


def verify(folder, n):
    info = load(folder / "links.json")
    assert info["inputs"] == run.hashes(study.INPUTS)
    assert info["lock"] == {"develop.lock": sha256(measure.lockfile().encode()).hexdigest()}
    assert info["traces"] == run.hashes(folder.glob("*.txt"))
    assert "01f6ddf75" in info["rustc"] and "083ac5135" in info["cargo"]
    assert info["flags"] == run.FLAGS
    for side, pin in PINS.items():
        data = info[side]
        assert data["revision"] == pin and data["linker"] == "LLD 21.1.8"
        assert data["source_root"] == info["develop"]["source_root"]
        assert data["source_root"]["bytes"] == n
        assert data["cargo"] == ["cargo", "build", "--release", "--locked", "-p", "perftest-c",
                                 "--config", "profile.release.build-override.opt-level=3",
                                 "--message-format=json-render-diagnostics", "--offline"]
        for key in ("generator", "library"):
            profile = data["profiles"][key]
            assert profile["opt_level"] == "3" and not profile["debug_assertions"]
        for name in ("bindings.h", "bindings.rs"):
            assert data["sha256"][name] == info["develop"]["sha256"][name]
        for name in ("bindings.h", run.LIB):
            assert data["sha256"][name] == data["counter"][name]
        assert data["counter"]["count"] == info["develop"]["counter"]["count"]
        assert data["counts"] == [[0, 0, 0, 0], [1, 0, 640, 1], [33, 0, 1248, 33]]


def walk(code, steps):
    """Match each call by linked address, including writer → fold without from_iter."""
    targets = {address: name for name, (address, _) in code.items()}
    frames = [("writer", 0)]
    for line in steps.splitlines():
        tag, *offsets = line.split()
        assert tag == "offsets" and offsets
        for i, offset in enumerate(offsets):
            name, pc = frames[-1]
            assert int(offset, 16) == pc
            start, instructions = code[name]
            size, asm = instructions[pc]
            yield name, pc, asm
            op, *args = asm.split()
            following = pc + size
            if op.startswith("j"):
                target = int(args[0], 16) - start
                if op == "jmp" or int(offsets[i + 1], 16) == target:
                    following = target
            frames[-1] = (name, following)
            if op == "call" and not args[0].startswith("*"):
                frames.append((targets[int(args[0], 16)], 0))
            if op == "ret":
                frames.pop()
    assert not frames


def split(path, side):
    clone, drop = [repeated(path, *loop) for loop in LOOPS[side]]
    first = path.index(clone[0])
    old = path.index(drop[0])
    assert first + len(clone) * 16 <= old
    fixed = path[:first] + path[first + len(clone) * 16:old] + path[old + len(drop) * 16:]
    assert fixed[-1][2] == "ret"
    return fixed, clone, drop


def audit(archive, paths_only=False):
    assert set(archive.iterdir()) == {archive / str(n) for n in LENGTHS}
    print("# Second replacement of 16 rows\n")
    for n in LENGTHS:
        if n != LENGTHS[0]:
            print()
        folder = archive / str(n)
        verify(folder, n)
        print(f"## {n} source bytes\n")
        print("| Build | Entry | Writer | from_iter | fold | Clone start | Drop start |")
        print("|---|---|---|---|---|---|---|")
        rows = []
        for side in PINS:
            text = (folder / f"{side}.txt").read_text()
            code = decode(text)
            assert "grow_one" not in text and "do_reserve" not in text
            expected = {"entry", "writer"}
            if side != "develop":
                expected.add("fold")
            if side == "first":
                expected.add("from_iter")
            assert set(code) == expected
            assert "catch_unwind" in text and "panic_cannot_unwind" in text
            assert f" -> {code['writer'][0]:#x} _ZN13perftest_flat" in text
            functions = ("entry", "writer", "from_iter", "fold")
            positions = [hex(code[k][0]) if k in code else "—" for k in functions]
            loops = [hex(code[k][0] + offset) for k, offset, _ in LOOPS[side]]
            print(f"| {side}", *positions, *loops, sep=" | ", end=" |\n")
            for label, kind in enumerate(("null", "text")):
                path = list(walk(code, (folder / f"{side}-{label}.txt").read_text()))
                fixed, clone, drop = split(path, side)
                assert costs(clone)[4] == 3 * label and costs(drop)[4] == 2 * label
                # Fixed calls are shim, allocation, deallocation and one per helper.
                helpers = {name for name, _, _ in path if name != "writer"}
                assert helpers == expected - {"entry", "writer"}
                assert costs(fixed)[4] == 3 + len(helpers)
                if side != "develop":
                    # The only row tests are label presence, allocation success
                    # (text only) and the iterator bound. No capacity test.
                    tests = [pc for _, pc, asm in clone if asm.split()[0] in ("test", "cmp")]
                    assert tests == ([0xb6, 0xd1, 0xab] if label else [0xb6, 0xab])
                for unit, segment in (("fixed", fixed), ("clone × 1", clone),
                                      ("drop × 1", drop), ("total", path)):
                    rows.append((side, kind, unit, *costs(segment)))
        print("\n| Build | Labels | Work | Instructions | Stack | cmp/test | Conditional jumps | Calls | Returns |")
        print("|---|---|---|---:|---:|---:|---:|---:|---:|")
        for row in rows:
            print("| " + " | ".join(map(str, row)) + " |")

    if paths_only:
        return
    print("\n# Paired writes\n\nPositive means slower on the right. Clears applies to one series.")
    windows = []
    shared = {}
    for n in LENGTHS:
        folder = archive / str(n)
        info = verify_builds(folder, n, shared, TIMED)
        print(f"\n## {n} source bytes\n")
        print("| Build | Heap call | Control call | Entry | Writer |")
        print("|---|---|---|---|---|")
        for name in TIMED:
            code = decode((folder / f"{name}.txt").read_text())
            print(f"| {name}", info[name]["heap_loop"]["timed"]["call"],
                  info[name]["control_loop"]["call"], hex(code["entry"][0]),
                  hex(code["writer"][0]), sep=" | ", end=" |\n")
        audit_series(folder, n, info, shared, windows)
    windows.sort()
    assert all(a[1] <= b[0] for a, b in zip(windows, windows[1:]))


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path, nargs="?", default=HERE / "results")
    parser.add_argument("--paths-only", action="store_true")
    args = parser.parse_args()
    audit(args.archive, args.paths_only)
