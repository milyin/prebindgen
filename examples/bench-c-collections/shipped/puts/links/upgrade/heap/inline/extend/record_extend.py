"""Follow the second heap replacement on each ordinary release link."""
import os
from pathlib import Path
import re
import sys

from build_extend import BASE, FIRST, HERE, LENGTHS, measure, run, trees
from sample import build, diagnostics, load, study, write
from trace import listing as previous_listing

PINS = dict(develop=BASE, first="facfc6f5d01083e1aea6bd2223d0201643287a7e",
            extend="3f073dc43e334ddfef04d7492e82b8463ba1929f")
HEAP = HERE.parents[1] / "heap.c"
study.INPUTS += [HERE / "build_extend.py", Path(__file__), HERE / "time_extend.py",
                 FIRST / "build_first.py", FIRST / "steps.gdb", FIRST / "trace.py"]


def listing(lib, side):
    text = previous_listing(lib, side)
    if side == "extend":
        # The writer calls fold directly, skipping from_iter.
        (address, symbol), = re.findall(r"call +([0-9a-f]+) <(\S+fold17h\w+)>", text)
        start = int(address, 16)
        code = list(diagnostics.instructions(lib, symbol))
        assert code[0][0] == start
        text += f"{symbol} at {start:#x}, {sum(len(row[1]) for row in code)} bytes\n"
        for pc, raw, asm in code:
            text += f"  {pc:x} +{pc-start:03x}  {raw.hex():22} {asm}\n"
    if side in ("first", "extend"):
        # The original listing resolves the writer's slots. Resolve the
        # remaining indirect calls inside the iterator helpers as well.
        names = {int(pc, 16): name for pc, name in re.findall(
            r"^(\w+) [tT] (\S+)$", run.output("nm", lib), re.M)}
        slots = {int(a, 16): int(b, 16) for a, b in re.findall(
            r"^(\w+)\s+\w+\s+R_X86_64_RELATIVE\s+(\w+)$", run.output("readelf", "-Wr", lib), re.M)}

        def resolve(match):
            address = slots[int(match[2], 16)]
            return f"{match[1]} -> {address:#x} {names[address]}"

        text = re.sub(r"(call +\*[^ ]+\(%rip\)) +# (\w+) .*", resolve, text)
    return text


def record(root):
    measure.clean_environment()
    assert trees(root) == PINS
    for n in LENGTHS:
        out = root / "results" / str(n)
        out.mkdir(parents=True)
        info = dict(inputs=run.hashes(study.INPUTS), lock=run.hashes([root / "develop.lock"]),
                    cache=build.identity(Path(os.environ["CARGO_HOME"])),
                    rustc=run.output("rustc", "-vV"), cargo=run.output("cargo", "-V"),
                    jobs=os.environ["CARGO_BUILD_JOBS"], flags=run.FLAGS,
                    cc=run.output("cc", "--version").splitlines()[0],
                    gdb=run.output("gdb", "-v").splitlines()[0])
        for side, pin in PINS.items():
            src = root / str(n) / side
            data = info[side] = load(src / "info.json")
            assert data["revision"] == pin
            assert data["sha256"] == run.hashes(src / file for file in data["sha256"])
            measure.check_sources("develop", BASE, src)
            lib = src / run.LIB
            assert "LLD 21.1.8" in run.output("readelf", "-p", ".comment", lib)
            data["linker"] = "LLD 21.1.8"
            (out / f"{side}.txt").write_text(listing(lib, side))
            dest = src / "trace"
            dest.mkdir(exist_ok=True)
            for name in ("bindings.h", run.LIB):
                if not (dest / name).exists():
                    (dest / name).symlink_to(src / name)
                assert (src / name).samefile(dest / name)
            measure.client(dest, "develop", HEAP, "count")
            assert lib.samefile(run.output(dest / "count"))
            data["counter"] = run.hashes(dest.iterdir())
            cases = [(3, 0, 0), (3, 16, 0), (3, 16, 1)]
            data["counts"] = [run.execute(dest, "count", case) for case in cases]
            for label in (0, 1):
                print(n, side, label, flush=True)
                output = run.output("gdb", "-nx", "-iex", "set auto-load off", "-batch",
                                    "-x", FIRST / "steps.gdb", "--args", dest / "count",
                                    "3", "16", str(label), "0")
                steps = [line for line in output.splitlines() if line.startswith("offsets ")]
                assert steps
                (out / f"{side}-{label}.txt").write_text("\n".join(steps) + "\n")
        info["traces"] = run.hashes(out.glob("*.txt"))
        write(out / "links.json", info)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    record(Path(sys.argv[1]).resolve())
