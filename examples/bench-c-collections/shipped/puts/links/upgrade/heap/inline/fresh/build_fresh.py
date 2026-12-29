"""Build the two ordinary C links with and without a reserved push loop."""
from concurrent.futures import ThreadPoolExecutor
import os
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from builds import FILE, LENGTHS, compile_at, measure, run

BASE = "a8c2a099cbc17bd773529deb0e41b798a22a2c54"
BEFORE = b"    *s = payloads.to_vec();"
AFTER = b"""    let mut next = Vec::with_capacity(payloads.len());
    for payload in payloads {
        next.push(payload.clone());
    }
    *s = next;"""


def candidate(root):
    # Use a temporary index so the trial never changes the working tree.
    with tempfile.TemporaryDirectory(dir=root) as tmp:
        env = dict(os.environ, GIT_INDEX_FILE=str(Path(tmp) / "index"))

        def git(*args, data=None):
            return subprocess.check_output(["git", *args], cwd=run.ROOT, env=env, input=data)

        source = git("show", f"{BASE}:{FILE}")
        assert source.count(BEFORE) == 1
        trial = source.replace(BEFORE, AFTER)
        git("read-tree", BASE)
        obj = git("hash-object", "-w", "--stdin", data=trial).decode().strip()
        git("update-index", "--cacheinfo", f"100644,{obj},{FILE}")
        tree = git("write-tree").decode().strip()
        assert git("diff", "--numstat", BASE, tree).decode().strip() == f"5\t1\t{FILE}"
        assert git("show", f"{tree}:{FILE}") == trial
        return tree


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    root = Path(sys.argv[1]).resolve()
    measure.clean_environment()
    assert "01f6ddf75" in run.output("rustc", "-V") and "083ac5135" in run.output("cargo", "-V")
    root.mkdir()
    lock = root / "develop.lock"
    lock.write_text(measure.lockfile())
    measure.compare.LOCKS["develop"] = lock
    pins = dict(fresh=candidate(root), develop=BASE)
    with ThreadPoolExecutor(2) as pool:
        list(pool.map(lambda n: compile_at(root, n, pins), LENGTHS))
