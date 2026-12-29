"""Use the integrated three-build sampler with first in the diagnostic slot."""
import argparse
from hashlib import sha256
import os
from pathlib import Path
import platform

from build_first import BASE, HERE, LENGTHS, measure, run, source
from trace import TRIAL, listing
from sample import CLIENTS, build, collect, diagnostics, heap_loops, load, sample, study, write

PINS = dict(legacy=run.LEGACY, develop=BASE, first=TRIAL)
run.SIDES = tuple(PINS)
study.INPUTS += [HERE / name for name in ("build_first.py", "campaign.py", "steps.gdb", "trace.py")]


def prepare(root, n):
    src = root / str(n)
    out = root / "results" / str(n)
    info = dict(first_sha256=sha256(source()).hexdigest(),
                inputs=run.hashes(study.INPUTS), lock=run.hashes([root / "develop.lock"]),
                cache=build.identity(Path(os.environ["CARGO_HOME"])),
                rustc=run.output("rustc", "-vV"), cargo=run.output("cargo", "-V"),
                jobs=os.environ["CARGO_BUILD_JOBS"], flags=run.FLAGS, san=measure.SAN,
                cc=run.output("cc", "--version").splitlines()[0],
                ld=run.output("ld", "-v"), kernel=platform.release(), libc=platform.libc_ver(),
                python=platform.python_version(), gdb=run.output("gdb", "-v").splitlines()[0],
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
        for kind in ("time", "count"):
            assert lib.samefile(run.output(original / kind))
        trace = out / f"{name}.txt"
        if name == "legacy":
            trace.write_text(listing(lib, name))
        else:
            assert trace.read_text() == listing(lib, name)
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
                    assert lib.samefile(run.output(dest / kind))
                record["heap_loop"] = heap_loops(dest / "time", side)
                if side == "develop":
                    assert (dest / "count").read_bytes() == (original / "trace/count").read_bytes()
            record[client] = run.hashes(dest.iterdir())
    assert len({info[name]["source_root"]["sha256"] for name in PINS}) == 1
    for client in CLIENTS:
        for file in ("bindings.h", "bindings.rs", "time", "count", "san"):
            assert info["develop"][client][file] == info["first"][client][file]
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
        for n in LENGTHS:
            prepare(root, n)
    else:
        sample(root, args.cpu)
