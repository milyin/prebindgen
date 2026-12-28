"""Generate disposable direct loans and verify the linked x86-64 call paths."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

from study import HERE, DRIVER, run, build_dir

ENTRY = dict(legacy="storage_put_slice", develop="labelled_storage_put_slice")


def shim(side):
    prefix = "" if side == "legacy" else "Labelled"
    row = f"perftest_flat::{prefix}Payload"
    if prefix:
        view = f"#[repr(C)] pub struct Probe {{ data: *const {row}, len: usize }}"
        args, parts = "p: Probe", "p.data, p.len"
    else:
        view = ""
        args, parts = f"data: *const {row}, len: usize", "data, len"
    # The driver passes its inline array even for length zero.
    return f"""
{view}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn direct_slice(s: &mut perftest_flat::{prefix}Storage, {args}) {{
    perftest_flat::{ENTRY[side]}(s, unsafe {{ std::slice::from_raw_parts({parts}) }});
}}
"""


def relink(root, side, offsets):
    src = build_dir(root, side) / "source"
    dest = root / "controls" / side
    tools = dest / "tools"
    tools.mkdir(parents=True)
    (tools / "cc").symlink_to(HERE / "link.py")
    env = dict(os.environ, REAL_CC=shutil.which("cc"), OUTPUT=str(dest),
               OFFSETS=",".join(map(str, offsets)), PATH=str(tools) + os.pathsep + os.environ["PATH"])
    cmd = json.loads((src.parent / "info.json").read_text())["cargo"]
    file = src / "examples/perftest-c/src/lib.rs"
    original = file.read_text()
    try:
        file.write_text(original + shim(side))
        subprocess.run(cmd, cwd=src, env=env, check=True, stdout=subprocess.DEVNULL)
    finally:
        file.write_text(original)
    subprocess.run(cmd, cwd=src, check=True, stdout=subprocess.DEVNULL)
    assert (src / "target/release" / run.LIB).read_bytes() == (root / "public" / side / run.LIB).read_bytes()
    for offset in offsets:
        folder = dest / str(offset)
        shutil.copyfile(root / "public" / side / "time", folder / "time")
        (folder / "time").chmod(0o755)
        flags = run.FLAGS + (["-DLEGACY"] if side == "legacy" else [])
        subprocess.run(["cc", *flags, "-D" + ENTRY[side] + "=direct_slice",
                        DRIVER, "-I", root / "public" / side, "-L.", "-lperftest_c",
                        "-Wl,-rpath,$ORIGIN", "-ldl", "-o", "direct"], cwd=folder, check=True)
        for name in ("time", "direct"):
            assert (folder / run.LIB).samefile(run.output(folder / name))


def instructions(file, name):
    text = run.output("objdump", "-dw", "--disassemble=" + name, file)
    for line in text.splitlines():
        if re.match(r"^\s*[a-f0-9]+:\t", line):
            addr, raw, asm = line.split("\t", 2)
            yield int(addr[:-1], 16), bytearray.fromhex(raw), asm


def reference(asm):
    return int(re.search(r"# ([a-f0-9]+) ", asm)[1], 16)


def caller(file, entry):
    code = list(instructions(file, "run"))
    i, = [i for i, (_, _, asm) in enumerate(code) if asm.endswith(f"<{entry}>")]
    addr, raw, asm = code[i]
    assert raw[:2] == b"\xff\x15" and asm.startswith("call")
    slot = reference(asm)
    assert re.search(rf"^0*{slot:x}\s+\w+\s+R_X86_64_GLOB_DAT\s+\w+\s+{entry} ",
                     run.output("readelf", "-Wr", file), re.M)
    raw[-4:] = bytes(4)
    loop = code[i-4:i+3]
    assert loop[-1][2].startswith("jne") and f"{loop[0][0]:x} " in loop[-1][2]
    return dict(call=hex(addr), slot=hex(slot), loop=b"".join(row[1] for row in loop).hex())


def inspect(folder, side, probe):
    lib = folder / run.LIB
    symbols = run.output("nm", "-S", lib)
    entry = ENTRY[side]
    pattern = rf"^(\w+) (\w+) t (_ZN13perftest_flat\w*\d{entry}17h\w+)$"
    (addr, size, name), = re.findall(pattern, symbols, re.M)
    writer = int(addr, 16)
    names = {int(a, 16): n for a, n in re.findall(r"^(\w+) \w+ [tT] (\S+)$", symbols, re.M)}
    got = {int(a, 16): int(b, 16) for a, b in re.findall(
        r"^(\w+)\s+\w+\s+R_X86_64_RELATIVE\s+(\w+)$", run.output("readelf", "-Wr", lib), re.M)}
    paths = {}
    for kind, symbol in [("time", entry)] + ([("direct", "direct_slice")] if probe else []):
        body = bytearray()
        slot = None
        for start, raw, asm in instructions(lib, symbol):
            if asm.startswith("call"):
                slot = reference(asm)
                assert got[slot] == writer and raw[:2] == b"\xff\x15"
                raw[-4:] = bytes(4)
            body.extend(raw)
            if asm.startswith("ret"):
                break
        assert slot is not None and body.endswith(b"\xc3")
        paths[kind] = dict(caller=caller(folder / kind, symbol), entry=hex(start + 1 - len(body)),
                           success=body.hex(), slot=hex(slot))
    assert len({path["slot"] for path in paths.values()}) == 1
    code = bytearray()
    targets = {}
    for pc, raw, asm in instructions(lib, name):
        if "(%rip)" in asm:
            ref = reference(asm)
            target = ref if asm.startswith("lea") else got[ref]
            targets[hex(pc - writer)] = names[target]
            raw[-4:] = bytes(4)
        elif raw[0] == 0xe8:
            targets[hex(pc - writer)] = asm.split("<")[1].rstrip(">")
            raw[-4:] = bytes(4)
        elif asm.startswith("call"):
            assert asm.endswith("*%r13")
            targets[hex(pc - writer)] = targets["0x17d"]
        code.extend(raw)
    assert len(code) == int(size, 16) == 604
    # BFD relaxes one GOT load into LEA. Keep that byte in the primary hash.
    assert code[0x17d:0x180] in (b"\x4c\x8b\x2d", b"\x4c\x8d\x2d")
    common = code.copy()
    common[0x17e] = 0x8b
    return dict(common=hashlib.sha256(common).hexdigest(), writer=hex(writer), size=len(code), normalized=hashlib.sha256(code).hexdigest(),
                load=code[0x17d:0x180].hex(), targets=targets, paths=paths)


def validate(trace):
    for side in run.SIDES:
        record = trace[side]
        normal = record["normal"]
        assert normal["normalized"] == trace["legacy"]["normal"]["normalized"]
        assert normal["size"] == 604
        if not record["writers"]:
            continue
        direct, generated = (record["probe"][name] for name in ("direct", "time"))
        assert generated["success"] == normal["paths"]["time"]["success"]
        assert generated["caller"] == normal["paths"]["time"]["caller"]
        assert direct["success"] == "50ff150000000058c3"
        assert direct["slot"] == generated["slot"]
        for key in ("call", "loop"):
            assert direct["caller"][key] == generated["caller"][key]
        base = int(direct["entry"], 16)
        assert base % 64 == 0 and int(generated["entry"], 16) == base + 64
        for offset, writer in record["writers"].items():
            assert int(writer, 16) == base + 576 + int(offset)


def text_hash(file):
    sections = run.output("readelf", "-SW", file)
    match = re.search(r"\.text\s+PROGBITS\s+\w+\s+(\w+)\s+(\w+)", sections)
    start, size = (int(field, 16) for field in match.groups())
    return hashlib.sha256(file.read_bytes()[start:start + size]).hexdigest()


def trace_links(root, offsets):
    trace = {}
    controls = {}
    build = json.loads((root / "build.json").read_text())
    for side in run.SIDES:
        public = root / "public" / side
        assert run.hashes(public.iterdir()) == build[side]["sha256"]
        normal = inspect(public, side, False)
        source = (build_dir(root, side) / "source").resolve()
        copies = (public / run.LIB).read_bytes().count(os.fsencode(source))
        record = trace[side] = dict(normal=normal, source_occurrences=copies, writers={},
                                   caller_text=text_hash(public / "time"))
        controls[side] = {}
        for offset in offsets:
            folder = root / "controls" / side / str(offset)
            probe = inspect(folder, side, True)
            # Archive the common targets and instruction hashes once after checking
            # every link. Only the writer address may change between controls.
            record["writers"][str(offset)] = probe["writer"]
            assert record.setdefault("probe", probe["paths"]) == probe["paths"]
            assert probe == dict(normal, writer=probe["writer"], paths=probe["paths"])
            files = controls[side][str(offset)] = run.hashes(folder.iterdir())
            assert files["time"] == build[side]["sha256"]["time"]
    validate(trace)
    out = root / "results"
    out.mkdir(exist_ok=True)
    trace["scripts"] = run.hashes([HERE / "link.py", Path(__file__)])
    (out / "trace.json").write_text(json.dumps(trace, indent=2) + "\n")
    if offsets:
        data = dict(offsets=offsets, controls=controls, trace=run.hashes([out / "trace.json"]))
        (root / "probe.json").write_text(json.dumps(data, indent=2) + "\n")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("offsets", type=int, nargs="*", choices=(0, 16, 32, 48))
    parser.add_argument("--inspect-only", action="store_true")
    args = parser.parse_args()
    root = args.root.resolve()
    if args.offsets and not args.inspect_only:
        for side in run.SIDES:
            relink(root, side, args.offsets)
    trace_links(root, args.offsets)
