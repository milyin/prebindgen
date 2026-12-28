"""Check the frozen comparisons and print their linked positions and paired timings."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import re

from build import HERE, LENGTHS, PAIRS, PINS, run
from collect import check_source, pair_info
from matched import matches
import replay
from study import CASES, recover


def load(path):
    return json.loads(path.read_text())


def check_roots(archive):
    builds, traces = {}, {}
    print("\n| Root bytes | A wrapper → writer | B wrapper → writer | Writers mod 64 | .rodata A/B |")
    print("|---:|---|---|---|---|")
    for n in LENGTHS:
        file = archive / f"{n}.json"
        trace = traces[n] = load(file)
        info = load(archive / f"{n}-{n}/provenance.json")
        replay.check_build(info, "pins", trace)
        assert info["builder"] == run.hashes([HERE / "build.py"])
        assert "01f6ddf75" in info["rustc"] and "083ac5135" in info["cargo"]
        assert re.fullmatch("[0-9a-f]{64}", info["cache"]["sha256"])
        assert info["legacy"]["source_root"] == info["develop"]["source_root"]
        for side in PINS:
            record = info[side]
            assert record["source_bytes"] == record["source_root"]["bytes"] == n
            assert record["cache_bytes"] == info["cache"]["bytes"]
            assert re.fullmatch("[0-9a-f]{64}", record["source_root"]["sha256"])
            checks = record["ownership"]
            assert set(checks) == {"time", "san", "count", "ownership.c", "bindings.h", run.LIB}
            assert checks["ownership.c"] == sha256(check_source().encode()).hexdigest()
            for name in ("bindings.h", run.LIB):
                assert checks[name] == record["sha256"][name]
            assert trace[side]["source_occurrences"] > 0
            baseline = traces[LENGTHS[0]][side]
            assert trace[side]["caller_text"] == baseline["caller_text"]
            first = baseline["normal"]
            current = trace[side]["normal"]
            assert current["normalized"] == first["normalized"] == current["common"]
            assert current["targets"] == first["targets"]
            for key in ("caller", "success"):
                assert current["paths"]["time"][key] == first["paths"]["time"][key]
        builds[n] = {k: v for k, v in info.items() if k not in
                     ("windows", "cpu", "rounds", "ms", "collector", "traces")}
        builds[n]["trace"] = {"trace.json": sha256(file.read_bytes()).hexdigest()}
        a, b = [trace[s]["normal"] for s in PINS]
        paths = [f'{t["paths"]["time"]["entry"]} → {t["writer"]}' for t in (a, b)]
        print(f"| {n} | {paths[0]} | {paths[1]} | {offset(a)}/{offset(b)} | "
              f'{info["legacy"]["rodata"]}/{info["develop"]["rodata"]} |')
    assert len({b["legacy"]["source_root"]["sha256"] for b in builds.values()}) == len(LENGTHS)
    for side in PINS:
        assert len({b[side]["sha256"]["time"] for b in builds.values()}) == 1
    return builds, traces


def offset(link):
    return int(link["writer"], 16) % 64


def audit(archive):
    print("# Same-directory upgrades and unequal-root controls")
    print("\nA is 0.5.1 and B is develop. Positive means slower on B. Clears applies to one series.")
    builds, traces = check_roots(archive)
    pairs = PAIRS + matches(traces)
    windows = []
    cpu = load(archive / "105-105/provenance.json")["cpu"]
    assert {p.name for p in archive.iterdir() if p.is_dir()} == {f"{a}-{b}" for a, b in pairs}
    for a, b in pairs:
        folder = archive / f"{a}-{b}"
        info = load(folder / "provenance.json")
        series = info.pop("windows")
        assert info == dict(pair_info(builds, a, b), cpu=cpu, rounds=16, ms=100)
        assert len(series) >= 2
        assert {p.name for p in folder.iterdir() if p.is_dir()} == {
            str(i) for i in range(1, len(series) + 1)}
        x, y = offset(traces[a]["legacy"]["normal"]), offset(traces[b]["develop"]["normal"])
        print(f"\n## Roots {a}/{b} bytes, writer offsets {x}/{y}")
        for i, hashes in enumerate(series, 1):
            dest = folder / str(i)
            assert hashes == run.hashes(dest.glob("*.csv"))
            print(f"\n### {a}/{b} series {i}")
            windows.append(replay.activity(dest, cpu, []))
            samples = replay.read(dest, [])
            replay.table()
            for case in CASES:
                print(f"| {a} → {b} ", end="")
                recover.report(samples, case, *run.SIDES)
    windows.sort()
    assert all(a[1] <= b[0] for a, b in zip(windows, windows[1:]))


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path, nargs="?", default=HERE / "results")
    audit(parser.parse_args().archive)
