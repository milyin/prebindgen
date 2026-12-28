"""Rebuild two in-place upgrades, add heap callers and sample both clients."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import re
import sys
import time

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import build
from build import PINS, diagnostics, measure, run, write
from study import collect, frozen

LENGTHS = (106, 119)
CLIENTS = ("heap", "control")
SOURCES = [Path(__file__), HERE / "heap.c"]


def load(file):
    return json.loads(file.read_text())


def rebuild(root):
    root.mkdir()
    assert "01f6ddf75" in run.output("rustc", "-V") and "083ac5135" in run.output("cargo", "-V")
    lock = root / "develop.lock"
    lock.write_text(measure.lockfile())
    measure.compare.LOCKS["develop"] = lock
    with ThreadPoolExecutor(2) as pool:
        list(pool.map(lambda n: build.build(root, n, True), LENGTHS))


def heap_loops(file, side):
    # GCC inlines run twice into main. Exclude warmup, prior contents and verification.
    entry = diagnostics.ENTRY[side]
    code = list(diagnostics.instructions(file, "main"))
    loops = []
    for i, (pc, raw, asm) in enumerate(code):
        if not asm.endswith(f"<{entry}>") or not code[i+2][2].startswith("jne"):
            continue
        loop = code[i-4:i+3]
        if loop[-1][2].split()[1] != f"{loop[0][0]:x}":
            continue
        assert raw[:2] == b"\xff\x15"
        slot = diagnostics.reference(asm)
        assert re.search(rf"^0*{slot:x}\s+\w+\s+R_X86_64_GLOB_DAT\s+\w+\s+{entry} ",
                         run.output("readelf", "-Wr", file), re.M)
        raw[-4:] = bytes(4)
        loops.append(dict(call=hex(pc), slot=hex(slot), loop=b"".join(row[1] for row in loop).hex()))
    calibration, timed = loops
    return dict(calibration=calibration, timed=timed, caller_text=diagnostics.text_hash(file))


def prepare(root, n):
    src = root / str(n)
    info = load(src / "build.json")
    frozen(src, info)
    assert info["trace"] == run.hashes([src / "trace.json"])
    trace = load(src / "trace.json")
    heap = src / "heap"
    info["experiment"] = run.hashes(SOURCES)
    os.environ.update(ASAN_OPTIONS="detect_leaks=1", UBSAN_OPTIONS="halt_on_error=1")
    for side in PINS:
        dest = heap / "public" / side
        dest.mkdir(parents=True, exist_ok=True)
        for name in ("bindings.h", "bindings.rs", run.LIB):
            original = src / "public" / side / name
            if not (dest / name).exists():
                (dest / name).symlink_to(original)
            assert original.samefile(dest / name)
        for kind in ("time", "count", "san"):
            measure.client(dest, side, HERE / "heap.c", kind)
            assert (dest / run.LIB).samefile(run.output(dest / kind))
        info[side]["sha256"] = run.hashes(dest.iterdir())
        info[side]["checks"] = ["heap", "count", "ASan+UBSan+leaks"]
        trace[side]["heap"] = heap_loops(dest / "time", side)
    out = root / "results" / str(n)
    out.mkdir(parents=True, exist_ok=True)
    write(out / "trace.json", trace)
    info["combined_trace"] = run.hashes([out / "trace.json"])
    write(heap / "build.json", info)


def wait_quiet(cpu):
    topology = Path(f"/sys/devices/system/cpu/cpu{cpu}/topology/thread_siblings_list")
    cpus = ["cpu" + i for i in topology.read_text().strip().split(",")]
    while True:
        before = measure.stamp(cpus)["ticks"]
        time.sleep(5)
        after = measure.stamp(cpus)["ticks"]
        if all(after[c][1] - before[c][1] > 0.9 * (after[c][0] - before[c][0]) for c in cpus):
            return


def sample(root, cpu, series):
    for _ in range(series):
        for n in LENGTHS:
            src = root / str(n)
            heap = src / "heap"
            out = root / "results" / str(n)
            info = load(heap / "build.json")
            assert info["experiment"] == run.hashes(SOURCES)
            assert info["combined_trace"] == run.hashes([out / "trace.json"])
            for side in PINS:
                assert (src / "public" / side / run.LIB).samefile(heap / "public" / side / run.LIB)
            for name, folder in zip(CLIENTS, (heap, src)):
                print(n, name, flush=True)
                (folder / "results").mkdir(exist_ok=True)
                dest = folder / "results/normal"
                (out / name).mkdir(exist_ok=True)
                if not dest.exists():
                    dest.symlink_to(out / name)
                assert dest.samefile(out / name)
                wait_quiet(cpu)
                collect(folder, "normal", cpu)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=("build", "prepare", "sample"))
    parser.add_argument("root", type=Path)
    parser.add_argument("--cpu", type=int, default=3)
    parser.add_argument("--series", type=int, default=2)
    args = parser.parse_args()
    root = args.root.resolve()
    measure.clean_environment()
    if args.step == "build":
        rebuild(root)
    elif args.step == "prepare":
        if (root / "results").exists() and list((root / "results").glob("*/*/provenance.json")):
            parser.error("keep frozen clients after sampling")
        for n in LENGTHS:
            prepare(root, n)
    else:
        sample(root, args.cpu, args.series)
