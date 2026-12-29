"""Check the ordinary C read loops and run two independent three-way comparisons."""
import argparse
import os
from pathlib import Path
import platform
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from record_clone import (BUILD_INPUTS, LENGTHS, PINS as MODERN, candidate, diagnostics,
                          load, lockfile, measure, run, write)
from controls import eligible, wait_quiet
from singles import campaign
import recover
from recover import series

PINS = dict(legacy=run.LEGACY, **MODERN)
CLIENTS = {"55": campaign.SOURCE, "7": measure.HERE / "driver.c"}
SCRIPT = HERE / "loop.gdb"
COUNTER = HERE / "san_count.c"
FIXTURE = [*BUILD_INPUTS, campaign.SOURCE, Path(campaign.__file__), SCRIPT, COUNTER,
           HERE.parent / "record_clone.py"]
SAMPLER = [Path(__file__), Path(series.__file__), Path(recover.__file__),
           HERE.parents[1] / "controls.py", HERE.parents[2] / "experiment.py"]


def configure(client):
    campaign.configure()
    recover.PINS = series.SIDES = PINS
    series.INPUTS = FIXTURE
    recover.INPUTS = SAMPLER
    if client == "7":
        recover.CASES = [(2, 1, label) for label in (0, 1)]


def symbols(lib, side):
    # Resolve Rust calls in the final library, including the row clone on trial.
    names = {int(a, 16): name for a, name in re.findall(
        r"^(\w+) [tT] (\S+)$", run.output("nm", lib), re.M)}
    slots = {int(a, 16): int(b, 16) for a, b in re.findall(
        r"^(\w+)\s+\w+\s+R_X86_64_RELATIVE\s+(\w+)$", run.output("readelf", "-Wr", lib), re.M)}
    getter, drop = campaign.exports(side)
    selected = [getter, drop]
    inner = None
    if side == "legacy":
        inner, = [name for name in names.values() if name.startswith("_ZN13perftest_flat11storage_get17h")]
        selected.append(inner)
    if side == "trial":
        inner, = [name for name in names.values() if "LabelledPayload$u20$as$u20$core..clone..Clone" in name]
        selected.append(inner)
    code = {}
    helper = 0
    for name in selected:
        for pc, raw, asm in diagnostics.instructions(lib, name):
            if raw[:2] in (b"\xff\x15", b"\xff\x25"):
                slot = diagnostics.reference(asm)
                if slot in slots and slots[slot] in names:
                    target = slots[slot]
                    asm = asm.split("<")[0] + f"-> {target:x} {names[target]}"
                    if names[target] in selected:
                        assert not helper and name == getter and names[target] == inner
                        helper = pc
            code["l", pc] = (name, raw.hex(), asm)
    assert bool(helper) == (side != "develop")
    return code, helper


def trace(dest, side, client, code, helper):
    exe = dest / "time"
    reloc = run.output("readelf", "-Wr", exe)
    getter, drop = campaign.exports(side)
    paths = {}
    loops = {2: "single", 7: "conditional"} if client == "55" else {2: "run"}
    for op, loop in loops.items():
        calls = {}
        for pc, raw, asm in diagnostics.instructions(exe, loop):
            code["c", pc] = (loop, raw.hex(), asm)
            for name in (getter, drop):
                if asm.endswith(f"<{name}>"):
                    slot = diagnostics.reference(asm)
                    assert raw[:2] == b"\xff\x15"
                    assert re.search(rf"^0*{slot:x}\s+\w+\s+R_X86_64_GLOB_DAT\s+\w+\s+{name} ", reloc, re.M)
                    calls.setdefault(name, []).append(pc)
        site, = calls[getter]
        assert calls[drop]
        for label in (0, 1):
            env = dict(os.environ, GET_SITE=hex(site), INNER_SITE=hex(helper))
            output = subprocess.check_output(
                ["gdb", "-nx", "-iex", "set auto-load off", "-batch", "-x", SCRIPT,
                 "--args", exe, str(op), "1", str(label), "100"], text=True, env=env)
            path = []
            for line in output.splitlines():
                if line.startswith("visit "):
                    _, image, addr, raw = line.split()
                    _, expected, asm = code[image, int(addr, 16)]
                    assert raw == expected
                    path.append(f"{image} {addr} {raw:22} {asm}")
            assert path and path[0].startswith(f"c {site:x} ")
            paths[f"{loop}-{label}"] = path
    return paths


def sanitized_counts(dest, abi, client, source):
    flags = [*run.FLAGS, *measure.SAN, "-DCOUNT"]
    if abi == "legacy":
        flags.append("-DLEGACY")
    subprocess.run(["cc", *flags, COUNTER, source, "-I.", "-L.", "-lperftest_c",
                    "-Wl,-rpath,$ORIGIN", "-ldl", "-o", "san_count"], cwd=dest, check=True)
    run.execute(dest, "san_count")
    configure(client)
    return dict(binary=run.hashes([dest / "san_count"]),
                counts=[run.execute(dest, "san_count", case) for case in recover.CASES])


def prepare(root, n):
    src = root / str(n)
    out = root / "reads" / str(n)
    assert not any(out.glob("*/provenance.json")), "already sampled"
    out.mkdir(parents=True, exist_ok=True)
    info = load(root / "environment.json")
    assert info["inputs"] == run.hashes(BUILD_INPUTS)
    assert (root / "develop.lock").read_text() == lockfile()
    info.update(lock=run.hashes([root / "develop.lock"]), flags=run.FLAGS, san=measure.SAN,
                cc=run.output("cc", "--version").splitlines()[0], ld=run.output("ld", "-v"),
                gdb=run.output("gdb", "-v").splitlines()[0], kernel=platform.release(),
                libc=platform.libc_ver(), python=platform.python_version(),
                model=run.output("grep", "-m1", "model name", "/proc/cpuinfo").split(": ")[1])
    os.environ.update(ASAN_OPTIONS="detect_leaks=1", UBSAN_OPTIONS="halt_on_error=1")
    for side, pin in PINS.items():
        print(n, side, flush=True)
        abi = "legacy" if side == "legacy" else "develop"
        original = src / side
        record = info[side] = load(original / "info.json")
        assert record["revision"] == pin and record["source_root"]["bytes"] == n
        assert record["sha256"] == run.hashes(original / name for name in record["sha256"])
        measure.check_sources(abi, pin, original)
        lib = original / run.LIB
        assert "LLD 21.1.8" in run.output("readelf", "-p", ".comment", lib)
        record["linker"] = "LLD 21.1.8"
        code, helper = symbols(lib, side)
        record["symbols"] = {}
        for (_, pc), (name, raw, _) in code.items():
            entry = record["symbols"].setdefault(name, dict(address=hex(pc), size=0))
            entry["size"] += len(bytes.fromhex(raw))
        record["sanitized"] = {}
        for client, source in CLIENTS.items():
            dest = src / client / side
            dest.mkdir(parents=True, exist_ok=True)
            for name in ("bindings.h", "bindings.rs", run.LIB):
                if not (dest / name).exists():
                    (dest / name).symlink_to(original / name)
                assert (dest / name).samefile(original / name)
            for kind in campaign.KINDS:
                measure.client(dest, abi, source, kind)
                assert lib.samefile(run.output(dest / kind))
            record["sanitized"][client] = sanitized_counts(dest, abi, client, source)
            record[client] = run.hashes(dest / name for name in series.ARTIFACTS)
            for key, path in trace(dest, side, client, code, helper).items():
                (out / f"{side}-{key}.txt").write_text("\n".join(path) + "\n")
        record["checks"] = ["optimized", "count", "ASan+UBSan+leaks"]
    info["paths"] = run.hashes(out.glob("*.txt"))
    write(out / "links.json", info)
    for client in CLIENTS:
        folder = src / client
        (out / client).mkdir(exist_ok=True)
        assert not (folder / "results/provenance.json").exists()
        if not (folder / "results").is_symlink():
            (folder / "results").symlink_to(out / client)
        data = dict(fixture=run.hashes(FIXTURE), links=run.hashes([out / "links.json"]),
                    client=client, rounds=recover.ROUNDS, ms=recover.MS)
        for side in PINS:
            data[side] = dict(sha256=info[side][client])
        write(folder / "build.json", data)


def sample(root, cpu):
    for client in CLIENTS:
        configure(client)
        for goal in (1, 2):
            for n in LENGTHS:
                base = root / str(n) / client
                out = root / "reads" / str(n)
                assert (base / "results").resolve() == out / client
                assert load(base / "build.json")["links"] == run.hashes([out / "links.json"])
                path = base / "results/provenance.json"
                while True:
                    windows = load(path)["windows"] if path.exists() else []
                    if sum(eligible(dict(w, cpu=cpu)) for w in windows) >= goal:
                        break
                    print(client, n, "attempt", len(windows) + 1, flush=True)
                    wait_quiet(cpu)
                    recover.append(base, cpu)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=("prepare", "sample"))
    parser.add_argument("root", type=Path)
    parser.add_argument("--cpu", type=int, default=3)
    args = parser.parse_args()
    root = args.root.resolve()
    measure.clean_environment()
    if args.step == "prepare":
        assert candidate(root) == MODERN["trial"]
        for n in LENGTHS:
            prepare(root, n)
    else:
        sample(root, args.cpu)
