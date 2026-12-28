"""Verify the shared release pairs and regenerate every series from the raw CSVs."""
import argparse
from hashlib import sha256
import json
from pathlib import Path

from experiment import CLIENTS, HERE, LENGTHS, PINS, SOURCES, build, load, run
from quiet import quiet
import replay
from study import CASES, recover


def check_pair(folder, n, info):
    heap, control = info
    trace = load(folder / "trace.json")
    replay.check_build(control, "pins", trace)
    assert control["builder"] == run.hashes([Path(build.__file__)])
    assert "01f6ddf75" in control["rustc"] and "083ac5135" in control["cargo"]
    assert heap["experiment"] == run.hashes(SOURCES)
    assert heap["combined_trace"] == run.hashes([folder / "trace.json"])
    assert control["legacy"]["source_root"] == control["develop"]["source_root"]
    expected = dict(control, experiment=heap["experiment"], combined_trace=heap["combined_trace"])
    for side in PINS:
        record = control[side]
        assert record["source_root"]["bytes"] == record["source_bytes"] == n
        assert record["cache_bytes"] == control["cache"]["bytes"]
        assert "--offline" in record["cargo"]
        # The clients must share the generated files and the actual library.
        files = {f: record["sha256"][f] for f in ("bindings.h", "bindings.rs", run.LIB)}
        for exe in ("time", "count", "san"):
            files[exe] = heap[side]["sha256"][exe]
            assert files[exe] != record["sha256"][exe]
        expected[side] = dict(record, sha256=files, checks=["heap", "count", "ASan+UBSan+leaks"])
    assert heap == expected
    original = {k: {key: v for key, v in t.items() if key != "heap"} for k, t in trace.items()}
    raw = (json.dumps(original, indent=2) + "\n").encode()
    assert control["trace"] == {"trace.json": sha256(raw).hexdigest()}
    return trace


def audit(archive):
    print("# Paired 16-row writes with a heap array and the shipped control")
    print("\nA is 0.5.1 and B is develop. Positive means slower on B. Clears applies to one series.")
    windows = []
    baseline = {}
    assert {p.name for p in archive.iterdir()} == set(map(str, LENGTHS))
    for n in LENGTHS:
        folder = archive / str(n)
        assert {p.name for p in folder.iterdir()} == {*CLIENTS, "trace.json"}
        info = [load(folder / name / "provenance.json") for name in CLIENTS]
        series = [item.pop("windows") for item in info]
        trace = check_pair(folder, n, info)
        for key in ("cache", "cpu", "model", "rustc", "cargo", "cc", "ld"):
            assert baseline.setdefault(key, info[0][key]) == info[0][key]
        print(f"\n## {n} source bytes")
        print("\n| ABI | Heap call | Control call | Wrapper | Writer | Writer mod 64 |")
        print("|---|---|---|---|---|---:|")
        for side in PINS:
            record = trace[side]
            link = record["normal"]
            path = link["paths"]["time"]
            for key, value in (("heap", record["heap"]), ("control", path["caller"]),
                               ("writer", link["normalized"]), ("wrapper", path["success"])):
                assert baseline.setdefault((side, key), value) == value
            print(f'| {side} | {record["heap"]["timed"]["call"]} | {path["caller"]["call"]} | '
                  f'{path["entry"]} | {link["writer"]} | {int(link["writer"], 16) % 64} |')
        for name, attempts in zip(CLIENTS, series):
            assert len(attempts) >= 2
            group = folder / name
            assert {p.name for p in group.iterdir()} == {
                "provenance.json", *(str(i + 1) for i in range(len(attempts)))}
            accepted = 0
            for i, hashes in enumerate(attempts, 1):
                dest = group / str(i)
                assert hashes == run.hashes(dest.iterdir())
                eligible = quiet(dest, info[0]["cpu"])
                accepted += eligible
                status = "quiet" if eligible else "busy sibling, excluded"
                print(f"\n### {n} {name} series {i} ({status})")
                windows.append(replay.activity(dest, info[0]["cpu"], []))
                samples = replay.read(dest, [], 14 if name == "heap" else 13)
                replay.table()
                for case in CASES:
                    print(f"| {name} ", end="")
                    recover.report(samples, case, *run.SIDES)
            assert accepted == 2
    windows.sort()
    assert all(a[1] <= b[0] for a, b in zip(windows, windows[1:]))


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path, nargs="?", default=HERE / "results")
    audit(parser.parse_args().archive)
