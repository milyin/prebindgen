"""Append one 100 ms slice-write series to a shipped build, or replay the archive."""
import argparse
import json
import os
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import measure
from measure import run


def series(base):
    repeats = sorted(base.glob("series-*"), key=lambda p: int(p.name.split("-")[1]))
    return [base / "results", *(path / "results" for path in repeats)]


def load(folder):
    return json.loads((folder / "provenance.json").read_text())


def append(base, cpu):
    measure.clean_environment()
    if not (base / "results").exists():
        # Compile and check the C clients once, before the first series.
        measure.measure(base, cpu)
        return
    info = load(base / "results")
    assert cpu == info["cpu"]
    measure.frozen(base, info)
    dest = base / f"series-{len(series(base)) + 1}"
    dest.mkdir()
    for group in ("storage", "callbacks"):
        (dest / group).symlink_to(base / group, target_is_directory=True)
    measure.sample(dest, info, cpu)


def replay(base):
    original = load(measure.HERE / "results")
    first = load(base / "results")
    for side in run.SIDES:
        assert first[side]["profiles"] == original[side]["profiles"]
        assert first[side]["checks"]["storage"]["sanitizers"] == "passed"
        cmd = original[side]["cargo"]
        assert first[side]["cargo"] in (cmd, cmd[:-1])  # --offline is optional
    expected = (measure.HERE / "results/storage-100/counts.csv").read_text().splitlines()
    puts = [row for row in expected if row.startswith(("op,", "storage_put_slice,"))]
    previous_end = ""
    for index, folder in enumerate(series(base), 1):
        info = load(folder)
        assert info == dict(first, windows=info["windows"])
        window = info["windows"]["storage-100"]
        start, end = window["start"], window["end"]
        assert previous_end <= start["utc"] < end["utc"]
        previous_end = end["utc"]
        assert f'cpu{info["cpu"]}' in start["ticks"]
        print("Series", index, "load", start["load"], "to", end["load"])
        for cpu, (total, idle) in start["ticks"].items():
            total_end, idle_end = end["ticks"][cpu]
            busy = 100 * (1 - (idle_end - idle) / (total_end - total))
            print(cpu, f"{busy:.2f}% busy")
        measure.replay(folder)
        counts = folder / "storage-100/counts.csv"
        assert counts.read_text().splitlines() == puts


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--measure", type=Path, help="directory from shipped/measure.py --build")
    parser.add_argument("--cpu", type=int)
    args = parser.parse_args()
    # Restrict the shipped sampler and its replay together, leaving the original grids intact.
    measure.INPUTS.append(Path(__file__))
    measure.CASES = {"storage": [case for case in run.CASES if run.OPS[case[0]] == "storage_put_slice"]}
    measure.WINDOWS = (100,)
    base = args.measure.resolve() if args.measure else HERE
    if args.measure:
        if args.cpu not in os.sched_getaffinity(0):
            parser.error("select an available --cpu")
        append(base, args.cpu)
    else:
        assert len(series(base)) >= 2
    replay(base)
