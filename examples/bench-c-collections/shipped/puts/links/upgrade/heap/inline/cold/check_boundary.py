"""Check Rust unwinding in separate archives and abort in isolated C processes."""
import os
from pathlib import Path
import resource
import shutil
import signal
import subprocess
import sys
import tempfile

from build_cold import BASE, HERE, LENGTHS, candidate, lockfile, measure, run, write
from integrated import load

PINS = dict(legacy=run.LEGACY, develop=BASE, cold="66117701d4f7a9cce79c08a901d3a420e4999500")
PROBES = [Path(__file__), HERE / "boundary.rs", HERE / "abort.c"]
SOURCE = "non-Result source panic"
ERROR = "C binding failed: Rust operation panicked"


def check_rust(tmp, pin):
    with subprocess.Popen(["git", "archive", pin], cwd=run.ROOT, stdout=subprocess.PIPE) as archive:
        subprocess.run(["tar", "-x", "-C", tmp], stdin=archive.stdout, check=True)
        assert archive.wait() == 0
    (tmp / "Cargo.lock").write_text(lockfile())
    tests = tmp / "prebindgen-runtime/tests"
    tests.mkdir(exist_ok=True)
    shutil.copyfile(HERE / "boundary.rs", tests / "cold_boundary.rs")
    subprocess.run(["cargo", "test", "--release", "--locked", "--offline",
                    "-p", "prebindgen-runtime", "--test", "cold_boundary"], cwd=tmp, check=True)


def check_abort(tmp, library):
    exe = tmp / "abort"
    subprocess.run(["cc", *run.FLAGS, HERE / "abort.c", "-I", tmp / "examples/perftest-c/generated",
                    library, "-o", exe], check=True)
    assert library.samefile(next(line.strip().split()[0] for line in run.output("ldd", exe).splitlines()
                                 if run.LIB in line))
    child = subprocess.run([exe], capture_output=True, text=True, env=dict(os.environ, RUST_BACKTRACE="0"))
    assert child.returncode == -signal.SIGABRT
    lines = child.stderr.splitlines()
    assert lines.index(SOURCE) < lines.index(ERROR)
    return dict(signal="SIGABRT", messages=[SOURCE, ERROR], **run.hashes([library]))


def check(root):
    measure.clean_environment()
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    assert candidate(root) == PINS["cold"]
    results = dict(inputs=run.hashes(PROBES))
    for name in ("develop", "cold"):
        pin = PINS[name]
        with tempfile.TemporaryDirectory(dir=root) as directory:
            tmp = Path(directory)
            check_rust(tmp, pin)
            record = results[name] = dict(revision=pin, unwind_and_resume="passed")
            for n in LENGTHS:
                src = root / str(n) / name
                info = load(src / "info.json")
                assert info["revision"] == pin
                assert info["sha256"] == run.hashes(src / f for f in info["sha256"])
                record[str(n)] = check_abort(tmp, src / run.LIB)
                print(name, n, record[str(n)], flush=True)
    write(root / "boundary.json", results)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    check(Path(sys.argv[1]).resolve())
