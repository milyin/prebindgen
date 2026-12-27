"""Replay the integrated callback runs and split paired changes by launch order."""
import json
from statistics import fmean, median

import compare
import repeat
from compare import HERE, run, verify

REVISION = "7e4f562ffddeed5187ff8264a66b03ace9e9d938"


def paired_change(slots, clock):
    def per_call(side):
        return fmean(int(row[clock]) / int(row["calls"]) for row in slots if row["side"] == side)

    return 100 * (per_call("develop") / per_call("legacy") - 1)


def by_order(folder):
    # The existing audits check every slot's side, checksum and positive times.
    rows = verify.read_rows(folder / "samples.csv", ["op", "n", "label", "round", "slot"])
    for op, n, label in run.CASES:
        case = run.OPS[op], str(n), str(label)
        wall, cpu = [], []
        for r in range(16):
            slots = [rows[(*case, str(r), str(i))] for i in range(4)]
            wall.append(paired_change(slots, "wall_ns"))
            cpu.append(paired_change(slots, "cpu_ns"))
        print(*case, f"paired wall {median(wall):+.2f}%, thread CPU {median(cpu):+.2f}%")
        for order, changes in (("ABBA", wall[::2]), ("BAAB", wall[1::2])):
            print(f"  {order} {median(changes):+.2f}%, slower in {sum(d > 0 for d in changes)}/8")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    run.OPS += ("storage_callback", "storage_callback_vec")
    run.CASES = [(op, n, label) for op, n in ((5, 1), (6, 16)) for label in (0, 1)]
    base = HERE / "recheck"
    original = json.loads((HERE / "results/provenance.json").read_text())
    info = json.loads((base / "provenance.json").read_text())
    assert info["flags"] == original["flags"] == run.FLAGS
    for side in run.SIDES:
        for name in ("bindings.h", "bindings.rs"):
            assert info[side]["sha256"][name] == original[side]["sha256"][name]
    compare.audit(base, REVISION)
    repeat.audit(base)
    for folder in (base, base / "repeat"):
        print(json.loads((folder / "provenance.json").read_text())["ms"], "ms")
        by_order(folder)
