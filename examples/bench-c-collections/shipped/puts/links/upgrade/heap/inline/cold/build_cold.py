"""Build the ordinary release links with one disposable runtime edit."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "integrated"))
from integrated import LENGTHS, build, compile_at, lockfile, measure, run, write

BASE = "f9c3e0863f6aca8952c6dc5007cc7ad78956ecfa"
FILE = "prebindgen-runtime/src/lib.rs"
BEFORE = b'''        .unwrap_or_else(|_| Err("Rust operation panicked".into()))
}'''
AFTER = b'''        .unwrap_or_else(|payload| Err(panic_message(payload)))
}

#[cold]
#[inline(never)]
fn panic_message(payload: Box<dyn std::any::Any + Send>) -> String {
    let message = "Rust operation panicked".into();
    drop(payload);
    message
}'''


def candidate(root):
    with tempfile.TemporaryDirectory(dir=root) as tmp:
        env = dict(os.environ, GIT_INDEX_FILE=str(Path(tmp) / "index"))

        def git(*args, data=None):
            return subprocess.check_output(["git", *args], cwd=run.ROOT, env=env, input=data)

        git("read-tree", BASE)
        original = git("show", f"{BASE}:{FILE}")
        assert original.count(BEFORE) == 1
        source = original.replace(BEFORE, AFTER)
        obj = git("hash-object", "-w", "--stdin", data=source).decode().strip()
        git("update-index", "--cacheinfo", f"100644,{obj},{FILE}")
        tree = git("write-tree").decode().strip()
        assert git("diff", "--name-only", BASE, tree).decode().splitlines() == [FILE]
        assert git("show", f"{tree}:{FILE}") == source
        return tree


def rebuild(root, legacy):
    measure.clean_environment()
    assert "01f6ddf75" in run.output("rustc", "-V") and "083ac5135" in run.output("cargo", "-V")
    cache = build.identity(Path(os.environ["CARGO_HOME"]))
    assert cache["bytes"] == 92 and os.environ["CARGO_BUILD_JOBS"] == "3"
    lock = root / "develop.lock"
    environment = dict(cache=cache, jobs=os.environ["CARGO_BUILD_JOBS"],
                       rustc=run.output("rustc", "-vV"), cargo=run.output("cargo", "-V"),
                       builder=run.hashes([Path(__file__)]))
    if legacy:
        from integrated import load
        assert load(root / "environment.json") == environment
        assert lock.read_text() == lockfile()
        pins = dict(legacy=run.LEGACY)
    else:
        root.mkdir()
        write(root / "environment.json", environment)
        lock.write_text(lockfile())
        pins = dict(develop=BASE, cold=candidate(root))
    print(pins, flush=True)
    measure.compare.LOCKS["develop"] = lock
    for n in LENGTHS:
        compile_at(root, n, pins)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    rebuild(Path(sys.argv[1]).resolve(), sys.argv[2:] == ["legacy"])
