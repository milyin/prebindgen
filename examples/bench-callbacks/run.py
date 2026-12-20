#!/usr/bin/env python3
"""Release JNI callback microbenchmark with a selectable generator checkout."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import statistics
import subprocess
import tempfile

from prepare import prepare

FIXTURE = Path(__file__).resolve().parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--checkout", type=Path, default=FIXTURE.parents[1])
parser.add_argument("--output", type=Path)
parser.add_argument("--jvms", type=int, default=3)
parser.add_argument("--iterations", type=int, default=200000)
parser.add_argument("--warmup", type=int, default=10)
parser.add_argument("--batches", type=int, default=9)
args = parser.parse_args()
if min(args.jvms, args.iterations, args.warmup, args.batches) < 1:
    parser.error("all measurement counts must be positive")
checkout = args.checkout.resolve()
output = args.output.resolve() if args.output else Path(tempfile.mkdtemp(prefix="callback-bench-"))
output.mkdir(parents=True, exist_ok=True)
out, jar = prepare(checkout, output, FIXTURE, "CallbackBench.kt")
validation = subprocess.run([
    "java", "-Xcheck:jni", "-Xms256m", "-Xmx256m", f"-Djava.library.path={output / 'target/release'}",
    "-jar", str(jar), "check",
], capture_output=True, text=True)
log = validation.stdout + validation.stderr
(output / "check.log").write_text(log)
validation.check_returncode()
if "CHECK OK" not in validation.stdout.splitlines() or "WARNING" in log:
    raise RuntimeError("JNI validation failed, see check.log")
samples = {case: [] for case in ("scalar", "record", "owned")}
for trial in range(args.jvms):
    result = subprocess.run(["java", "-Xms256m", "-Xmx256m", f"-Djava.library.path={output / 'target/release'}", "-jar", str(jar), str(args.iterations), str(args.warmup), str(args.batches)], text=True, capture_output=True)
    (output / f"run-{trial}.log").write_text(result.stdout + result.stderr)
    result.check_returncode()
    for line in result.stdout.splitlines():
        if line.startswith("BENCH,"):
            _, case, count, nanos = line.split(",")
            samples[case].append(int(nanos) / int(count))
    expected = (args.warmup + args.batches) * (args.iterations * (args.iterations - 1) // 2 + args.iterations ** 2 + args.iterations)
    expected = (expected + 2 ** 63) % (2 ** 64) - 2 ** 63
    if f"SINK,{expected}" not in result.stdout.splitlines():
        raise RuntimeError("callback results differ from the expected batch totals")
    for case in samples:
        if len(samples[case]) != (trial + 1) * args.batches:
            raise RuntimeError(f"incomplete measurements for {case}")
    print(f"JVM {trial + 1}/{args.jvms} complete", flush=True)
report = {
    "checkout": str(checkout),
    "commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=checkout, text=True).strip(),
    "dirty": bool(subprocess.check_output(["git", "status", "--porcelain"], cwd=checkout)),
    "cargo_lock_sha256": hashlib.sha256((output / "fixture/Cargo.lock").read_bytes()).hexdigest(),
    "fixture_sha256": hashlib.sha256(b"".join(
        (FIXTURE / name).read_bytes() for name in ("flat.rs", "bindings.rs", "CallbackBench.kt")
    )).hexdigest(),
    "profile": "release",
    "profile_environment": {key: value for key, value in os.environ.items() if key.startswith("CARGO_PROFILE_RELEASE_") or key in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS")},
    "rustc": subprocess.check_output(["rustc", "--version"], text=True).strip(),
    "java": subprocess.run(["java", "-version"], capture_output=True, text=True, check=True).stderr.strip(),
    "kotlin": subprocess.run([os.environ.get("KOTLINC", "kotlinc"), "-version"], capture_output=True, text=True, check=True).stderr.strip(),
    "iterations": args.iterations, "warmup": args.warmup, "batches": args.batches, "jvms": args.jvms,
    "median_ns_per_callback": {case: statistics.median(values) for case, values in samples.items()},
    "samples_ns_per_callback": samples,
}
(output / "results.json").write_text(json.dumps(report, indent=2) + "\n")
print(json.dumps(report["median_ns_per_callback"], indent=2))
