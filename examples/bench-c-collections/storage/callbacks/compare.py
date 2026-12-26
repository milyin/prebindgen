"""Measure the shipped C callback libraries with the storage sampler, or replay the CSVs."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import run
import verify

REVISION = "396926a6d051c03d4bb3f2d50a9f5205c8800b0a"
LOCKS = {"legacy": run.HERE / "legacy.lock.snapshot",
         "develop": run.ROOT / "examples/bench-jni-storage/B.lock.snapshot"}
FIXTURE = [*LOCKS.values(), HERE / "compare.py", HERE / "dispatch.c",
           run.HERE / "run.py", run.HERE / "counter.c", run.HERE / "verify.py"]


def build(dest, side, revision, offline):
    project = dest / "source"
    project.mkdir(parents=True)
    with subprocess.Popen(["git", "archive", revision], cwd=run.ROOT, stdout=subprocess.PIPE) as archive:
        subprocess.run(["tar", "-x", "-C", project], stdin=archive.stdout, check=True)
        if archive.wait():
            raise RuntimeError("git archive failed")
    shutil.copyfile(LOCKS[side], project / "Cargo.lock")
    for tool, option in (("rustc", "-vV"), ("cargo", "-V")):
        assert run.output(tool, option, cwd=project) == run.output(tool, option)
    cmd = ["cargo", "build", "--release", "--locked", "-p", "perftest-c",
           "--config", "profile.release.build-override.opt-level=3",
           "--message-format=json-render-diagnostics"]
    if offline:
        cmd.append("--offline")
    messages = [json.loads(line) for line in run.output(*cmd, cwd=project).splitlines()]
    artifacts = [m for m in messages if m["reason"] == "compiler-artifact"]
    library, = [m for m in artifacts if "cdylib" in m["target"]["kind"]]
    generator, = [m for m in artifacts if m["target"]["name"] == "prebindgen_c"]
    profiles = {"library": library["profile"], "generator": generator["profile"]}
    for p in profiles.values():
        assert p["opt_level"] == "3" and not p["debug_assertions"]
    generated, = [Path(m["out_dir"]) for m in messages
                  if m["reason"] == "build-script-executed" and m["package_id"] == library["package_id"]]
    so, = [Path(f) for f in library["filenames"] if Path(f).name == run.LIB]
    shutil.copyfile(so, dest / run.LIB)
    stem = "perftest" if side == "legacy" else "labelled"
    for ext in ("h", "rs"):
        shutil.copyfile(generated / f"{stem}.{ext}", dest / f"bindings.{ext}")
    for kind in ("time", "count"):
        flags = run.FLAGS + (["-DLEGACY"] if side == "legacy" else [])
        if kind == "count":
            flags += ["-DCOUNT", run.HERE / "counter.c"]
        subprocess.run(["cc", *flags, HERE / "dispatch.c", "-I.", "-L.", "-lperftest_c",
                        "-Wl,-rpath,$ORIGIN", "-ldl", "-o", kind], cwd=dest, check=True)
    return dict(revision=revision, cargo=cmd, profiles=profiles,
                sha256=run.hashes(dest / f for f in ("bindings.h", "bindings.rs", run.LIB, "time", "count")))


def checksum(op, n, label):
    return sum((i + 1) * (7 + i + 13 * label) for i in range(n))


def audit(out, revision):
    info = json.loads((out / "provenance.json").read_text())
    assert info["fixture"] == run.hashes(FIXTURE)
    assert info["ms"] == 18
    verify.verify_grid(out, info, revision, run.CASES, run.OPS, checksum)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path, nargs="?", help="empty output directory, omit to audit committed results")
    parser.add_argument("--cpu", type=int)
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--develop", default=REVISION)
    args = parser.parse_args()
    # Reserve the original five operation IDs so the sampler's put/get
    # allocator checks still apply only to the original storage workloads.
    run.OPS += ("storage_callback", "storage_callback_vec")
    run.CASES = [(op, n, label) for op, n in ((5, 1), (6, 16)) for label in (0, 1)]
    if not args.out:
        audit(HERE / "results", REVISION)
        return
    if args.cpu not in os.sched_getaffinity(0):
        parser.error("choose an available --cpu")
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    if any(out.iterdir()):
        parser.error("use an empty directory")
    for key in list(os.environ):
        if key.startswith(("CARGO_PROFILE_", "RUSTC_", "CARGO_TARGET_", "CARGO_BUILD_RUST")) or key in (
            "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "LD_PRELOAD", "LD_LIBRARY_PATH", "RUSTC"
        ):
            del os.environ[key]
    info = dict(fixture=run.hashes(FIXTURE), rustc=run.output("rustc", "-vV"), cargo=run.output("cargo", "-V"),
                cc=run.output("cc", "--version").splitlines()[0], flags=run.FLAGS, kernel=platform.release(),
                glibc=platform.libc_ver(), valgrind=run.output("valgrind", "--version"),
                cpu=args.cpu, model=run.output("grep", "-m1", "model name", "/proc/cpuinfo").split(": ")[1],
                rounds=16, ms=18, python=platform.python_version())
    revision = run.output("git", "rev-parse", "--verify", f"{args.develop}^{{commit}}")
    with ThreadPoolExecutor(max_workers=2) as pool:
        builds = {side: pool.submit(build, out / side, side, rev, args.offline)
                  for side, rev in zip(run.SIDES, (run.LEGACY, revision))}
        for side, job in builds.items():
            info[side] = job.result()
    os.sched_setaffinity(0, {args.cpu})
    samples, counts = run.measure(out, info["rounds"], info["ms"])
    for side in run.SIDES:
        frozen = info[side]["sha256"]
        assert frozen == run.hashes(out / side / f for f in frozen)
    (out / "provenance.json").write_text(json.dumps(info, indent=2) + "\n")
    run.summarize(out, samples, counts)
    audit(out, revision)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    main()
