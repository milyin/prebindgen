"""Prepare and sample the three original callers on the inline-c releases."""
import argparse
from contextlib import redirect_stdout
from io import StringIO
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
import time
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
BUILDER = HERE.parent / "inline-c"
sys.path.insert(0, str(BUILDER))
from build_c import HINT, candidate
from build_clone import BASE, LENGTHS, lockfile, measure, run, write
from sample import load
from record_clone import BUILD_INPUTS
from controls import busy, eligible
import recover
from recover import series
from release import linked

PINS = dict(legacy=run.LEGACY, develop=BASE, trial=HINT)
CLIENTS = {
    "take": (measure.HERE / "take/take.c", "repeated", 1, 1),
    "ids": (measure.HERE / "ids/ids.c", "on_payload_vec", 6, 16),
    "weighted": (measure.compare.HERE / "dispatch.c", "batch", 6, 16),
}
BUILD = [*BUILD_INPUTS, BUILDER / "build_c.py"]
INPUTS = [Path(__file__), Path(series.__file__), Path(recover.__file__),
          HERE.parents[1] / "controls.py", HERE / "check_weighted.c",
          BUILDER / "layout.c", BUILDER / "write_count.c", Path(linked.entries.__file__),
          *(src for src, *_ in CLIENTS.values()), run.HERE / "counter.c", Path(run.__file__),
          Path(measure.__file__)]
CHECKS = ["time", "count", "san"]
SHARED = ("bindings.h", "bindings.rs", run.LIB)


def configure(client):
    _, _, op, size = CLIENTS[client]
    recover.CASES = [(op, size, label) for label in (0, 1)]
    recover.PINS = series.SIDES = PINS
    recover.INPUTS = series.INPUTS = INPUTS


def inspect_library(lib, side):
    # Reuse the release study's legacy names and relocation resolution.
    label = linked.storage_label if side == "legacy" else linked.label
    output = StringIO()
    with patch.object(linked.entries, "label", label), redirect_stdout(output):
        code = linked.entries.inspect(lib)
    for op in ("put_by_take", "callback_vec"):
        assert any(c.endswith(" -> rust." + op) for c in code["c." + op][2])
    return [line for line in output.getvalue().splitlines()
            if re.search(r"  (c|rust)\.(put_by_take|callback_vec)\b", line)]


def caller(exe, symbol, entry):
    code = run.output("objdump", "-dw", exe)
    body = re.search(rf"^[0-9a-f]+ <{symbol}>:\n(?:[ \t]+[0-9a-f]+:.*\n?)+", code, re.M)
    assert body
    calls = [line.strip() for line in code.splitlines() if re.search(rf"\bcall\s+\*.*<{entry}>", line)]
    assert calls and (symbol != "repeated" or any(line in body[0] for line in calls))
    return dict(calls=calls, body=[line.rstrip() for line in body[0].strip().splitlines()])


def binding(dest, entry):
    # The unmodified batch clients print dladdr(dispatch_item). Independently
    # resolve the actual batch call with glibc's loader outside timing.
    exe = dest / "time"
    result = subprocess.run([exe], capture_output=True, check=True, text=True,
                            env=dict(os.environ, LD_DEBUG="bindings", LC_ALL="C"))
    prefix = f"binding file {exe} [0] to "
    suffix = f" [0]: normal symbol `{entry}'"
    target, = [line.split(prefix)[1].removesuffix(suffix) for line in result.stderr.splitlines()
               if prefix in line and line.endswith(suffix)]
    assert (dest / run.LIB).samefile(target) and Path(target).samefile(result.stdout.strip())
    return dict(symbol=entry, sha256=run.hashes([Path(target)])[run.LIB])


def compile_probe(dest, flags, name, *sources):
    subprocess.run(["cc", *flags, *sources, "-I.", "-L.", "-lperftest_c",
                    "-Wl,-rpath,$ORIGIN", "-ldl", "-o", name], cwd=dest, check=True)


def check_client(src, side, client):
    configure(client)
    source, symbol, op, _ = CLIENTS[client]
    abi = "legacy" if side == "legacy" else "develop"
    original = src / side
    dest = src / client / side
    dest.mkdir(parents=True, exist_ok=True)
    for name in SHARED:
        if not (dest / name).exists():
            (dest / name).symlink_to(original / name)
        assert (dest / name).samefile(original / name)
    flags = run.FLAGS + (["-DLEGACY"] if abi == "legacy" else [])
    checks = list(CHECKS)
    for kind in checks:
        measure.client(dest, abi, source, kind)
    if client == "weighted":
        for kind, extra in (("single", []), ("single_san", measure.SAN)):
            compile_probe(dest, [*flags, *extra, "-I", source.parent], kind, HERE / "check_weighted.c")
            checks.append(kind)
    for kind in checks:
        assert (original / run.LIB).samefile(run.output(dest / kind))
    # ASan hooks check balanced bytes on steady replacements. The ordinary
    # counter also checks individual unbalanced ownership transitions.
    compile_probe(dest, [*flags, *measure.SAN, "-DCOUNT"], "san_count",
                  BUILDER / "write_count.c", source)
    counts = {kind: [run.execute(dest, kind, case) for case in recover.CASES]
              for kind in ("count", "san_count")}
    assert counts["count"] == counts["san_count"]
    entry = ("" if abi == "legacy" else "labelled_") + run.OPS[op]
    return dict(sha256=run.hashes(dest / k for k in series.ARTIFACTS), checks=checks,
                probes=run.hashes(dest / k for k in [*checks[3:], "san_count"]),
                loaded=binding(dest, entry),
                linked=caller(dest / "time", symbol, entry), counts=counts)


def prepare(root, n):
    src = root / str(n)
    out = root / "archive" / str(n)
    out.mkdir(parents=True, exist_ok=True)
    assert not any(out.glob("*/provenance.json"))
    info = load(root / "environment.json")
    assert info["inputs"] == run.hashes(BUILD)
    assert (root / "develop.lock").read_text() == lockfile()
    info.update(lock=run.hashes([root / "develop.lock"]), flags=run.FLAGS, san=measure.SAN,
                cc=run.output("cc", "--version").splitlines()[0], ld=run.output("ld", "-v"),
                kernel=platform.release(), libc=platform.libc_ver(), python=platform.python_version(),
                model=run.output("grep", "-m1", "model name", "/proc/cpuinfo").split(": ")[1],
                fixture=run.hashes(INPUTS), inspection=run.hashes([Path(linked.__file__)]))
    os.environ.update(ASAN_OPTIONS="detect_leaks=1", UBSAN_OPTIONS="halt_on_error=1")
    for side, pin in PINS.items():
        print(n, side, flush=True)
        dest = src / side
        record = info[side] = load(dest / "info.json")
        assert record["revision"] == pin and record["source_root"]["bytes"] == n
        assert run.hashes(dest / name for name in record["sha256"]) == record["sha256"]
        measure.check_sources(side, pin, dest)
        assert "LLD 21.1.8" in run.output("readelf", "-p", ".comment", dest / run.LIB)
        record["linker"] = "LLD 21.1.8"
        flags = run.FLAGS + (["-DLEGACY"] if side == "legacy" else [])
        subprocess.run(["cc", *flags, "-I.", BUILDER / "layout.c", "-o", "layout"], cwd=dest, check=True)
        record["layout"] = list(map(int, run.output(dest / "layout").split()))
        assert record["layout"] == [40, 8, 0, 8, 16, 24, 32]
        record["entries"] = inspect_library(dest / run.LIB, side)
        for client in CLIENTS:
            record[client] = check_client(src, side, client)
    write(out / "links.json", info)
    for client in CLIENTS:
        folder = src / client
        (out / client).mkdir(exist_ok=True)
        if not (folder / "results").exists():
            (folder / "results").symlink_to(out / client)
        data = dict(fixture=info["fixture"], links=run.hashes([out / "links.json"]),
                    client=client, rounds=recover.ROUNDS, ms=recover.MS)
        for side in PINS:
            data[side] = dict(sha256=info[side][client]["sha256"])
        write(folder / "build.json", data)


def quiet(cpu):
    mask = Path(f"/sys/devices/system/cpu/cpu{cpu}/topology/thread_siblings").read_text()
    bits = int(mask.replace(",", ""), 16)
    cpus = [f"cpu{i}" for i in range(bits.bit_length()) if bits & 1 << i]
    assert len(cpus) == 2
    while True:
        before = measure.stamp(cpus)
        time.sleep(5)
        window = dict(start=before, end=measure.stamp(cpus))
        if all(busy(window, c) < 10 for c in cpus):
            return window


def sample(root, cpu):
    for client in CLIENTS:
        configure(client)
        for goal in (1, 2):
            for n in LENGTHS:
                base = root / str(n) / client
                out = root / "archive" / str(n)
                assert (base / "results").resolve() == out / client
                assert load(base / "build.json")["links"] == run.hashes([out / "links.json"])
                path = base / "results/provenance.json"
                while True:
                    windows = load(path)["windows"] if path.exists() else []
                    if sum(eligible(dict(w, cpu=cpu)) for w in windows) >= goal:
                        break
                    index = len(windows) + 1
                    print(client, n, "attempt", index, flush=True)
                    for side in PINS:
                        for name in SHARED:
                            assert (base / side / name).samefile(base.parent / side / name)
                    before = quiet(cpu)
                    recover.append(base, cpu)
                    write(out / client / str(index) / "before.json", before)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=("prepare", "sample"))
    parser.add_argument("root", type=Path)
    parser.add_argument("--cpu", type=int, default=3)
    args = parser.parse_args()
    root = args.root.resolve()
    measure.clean_environment()
    assert candidate(root) == HINT
    if args.step == "prepare":
        for length in LENGTHS:
            prepare(root, length)
    else:
        sample(root, args.cpu)
