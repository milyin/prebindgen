"""Prepare checked C clients and sample the three frozen releases."""
import argparse
import os
from pathlib import Path
import platform
import subprocess

from record_clone import HERE, LENGTHS, PINS, candidate, inspect, load, measure, run, study, write
from sample import CLIENTS, collect, diagnostics, heap_loops, sample

TIMED = dict(legacy=run.LEGACY, **PINS)
HEAP = HERE.parents[1] / "heap.c"
RECORD_INPUTS = study.INPUTS
study.INPUTS = [*RECORD_INPUTS, Path(__file__)]
run.SIDES = tuple(TIMED)


def leaks(folder, source, side):
    flags = [*run.FLAGS, "-fsanitize=leak", "-fno-omit-frame-pointer"]
    if side == "legacy":
        flags.append("-DLEGACY")
    subprocess.run(["cc", *flags, source, "-I.", "-L.", "-lperftest_c",
                    "-Wl,-rpath,$ORIGIN", "-ldl", "-o", "lsan"], cwd=folder, check=True)
    assert (folder / run.LIB).samefile(run.output(folder / "lsan"))


def prepare(root, n):
    src = root / str(n)
    out = root / "results" / str(n)
    info = load(out / "links.json")
    assert info["inputs"] == run.hashes(RECORD_INPUTS)
    info["inputs"] = run.hashes(study.INPUTS)
    assert info["traces"] == run.hashes(out.glob("*.txt"))
    assert info["rustc"] == run.output("rustc", "-vV") and info["cargo"] == run.output("cargo", "-V")
    info.update(ld=run.output("ld", "-v"), kernel=platform.release(), libc=platform.libc_ver(),
                python=platform.python_version(), san=measure.SAN,
                model=run.output("grep", "-m1", "model name", "/proc/cpuinfo").split(": ")[1])
    os.environ.update(ASAN_OPTIONS="detect_leaks=1", UBSAN_OPTIONS="halt_on_error=1")
    info["legacy"] = load(src / "legacy/info.json")
    for name, pin in TIMED.items():
        print(n, name, flush=True)
        side = "legacy" if name == "legacy" else "develop"
        original = src / name
        record = info[name]
        assert record["revision"] == pin
        assert run.hashes(original / f for f in record["sha256"]) == record["sha256"]
        measure.check_sources(side, pin, original)
        lib = original / run.LIB
        assert "LLD 21.1.8" in run.output("readelf", "-p", ".comment", lib)
        record["linker"] = "LLD 21.1.8"
        trace = out / f"{name}.txt"
        if name == "legacy":
            trace.write_text(inspect(lib, side))
        else:
            assert trace.read_text() == inspect(lib, side)
        for client in CLIENTS:
            dest = src / client / "public" / name
            dest.mkdir(parents=True)
            for file in ("bindings.h", "bindings.rs", run.LIB):
                (dest / file).symlink_to(original / file)
            if client == "control":
                study.check(dest, side)
                record["ownership"] = collect.ownership(src / client, name)
                checks = src / client / "checks" / name
                leaks(checks, "ownership.c", side)
                record["ownership"].update(run.hashes([checks / "lsan"]))
                record["control_loop"] = diagnostics.caller(dest / "time", diagnostics.ENTRY[side])
            else:
                for kind in ("time", "count", "san"):
                    measure.client(dest, side, HEAP, kind)
                    assert lib.samefile(run.output(dest / kind))
                leaks(dest, HEAP, side)
                record["heap_loop"] = heap_loops(dest / "time", side)
                if side == "develop":
                    assert (dest / "count").read_bytes() == (original / "trace/count").read_bytes()
            record[client] = run.hashes(dest.iterdir())
    info["traces"] = run.hashes(out.glob("*.txt"))
    write(out / "links.json", info)
    for client in CLIENTS:
        folder = src / client
        (folder / "results").mkdir()
        (out / client).mkdir()
        (folder / "results/normal").symlink_to(out / client)
        data = dict(inputs=info["inputs"], links=run.hashes([out / "links.json"]))
        for name in TIMED:
            data[name] = dict(sha256=info[name][client])
        write(folder / "build.json", data)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    measure.clean_environment()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=("prepare", "sample"))
    parser.add_argument("root", type=Path)
    parser.add_argument("--cpu", type=int, default=3)
    args = parser.parse_args()
    root = args.root.resolve()
    if args.step == "prepare":
        assert candidate(root) == PINS["trial"]
        for n in LENGTHS:
            prepare(root, n)
    else:
        sample(root, args.cpu)
