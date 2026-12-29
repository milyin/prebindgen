"""Check the x86-64 success path before spending time on the three-way comparison."""
from pathlib import Path
import re
import sys
import tempfile

from build_cold import HERE, LENGTHS, run
from check_boundary import PINS
from integrated import inspect, load
from audit_integrated import compare_code


def sections(text):
    bodies = {}
    for line in text.splitlines():
        if not line.startswith(" "):
            name, address, size = re.fullmatch(r"(\S+) at (0x\w+), (\d+) bytes", line).groups()
            start = int(address, 16)
            code = []
            bodies[name] = (start, int(size), code)
            offset = 0
        else:
            pc, delta, raw, asm = line.split(maxsplit=3)
            assert int(pc, 16) == start + offset and int(delta, 16) == offset
            raw = bytes.fromhex(raw)
            code.append((offset, raw, asm))
            offset += len(raw)
    for _, size, code in bodies.values():
        assert sum(len(raw) for _, raw, _ in code) == size
    writer, = [name for name in bodies if name.startswith("_ZN13perftest_flat")]
    entry, = [name for name in bodies if name.endswith("storage_put_slice")]
    assert len(bodies) == 2
    return (writer, *bodies[writer]), bodies[entry]


def normalized(writer):
    # Compare every instruction byte except the final disp32 of a linked
    # address. Require matching target symbols at each such offset as well.
    name, start, size, code = writer
    assert size == 604
    body = bytearray()
    targets = {}
    for offset, raw, asm in code:
        if "(%rip)" in asm or raw[0] == 0xe8:
            disp = int.from_bytes(raw[-4:], "little", signed=True)
            if raw[0] == 0xe8:
                assert asm.startswith(f"call   {start + offset + len(raw) + disp:x} <")
                targets[offset] = asm.split("<")[1].rstrip(">")
            else:
                assert f"{disp:#x}(%rip)" in asm
                targets[offset] = asm.split(" -> ")[1].split()[1]
            raw = raw[:-4] + bytes(4)
        body.extend(raw)
    return name, body, targets


def success(writer, entry):
    name, address, _, _ = writer
    _, _, code = entry
    instructions = []
    calls = []
    stack = peak = 0
    for offset, raw, asm in code:
        op = asm.split()[0]
        if op == "call":
            disp = int.from_bytes(raw[2:], "little", signed=True)
            assert len(raw) == 6 and raw[:2] == b"\xff\x15"
            assert asm.split() == ["call", f"*{disp:#x}(%rip)", "->", f"{address:#x}", name]
            calls.append(offset)
            raw = raw[:2] + bytes(4)
        elif op in ("push", "pop"):
            stack += 8 if op == "push" else -8
        elif op in ("sub", "add"):
            assert asm.endswith(",%rsp")
            stack += int(asm.split("$")[1].split(",")[0], 16) * (1 if op == "sub" else -1)
        else:
            assert op in ("mov", "or", "cmove", "test", "je", "cmovne", "ret")
        peak = max(peak, stack)
        instructions.append(raw)
        if op == "ret":
            break
    assert len(calls) == 1 and instructions[-1] == b"\xc3" and stack == 0
    return instructions, peak, calls[0]


def verify(folder, n, name):
    prior = HERE.parent / "integrated/results" / str(n)
    trace = folder / f"{name}.txt"
    writer, entry = sections(trace.read_text())
    path, stack, call = success(writer, entry)
    if name != "cold":
        compare_code(trace, prior, name)
    else:
        original, before = sections((folder / "develop.txt").read_text())
        assert normalized(writer) == normalized(original)
        old, old_stack, _ = success(original, before)
        # Only the saves and restores of r15 and r14 may disappear.
        assert [x.hex() for x in old[:2] + old[-3:-1]] == ["4157", "4156", "415e", "415f"]
        assert path == old[2:-3] + old[-1:]
        assert (old_stack, stack) == (72, 56)
        # Check the resolved calls after the return, in execution order.
        calls = [(offset, asm) for offset, raw, asm in entry[2][len(path):]
                 if raw.startswith(b"\xff\x15") and asm.startswith("call")]
        expected = [(0x23, "catch_unwind7cleanup"), (0x34, "prebindgen_runtime13panic_message"),
                    (0x7a, "panic_fmt"), (0x82, "panic_cannot_unwind")]
        assert len(calls) >= len(expected)
        for (offset, asm), (position, target) in zip(calls, expected):
            assert offset == position and target in asm
    return entry[0], entry[1], writer[1], len(path), stack, call


def gate(root):
    for n in LENGTHS:
        with tempfile.TemporaryDirectory(dir=root) as tmp:
            for name in ("develop", "cold"):
                src = root / str(n) / name
                info = load(src / "info.json")
                assert info["revision"] == PINS[name]
                assert info["sha256"] == run.hashes(src / f for f in info["sha256"])
                (Path(tmp) / f"{name}.txt").write_text(inspect(src / run.LIB, "develop"))
                address, size, writer, count, stack, call = verify(Path(tmp), n, name)
                print(n, name, f"entry {address:#x} ({size} bytes), writer {writer:#x}, "
                      f"{count} instructions, {stack} stack bytes, one call at +{call:#x}")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    gate(Path(sys.argv[1]).resolve())
