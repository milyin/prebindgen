"""Verify the frozen builds and replay every paired subtotal comparison."""
import argparse
import csv
import json
from pathlib import Path
import re
from statistics import median, quantiles

from subtotal import (CLIENTS, FILES, HERE, INPUTS, POSITIONS, batches, measure,
                      paired, run, schedule)


def checks(record, side, info, audit=False):
    hashes = record["hashes"]
    assert set(hashes) == set(FILES) - ({"count"} if audit else set())
    assert all(re.fullmatch("[0-9a-f]{64}", digest) for digest in hashes.values())
    for name in ("bindings.h", run.LIB):
        assert hashes[name] == info[side]["sha256"][name]
    assert record["checks"]["sanitizers"] == "passed"
    alloc, free = re.findall(r"([\d,]+) (?:allocs|frees)", record["checks"]["valgrind"])
    assert alloc == free


def address(lines):
    pc = int(lines[0].split()[0], 16)
    return f"{pc:#x} ({pc % 64})"


def loop(lines):
    # Only the displacement of the indirect string length call moves.
    normalized = [lines[0]]
    for line in lines[1:]:
        if "\tcall" in line:
            line, count = re.subn(r"ff 15 (?:[0-9a-f]{2} ){4}", "ff 15 00 00 00 00 ", line)
            assert count == 1
        normalized.append(line)
    return paired.machine_code(normalized)


def builds(info):
    paired.check_build(info)
    assert info["inputs"] == run.hashes(INPUTS)
    assert set(info["positions"]) == set(POSITIONS)
    assert set(info["audit"]) == set(CLIENTS)
    for records in info["positions"].values():
        assert set(records) == set(CLIENTS)
        assert len({r["hashes"]["time"] for r in records.values()}) == len(CLIENTS)
    print("## Linked addresses and offsets modulo 64\n")
    print("| Client | Normal | At 48 | At 0 | Entry | Rust dispatch |")
    print("|---|---:|---:|---:|---:|---:|")
    for client, side in CLIENTS.items():
        checks(info["audit"][client], side, info, audit=True)
        linked = info[side]["linked"]
        prefix = "labelled_" if side == "develop" else ""
        entry = prefix + "storage_callback_vec"
        assert entry in linked["entry"][0] and entry in linked["dispatch"][0]
        call = next(line for line in linked["entry"] if "\tcall" in line)
        assert f"# {int(linked['got'], 16):x} " in call
        assert "\tjmp" in linked["dispatch"][-1]
        pcs = []
        for pos in POSITIONS:
            records = info["positions"][pos]
            record = records[client]
            checks(record, side, info)
            lines = record["batch"]
            pcs.append(address(lines))
            body = "\n".join(lines)
            assert "<batch>:" in lines[0] and f"<{prefix}string_len>" in body
            assert "$0x28," in body and "imul" in body
            updates = re.findall(r"\tadd\s+%\w+,0x18\(", body)
            assert len(updates) == (2 if client in "AB" else 1)
            if pos == "normal":
                if client in "AB":
                    assert lines == linked["weighted"]
                    assert all(info[side]["weighted"][n] == record["hashes"][n] for n in FILES)
                continue
            assert int(lines[0].split()[0], 16) % 64 == int(pos)
            assert loop(lines) == loop(info["positions"]["normal"][client]["batch"])
        print(f"| {client} | {' | '.join(pcs)} | {address(linked['entry'])} | "
              f"{address(linked['dispatch'])} |")
    a, b = (paired.machine_code(info[s]["linked"]["dispatch"]) for s in run.SIDES)
    print(f"\nRust dispatch uses {len(a)} and {len(b)} bytes. "
          f"The bytes {'match' if a == b else 'differ'}.\n")


def read(folder, record):
    paths = [folder / "samples.csv", folder / "counts.csv"]
    assert record["sha256"] == run.hashes(paths)
    counts = measure.verify.read_rows(paths[1], ["label", "client", "repeat"])
    cases = {}
    for case in run.CASES:
        cases[case] = [{c: [] for c in CLIENTS} for _ in range(16)]
        for client in CLIENTS:
            for repeat in range(2):
                count = counts.pop((str(case[2]), client, str(repeat)))
                assert all(int(count[k]) == 0 for k in ("alloc", "realloc", "bytes", "free"))
    assert not counts
    with paths[0].open() as f:
        for row, (case, r, slot, client) in zip(csv.DictReader(f), schedule(), strict=True):
            assert (int(row["label"]), int(row["round"]), int(row["slot"])) == (case[2], r, slot)
            assert row["client"] == client
            calls, wall, cpu, total = (int(row[k]) for k in ("calls", "wall_ns", "cpu_ns", "sum"))
            assert min(calls, wall, cpu) > 0 and calls & (calls - 1) == 0
            assert total == calls * (4080 if case[2] else 2312)
            cases[case][r][client].append((wall / calls, cpu / calls))
    return cases


def p90(values):
    return quantiles(values, n=10, method="inclusive")[8]


def comparison(rounds, pair):
    def times(which, clock):
        return [[sample[clock] for sample in r[which]] for r in rounds]

    def change(clock):
        a, b = (times(c, clock) for c in pair)
        return [100 * (sum(y) / sum(x) - 1) for x, y in zip(a, b)]

    a, b = (times(c, 0) for c in pair)
    ns = [median(t for row in side for t in row) for side in (a, b)]
    noise = p90([100 * abs(y / x - 1) for x, y in a + b])
    wall = change(0)
    q1, mid, q3 = quantiles(wall, n=4, method="inclusive")
    agree = sum(x * mid > 0 for x in wall)
    result = "open"
    if agree >= 14 and abs(mid) > noise:
        result = "slower" if mid > 0 else "faster"
    return (f"{ns[0]:.3f} | {ns[1]:.3f} | {mid:+.2f} [{q1:+.2f}, {q3:+.2f}] | "
            f"{median(wall[::2]):+.2f} | {median(wall[1::2]):+.2f} | "
            f"{median(change(1)):+.2f} | {noise:.2f} | {agree}/16 | {result}")


def replay(out):
    info = json.loads((out / "provenance.json").read_text())
    print("# Weighted callback comparisons\n")
    builds(info)
    print("## Paired timings\n")
    print("A and B update each row on 0.5.1 and develop. C and D use subtotals on "
          "0.5.1 and develop. Each pair compares the second client with the first.\n")
    print("Asterisked series exceeded host activity limits. The last column applies "
          "the round and noise rule to that series alone. Only use quiet repeats "
          "for a conclusion.\n")
    print("| Position | Series | Labels | Pair | First ns | Second ns | Wall % [Q1, Q3] | "
          "ABBA % | BAAB % | CPU % | Noise p90 % | Agree | Result |")
    print("|---|---|---|---|" + "---:|" * 8 + "---|")
    activity = []
    number = dict.fromkeys(POSITIONS, 0)
    quiet = dict.fromkeys(POSITIONS, 0)
    previous = ""
    for record in info["windows"]:
        pos = record["position"]
        number[pos] += 1
        i = number[pos]
        assert record["libraries"] == {c: info[s]["sha256"][run.LIB] for c, s in CLIENTS.items()}
        cases = read(out / pos / str(i), record)
        start, end = record["start"], record["end"]
        assert previous <= start["utc"] < end["utc"]
        previous = end["utc"]
        target = f"cpu{info['cpu']}"
        assert target in start["ticks"] and start["ticks"].keys() == end["ticks"].keys()
        busy = {}
        for cpu, (total, idle) in start["ticks"].items():
            t, rest = end["ticks"][cpu]
            assert t > total and 0 <= rest - idle <= t - total
            busy[cpu] = 100 * (1 - (rest - idle) / (t - total))
        off = max(p90([100 * (1 - cpu / wall) for r in rounds for wall, cpu in r[c]])
                  for rounds in cases.values() for c in CLIENTS)
        eligible = off <= 1 and all(v <= 10 for k, v in busy.items() if k != target)
        quiet[pos] += eligible
        series = str(i) if eligible else f"{i}\\*"
        for case, rounds in cases.items():
            for pair in ("AB", "CD", "AC", "BD", "AD"):
                print(f"| {pos} | {series} | {'text' if case[2] else 'null'} | {pair} | "
                      f"{comparison(rounds, pair)} |")
        usage = ", ".join(f"{k} {v:.2f}%" for k, v in busy.items())
        activity.append(f"| {pos} | [{i}](results/{pos}/{i}/samples.csv) | {start['utc']} | {end['utc']} | "
                        f"{start['load'][0]:.2f} to {end['load'][0]:.2f} | {usage} | "
                        f"{off:.3f}% | {'yes' if eligible else 'no'} |")
    print("\n## Host activity\n")
    print("| Position | Series | Start | End | Load (1 min) | Busy | Max off CPU p90 | Quiet |")
    print("|---|---|---|---|---|---|---:|---|")
    print(*activity, sep="\n")
    if min(quiet.values()) < 2:
        raise ValueError(f"need two quiet series per position, have {quiet}")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", nargs="?", type=Path, default=HERE / "results")
    batches.configure()
    replay(parser.parse_args().archive)
