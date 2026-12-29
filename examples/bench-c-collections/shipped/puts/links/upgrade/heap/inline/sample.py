"""Use the heap study's sampler, with three sides in each balanced round."""
import argparse
from hashlib import sha256
import os
from pathlib import Path
import platform

from builds import BASE, HERE, LENGTHS, build, hinted_source, measure, run, write
from experiment import CLIENTS, SOURCES, diagnostics, heap_loops, load, wait_quiet
from quiet import quiet
import collect
import study
from linked import inspect

# study.schedule mirrors the side list in each round. Each pair projects
# to ABBA in even rounds and BAAB in odd rounds.
run.SIDES = ("legacy", "develop", "hint")
study.INPUTS = [*study.INPUTS, *SOURCES, *collect.CHECKS, Path(collect.__file__),
                Path(build.__file__), Path(diagnostics.__file__), HERE.parent / "quiet.py",
                HERE / "builds.py", HERE / "sample.py", HERE / "linked.py"]


def prepare(root, n):
    src = root / str(n)
    out = root / "results" / str(n)
    out.mkdir(parents=True)
    info = dict(hinted_sha256=sha256(hinted_source()).hexdigest(),
                inputs=run.hashes(study.INPUTS), lock=run.hashes([root / "develop.lock"]),
                cache=build.identity(Path(os.environ["CARGO_HOME"])),
                rustc=run.output("rustc", "-vV"), cargo=run.output("cargo", "-V"),
                jobs=os.environ.get("CARGO_BUILD_JOBS"), flags=run.FLAGS, san=measure.SAN,
                cc=run.output("cc", "--version").splitlines()[0],
                ld=run.output("ld", "-v"), kernel=platform.release(), libc=platform.libc_ver(),
                python=platform.python_version(),
                model=run.output("grep", "-m1", "model name", "/proc/cpuinfo").split(": ")[1])
    os.environ.update(ASAN_OPTIONS="detect_leaks=1", UBSAN_OPTIONS="halt_on_error=1")
    for name in run.SIDES:
        print(n, name, flush=True)
        side = "legacy" if name == "legacy" else "develop"
        original = src / name
        record = info[name] = load(original / "info.json")
        assert run.hashes(original / f for f in record["sha256"]) == record["sha256"]
        lib = original / run.LIB
        assert "LLD 21.1.8" in run.output("readelf", "-p", ".comment", lib)
        record["linker"] = "LLD 21.1.8"
        sections = run.output("size", "-A", lib).splitlines()
        record["text_bytes"] = int(next(row.split()[1] for row in sections if row.startswith(".text ")))
        if side == "develop":
            symbols = run.output("nm", "-S", lib).splitlines()
            record["nearby"] = {}
            for entry in ("labelled_storage_get", "labelled_storage_get_vec", "labelled_storage_put_by_take"):
                row, = [line.split() for line in symbols if line.endswith(" T " + entry)]
                record["nearby"][entry] = dict(address=hex(int(row[0], 16)), size=int(row[1], 16))
        measure.check_sources(side, run.LEGACY if side == "legacy" else BASE, original)
        for kind in ("time", "count"):
            assert lib.samefile(run.output(original / kind))
        (out / f"{name}.txt").write_text(inspect(lib, side))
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
                    measure.client(dest, side, HERE.parent / "heap.c", kind)
                    assert lib.samefile(run.output(dest / kind))
                record["heap_loop"] = heap_loops(dest / "time", side)
            record[client] = run.hashes(dest.iterdir())
    assert len({info[name]["source_root"]["sha256"] for name in run.SIDES}) == 1
    for client in CLIENTS:
        for file in ("bindings.h", "bindings.rs", "time", "count", "san"):
            assert info["develop"][client][file] == info["hint"][client][file]
    info["traces"] = run.hashes(out.glob("*.txt"))
    write(out / "links.json", info)
    for client in CLIENTS:
        folder = src / client
        (folder / "results").mkdir()
        (out / client).mkdir()
        (folder / "results/normal").symlink_to(out / client)
        data = dict(inputs=info["inputs"], links=run.hashes([out / "links.json"]))
        for name in run.SIDES:
            data[name] = dict(sha256=info[name][client])
        write(folder / "build.json", data)


def sample(root, cpu):
    for goal in (1, 2):
        for n in LENGTHS:
            for client in CLIENTS:
                folder = root / str(n) / client
                out = root / "results" / str(n)
                assert (out / client).samefile(folder / "results/normal")
                assert run.hashes([out / "links.json"]) == load(folder / "build.json")["links"]
                metadata = out / client / "provenance.json"
                while True:
                    count = len(load(metadata)["windows"]) if metadata.exists() else 0
                    if sum(quiet(metadata.parent / str(i + 1), cpu) for i in range(count)) >= goal:
                        break
                    print(n, client, count + 1, flush=True)
                    wait_quiet(cpu)
                    study.collect(folder, "normal", cpu)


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
        for n in LENGTHS:
            prepare(root, n)
    else:
        sample(root, args.cpu)
