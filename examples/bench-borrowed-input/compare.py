"""Collect or replay the generated borrowed-input comparison on Linux."""
import argparse
import csv
import json
import os
from pathlib import Path
import platform
from statistics import median
import subprocess
import sys

HERE = Path(__file__).resolve().parent
HANDLES = HERE.parent / "bench-gc-handles/comparison"
sys.path.insert(0, str(HANDLES))
from run import BATCHES, CALLBACKS, FLAGS, ROUNDS, artifacts, digest, java, prepare, schedule
from analyze import summarize

COMMITS = {"A": "5e149f869710dfb71162c5af854c20e3ccb44cef",
           "B": "e4f6d5f15863bfb7afd783a1aa34ee5dc3b572cf"}
COUNTS = {"flat": 100000, "object": 3000}
WARMUP = 20
HEADER = ["round", "control", "position", "build", "path", "count", "sink",
          *(f"warm{i}" for i in range(WARMUP)), *(f"ns{i}" for i in range(BATCHES)), "median_ns"]


def launches():
    order = list(schedule())
    for i in range(ROUNDS):
        controls = list(COUNTS)
        if i % 4 >= 2:
            controls.reverse()
        for control in controls:
            count = COUNTS[control]
            for r, pos, build in order[4*i:4*i+4]:
                path = control if build == "A" else "flat"
                yield r, control, pos, build, path, count, 64 * count


def output(*args, cwd=None):
    return subprocess.check_output(args, cwd=cwd, stderr=subprocess.STDOUT, text=True).strip()


def build_fixture(root, name):
    checkout = root / (name + "-src")
    out = root / name
    commit = output("git", "rev-parse", "HEAD", cwd=checkout)
    if commit != COMMITS[name] or output("git", "status", "--porcelain", cwd=checkout):
        raise ValueError(f"{name} requires a clean checkout of {COMMITS[name]}")
    snapshot = HANDLES / f"{name}.lock.snapshot"
    lock = out / "fixture/Cargo.lock"
    lock.parent.mkdir(parents=True, exist_ok=True)
    lock.write_bytes(snapshot.read_bytes())
    sources = out / "sources"
    sources.mkdir(exist_ok=True)
    (sources / "flat.rs").write_bytes((HERE / "flat.rs").read_bytes())
    (sources / "bindings.rs").write_bytes((HERE / f"{name}.rs").read_bytes())
    driver = (HERE / "Bench.kt").read_bytes() + (HERE / f"{name}.kt").read_bytes()
    (sources / "Bench.kt").write_bytes(driver)
    generated, jar = prepare(checkout, out, sources, "Bench.kt")
    if digest(lock) != digest(snapshot):
        raise ValueError("dependency lock changed")
    files = [generated / "bindings.rs", *sorted((generated / "kotlin").rglob("*.kt"))]
    info = {
        "commit": commit, "lock_sha256": digest(lock), "sha256": artifacts(out),
        "generated_sha256": {str(p.relative_to(generated)): digest(p) for p in files},
        "native_class": output("javap", "-classpath", jar, "-p", "-s", "bench.JNINative"),
        "checked_jni": {},
    }
    for path in (COUNTS if name == "A" else ["flat"]):
        result = java(out, path, "check", check=True)
        if result.stderr or result.stdout.splitlines() != [
            "ones=64 distinct=274877908960", "ones=64 distinct=274877908960", "single=64 OK"
        ]:
            raise RuntimeError(result.stdout + result.stderr)
        info["checked_jni"][path] = result.stdout
    return info


def measure(root, build, path, count, sink):
    result = java(root / build, path, WARMUP, BATCHES, count)
    lines = result.stdout.splitlines()
    if result.stderr or len(lines) != WARMUP + BATCHES:
        raise ValueError(result.stdout + result.stderr)
    times = []
    for batch, line in enumerate(lines, -WARMUP):
        *keys, elapsed = map(int, line.split(","))
        if keys != [batch, count, sink] or elapsed <= 0:
            raise ValueError(line)
        times.append(elapsed)
    return [*times, median(times[WARMUP:]) / count]


def collect(root):
    if (root / "samples.csv").exists() or (root / "artifacts.json").exists():
        raise ValueError("choose a fresh output directory")
    for key in os.environ:
        if key.startswith("CARGO_PROFILE_RELEASE_") or key in (
            "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "JDK_JAVA_OPTIONS", "JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS"
        ):
            raise ValueError(f"unset {key} for matched defaults")
    builds = {name: build_fixture(root, name) for name in COMMITS}
    fixture = [*sorted(HERE.glob("*.rs")), *sorted(HERE.glob("*.kt")), HERE / "protocol.md",
               Path(__file__), CALLBACKS / "prepare.py", HANDLES / "run.py", HANDLES / "analyze.py"]
    cpu = min(os.sched_getaffinity(0))
    info = {
        "builds": builds, "profile": "release", "flags": FLAGS, "logical_cpu": cpu,
        "rustc": output("rustc", "-V"), "cargo": output("cargo", "-V"),
        "java": output("java", "-version"), "kotlin": output(os.environ.get("KOTLINC", "kotlinc"), "-version"),
        "kernel": platform.release(), "architecture": platform.machine(),
        "cpu": next(line.split(":", 1)[1].strip() for line in Path("/proc/cpuinfo").read_text().splitlines()
                    if line.startswith("model name")),
        "fixture_sha256": {p.name: digest(p) for p in fixture},
    }
    os.sched_setaffinity(0, {cpu})
    with (root / "samples.csv").open("x", newline="") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        writer.writerow(HEADER)
        for keys in launches():
            writer.writerow([*keys, *measure(root, *keys[3:])])
            if keys[2] == 4:
                stream.flush()
                print(f"round {keys[0]}/{ROUNDS} {keys[1]}", flush=True)
    for name in COMMITS:
        if artifacts(root / name) != builds[name]["sha256"]:
            raise RuntimeError("artifact changed")
    (root / "artifacts.json").write_text(json.dumps(info, indent=2) + "\n")


def replay(root):
    groups = {case: [] for case in COUNTS}
    with (root / "samples.csv").open(newline="") as stream:
        rows = csv.reader(stream)
        if next(rows) != HEADER:
            raise ValueError("unexpected CSV header")
        for keys in launches():
            row = next(rows)
            if len(row) != len(HEADER) or row[:len(keys)] != list(map(str, keys)):
                raise ValueError(f"expected {keys}, found {row}")
            _, control, pos, build, _, count, _ = keys
            ns = list(map(int, row[len(keys):-1]))
            score = median(ns[WARMUP:]) / count
            if min(ns) <= 0 or score != float(row[-1]):
                raise ValueError(f"bad timing or median in {row}")
            if pos == 1:
                groups[control].append({"A": [], "B": []})
            groups[control][-1][build].append(score)
        if next(rows, None) is not None:
            raise ValueError("extra rows")
    print("control round AB% BA% combined%")
    summaries = [summarize(case, rounds, True) for case, rounds in groups.items()]
    for case, count in COUNTS.items():
        calls = ROUNDS * 2 * BATCHES * count
        print(f"{case} per build: {calls} measured calls, sink {64 * calls}")
    print("| Control | A ns/op | B ns/op | Change % [interval] | AB % | BA % | A repeat % | B repeat % | B |")
    print("| --- |" + " ---: |" * 7 + " --- |")
    print(*summaries, sep="\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path, nargs="?", default=HERE)
    parser.add_argument("--collect", action="store_true", help="build, check and time before replay")
    args = parser.parse_args()
    if args.collect:
        collect(args.root.resolve())
    replay(args.root)
