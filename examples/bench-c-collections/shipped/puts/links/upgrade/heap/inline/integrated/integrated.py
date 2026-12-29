"""Build the integrated release pair and run the existing balanced slice sampler."""
import argparse
from hashlib import sha256
import os
from pathlib import Path
import platform
import sys
import tomllib

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from builds import LENGTHS, build, compile_at, measure, run, write
from sample import CLIENTS, collect, diagnostics, heap_loops, inspect, load, sample, study

PINS = dict(legacy=run.LEGACY, develop="b05a6753b4a787db0ca97c223be0ae707322d041")
# The inline sampler defaults to three sides. Use only the two shipped releases.
run.SIDES = tuple(PINS)
study.INPUTS = [*study.INPUTS, Path(__file__)]
OLD = "c659a8f6549fa093d6a5db5ff4508ca0d25c3d2f7693c473c2e5d5e0c116d068"
NEW = "a9cd301bf8b75efdd961c97e8f5bb449f9e34ea5ea64d36dfbdb7f7bec6258f6"


def lockfile():
    old = measure.lockfile()
    if sha256(old.encode()).hexdigest() != OLD:
        raise ValueError("unexpected historical lock")
    start = old.index('name = "perftest-kotlin"')
    end = old.index(']\n', start)
    new = old[:end] + ' "syn 2.0.119",\n' + old[end:]
    # Compare every package field, including versions and registry checksums.
    expected = tomllib.loads(old)
    kotlin, = [p for p in expected["package"] if p["name"] == "perftest-kotlin"]
    kotlin["dependencies"].append("syn 2.0.119")
    if tomllib.loads(new) != expected or sha256(new.encode()).hexdigest() != NEW:
        raise ValueError("unexpected integrated lock")
    return new


def rebuild(root):
    assert "01f6ddf75" in run.output("rustc", "-V") and "083ac5135" in run.output("cargo", "-V")
    cache = build.identity(Path(os.environ["CARGO_HOME"]))
    assert cache["bytes"] == 92 and os.environ["CARGO_BUILD_JOBS"] == "3"
    root.mkdir()
    lock = root / "develop.lock"
    lock.write_text(lockfile())
    measure.compare.LOCKS["develop"] = lock
    write(root / "environment.json", dict(cache=cache, jobs=os.environ["CARGO_BUILD_JOBS"],
                                          rustc=run.output("rustc", "-vV"), cargo=run.output("cargo", "-V"),
                                          inputs=run.hashes(study.INPUTS)))
    for n in LENGTHS:
        compile_at(root, n, PINS)


def prepare(root, n):
    src = root / str(n)
    out = root / "results" / str(n)
    out.mkdir(parents=True)
    info = load(root / "environment.json")
    assert info["inputs"] == run.hashes(study.INPUTS)
    assert (root / "develop.lock").read_text() == lockfile()
    info.update(lock=run.hashes([root / "develop.lock"]), flags=run.FLAGS, san=measure.SAN,
                cc=run.output("cc", "--version").splitlines()[0], ld=run.output("ld", "-v"),
                kernel=platform.release(), libc=platform.libc_ver(), python=platform.python_version(),
                model=run.output("grep", "-m1", "model name", "/proc/cpuinfo").split(": ")[1])
    os.environ.update(ASAN_OPTIONS="detect_leaks=1", UBSAN_OPTIONS="halt_on_error=1")
    for side, pin in PINS.items():
        original = src / side
        record = info[side] = load(original / "info.json")
        assert record["revision"] == pin
        assert run.hashes(original / f for f in record["sha256"]) == record["sha256"]
        measure.check_sources(side, pin, original)
        lib = original / run.LIB
        assert "LLD 21.1.8" in run.output("readelf", "-p", ".comment", lib)
        record["linker"] = "LLD 21.1.8"
        (out / f"{side}.txt").write_text(inspect(lib, side))
        for client in CLIENTS:
            dest = src / client / "public" / side
            dest.mkdir(parents=True)
            for file in ("bindings.h", "bindings.rs", run.LIB):
                (dest / file).symlink_to(original / file)
            if client == "control":
                study.check(dest, side)
                record["ownership"] = collect.ownership(src / client, side)
                record["control_loop"] = diagnostics.caller(dest / "time", diagnostics.ENTRY[side])
            else:
                for kind in ("time", "count", "san"):
                    measure.client(dest, side, HERE.parents[1] / "heap.c", kind)
                    assert lib.samefile(run.output(dest / kind))
                record["heap_loop"] = heap_loops(dest / "time", side)
            record[client] = run.hashes(dest.iterdir())
    info["traces"] = run.hashes(out.glob("*.txt"))
    write(out / "links.json", info)
    for client in CLIENTS:
        folder = src / client
        (folder / "results").mkdir()
        (out / client).mkdir()
        (folder / "results/normal").symlink_to(out / client)
        data = dict(inputs=info["inputs"], links=run.hashes([out / "links.json"]))
        for side in PINS:
            data[side] = dict(sha256=info[side][client])
        write(folder / "build.json", data)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    measure.clean_environment()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=("lock", "build", "prepare", "sample"))
    parser.add_argument("root", type=Path, nargs="?")
    parser.add_argument("--cpu", type=int, default=3)
    args = parser.parse_args()
    if args.step == "lock":
        print(lockfile(), end="")
        sys.exit()
    if not args.root:
        parser.error("supply the run directory")
    root = args.root.resolve()
    if args.step == "build":
        rebuild(root)
    elif args.step == "prepare":
        for n in LENGTHS:
            prepare(root, n)
    else:
        sample(root, args.cpu)
