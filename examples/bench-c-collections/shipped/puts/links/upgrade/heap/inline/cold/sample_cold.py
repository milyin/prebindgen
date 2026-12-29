"""Prepare the three release builds and use the existing balanced sampler."""
import argparse
import os
from pathlib import Path
import platform

from build_cold import HERE, LENGTHS, build, candidate, lockfile, measure, run, write
from check_boundary import PINS, PROBES
from integrated import CLIENTS, collect, diagnostics, heap_loops, inspect, load, sample, study

run.SIDES = tuple(PINS)
study.INPUTS += [HERE / "build_cold.py", *PROBES, Path(__file__)]


def clients(src, name, side, record):
    original = src / name
    for client in CLIENTS:
        dest = src / client / "public" / name
        dest.mkdir(parents=True)
        for file in ("bindings.h", "bindings.rs", run.LIB):
            (dest / file).symlink_to(original / file)
        if client == "control":
            study.check(dest, side)
            record["ownership"] = collect.ownership(src / client, name)
            record["control_loop"] = diagnostics.caller(dest / "time", diagnostics.ENTRY[side])
        else:
            for kind in ("time", "count", "san"):
                measure.client(dest, side, HERE.parents[1] / "heap.c", kind)
                assert (original / run.LIB).samefile(run.output(dest / kind))
            record["heap_loop"] = heap_loops(dest / "time", side)
        record[client] = run.hashes(dest.iterdir())


def prepare(root, n):
    src = root / str(n)
    out = root / "results" / str(n)
    out.mkdir(parents=True)
    info = load(root / "environment.json")
    assert info.pop("builder") == run.hashes([HERE / "build_cold.py"])
    assert info["cache"] == build.identity(Path(os.environ["CARGO_HOME"]))
    assert info["rustc"] == run.output("rustc", "-vV") and info["cargo"] == run.output("cargo", "-V")
    assert (root / "develop.lock").read_text() == lockfile()
    info.update(inputs=run.hashes(study.INPUTS), boundary=load(root / "boundary.json"),
                lock=run.hashes([root / "develop.lock"]), flags=run.FLAGS, san=measure.SAN,
                cc=run.output("cc", "--version").splitlines()[0], ld=run.output("ld", "-v"),
                kernel=platform.release(), libc=platform.libc_ver(), python=platform.python_version(),
                model=run.output("grep", "-m1", "model name", "/proc/cpuinfo").split(": ")[1])
    os.environ.update(ASAN_OPTIONS="detect_leaks=1", UBSAN_OPTIONS="halt_on_error=1")
    for name, pin in PINS.items():
        print(n, name, flush=True)
        side = "legacy" if name == "legacy" else "develop"
        original = src / name
        record = info[name] = load(original / "info.json")
        assert record["revision"] == pin
        assert run.hashes(original / f for f in record["sha256"]) == record["sha256"]
        measure.check_sources(side, pin, original)
        lib = original / run.LIB
        assert "LLD 21.1.8" in run.output("readelf", "-p", ".comment", lib)
        record["linker"] = "LLD 21.1.8"
        (out / f"{name}.txt").write_text(inspect(lib, side))
        clients(src, name, side, record)
    info["traces"] = run.hashes(out.glob("*.txt"))
    write(out / "links.json", info)
    for client in CLIENTS:
        folder = src / client
        (folder / "results").mkdir()
        (out / client).mkdir()
        (folder / "results/normal").symlink_to(out / client)
        data = dict(inputs=info["inputs"], links=run.hashes([out / "links.json"]))
        for name in PINS:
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
        assert candidate(root) == PINS["cold"]
        for n in LENGTHS:
            prepare(root, n)
    else:
        sample(root, args.cpu)
