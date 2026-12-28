"""Measure empty C slice writes on the placement builds, or replay the archive."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import sys
import time

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "placement"))
import placement
from placement import measure, run, series

LINKS = ("release", "32", "48")
CASES = [(link, view, 0) for link in LINKS for view in ("array", "null")]
CASES.append(("release", "array", 16))
measure.INPUTS.extend([placement.HERE / "link.py", Path(placement.__file__),
                       HERE / "clear.c", Path(__file__)])


def diagnostic():
    # Change only the zero-row loop. The other cases still run in verify().
    source = (measure.HERE / "driver.c").read_text()
    case = "case PUT_SLICE:"
    assert source.count(case) == 1
    return source.replace(case, """case PUT_SLICE:
        if (!c->n) {
            for (uint64_t i = 0; i < calls; ++i) put(c->s, NULL, 0);
            break;
        }""")


def clear_check():
    source = (measure.HERE / "driver.c").read_text()
    assert source.count("int main(") == source.count("verify();") == 1
    check = (HERE / "clear.c").read_text()
    return source.replace("int main(", check + "\nint main(").replace("verify();", "verify(); check_clear();")


def folder(root, side, link, view):
    return root / "clients" / side / link / view


def prepare(root, cpu):
    info = dict(cpu=cpu, rounds=16, ms=100, fixture=run.hashes(measure.INPUTS),
                lock=run.hashes([root / "develop.lock"]), flags=run.FLAGS, sanitizers=measure.SAN,
                rustc=run.output("rustc", "-vV"), cargo=run.output("cargo", "-V"),
                cc=run.output("cc", "--version").splitlines()[0],
                ld=run.output("ld", "-v"), valgrind=run.output("valgrind", "--version"),
                kernel=platform.release(), glibc=platform.libc_ver(), python=platform.python_version(),
                model=run.output("grep", "-m1", "model name", "/proc/cpuinfo").split(": ")[1],
                artifacts={}, windows={})
    for side in run.SIDES:
        build = root / "callbacks" / side
        info[side] = json.loads((build / "info.json").read_text())
        lock = measure.lockfile() if side == "develop" else measure.compare.LOCKS[side].read_text()
        assert (build / "source/Cargo.lock").read_text() == lock
    measure.prepare(root, info)
    source = root / "null.c"
    source.write_text(diagnostic())
    clear = root / "clear.c"
    clear.write_text(clear_check())
    info["sources"] = run.hashes([source, clear])
    for side in run.SIDES:
        storage = root / "storage" / side
        for kind, src in (("null", source), ("clear", clear)):
            dest = root / kind / side
            dest.mkdir(parents=True)
            for name in ("bindings.h", run.LIB):
                (dest / name).symlink_to(storage / name)
            for name in ("time", "count"):
                measure.client(dest, side, src, name)
            info[side]["checks"][kind] = measure.check_client(dest, side, src)
            run.execute(dest, "count")
            info[side][kind] = run.hashes(dest / name for name in ("time", "count", "san"))

        info["artifacts"][side] = {}
        for index, link in enumerate(LINKS):
            base = storage if not index else root / "controls" / side / str(index - 1)
            for view in ("array", "null"):
                dest = folder(root, side, link, view)
                dest.mkdir(parents=True)
                (dest / run.LIB).symlink_to(base / run.LIB)
                client = storage if view == "array" else root / "null" / side
                for name in ("time", "count"):
                    shutil.copy2(client / name, dest / name)
            info["artifacts"][side][link] = placement.inspect(folder(root, side, link, "array"), side)
    validate(info)
    frozen(root, info)
    (root / "results").mkdir()
    save(root, info)


def save(root, info):
    (root / "results/provenance.json").write_text(json.dumps(info, indent=2) + "\n")


def validate(info):
    assert info["fixture"] == run.hashes(measure.INPUTS)
    for name, text in (("null.c", diagnostic()), ("clear.c", clear_check())):
        assert info["sources"][name] == hashlib.sha256(text.encode()).hexdigest()
    assert info["lock"] == {"develop.lock": hashlib.sha256(measure.lockfile().encode()).hexdigest()}
    assert info["ms"] == 100 and info["rounds"] == 16
    assert info["flags"] == run.FLAGS and info["sanitizers"] == measure.SAN
    reference = series.load(placement.HERE / "results")
    layout = series.load(placement.HERE / "orders")
    for side in run.SIDES:
        record = info[side]
        assert record["revision"] == reference[side]["revision"]
        assert record["revision"] == (run.LEGACY if side == "legacy" else measure.REV)
        assert record["profiles"] == reference[side]["profiles"]
        cmd = reference[side]["cargo"]
        assert record["cargo"] in (cmd, cmd[:-1])
        for name in ("bindings.h", "bindings.rs"):
            assert record["sha256"][name] == reference[side]["sha256"][name]
        assert record["storage"][run.LIB] == record["sha256"][run.LIB]
        for kind in ("storage", "null", "clear"):
            assert record["checks"][kind]["sanitizers"] == "passed"
        for link in LINKS:
            expected = layout["artifacts"][side][link]
            entry = info["artifacts"][side][link]
            for key in ("flat", "wrapper", "size", "normalized"):
                assert entry[key] == expected[key]
            for name in ("time", "count"):
                assert entry["sha256"][name] == record["storage"][name]
        assert info["artifacts"][side]["release"]["sha256"][run.LIB] == record["storage"][run.LIB]


def frozen(root, info):
    measure.frozen(root, info)
    assert run.hashes([root / "null.c", root / "clear.c"]) == info["sources"]
    assert run.hashes([root / "develop.lock"]) == info["lock"]
    for side in run.SIDES:
        for kind in ("null", "clear"):
            hashes = info[side][kind]
            assert run.hashes(root / kind / side / name for name in hashes) == hashes
        for link in LINKS:
            hashes = info["artifacts"][side][link]["sha256"]
            for view in ("array", "null"):
                dest = folder(root, side, link, view)
                expected = dict(hashes)
                if view == "null":
                    for name in ("time", "count"):
                        expected[name] = info[side]["null"][name]
                assert run.hashes(dest / name for name in expected) == expected


def windows():
    for number in (1, 2):
        for link, view, n in CASES:
            yield f"{number}-{link}-{view}-{n}", link, view, n


def busy(start, end):
    for cpu, (total, idle) in start["ticks"].items():
        t, i = end["ticks"][cpu]
        yield cpu, 100 * (1 - (i - idle) / (t - total))


def sample(root):
    results = root / "results"
    info = series.load(results)
    validate(info)
    cpu = info["cpu"]
    os.sched_setaffinity(0, {cpu})
    mask = Path(f"/sys/devices/system/cpu/cpu{cpu}/topology/thread_siblings")
    bits = int(mask.read_text().replace(",", ""), 16)
    cpus = [f"cpu{i}" for i in range(bits.bit_length()) if bits & (1 << i)]
    for name, link, view, n in windows():
        if name in info["windows"]:
            continue
        frozen(root, info)
        dest = results / name
        dest.mkdir()
        for side in run.SIDES:
            (dest / side).symlink_to(folder(root, side, link, view))
        run.CASES = [(placement.PUT, n, 0)]
        print(name, flush=True)
        while True:
            before = measure.stamp(cpus)
            time.sleep(5)
            start = measure.stamp(cpus)
            jobs = set(run.output("ps", "-eo", "comm=").splitlines())
            if (max(p for _, p in busy(before, start)) < 10 and
                    jobs.isdisjoint({"rustc", "cargo", "cc1", "java", "javac", "kotlinc"})):
                break
        samples, counts = run.measure(dest, info["rounds"], info["ms"])
        end = measure.stamp(cpus)
        raw = run.hashes([dest / "samples.csv", dest / "counts.csv"])
        info["windows"][name] = dict(before=before, start=start, end=end, raw=raw)
        run.summarize(dest, samples, counts)
        for side in run.SIDES:
            (dest / side).unlink()
        frozen(root, info)
        save(root, info)


def replay(results):
    info = series.load(results)
    validate(info)
    assert list(info["windows"]) == [name for name, *_ in windows()]
    previous = ""
    for name, _, _, n in windows():
        window = info["windows"][name]
        before, start, end = (window[k] for k in ("before", "start", "end"))
        assert previous <= before["utc"] < start["utc"] < end["utc"]
        previous = end["utc"]
        assert f'cpu{info["cpu"]}' in start["ticks"]
        assert before["ticks"].keys() == start["ticks"].keys() == end["ticks"].keys()
        assert max(p for _, p in busy(before, start)) < 10
        print(name, start["utc"], end["utc"], start["load"], end["load"])
        for cpu, pct in busy(start, end):
            print(cpu, f"{pct:.2f}% busy")
        dest = results / name
        run.CASES = [(placement.PUT, n, 0)]
        measure.verify.verify_grid(dest, info, measure.REV, run.CASES, run.OPS, measure.verify.storage_sum)
        baseline = placement.HERE / "results/storage-100/counts.csv"
        expected = [line for line in baseline.read_text().splitlines()
                    if line.startswith(("op,", f"storage_put_slice,{n},0,"))]
        assert (dest / "counts.csv").read_text().splitlines() == expected
        assert window["raw"] == run.hashes([dest / "samples.csv", dest / "counts.csv"])
        measure.diagnostics(dest)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("prepare", "sample", "replay"), nargs="?", default="replay")
    parser.add_argument("root", type=Path, nargs="?")
    parser.add_argument("--cpu", type=int)
    args = parser.parse_args()
    if args.mode != "replay" and not args.root:
        parser.error("supply a build directory")
    root = args.root.resolve() if args.root else HERE
    measure.clean_environment()
    if args.mode == "prepare":
        if args.cpu not in os.sched_getaffinity(0):
            parser.error("select an available --cpu")
        prepare(root, args.cpu)
    else:
        if args.mode == "sample":
            sample(root)
        replay(root / "results")
