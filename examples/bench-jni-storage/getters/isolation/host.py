"""Summarize load samples for the supplied comparison names."""
import csv
import sys
from statistics import median

print("""
## Host activity

Idle percentages use the change in idle ticks over the change in total
ticks between first and last samples. Busy counts samples with a compiler,
Cargo or more than one JVM.

| Samples | UTC range | Count | Busy | Load (min / median / max) | CPU 4 idle | CPU 0 idle |
| --- | --- | ---: | ---: | ---: | ---: | ---: |""")
for name in sys.argv[1:]:
    path = name + "-load.csv"
    with open(path) as src:
        rows = list(csv.DictReader(src))
    loads = [float(row["load1"]) for row in rows]
    busy = sum(int(row["compilers"]) > 0 or int(row["java"]) > 1 for row in rows)
    first, last = rows[0], rows[-1]
    cells = [f"[{name}]({path})", f"{first['utc']}–{last['utc']}", str(len(rows)), str(busy),
             f"{min(loads):.2f} / {median(loads):.2f} / {max(loads):.2f}"]
    for cpu in ("cpu4", "cpu0"):
        idle, total = (int(last[key]) - int(first[key]) for key in (cpu + "_idle", cpu + "_total"))
        cells.append(f"{100 * idle / total:.2f}%")
    print("| " + " | ".join(cells) + " |")
