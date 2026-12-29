"""Preserve library identity in launch order without publishing machine-specific paths."""
import csv
from hashlib import sha256
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "jni"))
from compare import LIB, measure


def expected(control):
    for side in "AB":
        yield "check", 0, 0, 0, control if side == "A" else "D"
    for series, r, pos, side in measure.schedule():
        yield "time", series, r, pos, control if side == "A" else "D"


def record(dest):
    # The runner waits for each JVM to exit before starting the next one.
    logs = sorted((log.stat().st_mtime_ns, log) for log in (dest / "logs").glob("*.log"))
    assert len({stamp for stamp, _ in logs}) == len(logs)
    hashes = {}
    with (dest / "order.csv").open("w") as out:
        writer = csv.writer(out, lineterminator="\n")
        writer.writerow(["mode", "series", "round", "position", "build", "sha256"])
        for (_, log), launch in zip(logs, expected(dest.name[0]), strict=True):
            line, = [s for s in log.read_text().splitlines() if "Loaded library " in s and LIB in s]
            lib = Path(line.split("Loaded library ")[1].split(", handle")[0]).resolve()
            assert lib == dest.parent / launch[-1] / LIB
            if lib not in hashes:
                hashes[lib] = sha256(lib.read_bytes()).hexdigest()
            writer.writerow([*launch, hashes[lib]])


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    from tables import attempts
    for dest, _ in attempts(Path(sys.argv[1]).resolve()):
        record(dest)
