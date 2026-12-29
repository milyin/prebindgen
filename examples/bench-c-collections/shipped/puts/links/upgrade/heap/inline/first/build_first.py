"""Build the label-first trial and unchanged develop at equal source paths."""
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
AFTER = b"""    *s = payloads
        .iter()
        .map(|row| LabelledPayload {
            label: row.label.clone(),
            id: row.id,
            seq: row.seq,
            value: row.value,
            flag: row.flag,
        })
        .collect();"""


def source():
    original = subprocess.check_output(["git", "show", f"{BASE}:{FILE}"], cwd=run.ROOT)
    assert original.count(BEFORE) == 1
    return original.replace(BEFORE, AFTER)


def candidate(root):
    with tempfile.TemporaryDirectory(dir=root) as tmp:
        env = dict(os.environ, GIT_INDEX_FILE=str(Path(tmp) / "index"))

        def git(*args, data=None):
            return subprocess.check_output(["git", *args], cwd=run.ROOT, env=env, input=data)

        git("read-tree", BASE)
        obj = git("hash-object", "-w", "--stdin", data=source()).decode().strip()
        git("update-index", "--cacheinfo", f"100644,{obj},{FILE}")
        tree = git("write-tree").decode().strip()
        assert git("diff", "--name-only", BASE, tree).decode().splitlines() == [FILE]
        assert git("show", f"{tree}:{FILE}") == source()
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
    pins = dict(first=candidate(root), develop=BASE)
    with ThreadPoolExecutor(2) as pool:
        list(pool.map(lambda n: compile_at(root, n, pins), LENGTHS))
