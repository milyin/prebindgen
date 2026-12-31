"""Collect and replay ordinary slice writes with a sibling limit for each group."""
import argparse
import csv
from datetime import datetime
from itertools import product
import os
from pathlib import Path
import tempfile
import time

import audit_query as audit
import clients

HERE = clients.HERE
LENGTHS = clients.LENGTHS
WRITERS = clients.WRITERS
PINS = clients.PINS
study = clients.study
run = clients.run
HISTORICAL = HERE / "results"
LINK_FILES = ("links.json", "legacy.txt", "develop.txt", "checks.csv")


def ticks(row, cpu):
    return int(row[cpu]), int(row[cpu + "_idle"])


def delta(first, last):
    total, idle = (b - a for a, b in zip(first, last, strict=True))
    assert 0 < total and 0 <= idle <= total
    return total, total - idle


def below_limit(total, busy):
    return 10 * busy < total


def activity(dest, cpu, client):
    with (dest / "host.csv").open() as f:
        host = list(csv.DictReader(f))
    scheduled = [fields for _, fields in clients.schedule(client) if fields[1] == 0]
    assert len(host) == len(scheduled) + 1
    assert all(a["utc"] <= b["utc"] for a, b in zip(host, host[1:]))
    sibling, = [key for key in host[0] if key.startswith("cpu") and key[3:].isdigit()
                and key != f"cpu{cpu}"]
    series = delta(ticks(host[0], sibling), ticks(host[-1], sibling))
    groups = [(fields[0], fields[2], *delta(ticks(a, sibling), ticks(b, sibling)))
              for fields, a, b in zip(scheduled, host[:-1], host[1:], strict=True)]
    return host, sibling, series, groups


def eligibility(series, groups):
    old = below_limit(*series)
    return old, old and all(below_limit(total, busy) for _, _, total, busy in groups)


def validate_start(window, host, cpu, sibling):
    before, after = window["before"], window["after"]
    start, end = host[0]["utc"], host[-1]["utc"]
    assert before["utc"] < after["utc"] <= start < end
    assert (datetime.fromisoformat(after["utc"]) - datetime.fromisoformat(before["utc"])).total_seconds() >= 5
    assert before["ticks"].keys() == after["ticks"].keys() == {f"cpu{cpu}", sibling}
    for key in before["ticks"]:
        records = [before["ticks"][key], after["ticks"][key], *(ticks(row, key) for row in host)]
        for (t1, i1), (t2, i2) in zip(records, records[1:]):
            assert 0 <= i2 - i1 <= t2 - t1
    assert clients.idle(before["ticks"], after["ticks"])
    return before["utc"], end


def provenance(folder, cpu):
    return dict(cpu=cpu, rounds=16, ms=100, links=run.hashes([folder / "links.json"]),
                scripts=run.hashes([Path(__file__), Path(audit.__file__)]))


def fresh_attempts(folder, client, cpu=None):
    group = folder / client
    if not group.exists():
        return
    entries = sorted(group.iterdir(), key=lambda p: int(p.name))
    for i, dest in enumerate(entries, 1):
        assert dest.name == str(i)
        window = clients.load(dest / "window.json")
        if cpu is None:
            cpu = window["run"]["cpu"]
        assert window["run"] == provenance(folder, cpu)
        assert {file.name for file in dest.iterdir()} == {"window.json", "host.csv", "samples.csv", "counts.csv"}
        yield dest, cpu, window


def previous_attempts(folder, client):
    group = folder / client
    meta = clients.load(group / "provenance.json")
    windows = meta.pop("windows")
    cpu = meta["cpu"]
    assert meta == {k: v for k, v in provenance(folder, cpu).items() if k != "scripts"}
    assert {p.name for p in group.iterdir()} == {"provenance.json", *map(str, range(1, len(windows) + 1))}
    for i, window in enumerate(windows, 1):
        yield group / str(i), cpu, window


def evidence(dest, cpu, client, window):
    files = [dest / name for name in ("host.csv", "samples.csv", "counts.csv")]
    assert window["sha256"] == run.hashes(files)
    host, sibling, series, groups = activity(dest, cpu, client)
    span = validate_start(window, host, cpu, sibling)
    samples = audit.read(dest, client)
    return sibling, series, groups, span, samples


def capture(root, cpu, max_attempts):
    os.sched_setaffinity(0, {cpu})
    path = Path(f"/sys/devices/system/cpu/cpu{cpu}/topology/thread_siblings_list")
    cpus = ["cpu" + n for n in path.read_text().strip().split(",")]
    assert len(cpus) == 2 and f"cpu{cpu}" in cpus
    archive = root / "interval-results"
    archive.mkdir(exist_ok=True)
    shared = {}
    for n in LENGTHS:
        folder = archive / str(n)
        folder.mkdir(exist_ok=True)
        for name in LINK_FILES:
            data = (root / "results" / str(n) / name).read_bytes()
            dest = folder / name
            if dest.exists():
                assert dest.read_bytes() == data
            else:
                dest.write_bytes(data)
        audit.verify(folder, n, shared)
    partial = root / "partial"
    partial.mkdir(exist_ok=True)
    accepted = {}
    for n, client in product(LENGTHS, WRITERS):
        folder = archive / str(n)
        prior = list(fresh_attempts(folder, client, cpu))
        total = 0
        for dest, _, window in prior:
            assert total < 2
            _, series, groups, _, _ = evidence(dest, cpu, client, window)
            total += eligibility(series, groups)[1]
        accepted[n, client] = (len(prior), total)
    for goal, n, client in product((1, 2), LENGTHS, WRITERS):
        folder = archive / str(n)
        group = folder / client
        group.mkdir(exist_ok=True)
        number, total = accepted[n, client]
        while total < goal:
            if max_attempts == 0:
                return False
            before = clients.measure.stamp(cpus)
            time.sleep(5)
            after = clients.measure.stamp(cpus)
            if not clients.idle(before["ticks"], after["ticks"]):
                print(f"Quiet start failed on {' and '.join(cpus)}. Resume with the same CPU.", flush=True)
                return False
            number += 1
            print(f"{n} {client} attempt {number}", flush=True)
            scratch = Path(tempfile.mkdtemp(prefix=f"{n}-{client}-{number}-", dir=partial))
            dest = scratch / str(number)
            clients.attempt(root / str(n), client, clients.load(folder / "links.json"), dest, cpus)
            window = dict(run=provenance(folder, cpu), before=before, after=after,
                          sha256=run.hashes(dest.iterdir()))
            _, series, groups, _, _ = evidence(dest, cpu, client, window)
            old, new = eligibility(series, groups)
            clients.write(dest / "window.json", window)
            dest.rename(group / dest.name)
            scratch.rmdir()
            print(f"Whole series: {'pass' if old else 'excluded'}. "
                  f"All intervals: {'pass' if new else 'excluded'}.", flush=True)
            total += new
            max_attempts -= 1
        accepted[n, client] = (number, total)
    return True


def excess_repeat(samples, r):
    return any(abs(b[0] / a[0] - 1) > 0.1 for a, b in
               (samples[study.CASES[0], r, side] for side in PINS))


def describe(folder, client, attempts, historical, shared, spans, association, decisions, partial):
    old_runs, new_runs = [], []
    last_end = None
    for dest, cpu, window in attempts:
        assert len(old_runs if historical else new_runs) < 2
        sibling, series, groups, span, samples = evidence(dest, cpu, client, window)
        assert shared.setdefault("topology", (cpu, sibling)) == (cpu, sibling)
        assert last_end is None or last_end <= span[0]
        last_end = span[1]
        spans.append(span)
        old, new = eligibility(series, groups)
        if old:
            old_runs.append((dest.name, samples))
            if historical:
                for r, label, total, busy in groups:
                    if label == 0:
                        tally = association[below_limit(total, busy)]
                        tally[0] += excess_repeat(samples, r)
                        tally[1] += 1
        if new:
            new_runs.append((dest.name, samples))
        peak = max(busy / total for _, _, total, busy in groups)
        bursts = [f"r{r} {'text' if label else 'null'} ({busy}/{total})"
                  for r, label, total, busy in groups if not below_limit(total, busy)]
        print(f"\n### {folder.name} {client} attempt {dest.name}\n")
        print(f"{span[0]} quiet start to {span[1]}. {sibling} averaged "
              f"{100 * series[1] / series[0]:.2f}% busy, peak {100 * peak:.2f}%. "
              f"Whole series: {'eligible' if old else 'excluded'}. "
              f"Every interval: {'eligible' if new else 'excluded'}.")
        if bursts:
            print("\nIntervals at or above 10% (busy/total ticks): " + ", ".join(bursts) + ".")
        audit.replay.table()
        for case in study.CASES:
            print("| legacy → develop ", end="")
            study.recover.report(samples, case, *PINS)
    if not partial:
        assert len(old_runs if historical else new_runs) >= 2, f"{folder.name} {client} needs two series"
    for case in study.CASES:
        label = "text" if case[2] else "null"
        old = summarize(old_runs, case)
        new = summarize(new_runs, case)
        decisions.append(f"| {folder.name} | {client} | {label} | {old} | {new} |")


def summarize(runs, case):
    if len(runs) < 2:
        available = ", ".join(i for i, _ in runs) or "none"
        return f"fewer than two ({available})"
    (a, first), (b, second) = runs[:2]
    verdicts = [audit.verdict(s, case) for s in (first, second)]
    result = verdicts[0] if verdicts[0] == verdicts[1] else "inconclusive"
    return f"{result} ({a}, {b})"


def replay(archive, historical=False, partial=False):
    print("# 16-row write eligibility " + ("on the archived query attempts" if historical else "on fresh attempts"))
    print("\nPositive is slower on develop. Clears applies to one attempt. "
          "The decision table names the first two eligible attempt numbers for each rule.")
    shared, spans, decisions = {}, [], []
    association = {False: [0, 0], True: [0, 0]}
    for n in LENGTHS:
        folder = archive / str(n)
        print(f"\n## {n} source bytes")
        audit.verify(folder, n, shared)
        for client in WRITERS:
            attempts = previous_attempts(folder, client) if historical else fresh_attempts(folder, client)
            describe(folder, client, attempts, historical, shared, spans, association, decisions, partial)
    spans.sort()
    assert all(a[1] <= b[0] for a, b in zip(spans, spans[1:]))
    if historical:
        busy, quiet = association[False], association[True]
        print(f"\nAmong null groups in the whole-series-eligible archive, at least one side varied "
              f"by more than 10% in {busy[0]}/{busy[1]} busy groups and {quiet[0]}/{quiet[1]} quiet groups.")
    if not partial:
        print("\n## Decisions\n\n| Source bytes | Caller | Label | Whole series | Every interval |"
              "\n|---:|---|---|---|---|")
        print(*decisions, sep="\n")
    else:
        print("\nPartial replay. No two-series decisions reported.")


def main():
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="step", required=True)
    sample = sub.add_parser("sample")
    sample.add_argument("root", type=Path, help="the query build's run directory")
    sample.add_argument("--cpu", type=int, default=3)
    sample.add_argument("--max-attempts", type=int, default=12)
    check = sub.add_parser("replay")
    check.add_argument("archive", type=Path, nargs="?", default=HERE / "interval-results")
    mode = check.add_mutually_exclusive_group()
    mode.add_argument("--historical", action="store_true")
    mode.add_argument("--partial", action="store_true")
    args = parser.parse_args()
    if args.step == "sample":
        if args.max_attempts < 1:
            parser.error("--max-attempts must be positive")
        clients.measure.clean_environment()
        return 0 if capture(args.root.resolve(), args.cpu, args.max_attempts) else 2
    replay(HISTORICAL if args.historical else args.archive, args.historical, args.partial)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
