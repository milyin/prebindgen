"""Run just the two ID 55 single-row loops on the writer study's three builds."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import platform
import re
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from audit_inline import PINS
from builds import LENGTHS, build, hinted_source, measure, run, write
from controls import eligible
from experiment import diagnostics, load, wait_quiet
import linked
import recover
from recover import series

SOURCE = measure.HERE / "reads/reads.c"
LOOPS = ("single", "conditional")
KINDS = ("time", "count", "san")


def configure():
    # Keep reads.c operation numbers. Both operations add 55 on every success.
    run.OPS = (*run.OPS[:7], "storage_get_conditional")
    recover.CASES = [(op, 1, label) for op in (2, 7) for label in (0, 1)]
    recover.PINS = series.SIDES = PINS
    series.INPUTS = [*measure.compare.FIXTURE, Path(measure.__file__), SOURCE,
                     HERE.parent / "builds.py", Path(build.__file__), Path(linked.__file__),
                     Path(diagnostics.__file__)]
    recover.INPUTS = [Path(__file__), Path(series.__file__), Path(recover.__file__),
                      HERE.parent / "controls.py", HERE.parent.parent / "experiment.py"]


def exports(abi):
    if abi == "legacy":
        return "storage_get", "payload_drop"
    return "labelled_storage_get", "labelled_drop_payload"


def listing(file, name):
    lines = []
    for pc, raw, asm in diagnostics.instructions(file, name):
        lines.append(f"{pc:x}  {raw.hex():22} {asm}")
    assert lines, name
    return lines


def paths(dest, abi):
    # Legacy forwards through a GOT slot. Check the linked destination too.
    lib = dest / run.LIB
    code = {name: listing(dest / "time", name) for name in LOOPS}
    getter, drop = exports(abi)
    code.update({name: listing(lib, name) for name in (getter, drop)})
    if abi == "legacy":
        call = next(line for line in code[getter] if "call " in line)
        slot = diagnostics.reference(call)
        target, = re.findall(rf"^0*{slot:x}\s+\w+\s+R_X86_64_RELATIVE\s+(\w+)$",
                             run.output("readelf", "-Wr", lib), re.M)
        name, = re.findall(rf"^0*{int(target, 16):x} [tT] (_ZN13perftest_flat\d+storage_get17h\w+)$",
                           run.output("nm", lib), re.M)
        code[name] = listing(lib, name)
    return code


def prepare(root, n):
    src = root / str(n)
    base = src / "singles"
    base.mkdir()
    info = dict(fixture=run.hashes(series.INPUTS), lock=run.hashes([root / "develop.lock"]),
                cache=build.identity(Path(os.environ["CARGO_HOME"])),
                hinted_sha256=sha256(hinted_source()).hexdigest(),
                rounds=recover.ROUNDS, ms=recover.MS, flags=run.FLAGS, sanitizers=measure.SAN,
                rustc=run.output("rustc", "-vV"), cargo=run.output("cargo", "-V"),
                jobs=os.environ["CARGO_BUILD_JOBS"], cc=run.output("cc", "--version").splitlines()[0],
                ld=run.output("ld", "-v"), kernel=platform.release(), glibc=platform.libc_ver(),
                python=platform.python_version(),
                model=run.output("grep", "-m1", "model name", "/proc/cpuinfo").split(": ")[1])
    prior = HERE.parent / "results" / str(n)
    previous = load(prior / "links.json")
    assert info["lock"] == previous["lock"] and info["hinted_sha256"] == previous["hinted_sha256"]
    assert info["cache"]["bytes"] == previous["cache"]["bytes"]
    os.environ.update(ASAN_OPTIONS="detect_leaks=1", UBSAN_OPTIONS="halt_on_error=1")
    for side, pin in PINS.items():
        abi = "legacy" if side == "legacy" else "develop"
        original = src / side
        record = info[side] = load(original / "info.json")
        assert record["revision"] == pin
        for key in ("cargo", "profiles"):
            assert record[key] == previous[side][key]
        assert record["source_root"] == info["legacy"]["source_root"]
        assert record["source_root"]["bytes"] == n
        assert record["sha256"] == run.hashes(original / name for name in record["sha256"])
        measure.check_sources(abi, pin, original)
        dest = base / side
        dest.mkdir()
        for name in ("bindings.h", "bindings.rs", run.LIB):
            (dest / name).symlink_to(original / name)
        lib = original / run.LIB
        assert "LLD 21.1.8" in run.output("readelf", "-p", ".comment", lib)
        record["linker"] = "LLD 21.1.8"
        writer = linked.inspect(lib, abi)
        reference = (prior / f"{side}.txt").read_text().splitlines()
        record["writer_changes"] = {str(i): new for i, (old, new) in enumerate(
            zip(reference, writer.splitlines(), strict=True), 1) if old != new}
        record["writer_sha256"] = sha256(writer.encode()).hexdigest()
        for kind in KINDS:
            measure.client(dest, abi, SOURCE, kind)
            assert lib.samefile(run.output(dest / kind))
        record["checks"] = ["optimized", "count", "ASan+UBSan+leaks"]
        record["sha256"] = run.hashes(dest / name for name in series.ARTIFACTS)
        record["linked"] = paths(dest, abi)
        record["linked_sha256"] = sha256(json.dumps(record["linked"], sort_keys=True).encode()).hexdigest()
    for name in KINDS:
        assert info["develop"]["sha256"][name] == info["hint"]["sha256"][name]
    write(base / "build.json", info)
    (root / "singles").mkdir(exist_ok=True)
    (root / "singles" / str(n)).symlink_to(base / "results")


def sample(root, cpu):
    for goal in (1, 2):
        for n in LENGTHS:
            base = root / str(n) / "singles"
            path = base / "results/provenance.json"
            while True:
                windows = load(path)["windows"] if path.exists() else []
                if sum(eligible(dict(item, cpu=cpu)) for item in windows) >= goal:
                    break
                print(n, "attempt", len(windows) + 1, flush=True)
                wait_quiet(cpu)
                recover.append(base, cpu)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=("prepare", "sample"))
    parser.add_argument("root", type=Path)
    parser.add_argument("--cpu", type=int, default=3)
    args = parser.parse_args()
    configure()
    measure.clean_environment()
    if args.step == "prepare":
        for length in LENGTHS:
            prepare(args.root.resolve(), length)
    else:
        sample(args.root.resolve(), args.cpu)
