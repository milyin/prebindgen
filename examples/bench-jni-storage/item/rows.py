"""Diagnostic only. Compare the same two live handles with 0, 1 or 16 rows."""
import csv
from pathlib import Path
from statistics import median
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import measure


def run(root, sides):
    with (root / f"{sides}.csv").open("x") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        writer.writerow(measure.HEADER[:6] + measure.HEADER[7:])
        for series, r, pos, build in measure.schedule():
            if r > 4:
                break
            side = sides["AB".index(build)]
            args = measure.FLAGS + ["-Djava.library.path=target/release", "-jar", "bench.jar"]
            lines = subprocess.check_output(args, cwd=root / side, text=True).splitlines()
            assert len(lines) == 45
            for case in range(5):
                calls = 32000 if case < 3 else 2000
                samples = [int(ns) for name, count, ns in (line.split(",") for line in lines)
                           if name == f"rows{case}" and int(count) == calls]
                assert len(samples) == 9 and min(samples) > 0
                writer.writerow([series, r, pos, side, case, calls,
                                 *samples, median(samples) / calls])


def summarize(path):
    sides = path.stem
    table = []
    with path.open(newline="") as stream:
        rows = csv.reader(stream)
        assert next(rows) == measure.HEADER[:6] + measure.HEADER[7:]
        for series, r, pos, build in measure.schedule():
            if r > 4:
                break
            side = sides["AB".index(build)]
            values = []
            for case in range(5):
                row = next(rows)
                calls = 32000 if case < 3 else 2000
                assert row[:6] == list(map(str, [series, r, pos, side, case, calls]))
                samples = list(map(int, row[6:-1]))
                assert len(samples) == 9 and min(samples) > 0
                assert median(samples) / calls == float(row[-1])
                values.append(float(row[-1]))
            null = (values[3] - values[0]) / 16
            text = (values[4] - values[3]) / 16
            table.append((side, values + [null, text]))
        assert next(rows, None) is None
    for side in sides:
        columns = zip(*(values for name, values in table if name == side))
        print("|", sides, "|", side, "|", " | ".join(f"{median(c):.2f}" for c in columns), "|")


if __name__ == "__main__":
    pairs = ("AB", "BC", "BD")
    if not __debug__:
        sys.exit("Enable Python assertions")
    if len(sys.argv) == 1:
        for pair in pairs:
            summarize(Path(__file__).with_name(f"{pair}.csv"))
    elif len(sys.argv) == 3 and sys.argv[2] in pairs:
        directory, pair = Path(sys.argv[1]), sys.argv[2]
        run(directory, pair)
        summarize(directory / f"{pair}.csv")
    else:
        sys.exit("Run python3 rows.py [PROBE_DIRECTORY AB|BC|BD]")
