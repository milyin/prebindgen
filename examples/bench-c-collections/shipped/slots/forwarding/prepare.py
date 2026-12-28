"""Build disposable direct entries and check the placements actually linked."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

from link import OFFSETS

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "recovery"))
import recover
from recover import measure, run, series

REV = "bde263d67858c791d69845c856d275720c21caf5"
series.SIDES = dict(legacy=run.LEGACY, develop=REV)
measure.REV = REV
ENTRY = dict(legacy="storage_put_by_read", develop="labelled_storage_put_by_read")


def inspect(lib, side, diagnostic):
    symbols = run.output("nm", "-S", lib)

    def symbol(kind, name):
        match, = re.findall(rf"^(\w+) (\w+) {kind} ({name})$", symbols, re.M)
        return int(match[0], 16), int(match[1], 16), match[2]

    wrapper = ENTRY[side]
    addr, size, name = symbol("t", rf"_ZN13perftest_flat\w*\d{wrapper}17h\w+")
    # Same normalization as the slice placement study. Keep internal jumps.
    code = bytearray()
    for line in run.output("objdump", "-dw", "--disassemble=" + name, lib).splitlines():
        if re.match(r"^\s*[0-9a-f]+:\t", line):
            _, raw, asm = line.split("\t", 2)
            insn = bytearray.fromhex(raw)
            if "(%rip)" in asm or insn[0] == 0xe8:
                insn[-4:] = bytes(4)
            code.extend(insn)
    assert len(code) == size
    info = dict(writer=addr, size=size, normalized=hashlib.sha256(code).hexdigest(),
                generated=symbol("T", wrapper)[0])
    # Both successful paths must call this exact body through the same GOT slot.
    relocations = run.output("readelf", "-rW", lib)
    slot, = re.findall(rf"^(\w+)\s+\w+\s+R_X86_64_RELATIVE\s+{addr:x}$", relocations, re.M)
    info["got"] = int(slot, 16)
    for entry in ([wrapper, "direct_read"] if diagnostic else [wrapper]):
        asm = run.output("objdump", "-d", "--disassemble=" + entry, lib)
        first = next(line for line in asm.splitlines() if "\tcall" in line)
        assert f"# {info['got']:x} " in first
    if diagnostic:
        info["direct"] = symbol("T", "direct_read")[0]
    else:
        assert "direct_read" not in symbols
    return info


def callers(root, side):
    # The normal C loops differ by 16 bytes in position. Match them in
    # every diagnostic, leaving the public comparison normally linked.
    dest = root / "probe" / side
    script = dest / "caller.ld"
    script.write_text("SECTIONS { .probe ALIGN(64) : { . = 48; *(.text.run) } } INSERT BEFORE .text;\n")
    flags = run.FLAGS + (["-DLEGACY"] if side == "legacy" else [])
    for a, b in OFFSETS:
        folder = dest / f"{a}-{b}"
        for entry in ("generated", "direct"):
            rename = [f"-D{ENTRY[side]}=direct_read"] if entry == "direct" else []
            subprocess.run(["cc", *flags, *rename, "-ffunction-sections", "-Wl,-T," + str(script),
                            series.SOURCE, "-I", root / side, "-L.", "-lperftest_c",
                            "-Wl,-rpath,$ORIGIN", "-ldl", "-o", entry], cwd=folder, check=True)
            run.execute(folder, entry)
            asm = run.output("objdump", "-d", "--disassemble=run", folder / entry)
            target = "direct_read" if rename else ENTRY[side]
            call, = re.findall(rf"^\s*([0-9a-f]+):.*\tcall.*<{target}>$", asm, re.M)
            assert int(call, 16) == 0x10aa


def relink(root, side):
    source = root / "callbacks" / side / "source"
    dest = root / "probe" / side
    tools = dest / "tools"
    tools.mkdir(parents=True)
    (tools / "cc").symlink_to(HERE / "link.py")
    env = dict(os.environ, REAL_CC=shutil.which("cc"), OUTPUT=str(dest),
               PATH=str(tools) + os.pathsep + os.environ["PATH"])
    cmd = json.loads((source.parent / "info.json").read_text())["cargo"]
    file = source / "examples/perftest-c/src/lib.rs"
    original = file.read_text()
    prefix = "" if side == "legacy" else "Labelled"
    try:
        file.write_text(original + f"""
#[unsafe(no_mangle)]
pub extern "C" fn direct_read(
    s: &mut perftest_flat::{prefix}Storage,
    p: &perftest_flat::{prefix}Payload,
) {{
    perftest_flat::{ENTRY[side]}(s, p);
}}
""")
        subprocess.run(cmd, cwd=source, env=env, check=True, stdout=subprocess.DEVNULL)
    finally:
        file.write_text(original)
    # Restore a normal build and check the release copy is reproducible.
    subprocess.run(cmd, cwd=source, check=True, stdout=subprocess.DEVNULL)
    release = root / side
    assert (source / "target/release" / run.LIB).read_bytes() == (release / run.LIB).read_bytes()
    callers(root, side)
    storage = root / "storage" / side
    storage.mkdir(parents=True)
    for name in (run.LIB, "bindings.h"):
        (storage / name).symlink_to(release / name)
    for kind in ("time", "count"):
        measure.client(storage, side, measure.HERE / "driver.c", kind)


def artifacts(root):
    results = {}
    for side in run.SIDES:
        data = results[side] = {"release": inspect(root / side / run.LIB, side, False)}
        for a, b in OFFSETS:
            name = f"{a}-{b}"
            folder = root / "probe" / side / name
            data[name] = dict(inspect(folder / run.LIB, side, True),
                              sha256=run.hashes(folder / f for f in (run.LIB, "direct", "generated")))
        for group in ("storage", "callbacks"):
            data[group] = run.hashes(root / group / side / f for f in (run.LIB, "time", "count"))
    return results


def validate(results, info):
    for side in run.SIDES:
        data = results[side]
        baseline = data["release"]
        assert baseline["normalized"] == results["legacy"]["release"]["normalized"]
        hashes = info[side]["sha256"]
        for group in ("storage", "callbacks"):
            assert data[group][run.LIB] == hashes[run.LIB]
        start = data["0-0"]["direct"]
        assert start % 64 == 0
        for a, b in OFFSETS:
            rec = data[f"{a}-{b}"]
            assert rec["direct"] == start + a and rec["generated"] == start + 64 + a
            assert rec["writer"] == start + 576 + b
            assert rec["size"] == baseline["size"] and rec["normalized"] == baseline["normalized"]
            for entry in ("generated", "direct"):
                assert rec["sha256"][entry] == data["0-0"]["sha256"][entry]


def build(root, offline):
    measure.build(root, offline)
    series.clients(root)
    for side in run.SIDES:
        relink(root, side)
    validate(artifacts(root), json.loads((root / "build.json").read_text()))
