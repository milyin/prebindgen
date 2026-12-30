"""Catch new workspace drift without changing either pinned build or the user's lock."""
from hashlib import sha256
import os
from pathlib import Path
import subprocess
import tempfile

from release import lockfile, measure, run

TREE = "bfeb5c6f5ca6949d9e02ad012df0ed39ad6fbddc85aaac72eb6a964e2e0b66af"


def check_workspace(root):
    path = root / "Cargo.lock"
    with path.open("x") as f:
        f.write(lockfile())
    tree = subprocess.check_output(["cargo", "tree", "--locked", "--offline", "-p", "perftest-c"],
                                   cwd=root, text=True)
    normalized = tree.replace(str(root), "SOURCE").strip()
    if sha256(normalized.encode()).hexdigest() != TREE:
        raise ValueError("perftest-c dependency tree changed")
    print(len(normalized.splitlines()), TREE)


if __name__ == "__main__":
    measure.clean_environment()
    with tempfile.TemporaryDirectory(dir=os.environ["ROOT"]) as tmp:
        with subprocess.Popen(["git", "archive", "HEAD"], cwd=run.ROOT, stdout=subprocess.PIPE) as archive:
            subprocess.run(["tar", "-x", "-C", tmp], stdin=archive.stdout, check=True)
            if archive.wait():
                raise RuntimeError("git archive failed")
        check_workspace(Path(tmp).resolve())
