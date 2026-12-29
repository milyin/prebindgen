"""Record and replay the Rust writer including direct iterator helpers."""
from pathlib import Path
import re
import subprocess
import sys
import tempfile

from build_first import BASE, HERE, LENGTHS, candidate, measure, run
from experiment import diagnostics, load
from linked import inspect

TRIAL = "3e6d0b44ef64c8d106eced3499c4a5de200dab4e"


def listing(lib, side):
    text = inspect(lib, "legacy" if side == "legacy" else "develop")
    if side == "first":
        for helper in ("from_iter", "fold"):
            # Follow the call, since there are several instances of each helper.
            (address, symbol), = re.findall(rf"call +([0-9a-f]+) <(\S+{helper}17h\w+)>", text)
            start = int(address, 16)
            code = list(diagnostics.instructions(lib, symbol))
            assert code[0][0] == start
            text += f"{symbol} at {start:#x}, {sum(len(row[1]) for row in code)} bytes\n"
            for pc, raw, asm in code:
                text += f"  {pc:x} +{pc-start:03x}  {raw.hex():22} {asm}\n"
    return text


def record(root):
    assert candidate(root) == TRIAL
    for n in LENGTHS:
        out = root / "results" / str(n)
        out.mkdir(parents=True)
        for side, pin in (("develop", BASE), ("first", TRIAL)):
            src = root / str(n) / side
            info = load(src / "info.json")
            assert info["revision"] == pin
            lib = src / run.LIB
            assert run.hashes([lib])[run.LIB] == info["sha256"][run.LIB]
            (out / f"{side}.txt").write_text(listing(lib, side))
            dest = src / "trace"
            dest.mkdir()
            for name in ("bindings.h", run.LIB):
                (dest / name).symlink_to(src / name)
            measure.client(dest, "develop", HERE.parents[1] / "heap.c", "count")
            assert lib.samefile(run.output(dest / "count"))
            for label in (0, 1):
                log = run.output("gdb", "-nx", "-iex", "set auto-load off", "-batch",
                                 "-x", HERE / "steps.gdb", "--args", dest / "count",
                                 "3", "16", str(label), "0")
                steps = [line for line in log.splitlines() if line.startswith("offsets ")]
                assert len(steps) == (5 if side == "first" else 1)
                (out / f"{side}-{label}.txt").write_text("\n".join(steps) + "\n")


def decode(text):
    """Decode saved bytes at their link addresses, independent of printed mnemonics."""
    sections = re.split(r"^(\S+) at (0x\w+), (\d+) bytes\n", text, flags=re.M)
    code = {}
    for i in range(1, len(sections), 4):
        symbol, address, size, body = sections[i:i + 4]
        start = int(address, 16)
        raw = bytearray()
        for line in body.splitlines():
            pc, offset, data, _ = line.split(maxsplit=3)
            assert int(pc, 16) - start == int(offset, 16) == len(raw)
            raw.extend(bytes.fromhex(data))
        assert len(raw) == int(size)
        with tempfile.NamedTemporaryFile() as binary:
            binary.write(raw)
            binary.flush()
            asm = run.output("objdump", "-Dwb", "binary", "-m", "i386:x86-64",
                             f"--adjust-vma={address}", binary.name)
        key = next((name for name in ("from_iter", "fold") if name + "17h" in symbol),
                   "writer" if symbol.startswith("_ZN") else "entry")
        assert key not in code
        code[key] = (start, {int(pc, 16) - start: (len(bytes.fromhex(data)), insn)
                             for pc, data, insn in re.findall(
                                 r"^\s*([0-9a-f]+):\t([^\t]+)\t(.+)$", asm, re.M)})
    return code


def walk(code, steps):
    """Check all executed edges, including calls to each nested helper and returns."""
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
                helper = {"writer": "from_iter", "from_iter": "fold"}[name]
                assert int(args[0], 16) == code[helper][0]
                frames.append((helper, 0))
            if op == "ret":
                frames.pop()
    assert not frames


def costs(path):
    # Besides explicit rsp accesses, the helpers write the returned vector
    # and access the iterator state in their caller's stack frame.
    aliases = {("from_iter", 0xc1), ("from_iter", 0xc9),
               ("fold", 0x11), ("fold", 0x14), ("fold", 0x3c), ("fold", 0x10d)}
    stack = tests = branches = calls = returns = 0
    for name, pc, asm in path:
        op = asm.split()[0]
        stack += (op in ("push", "pop") or (name, pc) in aliases
                  or ("(%rsp)" in asm and op != "lea"))
        tests += op in ("test", "cmp")
        branches += op.startswith("j") and op != "jmp"
        calls += op == "call"
        returns += op == "ret"
    return len(path), stack, tests, branches, calls, returns


def repeated(path, name, start, stop):
    begin, end = [[i for i, row in enumerate(path) if row[:2] == (name, pc)]
                  for pc in (start, stop)]
    assert len(begin) == len(end) == 16
    row = path[begin[0]:end[0] + 1]
    assert path[begin[0]:end[-1] + 1] == row * 16
    return row


def recount(archive):
    print("# Second write of 16 rows, including old-owner cleanup\n")
    print("| Bytes | Build | Labels | Instructions | Stack | cmp/test | Conditional jumps | Calls | Returns |")
    print("|---:|---|---|---:|---:|---:|---:|---:|---:|")
    for n in LENGTHS:
        folder = archive / str(n)
        for side in ("develop", "first"):
            text = (folder / f"{side}.txt").read_text()
            code = decode(text)
            assert f" -> {code['writer'][0]:#x} _ZN13perftest_flat" in text
            for label, kind in enumerate(("null", "text")):
                path = list(walk(code, (folder / f"{side}-{label}.txt").read_text()))
                if not label:
                    loop, start, stop = (("fold", 0xb2, 0xb0) if side == "first"
                                         else ("writer", 0xaf, 0xa9))
                    clones = repeated(path, loop, start, stop)
                    cleanup = repeated(path, "writer", *((0x58, 0x56) if side == "first"
                                                        else (0x1a9, 0x1a7)))
                    assert costs(clones) == ((17, 1, 2, 2, 0, 0) if side == "first"
                                              else (26, 6, 3, 3, 0, 0))
                    assert costs(cleanup) == (6, 0, 1, 2, 0, 0)
                print(f"| {n}", side, kind, *costs(path), sep=" | ", end=" |\n")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    if len(sys.argv) == 2:
        root = Path(sys.argv[1]).resolve()
        record(root)
        recount(root / "results")
    else:
        recount(HERE / "results")
