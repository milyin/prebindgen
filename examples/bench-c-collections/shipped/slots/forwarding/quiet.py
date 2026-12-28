"""Defer new C launches during builds, Java activity or a busy sibling."""
import argparse
import csv
import os
from pathlib import Path
import time

from compare_calls import activity, collect, measure, replay, run


def guarded(root, cpu, sibling):
    cpus = [f"cpu{cpu}", f"cpu{sibling}"]
    execute = run.execute
    previous = activity(cpus)
    index = 0

    def launch(dest, entry, case, ms=0):
        nonlocal previous, index
        if entry == "count":
            return execute(dest, entry, case, ms)
        # Bound each launch with its own samples. Never stop or repeat a child.
        before = activity(cpus)
        if not index:
            previous = before
        while True:
            total = before[6] - previous[6]
            busy = total - (before[7] - previous[7])
            if not any(before[-2:]) and 4 * busy <= total:
                break
            writer.writerow([index, "wait", *before])
            previous = before
            time.sleep(2)
            before = activity(cpus)
        writer.writerow([index, "start", *before])
        result = execute(dest, entry, case, ms)
        after = activity(cpus)
        writer.writerow([index, "end", *after])
        log.flush()
        index += 1
        previous = before
        return result

    with (root / "activity.csv").open("x") as log:
        writer = csv.writer(log, lineterminator="\n")
        writer.writerow(["index", "event", "utc", "load1", "load5", "load15",
                         cpus[0], cpus[0] + "_idle", cpus[1], cpus[1] + "_idle", "java", "build"])
        run.execute = launch
        try:
            collect(root, cpu)
        finally:
            run.execute = execute


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--cpu", required=True, type=int)
    args = parser.parse_args()
    cpu = args.cpu
    if cpu not in os.sched_getaffinity(0):
        parser.error("select an available --cpu")
    mask = Path(f"/sys/devices/system/cpu/cpu{cpu}/topology/thread_siblings").read_text()
    bits = int(mask.replace(",", ""), 16) & ~(1 << cpu)
    if bits.bit_count() != 1:
        parser.error("expected one SMT sibling")
    measure.clean_environment()
    guarded(args.root.resolve(), cpu, bits.bit_length() - 1)
    replay(args.root / "results", 1)
