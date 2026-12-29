"""Build the ordinary writer with a derived or label-first Clone in a clean archive."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "integrated"))
from integrated import LENGTHS, build, compile_at, lockfile, measure, run, study, write
from builds import FILE

BASE = "e8eb363dbeeb89c628245961915b66d32c1f45b2"
IMPL = b"""
impl Clone for LabelledPayload {
    fn clone(&self) -> Self {
        Self {
            label: self.label.clone(),
            id: self.id,
            seq: self.seq,
            value: self.value,
            flag: self.flag,
        }
    }
}
"""


def candidate(root):
    with tempfile.TemporaryDirectory(dir=root) as tmp:
        env = dict(os.environ, GIT_INDEX_FILE=str(Path(tmp) / "index"))

        def git(*args, data=None):
            return subprocess.check_output(["git", *args], cwd=run.ROOT, env=env, input=data)

        git("read-tree", BASE)
        original = git("show", f"{BASE}:{FILE}")
        derive = b"#[derive(Clone)]\n"
        assert original.count(derive) == 1
        source = original.replace(derive, b"").replace(b"\n}\n", b"\n}\n" + IMPL, 1)
        obj = git("hash-object", "-w", "--stdin", data=source).decode().strip()
        git("update-index", "--cacheinfo", f"100644,{obj},{FILE}")
        tree = git("write-tree").decode().strip()
        assert git("diff", "--name-only", BASE, tree).decode().splitlines() == [FILE]
        assert git("show", f"{tree}:{FILE}") == source
        return tree


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    root = Path(sys.argv[1]).resolve()
    measure.clean_environment()
    assert "01f6ddf75" in run.output("rustc", "-V") and "083ac5135" in run.output("cargo", "-V")
    cache = build.identity(Path(os.environ["CARGO_HOME"]))
    assert cache["bytes"] == 92 and os.environ["CARGO_BUILD_JOBS"] == "3"
    root.mkdir()
    lock = root / "develop.lock"
    lock.write_text(lockfile())
    measure.compare.LOCKS["develop"] = lock
    pins = dict(develop=BASE, trial=candidate(root))
    print(pins, flush=True)
    write(root / "environment.json", dict(cache=cache, jobs="3", rustc=run.output("rustc", "-vV"),
                                          cargo=run.output("cargo", "-V"),
                                          inputs=run.hashes([*study.INPUTS, Path(__file__)])))
    for n in LENGTHS:
        compile_at(root, n, pins)
