"""Measure shipped perftest-c, or replay both archived windows without rebuilding."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import statistics
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "storage/callbacks"))
import compare
import recheck
from compare import run, verify

REV = "fbcadc373d4d01418d48952cf1cc1fa86deec83f"
INPUTS = [*compare.FIXTURE, compare.HERE / "recheck.py", HERE / "driver.c", HERE / "measure.py"]
run.OPS += ("storage_callback", "storage_callback_vec")
CASES = {
    "storage": [case for case in run.CASES if case[0]],
    "callbacks": [(op, n, label) for op, n in ((5, 1), (6, 16)) for label in (0, 1)],
}
WINDOWS = (18, 100)
SAN = ["-fsanitize=address,undefined", "-fno-omit-frame-pointer"]


def lockfile():
    # The callback lock predates one workspace-only dependency of example-cbindgen.
    old = next(p for p in INPUTS if p.name == "B.lock.snapshot").read_text()
    start = old.index('name = "example-cbindgen"')
    pos = old.index(' "prebindgen-runtime",', start)
    return old[:pos] + ' "prebindgen-declarations",\n' + old[pos:]


def snapshots(side, revision):
    root = f"{revision}:examples/perftest-c/"
    files = ("include/perftest.h", "generated/perftest.rs") if side == "legacy" else (
        "generated/labelled.h", "generated/labelled.rs")
    return [subprocess.check_output(["git", "show", root + f], cwd=run.ROOT) for f in files]


def check_sources(side, revision, dest):
    header, rust = snapshots(side, revision)
    assert header == (dest / "bindings.h").read_bytes()
    assert rust == (dest / "bindings.rs").read_bytes()
    if side == "legacy":
        return
    builder = run.output("git", "show", f"{revision}:examples/perftest-c/build.rs")
    assert builder.count("fun!(labelled_storage_put_by_take)") == 1
    assert rust.count(b'fn labelled_storage_put_by_take(') == 1
    for func, expected in {
        "put_slice": (b"p1_w1.data.cast()", b"slice::from_raw_parts(ptr, p1_w1.len)"),
        "get": (b"__PbRecord_payload::from_rust(ret_w1)",),
        "get_vec": (b"__PbOwned_batch::guard(ret_w1)",),
    }.items():
        body = rust.split(f"fn labelled_storage_{func}(".encode())[1].split(b"\n}")[0]
        assert all(token in body for token in expected)


def client(dest, side, source, kind):
    flags = list(run.FLAGS)
    if side == "legacy":
        flags.append("-DLEGACY")
    if kind == "count":
        flags.extend(["-DCOUNT", run.HERE / "counter.c"])
    if kind == "san":
        flags.extend(SAN)
    subprocess.run(["cc", *flags, source, "-I.", "-L.", "-lperftest_c",
                    "-Wl,-rpath,$ORIGIN", "-ldl", "-o", kind], cwd=dest, check=True)


def check_client(dest, side, source):
    client(dest, side, source, "san")
    env = dict(os.environ, ASAN_OPTIONS="detect_leaks=1", UBSAN_OPTIONS="halt_on_error=1")
    loaded = subprocess.check_output([dest / "san"], env=env, text=True).strip()
    assert (dest / run.LIB).samefile(loaded)
    result = subprocess.run(["valgrind", "--leak-check=full", "--show-leak-kinds=all",
                             "--errors-for-leak-kinds=all", "--error-exitcode=9", dest / "time"],
                            check=True, capture_output=True, text=True, env=dict(os.environ, LC_ALL="C"))
    assert (dest / run.LIB).samefile(result.stdout.strip())
    assert "ERROR SUMMARY: 0 errors" in result.stderr
    heap = re.search(r"total heap usage: ([\d,]+) allocs, ([\d,]+) frees, ([\d,]+) bytes", result.stderr)
    assert heap and heap[1] == heap[2]
    return dict(sanitizers="passed", valgrind=heap[0])


def prepare(root, info):
    for side in run.SIDES:
        callbacks = root / "callbacks" / side
        storage = root / "storage" / side
        storage.mkdir(parents=True)
        record = info[side]
        check_sources(side, record["revision"], callbacks)
        for f in ("bindings.h", run.LIB):
            (storage / f).symlink_to(callbacks / f)
        for kind in ("time", "count"):
            client(storage, side, HERE / "driver.c", kind)
        record["checks"] = {
            "storage": check_client(storage, side, HERE / "driver.c"),
            "callbacks": check_client(callbacks, side, compare.HERE / "dispatch.c"),
        }
        record["sha256"]["san"] = run.hashes([callbacks / "san"])["san"]
        record["storage"] = run.hashes(storage / f for f in ("bindings.h", run.LIB, "time", "count", "san"))
        symbols = run.output("nm", callbacks / "time")
        record["callback_addresses"] = {name: hex(int(addr, 16)) for addr, name in
                                        re.findall(r"^(\w+) t (batch|item)$", symbols, re.M)}
    assert info["legacy"]["profiles"] == info["develop"]["profiles"]


def frozen(root, info):
    assert info["fixture"] == run.hashes(INPUTS)
    for side in run.SIDES:
        for group, key in (("storage", "storage"), ("callbacks", "sha256")):
            dest = root / group / side
            hashes = info[side][key]
            assert hashes == run.hashes(dest / name for name in hashes)
            assert (dest / run.LIB).samefile(root / "callbacks" / side / run.LIB)


def stamp(cpus):
    ticks = {}
    for line in Path("/proc/stat").read_text().splitlines():
        key, *values = line.split()
        if key in cpus:
            fields = list(map(int, values[:8]))
            ticks[key] = [sum(fields), fields[3] + fields[4]]
    return dict(utc=time.strftime("%FT%TZ", time.gmtime()), load=os.getloadavg(), ticks=ticks)


def sample(root, info, cpu):
    out = root / "results"
    out.mkdir()
    siblings = Path(f"/sys/devices/system/cpu/cpu{cpu}/topology/thread_siblings")
    mask = int(siblings.read_text().replace(",", ""), 16)
    cpus = [f"cpu{i}" for i in range(mask.bit_length()) if mask & (1 << i)]
    os.sched_setaffinity(0, {cpu})
    info.update(cpu=cpu, windows={})
    for ms in WINDOWS:
        for group, cases in CASES.items():
            run.CASES = cases
            name = f"{group}-{ms}"
            dest = out / name
            dest.mkdir()
            for side in run.SIDES:
                (dest / side).symlink_to(root / group / side, target_is_directory=True)
            frozen(root, info)
            start = stamp(cpus)
            samples, counts = run.measure(dest, info["rounds"], ms)
            info["windows"][name] = dict(start=start, end=stamp(cpus))
            run.summarize(dest, samples, counts)
            frozen(root, info)
            for side in run.SIDES:
                (dest / side).unlink()
            (out / "provenance.json").write_text(json.dumps(info, indent=2) + "\n")


def clean_environment():
    for key in list(os.environ):
        if key.startswith(("CARGO_PROFILE_", "RUSTC_", "CARGO_TARGET_", "CARGO_BUILD_RUST")) or key in (
            "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "LD_PRELOAD", "LD_LIBRARY_PATH", "RUSTC"
        ):
            del os.environ[key]


def build(root, offline):
    root.mkdir(parents=True, exist_ok=True)
    if any(root.iterdir()):
        raise ValueError("use an empty directory")
    lock = root / "develop.lock"
    lock.write_text(lockfile())
    compare.LOCKS["develop"] = lock
    for side, rev in zip(run.SIDES, (run.LEGACY, REV)):
        dest = root / "callbacks" / side
        record = compare.build(dest, side, rev, offline)
        (dest / "info.json").write_text(json.dumps(record))


def measure(root, cpu):
    info = dict(fixture=run.hashes(INPUTS), lock=run.hashes([root / "develop.lock"]), rounds=16,
                rustc=run.output("rustc", "-vV"), cargo=run.output("cargo", "-V"),
                cc=run.output("cc", "--version").splitlines()[0], flags=run.FLAGS,
                valgrind=run.output("valgrind", "--version"), sanitizers=SAN,
                kernel=platform.release(), glibc=platform.libc_ver(), python=platform.python_version(),
                model=run.output("grep", "-m1", "model name", "/proc/cpuinfo").split(": ")[1])
    for side, rev in zip(run.SIDES, (run.LEGACY, REV)):
        dest = root / "callbacks" / side
        info[side] = json.loads((dest / "info.json").read_text())
        assert info[side]["revision"] == rev
        assert info[side]["sha256"] == run.hashes(dest / f for f in info[side]["sha256"])
        assert (dest / "source/Cargo.lock").read_text() == (
            lockfile() if side == "develop" else compare.LOCKS[side].read_text())
    prepare(root, info)
    sample(root, info, cpu)


def diagnostics(folder):
    rows = verify.read_rows(folder / "samples.csv", ["op", "n", "label", "round", "slot"])
    for op, n, label in run.CASES:
        case = run.OPS[op], str(n), str(label)
        wall, cpu, off = [], [], []
        for r in range(16):
            slots = [rows[(*case, str(r), str(i))] for i in range(4)]
            wall.append(recheck.paired_change(slots, "wall_ns"))
            cpu.append(recheck.paired_change(slots, "cpu_ns"))
            off.extend(100 * (1 - int(s["cpu_ns"]) / int(s["wall_ns"])) for s in slots)
        abba, baab = statistics.median(wall[::2]), statistics.median(wall[1::2])
        p90 = statistics.quantiles(off, n=10, method="inclusive")[8]
        print(*case, f"ABBA {abba:+.2f}% BAAB {baab:+.2f}% CPU {statistics.median(cpu):+.2f}% "
              f"off-CPU p90 {p90:.2f}%")


def replay(out):
    info = json.loads((out / "provenance.json").read_text())
    assert info["fixture"] == run.hashes(INPUTS)
    assert info["lock"] == {"develop.lock": hashlib.sha256(lockfile().encode()).hexdigest()}
    assert info["flags"] == run.FLAGS and info["sanitizers"] == SAN
    assert info["legacy"]["profiles"] == info["develop"]["profiles"]
    for side, rev in zip(run.SIDES, (run.LEGACY, REV)):
        record = info[side]
        for name, data in zip(("bindings.h", "bindings.rs"), snapshots(side, rev)):
            assert record["sha256"][name] == hashlib.sha256(data).hexdigest()
        for name in ("bindings.h", run.LIB):
            assert record["storage"][name] == record["sha256"][name]
        assert set(record["callback_addresses"]) == {"item", "batch"}
    for ms in WINDOWS:
        for group, cases in CASES.items():
            run.CASES = cases
            name = f"{group}-{ms}"
            folder = out / name
            clock = info["windows"][name]
            print(name, clock["start"]["utc"], clock["end"]["utc"])
            checksum = verify.storage_sum if group == "storage" else compare.checksum
            verify.verify_grid(folder, info, REV, run.CASES, run.OPS, checksum)
            assert (folder / "counts.csv").read_bytes() == (
                out / f"{group}-{WINDOWS[0]}" / "counts.csv").read_bytes()
            diagnostics(folder)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--build", type=Path, help="empty directory for both release builds")
    mode.add_argument("--measure", type=Path, help="use both builds from --build")
    parser.add_argument("--cpu", type=int)
    parser.add_argument("--offline", action="store_true")
    args = parser.parse_args()
    base = HERE
    if args.build:
        clean_environment()
        build(args.build.resolve(), args.offline)
        sys.exit(0)
    if args.measure:
        clean_environment()
        base = args.measure.resolve()
        if args.cpu not in os.sched_getaffinity(0):
            parser.error("select an available --cpu")
        measure(base, args.cpu)
    replay(base / "results")
