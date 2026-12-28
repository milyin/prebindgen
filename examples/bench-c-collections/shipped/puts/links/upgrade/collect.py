"""Run balanced series for each pair on the same eight frozen libraries."""
import argparse
import json
import os
from pathlib import Path
import shutil

from build import HERE, LENGTHS, PAIRS, PINS, measure, run, write
from study import DRIVER, collect

CHECKS = [HERE.parent.parent / "empty/clear.c", HERE / "ownership.c"]


def check_source():
    code = DRIVER.read_text()
    assert code.count("int main(") == code.count("verify();") == 1
    extra = "\n".join(f.read_text() for f in CHECKS)
    return code.replace("int main(", extra + "\nint main(").replace(
        "verify();", "verify(); check_clear(); check_mixed();")


def ownership(root, side):
    # Extend only verify mode, leaving all measured executables untouched.
    dest = root / "checks" / side
    dest.mkdir(parents=True, exist_ok=True)
    for name in ("bindings.h", run.LIB):
        original = root / "public" / side / name
        if not (dest / name).exists():
            (dest / name).symlink_to(original)
        assert original.samefile(dest / name)
    source = dest / "ownership.c"
    source.write_text(check_source())
    os.environ.update(ASAN_OPTIONS="detect_leaks=1", UBSAN_OPTIONS="halt_on_error=1")
    for kind in ("time", "san", "count"):
        measure.client(dest, side, source, kind)
        assert (dest / run.LIB).samefile(run.output(dest / kind))
    return run.hashes(dest.iterdir())


def pair_info(builds, a, b):
    # The only allowed differences between roots are the artifacts and their traces.
    shared = {k: v for k, v in builds[a].items() if k not in (*PINS, "trace")}
    assert all(all(info[k] == v for k, v in shared.items()) for info in builds.values())
    return dict(shared, legacy=builds[a]["legacy"], develop=builds[b]["develop"],
                traces={str(n): builds[n]["trace"] for n in (a, b)},
                collector=run.hashes([Path(__file__), *CHECKS]))


def prepare_pairs(root):
    builds = {}
    out = root / "results"
    out.mkdir(exist_ok=True)
    for n in LENGTHS:
        src = root / str(n)
        info = builds[n] = json.loads((src / "build.json").read_text())
        for side in PINS:
            info[side]["ownership"] = ownership(src, side)
        assert info["trace"] == run.hashes([src / "trace.json"])
        trace = out / f"{n}.json"
        if not trace.exists():
            shutil.copyfile(src / "trace.json", trace)
        assert trace.read_bytes() == (src / "trace.json").read_bytes()
    for a, b in PAIRS:
        name = f"{a}-{b}"
        pair = root / name
        info = pair_info(builds, a, b)
        if not pair.exists():
            (pair / "public").mkdir(parents=True)
            for side, n in zip(PINS, (a, b)):
                (pair / "public" / side).symlink_to(root / str(n) / "public" / side)
            (pair / "results").mkdir()
            (out / name).mkdir()
            (pair / "results/normal").symlink_to(out / name)
            write(pair / "build.json", info)
        assert json.loads((pair / "build.json").read_text()) == info
        yield pair


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--cpu", type=int, default=3)
    parser.add_argument("--series", type=int, default=2)
    args = parser.parse_args()
    measure.clean_environment()
    pairs = list(prepare_pairs(args.root.resolve()))
    for _ in range(args.series):
        for pair in pairs:
            print(pair.name, flush=True)
            collect(pair, "normal", args.cpu)
