"""Measure retained ID sums with the shipped harness, or replay the archive."""
import argparse
import json
import os
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "slots"))
import series
from series import measure, run

REV = "9b9ef1b2681ec9aebc3374159a8f3d1971f325e8"


def checksum(op, n, label):
    return 55 if n == 1 else 120


def configure():
    # Use the slot runner's build, artifact checks and append-only 100 ms
    # series. Select the shipped callback grid and a separate C client.
    measure.REV = series.REV = REV
    series.SIDES = dict(zip(run.SIDES, (run.LEGACY, REV)))
    series.SOURCE = HERE / "ids.c"
    series.INPUTS = [*measure.compare.FIXTURE, measure.compare.HERE / "recheck.py",
                     Path(measure.__file__), Path(series.__file__), series.SOURCE, Path(__file__)]
    series.checksum = checksum
    run.CASES = measure.CASES["callbacks"]


def inspect(dest, side):
    # Keep only instructions and link addresses, without local file names.
    prefix = "" if side == "legacy" else "labelled_"
    symbols = {}
    for suffix in ("", "_vec"):
        for binary, name in (("time", "on_payload"), (run.LIB, prefix + "storage_callback")):
            symbol = name + suffix
            code = run.output("objdump", "-d", "--disassemble=" + symbol, dest / binary)
            match = re.search(rf"^[0-9a-f]+ <{symbol}>:\n(?:[ \t]+[0-9a-f]+:.*\n?)+", code, re.M)
            assert match, symbol
            symbols[symbol] = match[0].rstrip().splitlines()
    return symbols


def clients(base):
    series.clients(base)
    path = base / "build.json"
    info = json.loads(path.read_text())
    info["objdump"] = run.output("objdump", "--version").splitlines()[0]
    info["ld"] = run.output("ld", "-v")
    for side in run.SIDES:
        info[side]["linked"] = inspect(base / side, side)
    path.write_text(json.dumps(info, indent=2) + "\n")


def replay(out, minimum):
    series.replay(out, minimum)
    info = json.loads((out / "provenance.json").read_text())
    cargo = ["cargo", "build", "--release", "--locked", "-p", "perftest-c",
             "--config", "profile.release.build-override.opt-level=3",
             "--message-format=json-render-diagnostics"]
    for side in run.SIDES:
        assert info[side]["cargo"] in (cargo, cargo + ["--offline"])
        linked = info[side]["linked"]
        prefix = "" if side == "legacy" else "labelled_"
        assert set(linked) == {"on_payload", "on_payload_vec",
                               prefix + "storage_callback", prefix + "storage_callback_vec"}
        for symbol, lines in linked.items():
            address = int(lines[0].split()[0], 16)
            print(side, symbol, hex(address), "offset", address % 64)
        for symbol in ("on_payload", "on_payload_vec"):
            code = "\n".join(linked[symbol])
            assert "add" in code and "call" not in code and "imul" not in code
        assert "$0x28," in "\n".join(linked["on_payload_vec"])
    for name in info["windows"]:
        folder = out / name
        rows = measure.verify.read_rows(folder / "counts.csv", ["op", "n", "label", "side", "repeat"])
        assert all(int(row[k]) == 0 for row in rows.values() for k in ("alloc", "realloc", "bytes", "free"))
        print(name)
        measure.recheck.by_order(folder)


def main():
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--build", type=Path, help="empty directory for matched release builds")
    mode.add_argument("--measure", type=Path, help="append one series to a previous build")
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--cpu", type=int)
    args = parser.parse_args()
    configure()
    if args.build:
        measure.clean_environment()
        base = args.build.resolve()
        measure.build(base, args.offline)
        clients(base)
    elif args.measure:
        if args.cpu not in os.sched_getaffinity(0):
            parser.error("select an available --cpu")
        measure.clean_environment()
        base = args.measure.resolve()
        series.append(base, args.cpu)
        replay(base / "results", 1)
    else:
        replay(HERE / "results", 2)


if __name__ == "__main__":
    main()
