"""Show linked x86-64 entries, writers and resolved RIP-relative calls."""
import re

from builds import run
from experiment import diagnostics


def inspect(lib, side):
    entry = diagnostics.ENTRY[side]
    symbols = {}
    selected = []
    for line in run.output("nm", "-S", lib).splitlines():
        fields = line.split()
        if len(fields) != 4 or fields[2] not in ("t", "T"):
            continue
        address, size, _, name = fields
        symbols[int(address, 16)] = name
        if name == entry or re.fullmatch(rf"_ZN13perftest_flat\w*\d{entry}17h\w+", name):
            selected.append((int(address, 16), int(size, 16), name))
    slots = {int(a, 16): int(b, 16) for a, b in re.findall(
        r"^(\w+)\s+\w+\s+R_X86_64_RELATIVE\s+(\w+)$", run.output("readelf", "-Wr", lib), re.M)}
    assert any(name == entry for _, _, name in selected)
    lines = []
    for start, size, name in selected:
        lines.append(f"{name} at {start:#x}, {size} bytes")
        code = list(diagnostics.instructions(lib, name))
        assert sum(len(raw) for _, raw, _ in code) == size
        for pc, raw, asm in code:
            if "(%rip)" in asm:
                target = slots.get(diagnostics.reference(asm))
                if target in symbols:
                    asm = asm.split("#")[0].rstrip() + f" -> {target:#x} {symbols[target]}"
            lines.append(f"  {pc:x} +{pc-start:03x}  {raw.hex():22} {asm}")
    return "\n".join(lines) + "\n"
