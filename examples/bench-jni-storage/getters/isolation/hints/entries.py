"""Inspect the linked Linux x86-64 libraries, including calls through the GOT."""
from hashlib import sha256
from pathlib import Path
import re
import subprocess
import sys


def output(*args):
    return subprocess.check_output(args, text=True).splitlines()


def inspect(lib, release):
    symbols = {}
    exports = {}
    for line in output("nm", "-SC", lib):
        parts = line.split(maxsplit=3)
        if len(parts) == 4 and parts[2] in ("t", "T"):
            address, size, _, name = parts
            addr = int(address, 16)
            symbols[addr] = (int(size, 16), name)
            if name.startswith("Java_") and parts[2] == "T":
                exports[name] = (addr, int(size, 16))

    slots = {}
    for line in output("readelf", "-rW", lib):
        fields = line.split()
        if len(fields) == 4 and fields[2] == "R_X86_64_RELATIVE":
            slots[int(fields[0], 16)] = int(fields[-1], 16)

    # Map each selected address to a short name. Only follow calls to
    # these functions. A register-indirect call has no static destination.
    selected = {}
    for addr, (_, name) in symbols.items():
        match = re.fullmatch(r".*JNINative_call_1labelled_1storage_1(.+)_1[0-9a-f]{16}", name)
        if match:
            selected[addr] = "jni." + match[1].replace("_1", "_")
        elif release and "JNINative_storage" in name:
            suffix = name.split("JNINative_storage")[-1]
            selected[addr] = "jni." + re.sub(r"(?<!^)([A-Z])", r"_\1", suffix).lower()
        elif release and name.startswith("perftest_flat::storage_"):
            selected[addr] = "rust." + name.split("::storage_")[-1]
        elif name.startswith("perftest_flat::labelled_storage::labelled_storage_"):
            selected[addr] = "rust." + name.split("::")[-1].removeprefix("labelled_storage_")
        elif name == "<alloc::vec::Vec<T,A> as core::clone::Clone>::clone":
            selected[addr] = "Vec.clone"

    print("start   bytes  shape         function and selected calls (offset in hex)")
    bodies = {}
    start = None
    for line in output("objdump", "-dC", "--no-show-raw-insn", lib):
        header = re.match(r"^([0-9a-f]+) <.*>:$", line)
        if header:
            start = int(header[1], 16)
            if start in selected:
                size, _ = symbols[start]
                shape, calls = [], []
                bodies[start] = (shape, calls)
        if start not in selected or ":" not in line or header:
            continue
        pc, op = line.split(":", 1)
        offset = int(pc, 16) - start
        if offset >= size:  # skip inter-function padding
            continue
        op = op.strip()
        direct = re.match(r"(?:call|jmp)\s+([0-9a-f]+) <", op)
        slot = re.match(r"(?:call|jmp)\s+.*\(%rip\)\s+# ([0-9a-f]+)", op)
        target = None
        if direct:
            target = int(direct[1], 16)
        elif slot:
            target = slots.get(int(slot[1], 16))
        if target in selected and target != start:
            calls.append(f"+{offset:x} -> {selected[target]}")

        # Compare instruction shapes, ignoring RIP displacements and
        # absolute destinations. Keep local branch offsets and operands.
        op = re.sub(r"-?0x[0-9a-f]+\(%rip\).*", "(%rip)", op)
        branch = re.search(r" ([0-9a-f]+) <.*>$", op)
        if branch:
            delta = int(branch[1], 16) - start
            op = op[:branch.start()] + (f" +{delta:x}" if 0 <= delta < size else " external")
        shape.append(f"{offset:x} {op}")
    for start, label in sorted(selected.items()):
        shape, calls = bodies[start]
        digest = sha256("\n".join(shape).encode()).hexdigest()[:12]
        print(f"{start:05x}   {symbols[start][0]:5d}  {digest}  {label}", *calls)

    return exports


exports = {}
for side in ("A", "B", "S", "V", "D"):
    print(side)
    exports[side] = inspect(Path(sys.argv[1]) / side / "target/release/libperftest_kotlin.so", side == "A")

print("JNI exports compared with D (total, moved, resized)")
base = exports["D"]
for side in ("B", "S", "V"):
    other = exports[side]
    assert other.keys() == base.keys()
    print(side, len(base), sum(other[k][0] != base[k][0] for k in base),
          sum(other[k][1] != base[k][1] for k in base))
