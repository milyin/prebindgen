"""Recompute CPU activity inside launches separately from waits between launches."""
import csv
from pathlib import Path
import sys

from compare_calls import HERE, schedule


def summarize(path):
    totals = {"public": [0, 0, 0, 0], "probe": [0, 0, 0, 0]}
    with path.open() as f:
        rows = csv.reader(f)
        header = next(rows)
        assert header[:3] == ["index", "event", "utc"]
        for index, (_, _, _, _, entry, _, _) in enumerate(schedule()):
            stats = totals["public" if entry == "time" else "probe"]
            row = next(rows)
            while row[:2] == [str(index), "wait"]:
                stats[2] += 1
                row = next(rows)
            assert row[:2] == [str(index), "start"] and row[-2:] == ["0", "0"]
            end = next(rows)
            assert end[:2] == [str(index), "end"] and end[2] >= row[2]
            total, idle = (int(end[k]) - int(row[k]) for k in (8, 9))
            assert 0 <= idle <= total and total > 0
            stats[0] += total
            stats[1] += total - idle
            stats[3] += end[-2:] != ["0", "0"]
        assert next(rows, None) is None
    for phase, (total, busy, waits, jobs) in totals.items():
        print(path.name, phase, header[8], f"{100 * busy / total:.2f}% busy,",
              waits, "waits,", jobs, "ends with Java or build activity")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    for path in (map(Path, sys.argv[1:]) if sys.argv[1:] else sorted((HERE / "results").glob("activity-*.csv"))):
        summarize(path)
