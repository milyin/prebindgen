"""Build and check both revisions, then collect one balanced Linux run."""
import argparse
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
from statistics import median
import subprocess
import sys

HERE = Path(__file__).resolve().parent
CALLBACKS = HERE.parents[1] / "bench-callbacks"
sys.path.insert(0, str(CALLBACKS))
from prepare import prepare

COMMITS = {"A": "5e149f869710dfb71162c5af854c20e3ccb44cef",
           "B": "1fc74d2704b5484827ec374aa873a9e89698f53f"}
FLAGS = ["-Xms256m", "-Xmx256m", "-XX:+UseG1GC", "-Xbatch"]
CASES = ("plain-read", "managed-read", "plain-close", "managed-close")
ROUNDS, WARMUP, BATCHES, READS, CLOSES = 24, 10, 9, 250000, 50000
HEADER = ["round", "position", "build", "case", "count", "sink",
          *(f"ns{i}" for i in range(BATCHES)), "median_ns"]


def schedule():
    for r in range(1, ROUNDS + 1):
        for pos, name in enumerate("ABBA" if r % 2 else "BAAB", 1):
            yield r, pos, name


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def artifacts(root):
    return {"jar": digest(root / "bench.jar"),
            "native": digest(root / "target/release/libcallback_bench.so")}


def java(root, *args, check=False):
    result = subprocess.run([
        "java", *FLAGS, *(["-Xcheck:jni"] if check else []),
        f"-Djava.library.path={root / 'target/release'}",
        "-jar", str(root / "bench.jar"), *map(str, args),
    ], capture_output=True, text=True)
    if result.returncode:
        raise RuntimeError(result.stdout + result.stderr)
    return result


def build(root, name):
    checkout = root / (name + "-src")
    out = root / name
    commit = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=checkout, text=True).strip()
    if commit != COMMITS[name] or subprocess.check_output(["git", "status", "--porcelain"], cwd=checkout):
        raise ValueError(f"{name} requires a clean checkout of {COMMITS[name]}")
    lock = out / "fixture/Cargo.lock"
    lock.parent.mkdir(parents=True, exist_ok=True)
    snapshot = HERE / f"{name}.lock.snapshot"
    lock.write_bytes(snapshot.read_bytes())
    checks = {}
    for traced in (True, False):
        extra = (HERE / "drop.rs").read_text() if traced else ""
        generated, _ = prepare(checkout, out, HERE, "Bench.kt", extra)
        if digest(lock) != digest(snapshot):
            raise ValueError("dependency lock changed")
        result = java(out, "check", check=True)
        expected = ["plain closed 0", "plain closed 1", "managed closed 0", "managed closed 1"]
        if traced:
            expected.insert(2, "managed drop 4294967297")
            expected.insert(0, "plain drop -4294967297")
        if result.stdout.splitlines() != ["CHECK OK"] or result.stderr.splitlines() != expected:
            raise RuntimeError(result.stdout + result.stderr)
        checks["traced" if traced else "timed"] = {
            "sha256": artifacts(out), "stdout": result.stdout, "stderr": result.stderr,
        }
    sources = [generated / "bindings.rs", *sorted((generated / "kotlin").rglob("*.kt"))]
    return {"commit": commit, "lock_sha256": digest(lock), "checked_jni": checks,
            "generated_sha256": {str(p.relative_to(generated)): digest(p) for p in sources}}


def measure(root, writer, r, pos, name):
    result = java(root / name, WARMUP, BATCHES, READS, CLOSES)
    rows = result.stdout.splitlines()
    if result.stderr or len(rows) != len(CASES) * BATCHES:
        raise ValueError(result.stderr + result.stdout)
    samples = [[] for _ in CASES]
    for i, line in enumerate(rows):
        batch, index = divmod(i, len(CASES))
        case = index if batch % 2 == 0 else len(CASES) - 1 - index
        count, sink = totals(case)
        *keys, elapsed = map(int, line.split(","))
        if keys != [batch, case, count, sink] or elapsed <= 0:
            raise ValueError(line)
        samples[case].append(elapsed)
    for case, ns in enumerate(samples):
        count, sink = totals(case)
        writer.writerow([r, pos, name, CASES[case], count, sink, *ns, median(ns) / count])


def totals(case):
    return (READS, 7 * READS) if case < 2 else (CLOSES, CLOSES)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path, help="directory with clean A-src and B-src worktrees")
    args = parser.parse_args()
    root = args.root.resolve()
    if (root / "samples.csv").exists():
        parser.error("keep previous results and choose a fresh directory")
    for key in os.environ:
        if key.startswith("CARGO_PROFILE_RELEASE_") or key in (
            "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "JDK_JAVA_OPTIONS", "JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS"
        ):
            parser.error(f"unset {key} for matched defaults")
    builds = {name: build(root, name) for name in COMMITS}

    def version(command):
        return subprocess.check_output(command, stderr=subprocess.STDOUT, text=True).strip()

    fixture = [*sorted(HERE.glob("*.rs")), HERE / "Bench.kt", HERE / "protocol.md",
               Path(__file__), CALLBACKS / "prepare.py"]
    info = {
        "builds": builds, "profile": "release", "flags": FLAGS,
        "rustc": version(["rustc", "-V"]), "cargo": version(["cargo", "-V"]),
        "java": version(["java", "-version"]),
        "kotlin": version([os.environ.get("KOTLINC", "kotlinc"), "-version"]),
        "kernel": platform.release(), "architecture": platform.machine(),
        "cpu": next(line.split(":", 1)[1].strip() for line in Path("/proc/cpuinfo").read_text().splitlines()
                    if line.startswith("model name")),
        "fixture_sha256": {p.name: digest(p) for p in fixture},
    }
    cpu = min(os.sched_getaffinity(0))
    os.sched_setaffinity(0, {cpu})
    info["logical_cpu"] = cpu
    with (root / "samples.csv").open("x", newline="") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        writer.writerow(HEADER)
        for r, pos, name in schedule():
            measure(root, writer, r, pos, name)
            if pos == 4:
                print(f"round {r}/{ROUNDS}", flush=True)
    for name in COMMITS:
        if artifacts(root / name) != builds[name]["checked_jni"]["timed"]["sha256"]:
            raise RuntimeError("artifact changed")
    (root / "artifacts.json").write_text(json.dumps(info, indent=2) + "\n")


if __name__ == "__main__":
    main()
