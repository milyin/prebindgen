"""Build and check one matched pair, then collect normal or diagnostic series."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import csv
from itertools import product
import json
import os
from pathlib import Path
import platform
import random
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "slots/recovery"))
import recover
from recover import measure, run

measure.REV = "2d3c591fdfcca05bdeabc19e064c27f67738f98f"
PINS = dict(zip(run.SIDES, (run.LEGACY, measure.REV)))
DRIVER = measure.HERE / "driver.c"
MIXED = HERE.parent / "placement/mixed.c"
INPUTS = [*measure.INPUTS, Path(recover.__file__), Path(__file__), MIXED,
          run.ROOT / "examples/perftest-c/c/owned_storage.h"]
HEADER = "round,slot,label,side,offset,entry,calls,wall_ns,cpu_ns,sum".split(",")
COUNTS = "n,label,side,repeat,alloc,realloc,bytes,free".split(",")
CASES = [(3, 16, 0), (3, 16, 1)]


def check(dest, side):
    for kind in ("time", "count", "san"):
        measure.client(dest, side, DRIVER, kind)
        assert (dest / run.LIB).samefile(run.output(dest / kind))
    if side == "develop":
        (dest / "labelled.h").symlink_to("bindings.h")
        for name, extra in (("mixed", []), ("mixed-san", measure.SAN)):
            subprocess.run(["cc", *run.FLAGS, *extra, MIXED, "-I.", "-I",
                            run.ROOT / "examples/perftest-c/c", "-L.", "-lperftest_c",
                            "-Wl,-rpath,$ORIGIN", "-o", name], cwd=dest, check=True)
            subprocess.run([dest / name], check=True)


def short_build(root, offline):
    # Use the same builder without the intermediate "callbacks" directory.
    root.mkdir()
    lock = root / "develop.lock"
    lock.write_text(measure.lockfile())
    measure.compare.LOCKS["develop"] = lock

    def build(side):
        dest = root / side
        record = measure.compare.build(dest, side, PINS[side], offline)
        (dest / "info.json").write_text(json.dumps(record))

    with ThreadPoolExecutor(2) as pool:
        list(pool.map(build, PINS))


def build_dir(root, side):
    return root / "callbacks" / side if (root / "callbacks").exists() else root / side


def prepare(root):
    os.environ.update(ASAN_OPTIONS="detect_leaks=1", UBSAN_OPTIONS="halt_on_error=1")
    info = dict(inputs=run.hashes(INPUTS), lock=run.hashes([root / "develop.lock"]),
                rustc=run.output("rustc", "-vV"), cargo=run.output("cargo", "-V"),
                jobs=os.environ.get("CARGO_BUILD_JOBS"), flags=run.FLAGS, san=measure.SAN,
                cc=run.output("cc", "--version").splitlines()[0],
                ld=run.output("ld", "-v"), kernel=platform.release(), libc=platform.libc_ver(),
                python=platform.python_version(),
                model=run.output("grep", "-m1", "model name", "/proc/cpuinfo").split(": ")[1])
    for side, rev in PINS.items():
        src = build_dir(root, side)
        record = json.loads((src / "info.json").read_text())
        assert record["revision"] == rev
        built = record.pop("sha256")
        assert run.hashes(src / f for f in built) == built
        measure.check_sources(side, rev, src)
        dest = root / "public" / side
        dest.mkdir(parents=True)
        for name in ("bindings.h", "bindings.rs", run.LIB):
            (dest / name).symlink_to(src / name)
        check(dest, side)
        comment = run.output("readelf", "-p", ".comment", dest / run.LIB)
        record["linker"] = "LLD 21.1.8" if "LLD 21.1.8" in comment else info["ld"]
        source = (src / "source").resolve()
        record["source_bytes"] = len(os.fsencode(source))
        record["cache_bytes"] = len(os.fsencode(Path(os.environ.get("CARGO_HOME", "~/.cargo")).expanduser().resolve()))
        record["rodata"] = int(re.search(r"\.rodata\s+PROGBITS\s+\w+\s+\w+\s+(\w+)",
                                         run.output("readelf", "-SW", dest / run.LIB))[1], 16)
        for kind in ("time", "count"):
            assert (src / run.LIB).samefile(run.output(src / kind))
        record["checks"] = ["driver", "count", "ASan+UBSan+leaks", "callbacks"]
        if side == "develop":
            record["checks"] += ["mixed", "mixed-san"]
        record["sha256"] = run.hashes(dest.iterdir())
        info[side] = record
    assert info["legacy"]["profiles"] == info["develop"]["profiles"]
    (root / "build.json").write_text(json.dumps(info, indent=2) + "\n")


def counts():
    return product(((3, 0, 0), *CASES), run.SIDES, range(2))


def schedule(offsets):
    rng = random.Random(989)
    if offsets:
        # Project onto any pair to recover ABBA / BAAB in alternate rounds.
        clients = list(product(run.SIDES, offsets, ("time", "direct")))
    else:
        clients = [(side, "", "time") for side in run.SIDES]
    for r in range(recover.ROUNDS):
        order = clients[::-1] if r % 2 else clients
        for case in CASES[:1] if offsets else rng.sample(CASES, len(CASES)):
            for slot, client in enumerate(order + order[::-1]):
                yield case, (r, slot, case[2], *client)


def frozen(root, info):
    assert info["inputs"] == run.hashes(INPUTS)
    for side in run.SIDES:
        assert info[side]["sha256"] == run.hashes((root / "public" / side).iterdir())
    if "controls" in info:
        for side, offset in product(run.SIDES, info["offsets"]):
            folder = root / "controls" / side / str(offset)
            assert info["controls"][side][str(offset)] == run.hashes(folder.iterdir())


def collect(root, group, cpu):
    os.sched_setaffinity(0, {cpu})
    topology = Path(f"/sys/devices/system/cpu/cpu{cpu}/topology/thread_siblings_list")
    cpus = ["cpu" + i for i in topology.read_text().strip().split(",")]
    out = root / "results" / group
    out.mkdir(parents=True, exist_ok=True)
    metadata = out / "provenance.json"
    info = json.loads((root / "build.json").read_text())
    if group == "probe":
        info.update(json.loads((root / "probe.json").read_text()))
    info.update(cpu=cpu, rounds=recover.ROUNDS, ms=recover.MS)
    windows = []
    if metadata.exists():
        previous = json.loads(metadata.read_text())
        windows = previous.pop("windows")
        assert previous == info
    frozen(root, info)
    dest = out / str(len(windows) + 1)
    dest.mkdir()
    if group == "normal":
        with (dest / "counts.csv").open("x") as f:
            writer = csv.writer(f, lineterminator="\n")
            writer.writerow(COUNTS)
            for case, side, repeat in counts():
                values = run.execute(root / "public" / side, "count", case)
                writer.writerow([*case[1:], side, repeat, *values])
    with (dest / "samples.csv").open("x") as f, (dest / "host.csv").open("x") as host:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(HEADER)
        monitor = csv.writer(host, lineterminator="\n")
        monitor.writerow(["utc", "load1", "load5", "load15",
                          *(k for c in cpus for k in (c, c + "_idle"))])

        def log():
            stamp = measure.stamp(cpus)
            monitor.writerow([stamp["utc"], *stamp["load"],
                              *(v for c in cpus for v in stamp["ticks"][c])])
            host.flush()
            f.flush()

        for case, fields in schedule(info.get("offsets")):
            r, slot, label, side, offset, entry = fields
            if slot == 0:
                log()
                print(group, dest.name, r, label, flush=True)
            folder = root / "public" / side if offset == "" else root / "controls" / side / str(offset)
            writer.writerow([*fields, *run.execute(folder, entry, case, recover.MS)])
        log()
    frozen(root, info)
    windows.append(run.hashes(dest.glob("*.csv")))
    metadata.write_text(json.dumps(dict(info, windows=windows), indent=2) + "\n")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=("short", "build", "prepare", "normal", "probe"))
    parser.add_argument("root", type=Path)
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--cpu", type=int, default=3)
    args = parser.parse_args()
    root = args.root.resolve()
    # The Ubuntu packages may need a private library search path during the build.
    libs = os.environ.get("LD_LIBRARY_PATH")
    measure.clean_environment()
    if libs and args.step in ("short", "build", "prepare"):
        os.environ["LD_LIBRARY_PATH"] = libs
    if args.step == "short":
        short_build(root, args.offline)
    elif args.step == "build":
        measure.build(root, args.offline)
    elif args.step == "prepare":
        prepare(root)
    else:
        collect(root, args.step, args.cpu)
