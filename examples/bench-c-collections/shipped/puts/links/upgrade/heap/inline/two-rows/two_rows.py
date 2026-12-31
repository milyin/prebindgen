"""Prepare and sample the original and two-row weighted batch subscribers."""
import argparse
import csv
from itertools import product
import os
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
QUERY = HERE.parent / "query"
sys.path.insert(0, str(QUERY))
from clients import (BATCHES, FILES, LENGTHS, PINS, batches, load, measure, preflight, quiet,
                     run, schedule as query_schedule, study, write)

ORIGINAL = measure.compare.HERE / "dispatch.c"
INPUTS = [*FILES, *[HERE / name for name in ("two_rows.py", "two_rows.inc", "prefixes.c")]]
PAIRS = {
    "legacy-loop": ("legacy-original", "legacy-trial"),
    "develop-loop": ("develop-original", "develop-trial"),
    "trial-upgrade": ("legacy-trial", "develop-trial"),
    "caller-upgrade": ("legacy-original", "develop-trial"),
}
CLIENTS = tuple(f"{side}-{variant}" for side, variant in product(PINS, ("original", "trial")))
ONE_ROW = "    for (size_t i = 0; i < len; ++i) c->sum += (i + 1) * read_row(&rows[i]);"
PREFIX_RESULT = "21 deliveries, every prefix matched, one context drop"
ZERO_COUNTS = ", zero dispatch allocations"


def source(trial, prefixes=False):
    original = ORIGINAL.read_text()
    assert original.count(ONE_ROW) == 1
    if not trial and not prefixes:
        return original
    loop = (HERE / "two_rows.inc").read_text().rstrip() if trial else """\
    for (size_t i = 0; i < len; ++i) {
        c->sum += (i + 1) * read_row(&rows[i]);
        OBSERVE(c->sum);
    }"""
    if not prefixes:
        loop = re.sub(r"^ +OBSERVE\(c->sum\);\n", "", loop, flags=re.M)
        return original.replace(ONE_ROW, loop)
    assert original.endswith('    finish(&c);\n}\n')
    original = original[:-2] + '    return 0;\n}\n'
    return ('#define main benchmark_main\n#define OBSERVE(sum) observe(sum)\n' +
            original.replace("#include <time.h>", "#include <time.h>\n#include <string.h>\n"
                             "static void observe(uint64_t);").replace(ONE_ROW, loop) +
            '\n#undef main\n' + (HERE / "prefixes.c").read_text())


def path(root, n, name):
    side, variant = name.split("-")
    return root / str(n) / side if variant == "original" else root / str(n) / "trial" / side


def callback(binary, side):
    entry = ("labelled_" if side == "develop" else "") + "storage_callback_vec"
    assert re.search(rf"call\s+\*.*<{entry}>", run.output("objdump", "-d", binary))
    return batches.instructions(binary, "batch")


def prepare(root, n):
    src = root / str(n)
    out = root / "two-rows" / str(n)
    out.mkdir(parents=True)
    # clients.py prepared and checked the four ordinary clients on the frozen builds.
    query = load(root / "results" / str(n) / "links.json")
    info = {key: query[key] for key in ("cache", "jobs", "rustc", "cargo", "flags", "san", "cc",
                                        "ld", "kernel", "libc", "python", "model", "lock")}
    info.update(inputs=run.hashes(INPUTS), builds={}, clients={})
    for side in PINS:
        record = query[side]
        info["builds"][side] = {key: record[key] for key in ("revision", "source_root", "cargo",
                                                            "profiles", "linker", "sha256", "linked")}
        if side == "develop":
            info["builds"][side]["generated"] = record["generated"]
    os.environ.update(ASAN_OPTIONS="detect_leaks=1", UBSAN_OPTIONS="halt_on_error=1")
    for name in CLIENTS:
        side, variant = name.split("-")
        original = src / side
        dest = path(root, n, name)
        if variant == "trial":
            dest.mkdir(parents=True)
            for entry in batches.SHARED:
                (dest / entry).symlink_to(original / entry)
            client = dest / "dispatch.c"
            client.write_text(source(trial=True))
            for kind in ("time", "count", "san"):
                measure.client(dest, side, client, kind)
                assert (original / run.LIB).samefile(run.output(dest / kind))
        prefix = dest / "prefixes.c"
        prefix.write_text(source(trial=variant == "trial", prefixes=True))
        record = info["clients"][name] = dict(batch=callback(dest / "time", side), hashes={}, checks={})
        # The compiler helper names each executable after its mode.
        # A separate directory keeps the observer out of the measured executable.
        check = dest / "prefix-check"
        check.mkdir()
        (check / run.LIB).symlink_to(original / run.LIB)
        (check / "bindings.h").symlink_to(original / "bindings.h")
        for kind in ("time", "san", "count"):
            measure.client(check, side, prefix, kind)
            loaded, result = run.output(check / kind).splitlines()
            assert (original / run.LIB).samefile(loaded)
            assert result == PREFIX_RESULT + (ZERO_COUNTS if kind == "count" else "")
            record["checks"][kind] = dict(result=result, sha256=run.hashes([check / kind])[kind])
        record["hashes"] = run.hashes(dest / k for k in ("time", "count", *batches.SHARED))
        record["prefix_source"] = run.hashes([prefix])[prefix.name]
        if variant == "trial":
            record["trial_source"] = run.hashes([client])[client.name]
    write(out / "links.json", info)


def frozen(root, n, info):
    assert info["inputs"] == run.hashes(INPUTS)
    for name, record in info["clients"].items():
        dest = path(root, n, name)
        side = name.split("-")[0]
        assert (dest / run.LIB).samefile(root / str(n) / side / run.LIB)
        assert record["hashes"] == run.hashes(dest / k for k in record["hashes"])


def schedule(pair):
    for case, (round_, slot, label, side, offset, entry) in query_schedule("weighted"):
        yield case, (round_, slot, label, pair[tuple(PINS).index(side)], offset, entry)


def counts(pair):
    return product(BATCHES, pair, range(2))


def attempt(root, n, pair, dest, cpus):
    dest.mkdir()
    with (dest / "counts.csv").open("x") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(study.COUNTS)
        for case, name, repeat in counts(pair):
            values = run.execute(path(root, n, name), "count", case)
            assert values == (0, 0, 0, 0)
            writer.writerow([*case[1:], name, repeat, *values])
    with (dest / "samples.csv").open("x") as f, (dest / "host.csv").open("x") as host:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(study.HEADER)
        monitor = csv.writer(host, lineterminator="\n")
        monitor.writerow(["utc", "load1", "load5", "load15", *(k for c in cpus for k in (c, c + "_idle"))])

        def log():
            stamp = measure.stamp(cpus)
            monitor.writerow([stamp["utc"], *stamp["load"], *(v for c in cpus for v in stamp["ticks"][c])])
            host.flush()
            f.flush()

        for case, fields in schedule(pair):
            _, slot, _, name, _, entry = fields
            if slot == 0:
                log()
            writer.writerow([*fields, *run.execute(path(root, n, name), entry, case, 100)])
        log()


def sample(root, cpu):
    os.sched_setaffinity(0, {cpu})
    topology = Path(f"/sys/devices/system/cpu/cpu{cpu}/topology/thread_siblings_list")
    cpus = ["cpu" + i for i in topology.read_text().strip().split(",")]
    assert len(cpus) == 2 and f"cpu{cpu}" in cpus
    for goal, n, name in product((1, 2), LENGTHS, PAIRS):
        folder = root / "two-rows" / str(n)
        group = folder / name
        group.mkdir(exist_ok=True)
        meta = group / "provenance.json"
        data = dict(cpu=cpu, rounds=16, ms=100, links=run.hashes([folder / "links.json"]))
        windows = []
        if meta.exists():
            previous = load(meta)
            windows = previous.pop("windows")
            assert previous == data
            for i, window in enumerate(windows, 1):
                assert window["sha256"] == run.hashes((group / str(i)).iterdir())
        info = load(folder / "links.json")
        while sum(quiet(group / str(i + 1), cpu) for i in range(len(windows))) < goal:
            dest = group / str(len(windows) + 1)
            frozen(root, n, info)
            before, after = preflight(cpus)
            print(n, name, dest.name, after["utc"], flush=True)
            attempt(root, n, PAIRS[name], dest, cpus)
            frozen(root, n, info)
            windows.append(dict(before=before, after=after, sha256=run.hashes(dest.iterdir())))
            write(meta, dict(data, windows=windows))


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    measure.clean_environment()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=("prepare", "sample"))
    parser.add_argument("--cpu", type=int, default=3)
    args = parser.parse_args()
    root = Path(os.environ["ROOT"]).resolve() / "run"
    if args.step == "prepare":
        for n in LENGTHS:
            prepare(root, n)
    else:
        sample(root, args.cpu)
