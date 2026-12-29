"""Verify the frozen builds and replay all attempts, including exclusions."""
import argparse
from hashlib import sha256
from itertools import combinations
from pathlib import Path
import re

from sample import BASE, CLIENTS, HERE, LENGTHS, hinted_source, load, measure, quiet, run, study
import replay

PINS = dict(legacy=run.LEGACY, develop=BASE, hint="f9683a6b3cdfff94a23002a310a7a683ed057fae")


def verify_builds(folder, n, shared, pins):
    info = load(folder / "links.json")
    assert info["inputs"] == run.hashes(study.INPUTS)
    assert info["lock"] == {"develop.lock": sha256(measure.lockfile().encode()).hexdigest()}
    assert info["traces"] == run.hashes(folder.glob("*.txt"))
    assert info["flags"] == run.FLAGS and info["san"] == measure.SAN
    assert "01f6ddf75" in info["rustc"] and "083ac5135" in info["cargo"]
    for key in ("cache", "model", "rustc", "cargo", "cc", "ld", "jobs"):
        assert shared.setdefault(key, info[key]) == info[key]
    for name, pin in pins.items():
        record = info[name]
        assert record["revision"] == pin and record["linker"] == "LLD 21.1.8"
        assert record["source_root"] == info["legacy"]["source_root"]
        assert record["source_root"]["bytes"] == n
        assert record["cargo"] == ["cargo", "build", "--release", "--locked", "-p", "perftest-c",
                                   "--config", "profile.release.build-override.opt-level=3",
                                   "--message-format=json-render-diagnostics", "--offline"]
        assert shared.setdefault("profiles", record["profiles"]) == record["profiles"]
        for kind in ("generator", "library"):
            profile = record["profiles"][kind]
            assert profile["opt_level"] == "3" and not profile["debug_assertions"]
        side = "legacy" if name == "legacy" else "develop"
        for file, data in zip(("bindings.h", "bindings.rs"), measure.snapshots(side, pins[side])):
            assert record["sha256"][file] == sha256(data).hexdigest()
        for client in CLIENTS:
            for file in ("bindings.h", "bindings.rs", run.LIB):
                assert record[client][file] == record["sha256"][file]
            for file in ("time", "san", "count"):
                assert record[client][file] == info[side][client][file]
            key = client + "_loop"
            assert shared.setdefault((side, key), record[key]) == record[key]
        assert record["ownership"][run.LIB] == record["sha256"][run.LIB]
    return info


def verify_links(folder, n, shared):
    info = verify_builds(folder, n, shared, PINS)
    assert info["hinted_sha256"] == sha256(hinted_source()).hexdigest()
    print("\n| Build | Heap call | Control call | Entry (bytes) | Writer (bytes) | .text bytes |")
    print("|---|---|---|---|---|---:|")
    for name in PINS:
        record = info[name]
        trace = (folder / f"{name}.txt").read_text()
        entries = re.findall(r"^(\S+) at (0x\w+), (\d+) bytes$", trace, re.M)
        entry, = [(addr, size) for symbol, addr, size in entries if symbol.endswith("storage_put_slice")]
        assert "panic_cannot_unwind" in trace
        if name != "legacy":
            assert "catch_unwind" in trace
        if name == "hint":
            assert len(entries) == 1 and entry[1] == "931"
            body = entry[0]
            offsets = (0x90, 0x1c0)
            writer = "inlined"
        else:
            rust, = [(addr, size) for symbol, addr, size in entries if symbol.startswith("_ZN")]
            assert rust[1] == "604" and f" -> {rust[0]} _ZN13perftest_flat" in trace
            writer = f"{rust[0]} ({rust[1]})"
            body = rust[0]
            offsets = (0x70, 0x1a0)
        targets = []
        for offset in offsets:
            addr = int(body, 16) + offset
            assert re.search(rf"^  {addr:x} \+{offset:03x} ", trace, re.M)
            assert re.search(rf" je +{addr:x} <", trace)
            targets.append(addr % 64)
        if name in ("legacy", "hint"):
            assert shared.setdefault(("branches", n), targets) == targets
        heap = record["heap_loop"]["timed"]["call"]
        control = record["control_loop"]["call"]
        print(f'| {name} | {heap} | {control} | {entry[0]} ({entry[1]}) | {writer} | {record["text_bytes"]} |')
    return info


def audit_series(folder, n, info, shared, windows):
    for client in CLIENTS:
        group = folder / client
        metadata = load(group / "provenance.json")
        attempts = metadata.pop("windows")
        cpu = shared.setdefault("cpu", metadata["cpu"])
        expected = dict(cpu=cpu, rounds=16, ms=100, inputs=info["inputs"],
                        links=run.hashes([folder / "links.json"]))
        for name in run.SIDES:
            expected[name] = dict(sha256=info[name][client])
        assert metadata == expected
        assert {p.name for p in group.iterdir()} == {
            "provenance.json", *(str(i + 1) for i in range(len(attempts)))}
        accepted = 0
        for i, hashes in enumerate(attempts, 1):
            dest = group / str(i)
            assert hashes == run.hashes(dest.iterdir()) and accepted < 2
            eligible = quiet(dest, cpu)
            accepted += eligible
            status = "quiet" if eligible else "busy sibling, excluded"
            print(f"\n### {n} {client} series {i} ({status})")
            windows.append(replay.activity(dest, cpu, []))
            samples = replay.read(dest, [], 14 if client == "heap" else 13)
            replay.table()
            for case in study.CASES:
                for a, b in combinations(run.SIDES, 2):
                    print(f"| {a} → {b} ", end="")
                    study.recover.report(samples, case, a, b)
        assert accepted == 2


def audit(archive):
    print("# Paired 16-row writes with and without the writer hint")
    print("\nPositive means slower on the right. Clears applies to one series.")
    windows = []
    shared = {}
    assert set(archive.iterdir()) == {archive / str(n) for n in LENGTHS}
    for n in LENGTHS:
        folder = archive / str(n)
        print(f"\n## {n} source bytes")
        info = verify_links(folder, n, shared)
        audit_series(folder, n, info, shared, windows)
    windows.sort()
    assert all(a[1] <= b[0] for a, b in zip(windows, windows[1:]))


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path, nargs="?", default=HERE / "results")
    audit(parser.parse_args().archive)
