"""Recreate the unhinted tree and add one attribute using a temporary index."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from build_clone import BASE, FILE, candidate, lockfile


def hinted(root, trial):
    with tempfile.TemporaryDirectory(dir=root) as tmp:
        env = dict(os.environ, GIT_INDEX_FILE=str(Path(tmp) / "index"))

        def git(*args, data=None):
            return subprocess.check_output(["git", *args], cwd=HERE, env=env, input=data)

        git("read-tree", trial)
        source = git("show", f"{trial}:{FILE}")
        method = b"impl Clone for LabelledPayload {\n"
        assert source.count(method) == 1
        edited = source.replace(method, method + b"    #[inline]\n")
        blob = git("hash-object", "-w", "--stdin", data=edited).decode().strip()
        git("update-index", "--cacheinfo", f"100644,{blob},{FILE}")
        tree = git("write-tree").decode().strip()
        assert git("diff", "--name-only", trial, tree).decode().splitlines() == [FILE]
        assert git("show", f"{tree}:{FILE}") == edited
        return tree


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    root = Path(sys.argv[1]).resolve()
    trial = candidate(root)
    (root / "develop.lock").write_text(lockfile())
    print(f"B {BASE}\nA {trial}\nD {hinted(root, trial)}")
