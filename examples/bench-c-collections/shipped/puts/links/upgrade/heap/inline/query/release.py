"""Checked query workspace lock and same-name, offline release builds."""
import argparse
from hashlib import sha256
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import tomllib

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "integrated"))
import integrated
from integrated import LENGTHS, build, measure, run, study, write

PARENT = "19246ae63c7cac65e108626ff9c570337660bafd"
PINS = dict(legacy=run.LEGACY, develop="fed9d6d34c25a93b1581d5a8b21a716eb149c508")
DIGEST = "eb2ffaa6061d87b7bde2974b8974b1342d216849d7f1698d4d076432e98fcec9"
QUERY = dict(name="query-c", version="0.5.1", dependencies=[
    "konst", "perftest-flat", "prebindgen-c", "prebindgen-runtime", "syn 2.0.119"])
INPUTS = [*study.INPUTS, Path(__file__), measure.HERE / "ids/ids.c"]


def lockfile():
    old = integrated.lockfile()
    expected = tomllib.loads(old)
    packages = expected["package"]
    index, = [i for i, p in enumerate(packages) if p["name"] == "quote"]
    packages.insert(index, QUERY)
    pos = old.index('[[package]]\nname = "quote"')
    deps = "".join(f' "{dep}",\n' for dep in QUERY["dependencies"])
    new = old[:pos] + ('[[package]]\nname = "query-c"\nversion = "0.5.1"\n'
                       f'dependencies = [\n{deps}]\n\n') + old[pos:]
    if tomllib.loads(new) != expected or sha256(new.encode()).hexdigest() != DIGEST:
        raise ValueError("unexpected workspace lock")
    return new


def check(fetch):
    old = integrated.lockfile()
    legacy = measure.compare.LOCKS["legacy"].read_text()
    reference = None
    for pin, lock in ((PINS["legacy"], legacy), (PARENT, old), (PINS["develop"], lockfile())):
        with tempfile.TemporaryDirectory(dir=os.environ["ROOT"]) as tmp:
            with subprocess.Popen(["git", "archive", pin], cwd=run.ROOT, stdout=subprocess.PIPE) as archive:
                subprocess.run(["tar", "-x", "-C", tmp], stdin=archive.stdout, check=True)
                assert archive.wait() == 0
            path = Path(tmp) / "Cargo.lock"
            path.write_text(lock)
            if fetch:
                subprocess.run(["cargo", "fetch", "--locked", "--target", "x86_64-unknown-linux-gnu"],
                               cwd=tmp, check=True)
            tree = ["cargo", "tree", "--offline", "-p", "perftest-c"]
            if pin == PINS["develop"]:
                path.write_text(old)
                failure = subprocess.run([*tree, "--locked"], cwd=tmp, capture_output=True, text=True)
                assert failure.returncode == 101 and "cannot update the lock file" in failure.stderr
                subprocess.run(tree, cwd=tmp, check=True, stdout=subprocess.DEVNULL)
                assert path.read_bytes() == lock.encode()
            output = subprocess.check_output([*tree, "--locked"], cwd=tmp, text=True)
            normalized = output.replace(tmp, "SOURCE").strip()
            if pin == PARENT:
                reference = normalized
            if pin == PINS["develop"]:
                assert normalized == reference
            print(pin, len(normalized.splitlines()), sha256(normalized.encode()).hexdigest())


def compile_pair(root, length):
    # Same path as builds.compile_at. Check all six generated files before
    # discarding each clean develop source and its Cargo target directory.
    padding = length - len(os.fsencode(root / "x/source")) + 1
    assert padding > 0
    work = root / ("x" * padding)
    out = root / str(length)
    out.mkdir()
    for side, pin in PINS.items():
        print(length, side, flush=True)
        record = measure.compare.build(work, side, pin, True)
        source = work / "source"
        record["source_root"] = build.identity(source)
        assert record["source_root"]["bytes"] == length
        assert (source / "Cargo.lock").read_bytes() == measure.compare.LOCKS[side].read_bytes()
        measure.check_sources(side, pin, work)
        if side == "develop":
            header, = source.glob("target/release/build/perftest-c-*/out/labelled.h")
            files = sorted((source / "examples/perftest-c/generated").glob("*"))
            assert len(files) == 6
            record["generated"] = run.hashes(header.parent / f.name for f in files)
            assert record["generated"] == run.hashes(files)
        write(work / "info.json", record)
        work.rename(out / side)
        shutil.rmtree(out / side / "source")


def rebuild(root):
    assert "01f6ddf75" in run.output("rustc", "-V") and "083ac5135" in run.output("cargo", "-V")
    cache = build.identity(Path(os.environ["CARGO_HOME"]))
    assert cache["bytes"] == 92 and os.environ["CARGO_BUILD_JOBS"] == "3"
    root.mkdir()
    lock = root / "develop.lock"
    lock.write_text(lockfile())
    measure.compare.LOCKS["develop"] = lock
    write(root / "environment.json", dict(cache=cache, jobs="3", rustc=run.output("rustc", "-vV"),
                                          cargo=run.output("cargo", "-V"), inputs=run.hashes(INPUTS)))
    for n in LENGTHS:
        compile_pair(root, n)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    measure.clean_environment()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=("lock", "check", "build"))
    parser.add_argument("--fetch", action="store_true")
    args = parser.parse_args()
    if args.step == "lock":
        print(lockfile(), end="")
    elif args.step == "check":
        check(args.fetch)
    else:
        rebuild(Path(os.environ["ROOT"]).resolve() / "run")
