"""Record the second heap replacement and any out-of-line row clone."""
from pathlib import Path
import re
import sys

from build_clone import BASE, HERE, LENGTHS, candidate, lockfile, measure, run, study, write
from sample import diagnostics, inspect, load

FIRST = HERE.parent / "first"
PINS = dict(develop=BASE, trial="31d67cdd7ad6a1f688828a972dca1b2c43eafe8a")
BUILD_INPUTS = [*study.INPUTS, HERE / "build_clone.py"]
study.INPUTS = [*BUILD_INPUTS, Path(__file__), FIRST / "steps.gdb"]


def symbols(lib, folder, name):
    text = run.output("size", "-A", lib)
    size = int(re.search(r"^\.text\s+(\d+)", text, re.M)[1])
    clones = [line.split() for line in run.output("nm", "-S", lib).splitlines()
              if re.search(r"LabelledPayload\$u20\$as\$u20\$core\.\.clone\.\.Clone\$GT\$5clone17h", line)]
    assert len(clones) <= 1
    if clones:
        address, length, _, symbol = clones[0]
        start, length = int(address, 16), int(length, 16)
        lines = [f"{symbol} at {start:#x}, {length} bytes"]
        code = list(diagnostics.instructions(lib, symbol))
        assert code[0][0] == start and sum(len(raw) for _, raw, _ in code) == length
        for pc, raw, asm in code:
            lines.append(f"  {pc:x} +{pc-start:03x}  {raw.hex():22} {asm}")
        (folder / f"{name}-clone.txt").write_text("\n".join(lines) + "\n")
    return size


def trace(src, out, name):
    lib = src / run.LIB
    (out / f"{name}.txt").write_text(inspect(lib, "develop"))
    dest = src / "trace"
    dest.mkdir(exist_ok=True)
    for file in ("bindings.h", run.LIB):
        if not (dest / file).exists():
            (dest / file).symlink_to(src / file)
        assert (dest / file).samefile(src / file)
    measure.client(dest, "develop", HERE.parents[1] / "heap.c", "count")
    assert lib.samefile(run.output(dest / "count"))
    for label in (0, 1):
        output = run.output("gdb", "-nx", "-iex", "set auto-load off", "-batch",
                            "-x", FIRST / "steps.gdb", "--args", dest / "count",
                            "3", "16", str(label), "0")
        steps = [line for line in output.splitlines() if line.startswith("offsets ")]
        assert steps
        (out / f"{name}-{label}.txt").write_text("\n".join(steps) + "\n")
    cases = [(3, 0, 0), *study.CASES]
    return dict(counter=run.hashes(dest.iterdir()), text_bytes=symbols(lib, out, name),
                counts=[run.execute(dest, "count", case) for case in cases])


def record(root):
    assert candidate(root) == PINS["trial"]
    assert (root / "develop.lock").read_text() == lockfile()
    for n in LENGTHS:
        out = root / "results" / str(n)
        out.mkdir(parents=True, exist_ok=True)
        info = load(root / "environment.json")
        assert info["inputs"] == run.hashes(BUILD_INPUTS)
        info.update(inputs=run.hashes(study.INPUTS), flags=run.FLAGS,
                    lock=run.hashes([root / "develop.lock"]),
                    cc=run.output("cc", "--version").splitlines()[0],
                    gdb=run.output("gdb", "-v").splitlines()[0])
        for name, pin in PINS.items():
            src = root / str(n) / name
            data = info[name] = load(src / "info.json")
            assert data["revision"] == pin
            assert data["sha256"] == run.hashes(src / f for f in data["sha256"])
            measure.check_sources("develop", BASE, src)
            assert "LLD 21.1.8" in run.output("readelf", "-p", ".comment", src / run.LIB)
            print(n, name, flush=True)
            data.update(linker="LLD 21.1.8", **trace(src, out, name))
        info["traces"] = run.hashes(out.glob("*.txt"))
        write(out / "links.json", info)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    measure.clean_environment()
    record(Path(sys.argv[1]).resolve())
