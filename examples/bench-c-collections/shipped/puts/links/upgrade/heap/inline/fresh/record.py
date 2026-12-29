"""Record ordinary release writers and check the same libraries from C."""
import os
from pathlib import Path
import sys

from build_fresh import BASE, HERE, LENGTHS, candidate, measure, run
from builds import build, write
from experiment import load
from linked import inspect
import collect
import study

CLIENTS = {"heap": HERE.parents[1] / "heap.c", "control": study.DRIVER,
           "reads": measure.HERE / "reads/reads.c", "weighted": measure.compare.HERE / "dispatch.c",
           "ids": measure.HERE / "ids/ids.c"}
INPUTS = [*study.INPUTS, *collect.CHECKS, *CLIENTS.values(), Path(collect.__file__),
          HERE.parent / "builds.py", HERE.parent / "linked.py", HERE / "build_fresh.py",
          HERE.parents[1] / "experiment.py", HERE / "steps.gdb", Path(__file__)]


def check_clients(folder, original):
    results = {}
    for name, source in CLIENTS.items():
        dest = folder / name / "public" / original.name
        dest.mkdir(parents=True)
        for file in ("bindings.h", run.LIB):
            (dest / file).symlink_to(original / file)
        if name != "control":
            for kind in ("time", "count", "san"):
                measure.client(dest, "develop", source, kind)
                assert (original / run.LIB).samefile(run.output(dest / kind))
        else:
            study.check(dest, "develop")
            results["ownership"] = collect.ownership(folder / name, original.name)
        results[name] = dict(hashes=run.hashes(dest.iterdir()))
        if name in ("heap", "control"):
            cases = [(3, 0, 0), *study.CASES]
            results[name]["counts"] = [run.execute(dest, "count", case) for case in cases]
    return results


def record(root):
    measure.clean_environment()
    os.environ.update(ASAN_OPTIONS="detect_leaks=1", UBSAN_OPTIONS="halt_on_error=1")
    out = root / "results"
    out.mkdir()
    info = dict(inputs=run.hashes(INPUTS), lock=run.hashes([root / "develop.lock"]),
                cache=build.identity(Path(os.environ["CARGO_HOME"])),
                rustc=run.output("rustc", "-vV"), cargo=run.output("cargo", "-V"),
                jobs=os.environ["CARGO_BUILD_JOBS"], cc=run.output("cc", "--version").splitlines()[0],
                objdump=run.output("objdump", "-v").splitlines()[0], flags=run.FLAGS, san=measure.SAN)
    pins = dict(develop=BASE, fresh=candidate(root))
    for n in LENGTHS:
        builds = info[str(n)] = {}
        for side, pin in pins.items():
            src = root / str(n) / side
            data = builds[side] = load(src / "info.json")
            assert data["revision"] == pin
            assert data["sha256"] == run.hashes(src / file for file in data["sha256"])
            measure.check_sources("develop", BASE, src)
            lib = src / run.LIB
            assert "LLD 21.1.8" in run.output("readelf", "-p", ".comment", lib)
            data["linker"] = "LLD 21.1.8"
            (out / f"{n}-{side}.txt").write_text(inspect(lib, "develop"))
            data.update(check_clients(root / str(n), src))
    info["traces"] = run.hashes(out.glob("*.txt"))
    write(out / "links.json", info)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    record(Path(sys.argv[1]).resolve())
