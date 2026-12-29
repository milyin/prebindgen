"""Rebuild both baselines and the one-method hint in clean archives."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import build_clone as original

ROW = "31d67cdd7ad6a1f688828a972dca1b2c43eafe8a"
HINT = "47276e60cb811d0556a6f8c14446cb30e0584823"


def candidate(root):
    assert original.candidate(root) == ROW
    with tempfile.TemporaryDirectory(dir=root) as tmp:
        env = dict(os.environ, GIT_INDEX_FILE=str(Path(tmp) / "index"))

        def git(*args, data=None):
            return subprocess.check_output(["git", *args], cwd=HERE, env=env, input=data)

        git("read-tree", ROW)
        path = original.FILE
        source = git("show", f"{ROW}:{path}")
        method = b"impl Clone for LabelledPayload {\n"
        assert source.count(method) == 1
        edited = source.replace(method, method + b"    #[inline]\n")
        blob = git("hash-object", "-w", "--stdin", data=edited).decode().strip()
        git("update-index", "--cacheinfo", f"100644,{blob},{path}")
        assert git("write-tree").decode().strip() == HINT
        assert git("diff", "--numstat", ROW, HINT).decode().strip() == f"1\t0\t{path}"
        assert git("show", f"{HINT}:{path}") == edited
    return HINT


def main(root):
    run = original.run
    original.measure.clean_environment()
    assert "01f6ddf75" in run.output("rustc", "-V") and "083ac5135" in run.output("cargo", "-V")
    cache = original.build.identity(Path(os.environ["CARGO_HOME"]))
    assert cache["bytes"] == 92 and os.environ["CARGO_BUILD_JOBS"] == "3"
    root.mkdir()
    lock = root / "develop.lock"
    lock.write_text(original.lockfile())
    original.measure.compare.LOCKS["develop"] = lock
    pins = dict(develop=original.BASE, trial=candidate(root), legacy=run.LEGACY)
    original.write(root / "environment.json", dict(
        cache=cache, jobs="3", rustc=run.output("rustc", "-vV"), cargo=run.output("cargo", "-V"),
        inputs=run.hashes([*original.study.INPUTS, Path(original.__file__), Path(__file__)])))
    for length in original.LENGTHS:
        original.compile_at(root, length, pins)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    main(Path(sys.argv[1]).resolve())
