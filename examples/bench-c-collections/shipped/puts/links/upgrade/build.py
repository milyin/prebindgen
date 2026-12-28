"""Build both releases successively at each source root, then freeze the ordinary links."""
import argparse
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
import json
import os
from pathlib import Path
import shutil
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import diagnostics
from study import PINS, measure, prepare, run

LENGTHS = (105, 106, 119, 120)
PAIRS = [(n, n) for n in LENGTHS] + [(105, 106), (119, 120)]


def write(path, data):
    path.write_text(json.dumps(data, indent=2) + "\n")


def identity(path):
    name = os.fsencode(path.resolve(strict=True))
    return dict(bytes=len(name), sha256=sha256(name).hexdigest())


def build(root, length, offline):
    pair = root / str(length)
    pair.mkdir()
    lock = pair / "develop.lock"
    lock.write_text(measure.lockfile())
    # compare.build appends /source. Only the padding length varies across roots.
    padding = length - len(os.fsencode(root / "x/source")) + 1
    if padding < 1:
        raise ValueError("choose a shorter scratch root")
    work = root / ("x" * padding)
    trace = {"scripts": run.hashes([HERE.parent / name for name in ("diagnostics.py", "link.py")])}
    for side, pin in PINS.items():
        print(length, side, flush=True)
        assert not work.exists()
        record = measure.compare.build(work, side, pin, offline)
        source = work / "source"
        record["source_root"] = identity(source)
        assert record["source_root"]["bytes"] == length
        assert (source / "Cargo.lock").read_bytes() == measure.compare.LOCKS[side].read_bytes()
        copies = (work / run.LIB).read_bytes().count(os.fsencode(source))
        trace[side] = dict(source_occurrences=copies, writers={})
        write(work / "info.json", record)
        work.rename(pair / side)
        shutil.rmtree(pair / side / "source")

    prepare(pair)
    info = json.loads((pair / "build.json").read_text())
    info["cache"] = identity(Path(os.environ["CARGO_HOME"]))
    info["builder"] = run.hashes([Path(__file__)])
    for side in PINS:
        # prepare sees the saved artifacts. Report the actual build location instead.
        info[side]["source_bytes"] = info[side]["source_root"]["bytes"]
        folder = pair / "public" / side
        trace[side].update(normal=diagnostics.inspect(folder, side, False),
                           caller_text=diagnostics.text_hash(folder / "time"))
        assert info[side]["linker"] == "LLD 21.1.8"
    assert info["legacy"]["source_root"] == info["develop"]["source_root"]
    diagnostics.validate(trace)
    write(pair / "trace.json", trace)
    info["trace"] = run.hashes([pair / "trace.json"])
    write(pair / "build.json", info)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--offline", action="store_true")
    args = parser.parse_args()
    root = args.root.resolve()
    root.mkdir()
    measure.clean_environment()
    assert "01f6ddf75" in run.output("rustc", "-V") and "083ac5135" in run.output("cargo", "-V")
    lock = root / "develop.lock"
    lock.write_text(measure.lockfile())
    measure.compare.LOCKS["develop"] = lock
    with ThreadPoolExecutor(2) as pool:
        list(pool.map(lambda n: build(root, n, args.offline), LENGTHS))
