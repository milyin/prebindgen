"""Verify the same six links on both sides of the single-read timing decision."""
import argparse
from pathlib import Path
import re

from campaign_c import HERE, LENGTHS, extras, load, measure, prepare, reads, run, writes
import audit_clone as writer
import replay_reads as reader


def check_counts(record, build):
    assert record["layout"] == [40, 8, 0, 8, 16, 24, 32]
    for key in ("bindings.h", run.LIB):
        assert record["sha256"][key] == build["sha256"][key]
    for client, size in (("heap", 1248), ("control", 1232)):
        counts = record[client]
        assert counts["optimized"] == counts["sanitized"] == [
            [0, 0, 0, 0], [1, 0, 640, 1], [33, 0, size, 33]]


def same_build(read, write):
    for key in ("revision", "source_root", "cargo", "profiles", "linker", "sha256"):
        assert read[key] == write[key], key
    assert read["checks"] == ["optimized", "count", "ASan+UBSan+leaks"]
    for client, size in (("55", 38), ("7", 37)):
        checks = read["sanitized"][client]
        assert checks["counts"] == [[0] * 4, [2, size, size, 2]] * (2 if client == "55" else 1)
        assert set(read[client]) == set(reads.series.ARTIFACTS)
        for key in ("bindings.h", "bindings.rs", run.LIB):
            assert read[client][key] == write["sha256"][key]
    # The ID 7 control and the control writer use the identical driver.
    for key in ("time", "count", "san"):
        assert read["7"][key] == write["control"][key]


def read_paths(folder, built, shared):
    info = load(folder / "links.json")
    assert info["inputs"] == run.hashes(reads.BUILD_INPUTS)
    assert info["paths"] == run.hashes(folder.glob("*.txt"))
    for key in ("rustc", "cargo", "lock", "cache", "jobs", "flags", "san", "cc", "ld",
                "gdb", "kernel", "libc", "python", "model"):
        assert info[key] == built[key]
    print("\n| Build | Loop | Label | C | Getter | Inner | Drop | Total |")
    print("|---|---|---|---:|---:|---:|---:|---:|")
    for side in reads.PINS:
        record = info[side]
        same_build(record, built[side])
        abi = "legacy" if side == "legacy" else "develop"
        for client in reads.CLIENTS:
            for exe in reads.campaign.KINDS:
                digest = record[client][exe]
                assert shared.setdefault((abi, client, exe), digest) == digest
            binary = record["sanitized"][client]["binary"]
            assert shared.setdefault((abi, client, "san_count"), binary) == binary
        for loop in reader.LOOPS:
            for label, kind in enumerate(("null", "text")):
                path = (folder / f"{side}-{loop}-{label}.txt").read_text().splitlines()
                counts = reader.verify_loop(path, abi, record["symbols"], loop, label)
                print(f"| {side} | {loop} | {kind} | " + " | ".join(map(str, counts)) + " |")
    return info


def writer_body(text):
    """Keep local branches and compare external targets without link displacements."""
    body = text.split("\nlabelled_storage_put_slice at ")[0]
    assert body.splitlines()[0].endswith(", 556 bytes")
    for line in body.splitlines()[1:]:
        _, offset, raw, asm = line.split(maxsplit=3)
        if "(%rip)" in asm or raw.startswith("e8"):
            # Only the trailing disp32 can move. Retain the named destination.
            target = asm.split()[-1].strip("<>")
            raw = raw[:-8] + re.sub(r"17h[0-9a-f]{16}E$", "", target)
        yield offset, raw


def write_paths(folder, info, read):
    checks = load(folder / "checks.json")
    assert checks["inputs"] == run.hashes(extras)
    assert not list(folder.glob("*-clone.txt"))
    previous = HERE.parent / "results" / folder.name / "trial.txt"
    assert list(writer_body((folder / "trial.txt").read_text())) == list(writer_body(previous.read_text()))
    print("\n| Build | Getter (B) | Heap call | Control call | Entry (B) | Writer (B) | Loaded SHA-256 |")
    print("|---|---|---|---|---|---|---|")
    rows = []
    for side in writes.TIMED:
        build = info[side]
        check_counts(checks[side], build)
        text = (folder / f"{side}.txt").read_text()
        code = writer.decode(text)
        assert set(code) == {"entry", "writer"} and "panic_cannot_unwind" in text
        getter, _ = reads.campaign.exports(side)
        symbol = read[side]["symbols"][getter]
        print(f"| {side} | {symbol['address']} ({symbol['size']})", build["heap_loop"]["timed"]["call"],
              build["control_loop"]["call"], writer.section(code["entry"])[0],
              writer.section(code["writer"])[0], build["sha256"][run.LIB], sep=" | ", end=" |\n")
        if side == "legacy":
            continue
        assert "catch_unwind" in text
        entry = writer.entry_path(text, code)
        for label, kind in enumerate(("null", "text")):
            path = list(writer.walk(code, (folder / f"{side}-{label}.txt").read_text()))
            writer.check_calls(text, path, label)
            writer.split(path, side)
            rows.append((side, kind, *writer.costs(entry + path)))
    print("\n| Build | Label | Instructions including entry | Stack | cmp/test | Conditional jumps | Calls | Returns |")
    print("|---|---|---:|---:|---:|---:|---:|---:|")
    for row in rows:
        print("| " + " | ".join(map(str, row)) + " |")


def stop(decisions):
    return any(pair.endswith(" → trial") and result == "loss"
               for _, _, _, _, pair, _, _, result in decisions)


def audit(root, stage):
    print("# Single reads and slice writes with the inline row clone")
    print("\nTrial includes the hint. Positive means slower on the right. Clears applies to one series.")
    shared, intervals, decisions = {}, [], []
    for archive in ("reads", "results"):
        assert {p.name for p in (root / archive).iterdir()} == set(map(str, LENGTHS))
    for n in LENGTHS:
        print(f"\n## {n} source bytes")
        folder = root / "results" / str(n)
        group = root / "reads" / str(n)
        built = writer.verify(folder, n, shared, True)
        read = read_paths(group, built, shared)
        write_paths(folder, built, read)
        if stage != "paths":
            for client in reads.CLIENTS:
                decisions.extend(reader.audit_group(group, read, client, shared, intervals))
    if stage == "paths":
        return
    print("\n## Read decisions\n")
    print("| Bytes | ID | Loop | Label | Pair | First | Second | Result |")
    print("|---:|---:|---|---|---|---|---|---|")
    for row in decisions:
        print("| " + " | ".join(row) + " |")
    intervals.sort()
    assert all(a[1] <= b[0] for a, b in zip(intervals, intervals[1:]))
    loss = stop(decisions)
    if stage == "reads":
        return loss
    if loss:
        assert not list((root / "results").glob("*/*/provenance.json"))
        print("\nA read loss repeated. Stop before timing writes.")
    else:
        print("\n## Write timings")
        windows = []
        for n in LENGTHS:
            folder = root / "results" / str(n)
            writer.audit_series(folder, n, load(folder / "links.json"), shared, windows)
        windows.sort()
        assert intervals[-1][1] <= windows[0][0]
        assert all(a[1] <= b[0] for a, b in zip(windows, windows[1:]))
        writer.decisions(root / "results", shared["cpu"])
    return loss


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", nargs="?", default="replay",
                        choices=("prepare", "paths", "sample", "reads", "replay"))
    parser.add_argument("root", nargs="?", type=Path, default=HERE / "archive")
    parser.add_argument("--cpu", type=int, default=3)
    parser.add_argument("--prepare-length", type=int, choices=LENGTHS)
    args = parser.parse_args()
    root = args.root.resolve()
    if args.step in ("prepare", "sample"):
        measure.clean_environment()
    if args.step == "prepare":
        prepare(root, (args.prepare_length,) if args.prepare_length else LENGTHS)
    elif args.step == "sample":
        audit(root, "paths")
        reads.sample(root, args.cpu)
        if not audit(root, "reads"):
            writes.sample(root, args.cpu)
        audit(root, "replay")
    else:
        audit(root, args.step)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    main()
