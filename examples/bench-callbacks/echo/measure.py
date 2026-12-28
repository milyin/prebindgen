"""Schedule the unchanged calls comparison or its long-loop control on Linux."""
import csv
import os
from pathlib import Path
import resource
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
CPU, SIBLING = 5, 1
TICKS = os.sysconf("SC_CLK_TCK")


def sample():
    busy = {}
    with open("/proc/stat") as stats:
        for line in stats:
            if not line.startswith("cpu"):
                break
            name, *fields = line.split()
            busy[name] = sum(int(fields[i]) for i in (0, 1, 2, 5, 6, 7)) / TICKS
    return time.monotonic(), busy["cpu"], busy[f"cpu{CPU}"], busy[f"cpu{SIBLING}"]


def load(start, end):
    elapsed, *deltas = (b - a for a, b in zip(start, end))
    return elapsed, *(value / elapsed for value in deltas)


def quiet():
    start = sample()
    time.sleep(2)
    _, host, pinned, sibling = load(start, sample())
    return host <= 1 and pinned <= .10 and sibling <= .10


def child_seconds():
    usage = resource.getrusage(resource.RUSAGE_CHILDREN)
    return usage.ru_utime + usage.ru_stime


def measure(command, log):
    previous_cpu = child_seconds()
    samples = [sample()]
    with log.open("x") as output:
        child = subprocess.Popen(["taskset", "-c", str(CPU), *command], stdout=output)
        while True:
            try:
                status = child.wait(timeout=1)
            except subprocess.TimeoutExpired:
                samples.append(sample())
            else:
                samples.append(sample())
                if status:
                    raise subprocess.CalledProcessError(status, command)
                break
    return samples, child_seconds() - previous_cpu


def block(root, suite, order, dest):
    if suite == "short":
        cmd = [sys.executable, HERE.parent / "compare.py", "--calls", "--iterations", "80000",
               "--warmup", "10", "--batches", "9", "--jvms", "2", "--output", dest / "calls"]
        for side in order[:2]:
            cmd.extend(["--variant", f"{side}={root / side}"])
        return measure(cmd, dest / "summary")
    return measure([sys.executable, __file__, root, "control", order, dest], dest / "summary")


def control(root, order, dest):
    for pos, side in enumerate(order):
        d = root / side
        cmd = ["java", "-Xms256m", "-Xmx256m", f"-Djava.library.path={d / 'target/release'}",
               "-cp", f"{root}:{d / 'bench.jar'}", "Echo"]
        with (dest / f"{pos}-{side}").open("x") as log:
            subprocess.run(cmd, stdout=log, check=True)


def run(root, suite, first, resume=False, isolate=False):
    out = root / f"{suite}-{first}"
    log = out / "host.csv"
    header = "series block attempt order utc seconds child_cpu host pinned sibling peak quiet".split()
    if resume:
        subprocess.run(["sha256sum", "-c", "hashes"], cwd=root, check=True)
        previous = csv.DictReader(log.read_text().splitlines())
        if previous.fieldnames != header:
            raise ValueError("missing or invalid activity header")
    else:
        out.mkdir()
        previous = iter(())
    with log.open("a" if resume else "x") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        if not resume:
            writer.writerow(header)
            stream.flush()
        series_count, blocks = (1, 4) if isolate else (2, 8)
        for series in range(first, first + series_count):
            for number in range(1, blocks + 1):
                order = "ABBA" if (series + number) % 2 == 0 else "BAAB"
                attempt = 0
                while True:
                    attempt += 1
                    dest = out / f"{series}-{number}-{attempt}"
                    row = next(previous, None)
                    if row is not None:
                        key = [row[k] for k in ("series", "block", "attempt", "order")]
                        if key != [str(series), str(number), str(attempt), order] or not dest.is_dir():
                            raise ValueError("activity does not match the saved schedule")
                        if row["quiet"] == "1":
                            break
                        if row["quiet"] != "0":
                            raise ValueError("incomplete load record")
                        continue
                    if dest.exists():
                        raise FileExistsError("unrecorded attempt, preserve it and use a fresh run")
                    while not quiet():
                        pass
                    dest.mkdir()
                    stamp = time.strftime("%FT%TZ", time.gmtime())
                    samples, used = block(root, suite, order, dest)
                    duration, host, pinned, sibling = load(samples[0], samples[-1])
                    intervals = [load(a, b) for a, b in zip(samples, samples[1:])]
                    peak = max((h - p for dt, h, p, _ in intervals if dt >= .99), default=0)
                    ok = (host - used / duration <= 1 and pinned - used / duration <= .05
                          and sibling <= .10 and peak <= 3)
                    values = (duration, used, host, pinned, sibling, peak)
                    writer.writerow([series, number, attempt, order, stamp,
                                     *(f"{v:.6f}" for v in values), int(ok)])
                    stream.flush()
                    if ok:
                        break


if __name__ == "__main__":
    root = Path(sys.argv[1]).resolve()
    if sys.argv[2] == "control":
        control(root, sys.argv[3], Path(sys.argv[4]))
    elif sys.argv[2] == "isolate":
        run(root, "short", 1, isolate=True)
    elif sys.argv[2] in ("short", "long"):
        run(root, sys.argv[2], int(sys.argv[3]), resume=sys.argv[4:] == ["--resume"])
    else:
        sys.exit("expected short, long or isolate")
