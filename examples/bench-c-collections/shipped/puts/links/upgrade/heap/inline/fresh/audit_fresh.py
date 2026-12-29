"""Recount the linked writer paths from the saved x86-64 instruction bytes."""
from hashlib import sha256
from pathlib import Path
import re
import subprocess
import sys
import tempfile

from build_fresh import BASE, HERE, LENGTHS, measure, run
from experiment import load
from record import CLIENTS, INPUTS

TRIAL = "076b09d8a3c1e1e0429189970586a4e886d6900a"


def writer(listing):
    # The Rust symbol and C export both start at relative offset zero.
    text = listing.read_text()
    symbol, = re.findall(r"^_ZN13perftest_flat\w*storage_put_slice17h\w+ at (0x\w+), (\d+) bytes$", text, re.M)
    address, size = int(symbol[0], 16), int(symbol[1])
    raw = bytearray()
    for pc, offset, data in re.findall(r"^  (\w+) \+(\w+)  (\w+) ", text, re.M):
        if address <= int(pc, 16) < address + size:
            assert int(pc, 16) - address == int(offset, 16) == len(raw)
            raw.extend(bytes.fromhex(data))
    assert len(raw) == size
    with tempfile.NamedTemporaryFile() as binary:
        binary.write(raw)
        binary.flush()
        asm = subprocess.check_output(["objdump", "-Dwb", "binary", "-m", "i386:x86-64",
                                       binary.name], text=True)
    code = {}
    for line in asm.splitlines():
        if re.match(r"^\s*[0-9a-f]+:\t", line):
            pc, _, instruction = line.split("\t")
            code[int(pc[:-1], 16)] = instruction
    return address, code


def verify(archive):
    info = load(archive / "links.json")
    assert info["inputs"] == run.hashes(INPUTS)
    assert info["traces"] == run.hashes(archive.glob("*.txt"))
    assert info["lock"] == {"develop.lock": sha256(measure.lockfile().encode()).hexdigest()}
    assert info["flags"] == run.FLAGS and info["san"] == measure.SAN
    assert "01f6ddf75" in info["rustc"] and "083ac5135" in info["cargo"]
    for n in LENGTHS:
        builds = info[str(n)]
        previous = load(HERE.parent / "results" / str(n) / "links.json")["develop"]
        for side, pin in (("develop", BASE), ("fresh", TRIAL)):
            record = builds[side]
            assert record["revision"] == pin and record["linker"] == "LLD 21.1.8"
            assert record["source_root"] == builds["develop"]["source_root"]
            assert record["source_root"]["bytes"] == n
            for key in ("cargo", "profiles"):
                assert record[key] == previous[key]
            for file in ("bindings.h", "bindings.rs"):
                assert record["sha256"][file] == previous["sha256"][file]
            for client in CLIENTS:
                hashes = record[client]["hashes"]
                for file in ("time", "count", "san"):
                    assert hashes[file] == builds["develop"][client]["hashes"][file]
                for file in (run.LIB, "bindings.h"):
                    assert hashes[file] == record["sha256"][file] == record["ownership"][file]
            for client, size in (("heap", 1248), ("control", 1232)):
                assert record[client]["counts"] == [[0, 0, 0, 0], [1, 0, 640, 1], [33, 0, size, 33]]


def block(code, start, end):
    return [asm for pc, asm in code.items() if start <= pc < end]


def branches(path):
    return [asm.split() for asm in path if asm.startswith("j")]


def paths(code, fresh):
    # Start at the initial jump's destination and end on the row's exit test.
    # Assume successful allocations and spare capacity on each push.
    # Fixed work covers setup, transition to old-owner drop and return.
    if fresh:
        assert code[0x69].split() == ["jmp", "0xb6"]
        assert code[0xad].split() == ["cmp", "%rbx,%r14"]
        assert code[0x132].split() == ["cmp", "0x8(%rsp),%r12"]
        assert code[0x142].startswith("call") and code[0x148].split() == ["jmp", "0x70"]
        clone = block(code, 0xb6, 0xdb) + block(code, 0x130, 0x13d) + block(code, 0x70, 0xb6)
        assert branches(clone) == [["je", "0x130"], ["jne", "0x70"], ["je", "0x168"]]
        text = block(code, 0xb6, 0x12d) + block(code, 0x70, 0xb6)
        assert code[0x122].split() == code[0x132].split()
        assert code[0x127].split() == ["jne", "0x70"]
        fixed = block(code, 0, 0x6b) + block(code, 0x168, 0x1a5) + block(code, 0x1e8, 0x228)
        cleanup = block(code, 0x1c9, 0x1d2) + block(code, 0x1c0, 0x1c9)
        assert branches(cleanup) == [["je", "0x1c0"], ["je", "0x1e8"]]
    else:
        assert code[0x6c].split() == ["jmp", "0xaf"]
        assert code[0xa6].split() == code[0xaf].split() == ["cmp", "%r12,%rax"]
        clone = block(code, 0xaf, 0xe0) + block(code, 0x70, 0xaf)
        assert branches(clone) == [["je", "0x149"], ["je", "0x70"], ["je", "0x149"]]
        text = block(code, 0xaf, 0x137) + block(code, 0x72, 0xaf)
        assert code[0x132].split() == ["jmp", "0x72"]
        fixed = block(code, 0, 0x6e) + block(code, 0x149, 0x186) + block(code, 0x1c8, 0x208)
        cleanup = block(code, 0x1a9, 0x1b2) + block(code, 0x1a0, 0x1a9)
        assert branches(cleanup) == [["je", "0x1a0"], ["je", "0x1c8"]]
    assert not any(asm.startswith("call") for asm in clone + cleanup)
    assert sum(asm.startswith("call") for asm in text) == 3
    assert fixed[-1] == "ret"
    return clone, cleanup, fixed, text


def audit(archive):
    verify(archive)
    print("| Bytes | Build | Writer | Null clone | Branches | Stack reads | Stack writes "
          "| Null cleanup | Fixed | 16 null | Text clone |")
    print("|---:|---|---|---:|---:|---:|---:|---:|---:|---:|---:|")
    for n in LENGTHS:
        baseline = paths(writer(HERE.parent / "results" / str(n) / "legacy.txt")[1], False)
        for side in ("develop", "fresh"):
            listing = archive / f"{n}-{side}.txt"
            address, code = writer(listing)
            trace = listing.read_text()
            assert f" -> {address:#x} _ZN13perftest_flat" in trace
            assert "catch_unwind" in trace and "panic_cannot_unwind" in trace
            assert ("grow_one" in trace) == (side == "fresh")
            clone, cleanup, fixed, text = paths(code, side == "fresh")
            if side == "develop":
                assert clone == baseline[0]
            stack = [asm for asm in clone if "(%rsp)" in asm]
            assert all(asm.startswith(("mov", "cmp")) for asm in stack)
            writes = sum(asm.endswith("(%rsp)") for asm in stack)
            total = len(fixed) + 16 * (len(clone) + len(cleanup))
            print(f"| {n} | {side} | {address:#x} | {len(clone)} | {len(branches(clone))} "
                  f"| {len(stack) - writes} | {writes} | {len(cleanup)} | {len(fixed)} "
                  f"| {total} | {len(text)} |")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    audit(Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "results")
