"""Check archived schedules, host exclusions, preflights and raw batch medians."""
import csv
from pathlib import Path
from statistics import median
import sys

from compare import CASES, HERE, LIB, NAMES, WRITE_HEADER, measure, quiet
from summarize import read, summarize


def read_writes(path, late):
    groups = {}
    with path.open() as f:
        rows = csv.reader(f)
        assert next(rows) == WRITE_HEADER
        for series, r, pos, side in measure.schedule():
            for case in CASES:
                row = next(rows)
                assert row[:5] == [str(series), str(r), str(pos), side, case]
                values = list(map(int, row[5:]))
                assert len(values) == 9 and min(values) > 0
                time = median(values[2:] if late else values) / 16000
                rounds = groups.setdefault((case, series), {})
                rounds.setdefault(r, []).append((side, time))
        assert next(rows, None) is None
    return groups


def attempts(root):
    found = set()
    for name in NAMES:
        n = 1
        while True:
            dest = root / f"{name}-{n}"
            found.add(dest)
            accepted = quiet(dest / "load.csv")
            yield dest, accepted
            if accepted:
                break
            n += 1
    assert set(root.glob("[AB]-*-*")) == found


def check_loads(dest):
    root = dest.parent if (dest.parent / "sha256.txt").is_file() else dest.parent.parent
    manifest = (root / "sha256.txt").read_text().splitlines()
    hashes = {name: digest for digest, name in (line.split() for line in manifest)}
    for file in ("bench.jar", "writes.jar", "Cargo.lock", "dependencies.txt"):
        assert hashes["B/" + file] == hashes["D/" + file]
    assert len({hashes[f"{build}/{LIB}"] for build in "ABD"}) == 3
    with (dest / "loaded.csv").open() as f:
        rows = csv.reader(f)
        assert next(rows) == ["build", "loads", "sha256"]
        for side in (dest.name[0], "D"):
            assert next(rows) == [side, "65", hashes[f"{side}/{LIB}"]]
        assert next(rows, None) is None


def host(dest, accepted):
    check_loads(dest)
    with (dest / "idle.csv").open() as f:
        header, values = csv.reader(f)
        assert header == ["cpu", "cpu0", "cpu4"] and len(values) == 3
        assert all(.8 <= float(v) <= 1 for v in values)
    with (dest / "load.csv").open() as f:
        rows = list(csv.DictReader(f))
    loads = [float(row["load1"]) for row in rows]
    busy = sum(int(row["compilers"]) > 0 or int(row["java"]) > 1 for row in rows)
    first, last = rows[0], rows[-1]
    path = f"results/{dest.name}"
    preflight = " / ".join(f"{float(v):.1%}" for v in values)
    cells = [f"[{dest.name}]({path}/load.csv)", "use" if accepted else "exclude",
             f"[{preflight}]({path}/idle.csv)", f"{first['utc']}–{last['utc']}",
             str(len(rows)), str(busy), f"{min(loads):.2f} / {median(loads):.2f} / {max(loads):.2f}"]
    for cpu in ("cpu4", "cpu0"):
        idle, total = (int(last[key]) - int(first[key]) for key in (cpu + "_idle", cpu + "_total"))
        assert 0 <= idle <= total and total > 0
        cells.append(f"{idle / total:.2%}")
    cells.append(f"[130]({path}/loaded.csv)")
    print("| " + " | ".join(cells) + " |")


def report(dest, accepted, late):
    base, mode, n = dest.name.split("-")
    label = "develop" if base == "B" else "0.5.1"
    window = "3–9" if late else "1–9"
    file = {"slice": "slice.csv", "mixed": "results.csv", "writes": "writes.csv"}[mode]
    state = "" if accepted else " (excluded)"
    print(f"\n## [{label} to trial, {mode} {n}](results/{dest.name}/{file}){state} · batches {window}\n")
    if mode == "writes":
        groups = read_writes(dest / file, late)
        ops = ("take", "read")
    else:
        isolated = "slice" if mode == "slice" else None
        groups = read(dest / file, late, isolated)
        ops = measure.workload(isolated)[0]
    print("| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | "
          "A repeat % | B repeat % | Result |")
    print("| --- |" + " ---: |" * 8 + " --- |")
    for op in ops:
        for tag in ("null", "text"):
            case = f"{op}-{tag}"
            results = [summarize(case, n, groups[case, n], False) for n in (1, 2)]
            first, second = results
            verdict = first[0] if first[0] == second[0] != "?" else "unresolved"
            for _, cells in results:
                print("| " + " | ".join([*cells, verdict]) + " |")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "results"
    runs = list(attempts(root))
    print("# Kotlin storage with label-first Clone\n")
    print("A is the named baseline. B is the trial. Positive changes mean slower calls.")
    print("In writes, read means storagePutByRead. Excluded runs have no bearing on the conclusions.\n")
    print("## Host activity\n")
    print("| Attempt | Decision | Preflight idle, host / 0 / 4 | UTC | Samples | Busy | Load, min / median / max | CPU 4 idle | CPU 0 idle | Loads |")
    print("| --- | --- | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |")
    for dest, accepted in runs:
        host(dest, accepted)
    for dest, accepted in sorted(runs, key=lambda pair: not pair[1]):
        for late in (False, True):
            report(dest, accepted, late)
