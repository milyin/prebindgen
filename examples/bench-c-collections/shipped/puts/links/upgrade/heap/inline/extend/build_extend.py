"""Rebuild develop and both label-first assignments at identical source paths."""
from concurrent.futures import ThreadPoolExecutor
import os
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
FIRST = HERE.parent / "first"
sys.path.insert(0, str(FIRST))
from build_first import AFTER, BEFORE, FILE, LENGTHS, compile_at, measure, run

BASE = "0752535cc3b7aa77285a70e9485dc65b69980c69"
EXTEND = b"""    let mut next = Vec::with_capacity(payloads.len());
    next.extend(payloads.iter().map(|row| LabelledPayload {
        label: row.label.clone(),
        id: row.id,
        seq: row.seq,
        value: row.value,
        flag: row.flag,
    }));
    *s = next;"""


def trees(root):
    with tempfile.TemporaryDirectory(dir=root) as tmp:
        env = dict(os.environ, GIT_INDEX_FILE=str(Path(tmp) / "index"))

        def git(*args, data=None):
            return subprocess.check_output(["git", *args], cwd=run.ROOT, env=env, input=data)

        git("read-tree", BASE)
        original = git("show", f"{BASE}:{FILE}")
        assert original.count(BEFORE) == 1
        pins = {}
        for name, assignment in (("extend", EXTEND), ("first", AFTER)):
            source = original.replace(BEFORE, assignment)
            obj = git("hash-object", "-w", "--stdin", data=source).decode().strip()
            git("update-index", "--cacheinfo", f"100644,{obj},{FILE}")
            tree = git("write-tree").decode().strip()
            assert git("diff", "--name-only", BASE, tree).decode().splitlines() == [FILE]
            assert git("show", f"{tree}:{FILE}") == source
            pins[name] = tree
        return dict(**pins, develop=BASE)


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
    pins = trees(root)
    print(pins, flush=True)
    with ThreadPoolExecutor(2) as pool:
        list(pool.map(lambda n: compile_at(root, n, pins), LENGTHS))
