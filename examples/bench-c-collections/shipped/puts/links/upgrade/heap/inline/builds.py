"""Build the three unmodified release links from clean, same-name archives."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import os
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from experiment import LENGTHS, build, measure, run, write

BASE = "9e5896d2f19e621cab58a7b133bde1f42ae3762f"
FILE = "examples/perftest-flat/src/labelled_storage.rs"


def hinted_source():
    source = subprocess.check_output(["git", "show", f"{BASE}:{FILE}"], cwd=run.ROOT)
    writer = b"pub fn labelled_storage_put_slice("
    assert source.count(writer) == 1
    return source.replace(writer, b"#[inline]\n" + writer)


def candidate(root):
    # Feed the existing git archive builder a tree with exactly one insertion.
    with tempfile.TemporaryDirectory(dir=root) as tmp:
        env = dict(os.environ, GIT_INDEX_FILE=str(Path(tmp) / "index"))

        def git(*args, data=None):
            return subprocess.check_output(["git", *args], cwd=run.ROOT, env=env,
                                           input=data).decode().strip()

        git("read-tree", BASE)
        obj = git("hash-object", "-w", "--stdin", data=hinted_source())
        git("update-index", "--cacheinfo", f"100644,{obj},{FILE}")
        tree = git("write-tree")
        assert git("diff", "--numstat", BASE, tree) == f"1\t0\t{FILE}"
        return tree


def compile_at(root, length, pins):
    out = root / str(length)
    out.mkdir(exist_ok=True)
    padding = length - len(os.fsencode(root / "x/source")) + 1
    if padding < 1:
        raise ValueError("choose a shorter scratch root")
    work = root / ("x" * padding)
    for name, revision in pins.items():
        print(length, name, flush=True)
        side = "legacy" if name == "legacy" else "develop"
        assert not work.exists() and not (out / name).exists()
        record = measure.compare.build(work, side, revision, True)
        source = work / "source"
        record["source_root"] = build.identity(source)
        assert record["source_root"]["bytes"] == length
        assert (source / "Cargo.lock").read_bytes() == measure.compare.LOCKS[side].read_bytes()
        if name == "hint":
            assert (source / FILE).read_bytes() == hinted_source()
        measure.check_sources(side, revision, work)
        write(work / "info.json", record)
        work.rename(out / name)
        shutil.rmtree(out / name / "source")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    root = Path(sys.argv[1]).resolve()
    measure.clean_environment()
    assert "01f6ddf75" in run.output("rustc", "-V") and "083ac5135" in run.output("cargo", "-V")
    if sys.argv[2:] == ["legacy"]:
        pins = dict(legacy=run.LEGACY)
    else:
        root.mkdir()
        pins = dict(hint=candidate(root), develop=BASE)
        lock = root / "develop.lock"
        lock.write_text(measure.lockfile())
        measure.compare.LOCKS["develop"] = lock
    with ThreadPoolExecutor(2) as pool:
        list(pool.map(lambda n: compile_at(root, n, pins), LENGTHS))
