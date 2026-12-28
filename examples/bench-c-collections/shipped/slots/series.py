"""Build the shipped libraries, append one 100 ms slot series or replay both."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import measure
from measure import run, verify

REV = "1b1de80af3b68f68b9060c2319a87a8a7f23b29d"
SIDES = dict(zip(run.SIDES, (run.LEGACY, REV)))
SOURCE = HERE / "slots.c"
INPUTS = [*measure.compare.FIXTURE, measure.compare.HERE / "recheck.py",
          measure.HERE / "measure.py", SOURCE, Path(__file__)]
OPS = ("storage_put_by_read", "storage_put_by_read_and_update",
       "storage_get_into_init", "storage_get_into_uninit")
ARTIFACTS = ("bindings.h", "bindings.rs", run.LIB, "time", "count", "san")


def clients(base):
    info = dict(fixture=run.hashes(INPUTS), lock=run.hashes([base / "develop.lock"]),
                rounds=16, ms=100, rustc=run.output("rustc", "-vV"), cargo=run.output("cargo", "-V"),
                jobs=os.getenv("CARGO_BUILD_JOBS"), cc=run.output("cc", "--version").splitlines()[0],
                flags=run.FLAGS, sanitizers=measure.SAN, valgrind=run.output("valgrind", "--version"),
                kernel=platform.release(), glibc=platform.libc_ver(), python=platform.python_version(),
                model=run.output("grep", "-m1", "model name", "/proc/cpuinfo").split(": ")[1])
    for side, rev in SIDES.items():
        lib = base / "callbacks" / side
        record = json.loads((lib / "info.json").read_text())
        assert record["revision"] == rev
        assert record["sha256"] == run.hashes(lib / name for name in record["sha256"])
        measure.check_sources(side, rev, lib)
        lock = base / "develop.lock" if side == "develop" else measure.compare.LOCKS[side]
        assert (lib / "source/Cargo.lock").read_bytes() == lock.read_bytes()
        dest = base / side
        dest.mkdir()
        for name in ("bindings.h", "bindings.rs", run.LIB):
            (dest / name).symlink_to(lib / name)
        for kind in ("time", "count"):
            measure.client(dest, side, SOURCE, kind)
        record["checks"] = measure.check_client(dest, side, SOURCE)
        run.execute(dest, "count")  # Check individual drops outside timing.
        record["sha256"] = run.hashes(dest / name for name in ARTIFACTS)
        info[side] = record
    assert info["legacy"]["profiles"] == info["develop"]["profiles"]
    (base / "build.json").write_text(json.dumps(info, indent=2) + "\n")


def evidence(folder):
    return run.hashes(folder / name for name in ("samples.csv", "counts.csv", "summary.json"))


def artifacts(info):
    return {side: info[side]["sha256"] for side in SIDES}


def frozen(base, info):
    assert info["fixture"] == run.hashes(INPUTS)
    for side in SIDES:
        assert info[side]["sha256"] == run.hashes(base / side / name for name in ARTIFACTS)


def append(base, cpu):
    info = json.loads((base / "build.json").read_text())
    out = base / "results"
    out.mkdir(exist_ok=True)
    metadata = out / "provenance.json"
    windows = {}
    if metadata.exists():
        previous = json.loads(metadata.read_text())
        windows = previous.pop("windows")
        assert previous == dict(info, cpu=cpu)
    name = f"series-{len(windows) + 1}"
    folder = out / name
    frozen(base, info)
    folder.mkdir()
    for side in SIDES:
        (folder / side).symlink_to(base / side, target_is_directory=True)
    mask = Path(f"/sys/devices/system/cpu/cpu{cpu}/topology/thread_siblings").read_text()
    bits = int(mask.replace(",", ""), 16)
    cpus = [f"cpu{i}" for i in range(bits.bit_length()) if bits & (1 << i)]
    os.sched_setaffinity(0, {cpu})
    start = measure.stamp(cpus)
    samples, counts = run.measure(folder, info["rounds"], info["ms"])
    windows[name] = dict(start=start, end=measure.stamp(cpus), artifacts=artifacts(info))
    frozen(base, info)
    for side in SIDES:
        (folder / side).unlink()
    run.summarize(folder, samples, counts)
    windows[name]["sha256"] = evidence(folder)
    metadata.write_text(json.dumps(dict(info, cpu=cpu, windows=windows), indent=2) + "\n")


def checksum(op, n, label):
    return 55 if run.OPS[op].startswith("storage_get") else 0


def replay(out, minimum):
    info = json.loads((out / "provenance.json").read_text())
    assert info["fixture"] == run.hashes(INPUTS)
    assert info["lock"] == {"develop.lock": hashlib.sha256(measure.lockfile().encode()).hexdigest()}
    assert info["flags"] == run.FLAGS and info["sanitizers"] == measure.SAN
    assert info["ms"] == 100 and len(info["windows"]) >= minimum
    assert info["legacy"]["profiles"] == info["develop"]["profiles"]
    for side, rev in SIDES.items():
        record = info[side]
        assert set(record["sha256"]) == set(ARTIFACTS)
        assert record["checks"]["sanitizers"] == "passed"
        for name, data in zip(("bindings.h", "bindings.rs"), measure.snapshots(side, rev)):
            assert record["sha256"][name] == hashlib.sha256(data).hexdigest()
    previous_end = ""
    for i in range(1, len(info["windows"]) + 1):
        name = f"series-{i}"
        window = info["windows"][name]
        assert window["artifacts"] == artifacts(info)
        start, end = window["start"], window["end"]
        assert previous_end <= start["utc"] < end["utc"]
        previous_end = end["utc"]
        assert f'cpu{info["cpu"]}' in start["ticks"]
        print(name, start["utc"], end["utc"], "load", start["load"], "to", end["load"])
        for cpu, (total, idle) in start["ticks"].items():
            total_end, idle_end = end["ticks"][cpu]
            busy = 100 * (1 - (idle_end - idle) / (total_end - total))
            print(cpu, f"{busy:.2f}% busy")
        folder = out / name
        assert window["sha256"] == evidence(folder)
        verify.verify_grid(folder, info, REV, run.CASES, run.OPS, checksum)
        assert (folder / "counts.csv").read_bytes() == (out / "series-1/counts.csv").read_bytes()
        measure.diagnostics(folder)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--build", type=Path, help="empty directory for matched release builds")
    mode.add_argument("--measure", type=Path, help="append one series to a previous build")
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--cpu", type=int)
    args = parser.parse_args()
    run.OPS += OPS
    run.CASES = [(run.OPS.index(op), 1, label) for op in OPS for label in (0, 1)]
    if args.build:
        measure.clean_environment()
        measure.REV = REV
        measure.build(args.build.resolve(), args.offline)
        clients(args.build.resolve())
    elif args.measure:
        if args.cpu not in os.sched_getaffinity(0):
            parser.error("select an available --cpu")
        measure.clean_environment()
        append(args.measure.resolve(), args.cpu)
        replay(args.measure / "results", 1)
    else:
        replay(HERE / "results", 2)
