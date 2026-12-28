"""Append full series until each client and root has two quiet windows."""
import argparse
import csv
from pathlib import Path

from experiment import CLIENTS, LENGTHS, SOURCES, collect, load, measure, run, wait_quiet


def quiet(folder, cpu):
    with (folder / "host.csv").open() as f:
        rows = list(csv.DictReader(f))
    sibling, = [c for c in rows[0] if c.startswith("cpu") and c[3:].isdigit() and c != f"cpu{cpu}"]
    total, idle = [int(rows[-1][k]) - int(rows[0][k]) for k in (sibling, sibling + "_idle")]
    assert len(rows) == 33 and 0 <= idle <= total and total > 0
    return 10 * idle > 9 * total


def complete(root):
    for n in LENGTHS:
        src = root / str(n)
        for name, folder in zip(CLIENTS, (src / "heap", src)):
            dest = root / "results" / str(n) / name
            assert dest.samefile(folder / "results/normal")
            while True:
                info = load(dest / "provenance.json")
                cpu = info["cpu"]
                if name == "heap":
                    assert info["experiment"] == run.hashes(SOURCES)
                attempts = range(1, len(info["windows"]) + 1)
                if sum(quiet(dest / str(i), cpu) for i in attempts) >= 2:
                    break
                print(n, name, flush=True)
                wait_quiet(cpu)
                collect(folder, "normal", cpu)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    measure.clean_environment()
    complete(parser.parse_args().root.resolve())
