"""Measure owned and projected storage calls against 0.5.1, or audit the archive."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import csv
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent / name) for name in ("storage", "slice")]
import run
import compare

# All modern fixtures use exactly the same integrated generator and runtime.
BASE = "a44c87f10568f731a7ca24f9f9676d8ef0788550"
compare.REVISIONS = {"legacy": run.LEGACY, "develop": BASE, "unhinted": BASE, "owned": BASE}
compare.ROUNDS = 24  # Every permutation of the four builds, followed by its reverse.
compare.ADJUSTED = {
    "Cargo.lock": "e33458c6b4ea1ef548e62fe2ebf8a150a068896e043752e09a69b7aaa87d3062",
    "Cargo.toml": "e3eb792a623396c3a977c82a8268ca3507c4af14d50a740df4cb5830eee0fbeb",
}
STORAGE = [run.HERE / name for name in (
    "run.py", "flat.rs", "driver.c", "counter.c", "develop.rs", "develop-flat.rs",
    "legacy.rs", "legacy-flat.rs", "legacy.lock.snapshot", "develop.lock.snapshot")]
EXTRA = [HERE / "measure.py", HERE / "bindings.rs", HERE / "driver.patch",
         HERE.parent / "slice/compare.py"]


def modern(project, dest):
    owned = dest.name != "develop"
    dest.mkdir()
    flat = project / "examples/perftest-flat/src/lib.rs"
    adapter = project / "examples/perftest-c"
    source = (run.HERE / "flat.rs").read_text()
    if dest.name == "owned":
        # Match the two cross-crate hints in the shipped labelled example.
        assert source.count("pub fn storage_get") == 2
        source = source.replace("pub fn storage_get", "#[inline]\npub fn storage_get")
    helpers = (run.HERE / "develop-flat.rs").read_text()
    driver = run.HERE / "driver.c"
    if owned:
        # Capture the actual repr(C) fields. Keep borrow and its take helper
        # for reconstructed slice inputs, with String as the opaque handle type.
        _, sep, suffix = helpers.partition("pub type Label = String;")
        assert sep
        helpers = "payload!(#[prebindgen] Payload);\n" + suffix.replace("Label", "String")
        shutil.copy(driver, dest)
        driver = "driver.c"  # Identical __FILE__ in both owned clients.
        subprocess.run(["patch", "-F0", "-p1", "-i", HERE / "driver.patch"], cwd=dest, check=True)
    flat.write_text(source + helpers)
    shutil.copyfile(HERE / "bindings.rs" if owned else run.HERE / "develop.rs", adapter / "build.rs")
    cmd = ["cargo", "build", "--release", "--locked", "-p", "perftest-c",
           "--config", "profile.release.build-override.opt-level=3",
           "--message-format=json-render-diagnostics", "--offline"]
    events = [json.loads(line) for line in run.output(*cmd, cwd=project).splitlines()]
    artifacts = [m for m in events if m["reason"] == "compiler-artifact"]
    lib, = [m for m in artifacts if "cdylib" in m["target"]["kind"]]
    gen, = [m for m in artifacts if m["target"]["name"] == "prebindgen_c"]
    profiles = {"library": lib["profile"], "generator": gen["profile"]}
    for p in profiles.values():
        assert p["opt_level"] == "3" and not p["debug_assertions"]
    generated, = [Path(m["out_dir"]) for m in events if m["reason"] == "build-script-executed"
                  and m["package_id"] == lib["package_id"]]
    library, = [Path(f) for f in lib["filenames"] if Path(f).name == run.LIB]
    shutil.copyfile(library, dest / run.LIB)
    for name in ("bindings.rs", "bindings.h"):
        shutil.copyfile(generated / name, dest / name)
    wrappers = (dest / "bindings.rs").read_text()
    assert "perftest_flat::borrow(" in wrappers
    for helper in ("take", "unpack"):
        assert (f"perftest_flat::{helper}(" in wrappers) == (not owned)
    for kind in ("time", "count"):
        flags = ["-DCOUNT", run.HERE / "counter.c"] if kind == "count" else []
        compile_c(dest, driver, kind, flags)
    return dict(revision=BASE, cargo=cmd, profiles=profiles,
                sha256=run.hashes(dest / f for f in ("bindings.h", "bindings.rs", run.LIB, "time", "count")))


def compile_c(dest, source, name, flags):
    subprocess.run(["cc", *run.FLAGS, *flags, source, "-I.", "-L.", "-lperftest_c",
                    "-Wl,-rpath,$ORIGIN", "-ldl", "-o", name], cwd=dest, check=True)


def check_clients(dest, side):
    run.execute(dest, "time")  # Valgrind
    run.execute(dest, "count")
    driver = dest / "driver.c" if side in ("unhinted", "owned") else run.HERE / "driver.c"
    flags = ["-fsanitize=address,undefined", "-fno-sanitize-recover=all", "-fno-omit-frame-pointer"]
    if side == "legacy":
        flags.append("-DLEGACY")
    compile_c(dest, driver, "driver-san", flags)
    run.output(dest / "driver-san")


def build_modern(out):
    project = out / "source"
    project.mkdir()
    with subprocess.Popen(["git", "archive", BASE], cwd=run.ROOT, stdout=subprocess.PIPE) as archive:
        subprocess.run(["tar", "-x", "-C", project], stdin=archive.stdout, check=True)
        assert archive.wait() == 0
    adapter = project / "examples/perftest-c"
    manifest = adapter / "Cargo.toml"
    # The unrelated example helper references CanonMillis, absent from the storage fixture.
    manifest.write_text("".join(line for line in manifest.read_text().splitlines(True)
                                if not line.startswith("cov_helpers = ")))
    (adapter / "src/lib.rs").write_text(
        '#![allow(non_camel_case_types, unused_variables)]\n'
        'include!(concat!(env!("OUT_DIR"), "/bindings.rs"));\n')
    shutil.copyfile(run.HERE / "develop.lock.snapshot", project / "Cargo.lock")
    run.output("cargo", "tree", "--offline", "-p", "perftest-c", cwd=project)
    assert run.hashes([manifest, project / "Cargo.lock"]) == compare.ADJUSTED
    return {side: modern(project, out / side) for side in compare.REVISIONS if side != "legacy"}


def build(out):
    with ThreadPoolExecutor(max_workers=1) as pool:
        legacy = pool.submit(run.build, out / "legacy", "legacy", run.LEGACY, True)
        modern_builds = build_modern(out)
        return dict(legacy=legacy.result(), **modern_builds)


def measure(out, cpu, builds):
    info = dict(fixture=run.hashes(STORAGE), extra=run.hashes(EXTRA), adjusted=compare.ADJUSTED,
                rustc=run.output("rustc", "-vV"), cargo=run.output("cargo", "-V"),
                cc=run.output("cc", "--version").splitlines()[0], flags=run.FLAGS,
                glibc=platform.libc_ver(), kernel=platform.release(), python=platform.python_version(),
                valgrind=run.output("valgrind", "--version"), cpu=cpu,
                model=run.output("grep", "-m1", "model name", "/proc/cpuinfo").split(": ")[1],
                rounds=compare.ROUNDS, ms=compare.MS, **builds)
    results = out / "results"
    results.mkdir()
    os.sched_setaffinity(0, {cpu})
    for side in compare.REVISIONS:
        check_clients(out / side, side)
    with (results / "counts.csv").open("w") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow("op,n,label,side,repeat,alloc,realloc,bytes,free".split(","))
        for side in compare.REVISIONS:
            for case in run.CASES:
                for repeat in range(2):
                    writer.writerow([run.OPS[case[0]], *case[1:], side, repeat,
                                     *run.execute(out / side, "count", case)])
    with (results / "samples.csv").open("w") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow("op,n,label,round,slot,side,calls,wall_ns,cpu_ns,sum".split(","))
        for case, r, slot, side in compare.schedule():
            writer.writerow([run.OPS[case[0]], *case[1:], r, slot, side,
                             *run.execute(out / side, "time", case, compare.MS)])
            if slot == 2 * len(compare.REVISIONS) - 1:
                f.flush()
    for side in compare.REVISIONS:
        frozen = info[side]["sha256"]
        assert frozen == run.hashes(out / side / name for name in frozen)
    (results / "provenance.json").write_text(json.dumps(info, indent=2) + "\n")
    (results / "summary.json").write_text(compare.summarize(results))
    return results


def audit(results):
    info = json.loads((results / "provenance.json").read_text())
    assert info["extra"] == run.hashes(EXTRA) and info["fixture"] == run.hashes(STORAGE)
    assert info["flags"] == run.FLAGS
    for artifact in ("bindings.rs", "bindings.h", "time", "count"):
        assert info["unhinted"]["sha256"][artifact] == info["owned"]["sha256"][artifact]
    summary = results / "summary.json"
    assert summary.read_text() == compare.summarize(results)
    pairs = json.loads(summary.read_text())
    for name, result in pairs["legacy to owned"].items():
        variants = pairs["unhinted to owned"][name]["alloc_realloc_bytes_free"]
        assert variants["unhinted"] == variants["owned"]
        counts = result["alloc_realloc_bytes_free"]
        if name.startswith("storage_put_slice") or name == "control":
            control = pairs["develop to owned"][name]["alloc_realloc_bytes_free"]
            assert control["develop"] == control["owned"]
        else:
            saved = 1 if name.startswith("storage_get_vec 16 ") else 0
            alloc, realloc, size, free = counts["legacy"]
            assert counts["owned"] == [alloc - saved, 0, size - saved * 640, free - saved], name
            assert realloc == 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path, nargs="?", help="empty directory, omit to audit the archive")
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
    audit(measure(out, args.cpu, build(out)))


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    main()
