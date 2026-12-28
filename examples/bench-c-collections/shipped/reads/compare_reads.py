"""Build shipped releases, append a 100 ms owned-read series or replay the archive."""
import argparse
import json
import os
from pathlib import Path
import re
import sys
import time

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "slots"))
import series
from series import measure, run

REV = "ef6ea22c59e0110ae8ff824f2a2c806daa68b2cd"


def checksum(op, n, label):
    return 55 if n == 1 else 120


def configure():
    # Keep the original sampler's operation IDs and positive allocation probe.
    measure.REV = series.REV = REV
    series.SIDES = dict(zip(run.SIDES, (run.LEGACY, REV)))
    series.SOURCE = HERE / "reads.c"
    series.INPUTS = [*measure.compare.FIXTURE, measure.compare.HERE / "recheck.py",
                     Path(measure.__file__), Path(series.__file__), series.SOURCE, Path(__file__)]
    series.checksum = checksum
    run.OPS += ("conditional_get", "conditional_get_vec")
    run.CASES = [(op, n, label) for op, n in ((2, 1), (4, 16), (7, 1), (8, 16))
                 for label in (0, 1)]


def symbols(side):
    if side == "legacy":
        return (["single", "conditional", "vector", "conditional_vec"],
                ["storage_get", "payload_drop", "storage_get_vec", "perftest_free"])
    return (["single", "conditional", "vector"],
            ["labelled_storage_get", "labelled_drop_payload", "labelled_storage_get_vec",
             "labelled_batch_view", "labelled_drop_batch"])


def clients(base):
    series.clients(base)
    path = base / "build.json"
    info = json.loads(path.read_text())
    info["objdump"] = run.output("objdump", "--version").splitlines()[0]
    info["ld"] = run.output("ld", "-v")
    for side in run.SIDES:
        linked = {}
        for binary, names in zip(("time", run.LIB), symbols(side)):
            for name in names:
                code = run.output("objdump", "-d", "--no-show-raw-insn",
                                  "--disassemble=" + name, base / side / binary)
                # Omit local filenames and unrelated sections.
                match = re.search(rf"^[0-9a-f]+ <{name}>:\n(?:[ \t]+[0-9a-f]+:.*\n?)+", code, re.M)
                assert match, name
                linked[name] = match[0].rstrip().splitlines()
        check_code(side, linked)
        info[side]["linked"] = linked
    path.write_text(json.dumps(info, indent=2) + "\n")


def check_code(side, linked):
    loops, exports = symbols(side)
    assert set(linked) == set(loops + exports)
    for symbol, lines in linked.items():
        address = int(lines[0].split()[0], 16)
        print(side, symbol, hex(address), "offset", address % 64)
        if symbol in loops:
            assert address % 64 == 0
            calls = re.findall(r"\bcall\s+.*?<([\w]+)", "\n".join(lines))
            if symbol in ("single", "conditional"):
                expected = exports[:2]
            elif side == "legacy":
                expected = ["storage_get_vec", "payload_drop", "perftest_free"]
            else:
                expected = exports[2:]
            # GCC can duplicate the final free on distinct exit paths.
            assert set(calls) - {"__stack_chk_fail"} == set(expected), (symbol, calls)
            # GCC 15.2 on x86-64 compares the label at byte 32 with null.
            tests_label = any("cmpq" in line and "$0x0,0x20(" in line for line in lines)
            assert tests_label == symbol.startswith("conditional")
            assert any("add" in line and "(" in line for line in lines)


def replay(out, minimum):
    series.replay(out, minimum)
    info = json.loads((out / "provenance.json").read_text())
    cargo = ["cargo", "build", "--release", "--locked", "-p", "perftest-c",
             "--config", "profile.release.build-override.opt-level=3",
             "--message-format=json-render-diagnostics"]
    for side in run.SIDES:
        assert info[side]["cargo"] in (cargo, cargo + ["--offline"])
        check_code(side, info[side]["linked"])
    for name in info["windows"]:
        folder = out / name
        print(name)
        measure.recheck.by_order(folder)
        counts = measure.verify.read_rows(folder / "counts.csv", ["op", "n", "label", "side", "repeat"])
        for (_, n, label, side, _), row in counts.items():
            blocks = (2 if side == "legacy" else 1) if n == "16" else 0
            strings = int(n) * int(label)
            expected = (blocks + 2 * strings, 0, blocks * 640 + strings * 38)
            assert tuple(int(row[k]) for k in ("alloc", "realloc", "bytes")) == expected


def idle_launch(dest, kind, case=None, ms=0, execute=run.execute):
    # Yield between launches when another benchmark or a build needs the host.
    while True:
        for path in Path("/proc").glob("[0-9]*/comm"):
            try:
                name = path.read_text().strip()
            except (OSError, UnicodeError):
                continue
            if name in ("java", "time", "cargo", "rustc", "cc1", "cc1plus", "ld"):
                print("waiting for", name, flush=True)
                time.sleep(2)
                break
        else:
            return execute(dest, kind, case, ms)


def main():
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--build", type=Path, help="empty directory for matched release builds")
    mode.add_argument("--measure", type=Path, help="append one series to a previous build")
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--cpu", type=int)
    parser.add_argument("--yield-host", action="store_true", help="defer launches during other timings and builds")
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
        if args.yield_host:
            run.execute = idle_launch
        series.append(base, args.cpu)
        replay(base / "results", 1)
    else:
        replay(HERE / "results", 2)


if __name__ == "__main__":
    main()
