"""Verify the paired batch archive and print the comparison tables."""
import argparse
from contextlib import redirect_stdout
import hashlib
import io
import json
from pathlib import Path
import re
from statistics import median, quantiles
import subprocess

from batches import CLIENTS, HERE, REV, SHARED, compare_ids, configure, measure, run, series


def check_build(info):
    assert info["fixture"] == run.hashes(series.INPUTS)
    assert info["lock"] == {"develop.lock": hashlib.sha256(measure.lockfile().encode()).hexdigest()}
    assert info["flags"] == run.FLAGS and info["sanitizers"] == measure.SAN
    assert (info["ms"], info["rounds"]) == (100, 16)
    assert info["legacy"]["profiles"] == info["develop"]["profiles"]
    cargo = ["cargo", "build", "--release", "--locked", "-p", "perftest-c",
             "--config", "profile.release.build-override.opt-level=3",
             "--message-format=json-render-diagnostics"]
    for side, rev in series.SIDES.items():
        record = info[side]
        assert record["sha256"]["time"] != record["weighted"]["time"]
        assert record["revision"] == rev and record["cargo"] in (cargo, cargo + ["--offline"])
        for checks in (record["checks"], record["weighted_checks"]):
            assert checks["sanitizers"] == "passed"
            alloc, free = re.findall(r"([\d,]+) (?:allocs|frees)", checks["valgrind"])
            assert alloc == free
        for hashes in (record["sha256"], record["weighted"]):
            assert set(hashes) == set(series.ARTIFACTS)
            assert all(re.fullmatch("[0-9a-f]{64}", digest) for digest in hashes.values())
        for name in SHARED:
            assert record["sha256"][name] == record["weighted"][name]
        for name, data in zip(SHARED, measure.snapshots(side, rev)):
            assert record["sha256"][name] == hashlib.sha256(data).hexdigest()
    prefix = f"{REV}:examples/perftest-c/generated"
    names = run.output("git", "ls-tree", "--name-only", prefix).splitlines()
    assert info["generated"] == {
        name: hashlib.sha256(subprocess.check_output(["git", "show", f"{prefix}/{name}"],
                                                    cwd=run.ROOT)).hexdigest() for name in names
    }


def machine_code(lines):
    pc = int(lines[0].split()[0], 16)
    code = bytearray()
    for line in lines[1:]:
        address, raw, _ = line.split("\t", 2)
        assert int(address.strip()[:-1], 16) == pc + len(code)
        code.extend(bytes.fromhex(raw))
    return code


def linked(info):
    print("## Linked addresses and offsets modulo 64\n")
    print("| Build | ID sum | Weighted | Entry | Rust dispatch |")
    print("|---|---:|---:|---:|---:|")
    for side in run.SIDES:
        code = info[side]["linked"]
        prefix = "" if side == "legacy" else "labelled_"
        entry = prefix + "storage_callback_vec"
        assert f"<{entry}>" in code["entry"][0] and entry in code["dispatch"][0]
        first = next(line for line in code["entry"] if "\tcall" in line)
        assert f"# {int(code['got'], 16):x} " in first
        for client, symbol in CLIENTS.items():
            body = "\n".join(code[client])
            assert f"<{symbol}>:" in body and "$0x28," in body
            if client == "ids":
                assert "add" in body and "call" not in body and "imul" not in body
            else:
                assert f"<{prefix}string_len>" in body and "imul" in body
        assert "\tjmp" in code["dispatch"][-1]
        addresses = [int(code[key][0].split()[0], 16) for key in (*CLIENTS, "entry", "dispatch")]
        print(f"| {side} |", " ".join(f"{a:#x} ({a % 64}) |" for a in addresses))

    a, b = (machine_code(info[side]["linked"]["dispatch"]) for side in run.SIDES)
    print(f"\nRust dispatch uses {len(a)} bytes in A and {len(b)} in B. "
          f"The instructions {'match' if a == b else 'differ'} byte for byte.")


def results(folder, info, client, number):
    checksum = compare_ids.checksum if client == "ids" else measure.compare.checksum
    with redirect_stdout(io.StringIO()):
        measure.verify.verify_grid(folder, info, REV, run.CASES, run.OPS, checksum)
    rows = measure.verify.read_rows(folder / "samples.csv", ["op", "n", "label", "round", "slot"])
    summary = json.loads((folder / "summary.json").read_text())
    worst_off_cpu = 0
    for op, n, label in run.CASES:
        case = run.OPS[op], str(n), str(label)
        result = summary[f"{case[0]} {n} {'str' if label else 'null'}"]
        assert all(v == [0] * 4 for v in result["alloc_realloc_bytes_free"].values())
        wall, cpu, off = [], [], []
        for r in range(info["rounds"]):
            slots = [rows[(*case, str(r), str(i))] for i in range(4)]
            wall.append(measure.recheck.paired_change(slots, "wall_ns"))
            cpu.append(measure.recheck.paired_change(slots, "cpu_ns"))
            off.extend(100 * (1 - int(s["cpu_ns"]) / int(s["wall_ns"])) for s in slots)
        a, b = (result["wall_ns"][side][1] for side in run.SIDES)
        q1, change, q3 = result["change_pct"]
        p90 = quantiles(off, n=10, method="inclusive")[8]
        worst_off_cpu = max(worst_off_cpu, p90)
        print(f"| {number} | {client} | {'text' if label else 'null'} | {a:.3f} | {b:.3f} | "
              f"{change:+.3f} [{q1:+.3f}, {q3:+.3f}] | {median(wall[::2]):+.2f} | "
              f"{median(wall[1::2]):+.2f} | {median(cpu):+.2f} | {p90:.2f} | "
              f"{result['noise_p90_pct']:.3f} | {result['agreeing_rounds']}/16 | "
              f"{'yes' if result['repeatable'] else 'no'} |")
    return worst_off_cpu


def replay(out):
    info = json.loads((out / "provenance.json").read_text())
    check_build(info)
    assert len(info["windows"]) >= 2
    print("# Paired batch timings\n")
    print("| Series | Client | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | "
          "CPU % | Off CPU p90 % | Noise % | Agree | Clears |")
    print("|---|---|---|" + "---:|" * 9 + "---|")
    previous = ""
    activity = []
    quiet = []
    target = f"cpu{info['cpu']}"
    for number, window in enumerate(info["windows"], 1):
        eligible = True
        assert set(window) == set(CLIENTS)
        for client in CLIENTS:
            record = window[client]
            assert record["libraries"] == {s: info[s]["sha256"][run.LIB] for s in run.SIDES}
            folder = out / str(number) / client
            assert record["sha256"] == series.evidence(folder)
            if results(folder, info, client, number) > 1:
                eligible = False
            start, end = record["start"], record["end"]
            assert previous <= start["utc"] < end["utc"]
            previous = end["utc"]
            assert target in start["ticks"] and start["ticks"].keys() == end["ticks"].keys()
            busy = []
            for cpu, (total, idle) in start["ticks"].items():
                t, i = end["ticks"][cpu]
                assert t > total and 0 <= i - idle <= t - total
                pct = 100 * (1 - (i - idle) / (t - total))
                busy.append(f"{cpu} {pct:.2f}%")
                if cpu != target and pct > 10:
                    eligible = False
            activity.append(f"| {number} | {client} | {start['utc']} | {end['utc']} | "
                            f"{start['load'][0]:.2f} to {end['load'][0]:.2f} | {', '.join(busy)} |")
        if eligible:
            quiet.append(str(number))
    print("\n## Host activity\n")
    print("| Series | Client | Start | End | Load (1 min) | Busy |")
    print("|---|---|---|---|---|---|")
    print(*activity, sep="\n", end="\n\n")
    print("**Quiet series**", ", ".join(quiet) or "none", end="\n\n")
    linked(info)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", nargs="?", type=Path, default=HERE / "results")
    configure()
    replay(parser.parse_args().archive)
