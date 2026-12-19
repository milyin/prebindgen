#!/usr/bin/env python3
"""Compare the same storage workload across two generated C ABIs on glibc Linux."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import random
import shutil
import statistics
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
LEGACY = "5e149f869710dfb71162c5af854c20e3ccb44cef"
DEVELOP = "da931f3dbf041cfa6f9765da19aa9863a4a55323"
SIDES = ("legacy", "develop")
OPS = ("control", "storage_put_by_take", "storage_get", "storage_put_slice", "storage_get_vec")
CASES = [(op, n, label) for op, sizes in enumerate(((0,), (1,), (1,), (0, 16), (0, 16)))
         for n in sizes for label in ((0, 1) if op else (0,))]
FLAGS = ["-std=gnu11", "-O3", "-fno-plt", "-Wall", "-Wextra", "-Werror"]
LIB = "libperftest_c.so"


def output(*args, cwd=ROOT):
    return subprocess.check_output(args, cwd=cwd, text=True).strip()


def hashes(paths):
    return {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in paths}


def build(dest, side, rev, offline):
    project = dest / "source"
    project.mkdir(parents=True)
    # Use the revision's own manifests, runtime, proc macro and generator.
    with subprocess.Popen(["git", "archive", rev], cwd=ROOT, stdout=subprocess.PIPE) as archive:
        subprocess.run(["tar", "-x", "-C", project], stdin=archive.stdout, check=True)
        if archive.wait():
            raise RuntimeError("git archive failed")
    for tool, option in (("rustc", "-vV"), ("cargo", "-V")):
        if output(tool, option, cwd=project) != output(tool, option):
            raise RuntimeError("toolchain mismatch")
    shutil.copyfile(HERE / f"{side}.lock.snapshot", project / "Cargo.lock")
    flat = project / "examples/perftest-flat/src/lib.rs"
    flat.write_text((HERE / "flat.rs").read_text() + (HERE / f"{side}-flat.rs").read_text())
    adapter = project / "examples/perftest-c"
    shutil.copyfile(HERE / f"{side}.rs", adapter / "build.rs")
    (adapter / "src/lib.rs").write_text(
        '#![allow(non_camel_case_types, unused_variables)]\n'
        'include!(concat!(env!("OUT_DIR"), "/bindings.rs"));\n'
    )
    # Cargo normally leaves build dependencies (including the generator)
    # unoptimized even for a release cdylib.
    cmd = ["cargo", "build", "--release", "--locked", "-p", "perftest-c",
           "--config", "profile.release.build-override.opt-level=3",
           "--message-format=json-render-diagnostics"]
    if offline:
        cmd.append("--offline")
    messages = [json.loads(line) for line in output(*cmd, cwd=project).splitlines()]
    artifact, = [m for m in messages if m["reason"] == "compiler-artifact"
                 and "cdylib" in m["target"]["kind"]]
    generator, = [m for m in messages if m["reason"] == "compiler-artifact"
                  and m["target"]["name"] == "prebindgen_c"]
    profiles = {"library": artifact["profile"], "generator": generator["profile"]}
    for profile in profiles.values():
        if profile["opt_level"] != "3" or profile["debug_assertions"]:
            raise RuntimeError("unexpected Cargo profile")
    generated, = [Path(m["out_dir"]) for m in messages
                  if m["reason"] == "build-script-executed" and m["package_id"] == artifact["package_id"]]
    library, = [Path(f) for f in artifact["filenames"] if Path(f).name == LIB]
    shutil.copyfile(library, dest / LIB)
    for name in ("bindings.rs", "bindings.h"):
        shutil.copyfile(generated / name, dest / name)
    for kind in ("time", "count"):
        flags = FLAGS + (["-DLEGACY"] if side == "legacy" else [])
        if kind == "count":
            flags += ["-DCOUNT", HERE / "counter.c"]
        subprocess.run(["cc", *flags, HERE / "driver.c", "-I.", "-L.", "-lperftest_c",
                        "-Wl,-rpath,$ORIGIN", "-ldl", "-o", kind], cwd=dest, check=True)
    return dict(revision=rev, cargo=cmd, profiles=profiles,
                sha256=hashes(dest / f for f in ("bindings.h", "bindings.rs", LIB, "time", "count")))


def execute(dest, kind, case=None, ms=0):
    command = [dest / kind]
    if case is None and kind == "time":
        command = ["valgrind", "--quiet", "--leak-check=full", "--error-exitcode=9", *command]
    if case is not None:
        command.extend(map(str, (*case, ms)))
    library, *rows = output(*command).splitlines()
    if not (dest / LIB).samefile(library):
        raise RuntimeError("wrong dynamic library")
    if case is not None:
        row, = rows
        return tuple(map(int, row.split(",")))


def measure(out, rounds, ms):
    counts = {}
    with (out / "counts.csv").open("w") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow("op,n,label,side,repeat,alloc,realloc,bytes,free".split(","))
        for side in SIDES:
            execute(out / side, "time")
            execute(out / side, "count")
            for case in CASES:
                op, n, label = case
                for repeat in range(2):
                    values = execute(out / side, "count", case)
                    if case == (1, 1, 1) and not values[0]:
                        raise RuntimeError("missing labelled take allocations")
                    if counts.setdefault((case, side), values) != values:
                        raise RuntimeError("allocation counts changed across processes")
                    writer.writerow([OPS[op], n, label, side, repeat, *values])
                if side == "legacy" and case == (4, 16, 0) and values != (2, 0, 1280, 2):
                    raise RuntimeError("check interception of Vec and returned row allocations")
    samples = {case: [] for case in CASES}
    rng = random.Random(989)
    with (out / "samples.csv").open("w") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow("op,n,label,round,slot,side,calls,wall_ns,cpu_ns,sum".split(","))
        for r in range(rounds):
            order = (0, 1, 1, 0) if r % 2 == 0 else (1, 0, 0, 1)
            for case in rng.sample(CASES, len(CASES)):
                op, n, label = case
                pair = [[], []]
                for slot, i in enumerate(order):
                    values = execute(out / SIDES[i], "time", case, ms)
                    calls, wall, cpu, checksum = values
                    pair[i].append(wall / calls)
                    writer.writerow([OPS[op], n, label, r, slot, SIDES[i], *values])
                samples[case].append(pair)
            f.flush()
            print("round", r + 1, "of", rounds, flush=True)
    return samples, counts


def summarize(out, samples, counts):
    median = statistics.median

    def spread(values):
        q1, mid, q3 = statistics.quantiles(values, n=4, method="inclusive")
        return [round(x, 3) for x in (q1, mid, q3)]

    results = {}
    for case in CASES:
        op, n, label = case
        name = f"{OPS[op]} {n} {'str' if label else 'null'}" if op else OPS[op]
        pairs = samples[case]
        deltas = [100 * (median(b) / median(a) - 1) for a, b in pairs]
        noise = [100 * abs(y / x - 1) for pair in pairs for x, y in pair]
        threshold = statistics.quantiles(noise, n=10, method="inclusive")[8]
        change = median(deltas)
        agrees = sum(d * change > 0 for d in deltas)
        repeatable = agrees >= 0.875 * len(pairs) and abs(change) > threshold
        results[name] = dict(
            wall_ns={side: spread([x for pair in pairs for x in pair[i]])
                     for i, side in enumerate(SIDES)},
            change_pct=spread(deltas), same_build_abs_pct=spread(noise),
            noise_p90_pct=round(threshold, 3), agreeing_rounds=agrees,
            repeatable=repeatable,
            alloc_realloc_bytes_free={s: counts[case, s] for s in SIDES},
        )
        print(name, results[name]["wall_ns"], spread(deltas), round(threshold, 2), agrees, repeatable)
    (out / "summary.json").write_text(json.dumps(results, indent=2) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path)
    parser.add_argument("--develop", default=DEVELOP)
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--cpu", type=int, required=True)
    parser.add_argument("--rounds", type=int, default=16)
    parser.add_argument("--ms", type=int, default=18)
    args = parser.parse_args()
    if args.rounds < 2 or args.rounds % 2 or args.ms < 1:
        parser.error("use an even number of rounds >= 2 and a positive target duration")
    if args.cpu not in os.sched_getaffinity(0):
        parser.error("choose an available CPU")
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    if any(out.iterdir()):
        parser.error("use an empty output directory")
    for key in list(os.environ):
        if key.startswith(("CARGO_PROFILE_", "RUSTC_", "CARGO_TARGET_", "CARGO_BUILD_RUST")) or key in (
            "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "LD_PRELOAD", "LD_LIBRARY_PATH", "RUSTC"
        ):
            del os.environ[key]
    fixture = [HERE / "run.py", *HERE.glob("*.rs"), *HERE.glob("*.c"), *HERE.glob("*.snapshot")]
    info = dict(fixture=hashes(sorted(fixture)), rustc=output("rustc", "-vV"), cargo=output("cargo", "-V"),
                cc=output("cc", "--version").splitlines()[0], flags=FLAGS, kernel=platform.release(),
                glibc=platform.libc_ver(), valgrind=output("valgrind", "--version"),
                cpu=args.cpu, model=output("grep", "-m1", "model name", "/proc/cpuinfo").split(": ")[1],
                rounds=args.rounds, ms=args.ms, python=platform.python_version())
    develop = output("git", "rev-parse", "--verify", f"{args.develop}^{{commit}}")
    with ThreadPoolExecutor(max_workers=2) as pool:
        builds = {side: pool.submit(build, out / side, side, rev, args.offline)
                  for side, rev in zip(SIDES, (LEGACY, develop))}
        for side, job in builds.items():
            info[side] = job.result()
    os.sched_setaffinity(0, {args.cpu})
    samples, counts = measure(out, args.rounds, args.ms)
    for side in SIDES:
        frozen = info[side]["sha256"]
        if frozen != hashes(out / side / f for f in frozen):
            raise RuntimeError("artifacts changed")
    if info["fixture"] != hashes(fixture):
        raise RuntimeError("fixture changed")
    (out / "provenance.json").write_text(json.dumps(info, indent=2) + "\n")
    summarize(out, samples, counts)


if __name__ == "__main__":
    main()
