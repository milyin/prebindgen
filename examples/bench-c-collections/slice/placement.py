"""Cross getter locations in disposable x86-64 Linux builds of the storage fixture."""
import csv
import json
import os
from pathlib import Path
import random
import re
import shutil
import subprocess
import sys
import tempfile

import run  # Pinned storage runner on PYTHONPATH

RESULTS = Path(__file__).resolve().parent / "results"
ORIGINAL = json.loads((RESULTS / "provenance.json").read_text())
# First letter selects wrapper and boundary, second selects native getter.
# Fixed targets from the archived binaries. Fresh originals may land elsewhere.
LOCATIONS = {"A": (0x14a10, 0x13290, 0x15070), "B": (0x13490, 0x13a90, 0x14f20)}
SIDES = ("develop", "candidate")
LAYOUTS = ("AA", "AB", "BA", "BB")
TARGETS = {a + b: [*LOCATIONS[a][:2], LOCATIONS[b][2]] for a, b in LAYOUTS}
BUILDS = [side + suffix for side in SIDES for suffix in ("", *LAYOUTS)]
CASES = [(4, 0, 0), (4, 0, 1)]
ROUNDS, MS = 20, 36


def symbols(lib):
    nm = run.output("nm", "-n", lib)
    getter = "bench_storage_get_vec"
    code = run.output("objdump", "-d", "--disassemble=" + getter, lib)
    boundary, = re.findall(r"call\s+[0-9a-f]+ <(_ZN18prebindgen_runtime8boundary\w+)>", code)
    native, = re.findall(r" t (_ZN13perftest_flat15storage_get_vec\w+)$", nm, re.M)
    return [getter, boundary, native]


def locations(lib, names):
    nm = run.output("nm", "-n", lib)
    addresses = {s: int(a, 16) for a, s in re.findall(r"^([0-9a-f]+) [tT] (\S+)$", nm, re.M)}
    return [addresses[n] for n in names]


def relink(src, dst, names, positions):
    script = dst / "layout.ld"
    sections = []
    for pos, section, name in sorted(zip(positions, ("getter", "boundary", "native"), names)):
        # Hold the rest of .text fixed even when the last function moves.
        pad = " . = ABSOLUTE(0x15100);" if section == "native" else ""
        sections.append(f"  .{section} {pos:#x} : {{ *(.text.{name}){pad} }}")
    script.write_text("SECTIONS {\n" + "\n".join(sections) + "\n} INSERT BEFORE .text;\n")
    subprocess.run(["cargo", "rustc", "--offline", "--locked", "--release", "--config",
                    "profile.release.build-override.opt-level=3", "-p", "perftest-c",
                    "--", "-Clink-arg=-Wl,-T," + str(script)], cwd=src, check=True)
    lib = dst / run.LIB
    shutil.copyfile(src / "target/release" / run.LIB, lib)
    # Compare complete executable sections across the native-only intervention.
    for section in ("getter", "boundary", "text", "native"):
        subprocess.run(["objcopy", "-O", "binary", "--only-section=." + section,
                        lib, dst / section], check=True)
    # The 44-byte native getter has one rel32 call in the nonempty branch.
    native = (dst / "native").read_bytes()[:44]
    assert len(native) == 44 and native[17] == 0xe8 and native[-1] == 0xc3
    return native[:18] + native[22:]


def check_inputs(inputs):
    for side in SIDES:
        frozen = inputs[side]
        assert frozen["revision"] == ORIGINAL[side]["revision"]
        for f in ("bindings.rs", "bindings.h"):
            assert frozen["sha256"][f] == ORIGINAL[side]["sha256"][f]
    # Absolute fixture paths in C assertions can change both caller hashes.
    for f in ("time", "count"):
        assert inputs["develop"]["sha256"][f] == inputs["candidate"]["sha256"][f]


def check_builds(hashes, inputs):
    assert set(hashes) == set(BUILDS)
    for side in SIDES:
        expected = inputs[side]["sha256"]
        assert hashes[side][run.LIB] == expected[run.LIB]
        for key in ("time", "count"):
            for suffix in ("", *LAYOUTS):
                assert hashes[side + suffix][key] == expected[key], (side + suffix, key)
        for letter in LOCATIONS:
            for section in ("getter", "boundary", "text"):
                assert hashes[side + letter + "A"][section] == hashes[side + letter + "B"][section]


def prepare(work, roots):
    inputs, observed = {}, {}
    for side, root in zip(SIDES, roots):
        provenance = json.loads((root / "provenance.json").read_text())
        assert provenance["fixture"] == ORIGINAL["fixture"]
        assert run.output("rustc", "-vV") == provenance["rustc"] == ORIGINAL["rustc"]
        inputs[side] = provenance["develop"]
        expected = inputs[side]["sha256"]
        files = ORIGINAL[side]["sha256"]
        assert run.hashes(root / "develop" / f for f in files) == expected
    check_inputs(inputs)
    signatures = set()
    hashes = {}
    for side, root in zip(SIDES, roots):
        original = root / "develop"
        names = symbols(original / run.LIB)
        src = work / (side + "-src")
        shutil.copytree(original / "source", src)
        for suffix in ("", *LAYOUTS):
            key = side + suffix
            dst = work / key
            dst.mkdir()
            for f in ("count", "time"):
                shutil.copy(original / f, dst / f)
            if suffix:
                signatures.add(relink(src, dst, names, TARGETS[suffix]))
                files = ("getter", "boundary", "native", "text", "layout.ld")
            else:
                shutil.copyfile(original / run.LIB, dst / run.LIB)
                files = ()
            observed[key] = locations(dst / run.LIB, names)
            if suffix:
                assert observed[key] == TARGETS[suffix], (key, observed[key], TARGETS[suffix])
            hashes[key] = run.hashes(dst / f for f in (run.LIB, "count", "time", *files))
        bindings, = (src / "target/release/build").glob("perftest-c-*/out/bindings.rs")
        assert bindings.read_bytes() == (original / "bindings.rs").read_bytes()
    assert len(signatures) == 1
    check_builds(hashes, inputs)
    return hashes, {"inputs": inputs, "observed": observed, "requested": TARGETS}


def schedule():
    rng = random.Random(999)
    for r in range(ROUNDS):
        if r % len(BUILDS) == 0:
            order = rng.sample(BUILDS, len(BUILDS))
        for case in rng.sample(CASES, len(CASES)):
            for slot, key in enumerate(order + order[::-1]):
                yield case, r, slot, key
        order = order[1:] + order[:1]


def measure(out, base, candidate):
    out.mkdir()
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        hashes, provenance = prepare(work, (base, candidate))
        os.sched_setaffinity(0, {ORIGINAL["cpu"]})
        with (out / "counts.csv").open("w") as f:
            writer = csv.writer(f, lineterminator="\n")
            writer.writerow("build,label,repeat,alloc,realloc,bytes,free".split(","))
            for key in BUILDS:
                run.execute(work / key, "time")  # Valgrind and content checks
                run.execute(work / key, "count")
                for case in CASES:
                    for repeat in range(2):
                        writer.writerow([key, case[2], repeat, *run.execute(work / key, "count", case)])
        with (out / "samples.csv").open("w") as f:
            writer = csv.writer(f, lineterminator="\n")
            writer.writerow("build,label,round,slot,calls,wall_ns,cpu_ns,sum".split(","))
            for case, r, slot, key in schedule():
                writer.writerow([key, case[2], r, slot, *run.execute(work / key, "time", case, MS)])
                if slot == 2 * len(BUILDS) - 1:
                    f.flush()
        for key, frozen in hashes.items():
            assert run.hashes(work / key / f for f in frozen) == frozen
        (out / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")
        (out / "hashes.json").write_text(json.dumps(hashes, indent=2) + "\n")


def comparisons():
    yield SIDES
    yield "developAA", "candidateBB"
    yield "developBB", "candidateAA"
    for layout in LAYOUTS:
        yield "develop" + layout, "candidate" + layout
    for side in SIDES:
        for first, second in (("AA", "AB"), ("BA", "BB"), ("AA", "BA"), ("AB", "BB")):
            yield side + first, side + second


def audit(out, summary):
    hashes = json.loads((out / "hashes.json").read_text())
    record = out / "provenance.json"
    # The archived run predates per-run metadata and used the published inputs.
    if out == RESULTS / "placement" or not record.exists():
        inputs = ORIGINAL
    else:
        provenance = json.loads(record.read_text())
        inputs = provenance["inputs"]
        assert provenance["requested"] == TARGETS
        observed = provenance["observed"]
        assert set(observed) == set(BUILDS)
        for side in SIDES:
            assert len(observed[side]) == 3 and all(x > 0 for x in observed[side])
            for layout in LAYOUTS:
                assert observed[side + layout] == TARGETS[layout]
    check_inputs(inputs)
    check_builds(hashes, inputs)
    counts, times = {}, {}
    with (out / "counts.csv").open() as f:
        rows = csv.reader(f)
        next(rows)
        for key in BUILDS:
            for case in CASES:
                for repeat in range(2):
                    row = next(rows)
                    assert row[:3] == [key, str(case[2]), str(repeat)]
                    counts[case, key] = tuple(map(int, row[3:]))
                    assert counts[case, key] == (0, 0, 0, 0)
        assert next(rows, None) is None
    with (out / "samples.csv").open() as f:
        rows = csv.reader(f)
        next(rows)
        for case, r, slot, key in schedule():
            row = next(rows)
            assert row[:4] == [key, str(case[2]), str(r), str(slot)]
            calls, wall, cpu, checksum = map(int, row[4:])
            assert min(calls, wall, cpu) > 0 and checksum == 0
            times.setdefault((case, r, key), []).append(wall / calls)
        assert next(rows, None) is None
    with tempfile.TemporaryDirectory() as tmp, summary.open("w") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow("before,after,label,before_ns,after_ns,q1_pct,median_pct,q3_pct,noise_p90_pct,agree,repeatable".split(","))
        run.CASES = CASES
        for pair in comparisons():
            run.SIDES = pair
            samples = {c: [[times[c, r, k] for k in pair] for r in range(ROUNDS)] for c in CASES}
            run.summarize(Path(tmp), samples, counts)
            results = json.loads((Path(tmp) / "summary.json").read_text())
            for case, result in zip(CASES, results.values()):
                writer.writerow([*pair, case[2], *(result["wall_ns"][k][1] for k in pair),
                                 *result["change_pct"], result["noise_p90_pct"],
                                 result["agreeing_rounds"], result["repeatable"]])


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) not in (2, 4):
        raise SystemExit("Use python3 -B placement.py RESULTS [BASE_RUN CANDIDATE_RUN]")
    assert run.hashes(run.HERE / f for f in ORIGINAL["fixture"]) == ORIGINAL["fixture"]
    dest = Path(sys.argv[1]).resolve()
    report = dest / "summary.csv"
    if len(sys.argv) == 4:
        measure(dest, *[Path(p).resolve() for p in sys.argv[2:]])
        audit(dest, report)
    else:
        with tempfile.TemporaryDirectory() as tmp:
            check = Path(tmp) / report.name
            audit(dest, check)
            assert check.read_bytes() == report.read_bytes()
