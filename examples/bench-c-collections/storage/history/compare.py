"""Measure the shipped Calculator ABIs, or replay both pairs without building."""
import argparse
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import run
from verify import read_rows

REVISIONS = {
    "legacy": run.LEGACY,
    "parent": "aba8af3a14b15991e7b6487bcc365c8c27aa8588",
    "rows": "75480014955c875746a9d03e400b31f9211fb15c",
}
LEGACY_LOCK = run.HERE / "legacy.lock.snapshot"
STACK_LOCK = run.ROOT / "examples/bench-jni-storage/B.lock.snapshot"
FIXTURE = [HERE / "compare.py", HERE / "history.c", run.HERE / "run.py",
           run.HERE / "counter.c", run.HERE / "verify.py", LEGACY_LOCK, STACK_LOCK]
FLAGS = ["-std=c11", "-O2", "-Wall", "-Wextra", "-Werror"]
run.LIB = "libexample_cbindgen.so"
# Leave the storage operation IDs intact. In particular, its scalar control
# omits the size from the summary key.
run.OPS += ("history",)
run.CASES = [(run.OPS.index("history"), n, 0) for n in (0, 1, 2, 16)]


def build(dest, side, revision):
    source = dest / "source"
    source.mkdir(parents=True)
    with subprocess.Popen(["git", "archive", revision], cwd=run.ROOT, stdout=subprocess.PIPE) as archive:
        subprocess.run(["tar", "-x", "-C", source], stdin=archive.stdout, check=True)
        if archive.wait():
            raise RuntimeError("git archive failed")
    legacy = side == "legacy"
    shutil.copyfile(LEGACY_LOCK if legacy else STACK_LOCK, source / "Cargo.lock")
    if side == "rows":
        # Record the added workspace dependency on prebindgen-declarations.
        run.output("cargo", "metadata", "--offline", "--format-version=1", cwd=source)
    cmd = ["cargo", "build", "--release", "--offline", "--locked", "-p", "example-cbindgen",
           "--message-format=json-render-diagnostics"]
    events = [json.loads(line) for line in run.output(*cmd, cwd=source).splitlines()]
    lib, = [e for e in events if e["reason"] == "compiler-artifact" and "cdylib" in e["target"]["kind"]]
    generated, = [Path(e["out_dir"]) for e in events if e["reason"] == "build-script-executed"
                  and e["package_id"] == lib["package_id"]]
    so, = [Path(f) for f in lib["filenames"] if Path(f).name == run.LIB]
    shutil.copyfile(so, dest / run.LIB)
    for ext in ("h", "rs"):
        path = generated / (("example_flat." if legacy else "bindings.") + ext)
        folder = "include" if legacy and ext == "h" else "generated"
        name = "example_flat_x86_64." + ext if legacy else path.name
        # The legacy build rewrites in-tree snapshots, so compare against Git.
        ref = f"{revision}:examples/example-cbindgen/{folder}/{name}"
        assert path.read_bytes() == subprocess.check_output(["git", "show", ref], cwd=run.ROOT)
        shutil.copyfile(path, dest / f"bindings.{ext}")
    for kind in ("time", "count"):
        flags = FLAGS + ["-D" + side.upper()]
        if kind == "count":
            flags += ["-DCOUNT", run.HERE / "counter.c"]
        subprocess.run(["cc", *flags, HERE / "history.c", "-I.", "-L.", "-lexample_cbindgen",
                        "-Wl,-rpath,$ORIGIN", "-ldl", "-o", kind], cwd=dest, check=True)
    return dict(revision=revision, profile=lib["profile"], cargo=cmd, sha256=artifacts(dest))


def artifacts(dest):
    return run.hashes(dest / name for name in
                      ("source/Cargo.lock", "bindings.h", "bindings.rs", run.LIB, "time", "count"))


def audit(out):
    info = json.loads((out / "provenance.json").read_text())
    assert info["fixture"] == run.hashes(FIXTURE) and info["flags"] == FLAGS
    assert (info["rounds"], info["ms"]) == (16, 18)
    for side, revision in REVISIONS.items():
        assert info[side]["revision"] == revision
        profile = info[side]["profile"]
        assert profile["opt_level"] == "3" and not profile["debug_assertions"]
    for control in ("legacy", "parent"):
        pair = out / control
        run.SIDES = (control, "rows")
        keys = ["op", "n", "label"]
        times = read_rows(pair / "samples.csv", keys + ["round", "slot"])
        allocs = read_rows(pair / "counts.csv", keys + ["side", "repeat"])
        samples, counts = {}, {}
        for case in run.CASES:
            _, n, _ = case
            key = "history", str(n), "0"
            samples[case] = []
            for r in range(16):
                runs = [[], []]
                for slot, i in enumerate((0, 1, 1, 0) if r % 2 == 0 else (1, 0, 0, 1)):
                    row = times.pop((*key, str(r), str(slot)))
                    calls = int(row["calls"])
                    assert row["side"] == run.SIDES[i] and calls > 0
                    assert int(row["sum"]) == n * calls and min(int(row[k]) for k in ("wall_ns", "cpu_ns")) > 0
                    runs[i].append(int(row["wall_ns"]) / calls)
                samples[case].append(runs)
            present = int(n > 0)
            expected = {"legacy": (2 * present, 16 * n), "parent": (1 + present, 24 + 8 * n),
                        "rows": (present, 8 * n)}
            for side in run.SIDES:
                allocations, size = expected[side]
                for repeat in ("0", "1"):
                    row = allocs.pop((*key, side, repeat))
                    values = tuple(int(row[k]) for k in ("alloc", "realloc", "bytes", "free"))
                    assert values == (allocations, 0, size, allocations)
                    counts[case, side] = values
        assert not times and not allocs
        with tempfile.TemporaryDirectory() as tmp:
            run.summarize(Path(tmp), samples, counts)
            summary = (pair / "summary.json").read_bytes()
            assert len(json.loads(summary)) == len(run.CASES)
            assert (Path(tmp) / "summary.json").read_bytes() == summary


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path, nargs="?", help="empty output directory, omit to audit")
    parser.add_argument("--cpu", type=int)
    args = parser.parse_args()
    if not args.out:
        return audit(HERE / "results")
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
                cc=run.output("cc", "--version").splitlines()[0], flags=FLAGS, kernel=platform.release(),
                glibc=platform.libc_ver(), valgrind=run.output("valgrind", "--version"),
                cpu=args.cpu, model=run.output("grep", "-m1", "model name", "/proc/cpuinfo").split(": ")[1],
                rounds=16, ms=18, python=platform.python_version())
    for side, revision in REVISIONS.items():
        info[side] = build(out / "build" / side, side, revision)
    os.sched_setaffinity(0, {args.cpu})
    for control in ("legacy", "parent"):
        run.SIDES = (control, "rows")
        pair = out / control
        pair.mkdir()
        for side in run.SIDES:
            (pair / side).symlink_to(out / "build" / side)
        samples, counts = run.measure(pair, info["rounds"], info["ms"])
        run.summarize(pair, samples, counts)
    for side in REVISIONS:
        assert artifacts(out / "build" / side) == info[side]["sha256"]
    (out / "provenance.json").write_text(json.dumps(info, indent=2) + "\n")
    audit(out)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    main()
