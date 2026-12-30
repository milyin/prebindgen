"""Check the frozen releases and run the existing three-way C schedule."""
from contextlib import redirect_stdout
import csv
from io import StringIO
import os
from pathlib import Path
import platform
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
MATCHED = HERE.parent / "inline-c"
sys.path[:0] = [str(MATCHED), str(HERE.parent / "hint")]
import entries
from campaign_c import LENGTHS, candidate, load, measure, reads, run, write
from controls import busy, eligible
import recover

PINS = reads.PINS
recover.PINS = PINS
GROUPS = {"batch": (4,), "writes": (7, 8), "slots": (9, 10)}
SOURCES = {"batch": measure.HERE / "reads/reads.c", "writes": measure.HERE / "slots/slots.c",
           "slots": measure.HERE / "slots/cleanup/reads.c"}
HELPER = run.ROOT / "examples/perftest-c/c/retire_labelled.h"
LAYOUT = MATCHED / "layout.c"
COUNTER = MATCHED / "write_count.c"
SCRIPT = HERE / "calls.gdb"
FILES = (*reads.series.ARTIFACTS, "san_count")
INPUTS = [Path(__file__), Path(entries.__file__), MATCHED / "campaign_c.py",
          Path(reads.__file__), Path(reads.series.__file__), HERE.parents[1] / "controls.py",
          SCRIPT, LAYOUT, COUNTER, HELPER]
SHARED = ("bindings.h", "bindings.rs", run.LIB)


def cases(group):
    """Set the workload for the shared three-way scheduler and counter."""
    recover.CASES = [(op, 16 if op == 4 else 1, label)
                     for op in GROUPS[group] for label in (0, 1)]
    return recover.CASES


def arguments(side, case):
    op, n, label = case
    if op == 9:
        return 0, n, label  # live
    if op == 10:
        return (1 if side == "legacy" else 2), n, label
    return case


def slot_source():
    original = SOURCES["slots"].read_text()
    guard = "if (p->label) drop(p);"
    assert original.count(guard) == 1
    edited = original.replace('#include "bindings.h"', '#include "retire_labelled.h"')
    return edited.replace(guard, "retire_labelled_row(p);")


def source(group, side, dest):
    if group != "slots" or side == "legacy":
        return SOURCES[group]
    # Match slots/cleanup/retire/compare_reads.py, on BOTH modern releases.
    header = subprocess.check_output(["git", "show", f"{PINS[side]}:{HELPER.relative_to(run.ROOT)}"],
                                     cwd=run.ROOT)
    assert header == HELPER.read_bytes()
    (dest / "labelled.h").symlink_to("bindings.h")
    (dest / HELPER.name).write_bytes(header)
    (dest / "reads.c").write_text(slot_source())
    return Path("reads.c")


def inspect(lib, side, out):
    if side != "legacy":
        with redirect_stdout(StringIO()) as listing:
            code = entries.inspect(lib)
        entries.check(code, "B" if side == "develop" else "D", "c")
        (out / f"{side}.txt").write_text(listing.getvalue())
    symbols = {}
    for line in entries.output("nm", "-SC", lib):
        fields = line.split(maxsplit=3)
        if len(fields) != 4 or fields[2] not in ("T", "t"):
            continue
        name = fields[3]
        key = entries.label(name)
        if side == "legacy" and name.startswith("perftest_flat::storage_"):
            key = "rust." + name.split("::storage_")[1]
        elif side == "legacy" and name.startswith("storage_"):
            key = "c." + name.removeprefix("storage_")
        elif name in ("payload_drop", "string_drop", "perftest_free", "labelled_drop_payload",
                      "labelled_batch_view", "labelled_drop_batch"):
            key = name
        if key:
            assert key not in symbols, key
            symbols[key] = [format(int(fields[0], 16), "x"), int(fields[1], 16)]
    return symbols


def trace(dest, side, case, symbols):
    op = case[0]
    name = run.OPS[op].removeprefix("storage_")
    watch = ["rust." + name] if op != 4 or side == "legacy" else ["Vec.clone"]
    if op == 8:
        watch.append("rust.put_by_read")
    watch.append("String.clone")
    if op == 4:
        watch += (["Vec.clone", "payload_drop", "perftest_free"] if side == "legacy"
                  else ["labelled_batch_view", "labelled_drop_batch", "labelled_drop_payload"])
    if op in (9, 10):
        watch += ["string_drop", "payload_drop"] if side == "legacy" else ["labelled_drop_payload"]
    env = dict(os.environ, ENTRY=symbols["c." + name][0], SKIP=str(2 if op == 7 else 1),
               WATCH=" ".join(symbols[k][0] for k in watch))
    args = [*arguments(side, case), 1]
    result = subprocess.check_output(
        ["gdb", "-nx", "-iex", "set auto-load off", "-batch", "-x", SCRIPT,
         "--args", dest / "time", *map(str, args)], text=True, env=env)
    hits = [line.split()[1] for line in result.splitlines() if line.startswith("hit ")]
    assert hits and hits[0] == env["ENTRY"]
    return hits


def clients(src, side, symbols):
    flags = [*run.FLAGS, "-I."]
    if side == "legacy":
        flags.append("-DLEGACY")
    record = {}
    for group in GROUPS:
        dest = src / group / side
        dest.mkdir(parents=True, exist_ok=True)
        for file in SHARED:
            (dest / file).symlink_to(src / side / file)
        path = source(group, side, dest)
        if group == "batch":
            subprocess.run(["cc", *flags, LAYOUT, "-o", "layout"], cwd=dest, check=True)
            record["probe"] = run.hashes([dest / "layout"])
            record["layout"] = list(map(int, run.output(dest / "layout").split()))
        for kind in ("time", "count", "san"):
            measure.client(dest, side, path, kind)
            assert (src / side / run.LIB).samefile(run.output(dest / kind))
        subprocess.run(["cc", *flags, *measure.SAN, "-DCOUNT", COUNTER, path, "-L.",
                        "-lperftest_c", "-Wl,-rpath,$ORIGIN", "-ldl", "-o", "san_count"],
                       cwd=dest, check=True)
        group_cases = cases(group)
        record[group] = dict(
            sha256=run.hashes(dest / name for name in FILES),
            source=run.hashes([dest / path]),
            checks=["optimized", "count", "ASan+UBSan+leaks"],
            sanitized=[run.execute(dest, "san_count", arguments(side, c)) for c in group_cases],
            optimized=[run.execute(dest, "count", arguments(side, c)) for c in group_cases],
            hits=[trace(dest, side, c, symbols) for c in group_cases])
    return record


def prepare(root, n):
    src = root / str(n)
    out = root / "archive" / str(n)
    out.mkdir(parents=True)
    info = load(root / "environment.json")
    assert info["inputs"] == run.hashes(reads.BUILD_INPUTS)
    assert (root / "develop.lock").read_text() == reads.lockfile()
    assert candidate(root) == PINS["trial"]
    info.update(sources={k: run.hashes([v]) for k, v in SOURCES.items()},
                lock=run.hashes([root / "develop.lock"]), fixture=run.hashes(INPUTS),
                flags=run.FLAGS, san=measure.SAN, cc=run.output("cc", "--version").splitlines()[0],
                ld=run.output("ld", "-v"), gdb=run.output("gdb", "-v").splitlines()[0],
                kernel=platform.release(), libc=platform.libc_ver(), python=platform.python_version(),
                model=run.output("grep", "-m1", "model name", "/proc/cpuinfo").split(": ")[1])
    os.environ.update(ASAN_OPTIONS="detect_leaks=1", UBSAN_OPTIONS="halt_on_error=1")
    for side, pin in PINS.items():
        print(n, side, flush=True)
        original = src / side
        record = info[side] = load(original / "info.json")
        assert record["revision"] == pin and record["source_root"]["bytes"] == n
        assert record["sha256"] == run.hashes(original / name for name in record["sha256"])
        measure.check_sources(side, pin, original)
        lib = original / run.LIB
        assert "LLD 21.1.8" in run.output("readelf", "-p", ".comment", lib)
        record["linker"] = "LLD 21.1.8"
        record["symbols"] = inspect(lib, side, out)
        record.update(clients(src, side, record["symbols"]))
    info["listings"] = run.hashes(out.glob("*.txt"))
    write(out / "links.json", info)


def preflight(cpu):
    topology = Path(f"/sys/devices/system/cpu/cpu{cpu}/topology/thread_siblings_list")
    cpus = ["cpu" + i for i in topology.read_text().strip().split(",")]
    assert len(cpus) == 2 and f"cpu{cpu}" in cpus
    checks = []
    while True:
        start = measure.stamp(cpus)
        time.sleep(5)
        checks.append(dict(start=start, end=measure.stamp(cpus)))
        if all(busy(checks[-1], c) < 10 for c in cpus):
            return checks


def sample_group(root, n, group, goal, cpu):
    src = root / str(n) / group
    links = root / "archive" / str(n) / "links.json"
    info = load(links)
    out = links.parent / group
    out.mkdir(exist_ok=True)
    metadata = out / "provenance.json"
    artifacts = {s: info[s][group]["sha256"] for s in PINS}
    meta = dict(cpu=cpu, links=run.hashes([links]), ms=recover.MS, rounds=recover.ROUNDS,
                group=group, artifacts=artifacts)
    windows = []
    if metadata.exists():
        previous = load(metadata)
        windows = previous.pop("windows")
        assert previous == meta

    def frozen():
        assert info["inputs"] == run.hashes(reads.BUILD_INPUTS)
        assert info["sources"][group] == run.hashes([SOURCES[group]])
        assert info["fixture"] == run.hashes(INPUTS) and meta["links"] == run.hashes([links])
        for side in PINS:
            assert artifacts[side] == run.hashes(src / side / name for name in FILES)
            assert (src / side / run.LIB).samefile(src.parent / side / run.LIB)

    cases(group)
    while sum(eligible(dict(w, cpu=cpu)) for w in windows) < goal:
        frozen()
        folder = out / str(len(windows) + 1)
        print(n, group, "attempt", folder.name, flush=True)
        checks = preflight(cpu)
        folder.mkdir()
        with (folder / "counts.csv").open("x") as f:
            writer = csv.writer(f, lineterminator="\n")
            writer.writerow("op,n,label,side,repeat,alloc,realloc,bytes,free".split(","))
            for case, side, repeat in recover.counts():
                result = run.execute(src / side, "count", arguments(side, case))
                writer.writerow([*recover.key(case), side, repeat, *result])
        cpus = checks[-1]["end"]["ticks"].keys()
        start = measure.stamp(cpus)
        with (folder / "samples.csv").open("x") as f:
            writer = csv.writer(f, lineterminator="\n")
            writer.writerow("op,n,label,round,slot,side,calls,wall_ns,cpu_ns,sum".split(","))
            for case, r, slot, side in recover.schedule():
                data = run.execute(src / side, "time", arguments(side, case), recover.MS)
                writer.writerow([*recover.key(case), r, slot, side, *data])
        end = measure.stamp(cpus)
        frozen()
        windows.append(dict(preflight=checks, start=start, end=end, sha256=run.hashes(folder.iterdir())))
        write(metadata, dict(meta, windows=windows))
        print(end["utc"], "quiet" if eligible(dict(windows[-1], cpu=cpu)) else "excluded", flush=True)


def sample(root, cpu):
    os.sched_setaffinity(0, {cpu})
    for group in GROUPS:
        for goal in (1, 2):
            for n in LENGTHS:
                sample_group(root, n, group, goal, cpu)
