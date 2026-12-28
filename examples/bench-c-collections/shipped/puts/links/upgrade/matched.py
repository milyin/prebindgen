"""Time every additional pair matching both wrapper and writer positions modulo 64."""
import argparse
import json
from pathlib import Path

from build import LENGTHS, PAIRS, measure
from collect import collect, prepare_pairs


def positions(record):
    link = record["normal"]
    return int(link["paths"]["time"]["entry"], 16) % 64, int(link["writer"], 16) % 64


def matches(traces):
    return [(a, b) for a in LENGTHS for b in LENGTHS
            if (a, b) not in PAIRS
            and positions(traces[a]["legacy"]) == positions(traces[b]["develop"])]


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--cpu", type=int, default=3)
    args = parser.parse_args()
    root = args.root.resolve()
    measure.clean_environment()
    traces = {n: json.loads((root / str(n) / "trace.json").read_text()) for n in LENGTHS}
    # Reuse the same preparation and checks, measuring only the extra pairs.
    extra = matches(traces)
    if extra:
        start = len(PAIRS)
        PAIRS.extend(extra)
        pairs = list(prepare_pairs(root))[start:]
        for _ in range(2):
            for pair in pairs:
                print(pair.name, flush=True)
                collect(pair, "normal", args.cpu)
