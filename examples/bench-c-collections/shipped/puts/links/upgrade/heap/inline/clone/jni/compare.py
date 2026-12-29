"""Run full paired comparisons, retaining attempts rejected by the host monitor."""
import csv
from hashlib import sha256
from pathlib import Path
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
BENCH = HERE.parents[8] / "bench-jni-storage"
sys.path.insert(0, str(BENCH))
import measure

CASES = ("take-null", "read-null", "take-text", "read-text")
WRITE_HEADER = measure.HEADER[:5] + measure.HEADER[7:-1]
NAMES = [f"{base}-{mode}" for base in "BA" for mode in ("slice", "writes", "mixed")]
LIB = "target/release/libperftest_kotlin.so"


def writes(root):
    def launch(side, check):
        flags = ["-Xcheck:jni"] if check else []
        cmd = [*measure.FLAGS, *flags, "-Djava.library.path=target/release",
               "-cp", "bench.jar:writes.jar", "WritesKt", "check" if check else "time"]
        result = subprocess.run(cmd, cwd=root / side, text=True, capture_output=True, check=True)
        lines = result.stdout.splitlines()
        assert not result.stderr and lines.pop() == "OK"
        return lines

    for side in "AB":
        assert launch(side, True) == []
    with (root / "writes.csv").open("x") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(WRITE_HEADER)
        for series, r, pos, side in measure.schedule():
            lines = iter(launch(side, False))
            samples = {case: [] for case in CASES}
            for i in range(9):
                for case in CASES if i % 2 == 0 else CASES[2:] + CASES[:2]:
                    name, ns = next(lines).split(",")
                    assert name == case and int(ns) > 0
                    samples[case].append(ns)
            assert next(lines, None) is None
            for case, values in samples.items():
                writer.writerow([series, r, pos, side, case, *values])
            f.flush()


def wait_idle(dest):
    def ticks():
        rows = (line.split() for line in Path("/proc/stat").read_text().splitlines())
        return {r[0]: (int(r[4]), sum(map(int, r[1:9]))) for r in rows
                if r[0] in ("cpu", "cpu0", "cpu4")}

    while True:
        before = ticks()
        time.sleep(15)
        after = ticks()
        assert len(before) == 3
        idle = [(after[c][0] - i) / (after[c][1] - t) for c, (i, t) in before.items()]
        if min(idle) >= .8:
            (dest / "idle.csv").write_text("cpu,cpu0,cpu4\n" + ",".join(map(str, idle)) + "\n")
            return


def quiet(path):
    with path.open() as f:
        rows = list(csv.DictReader(f))
    assert len(rows) >= 2
    idle, total = (int(rows[-1][k]) - int(rows[0][k]) for k in ("cpu0_idle", "cpu0_total"))
    return total > 0 and idle >= .8 * total and all(
        int(row["compilers"]) == 0 and int(row["java"]) <= 1 for row in rows)


def run(out, name, attempt):
    base, mode = name.split("-")
    dest = out / f"{name}-{attempt}"
    dest.mkdir()
    logs = dest / "logs"
    logs.mkdir()
    for side, build in zip("AB", (base, "D")):
        (dest / side).symlink_to(out / build)
    wait_idle(dest)
    load = dest / "load.csv"
    # HotSpot logs the resolved System.loadLibrary path once per fresh JVM.
    measure.FLAGS.append(f"-Xlog:library=info:file={logs}/%p.log")
    with load.open("x") as f:
        monitor = subprocess.Popen(["taskset", "-c", "2", "bash", BENCH / "layout/isolation/load.sh"],
                                   stdout=f)
        try:
            if mode == "writes":
                writes(dest)
            else:
                measure.run(dest, "slice" if mode == "slice" else None)
        finally:
            monitor.terminate()
            monitor.wait()
            measure.FLAGS.pop()
    loaded = []
    for log in logs.glob("*.log"):
        line, = [s for s in log.read_text().splitlines() if "Loaded library " in s and LIB in s]
        loaded.append(Path(line.split("Loaded library ")[1].split(", handle")[0]).resolve())
    assert len(loaded) == 130
    with (dest / "loaded.csv").open("x") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(["build", "loads", "sha256"])
        for side in "AB":
            lib = (dest / side / LIB).resolve()
            assert loaded.count(lib) == 65
            writer.writerow([lib.parents[2].name, loaded.count(lib), sha256(lib.read_bytes()).hexdigest()])
    subprocess.run(["sha256sum", "--quiet", "-c", "sha256.txt"], cwd=out, check=True)
    (dest / "complete").touch()
    return quiet(load)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    out = Path(sys.argv[1]).resolve()
    subprocess.run(["sha256sum", "--quiet", "-c", "sha256.txt"], cwd=out, check=True)
    for name in NAMES:
        attempt = 1
        while True:
            dest = out / f"{name}-{attempt}"
            if dest.exists():
                assert (dest / "complete").exists(), f"incomplete {dest.name}"
                accepted = quiet(dest / "load.csv")
            else:
                print(dest.name, flush=True)
                accepted = run(out, name, attempt)
            if accepted:
                break
            print("Excluded", dest.name, flush=True)
            attempt += 1
