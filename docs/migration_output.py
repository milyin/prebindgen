"""Find a migration caller's generated inputs in this build's Cargo messages."""
import argparse
import json
from pathlib import Path
import subprocess
import sys


def output_dir(name, packages, messages):
    ids = {p["id"] for p in packages if p["name"] == name}
    outputs = {
        Path(message["out_dir"])
        for message in messages
        if message["reason"] == "build-script-executed" and message["package_id"] in ids
    }
    if len(outputs) != 1:
        raise ValueError(f"expected one Cargo output directory for {name}, found {len(outputs)}")
    out = outputs.pop()
    if name == "example-cbindgen":
        if not (out / "bindings.h").is_file():
            raise ValueError(f"{name}: missing bindings.h in {out}")
        return out
    kotlin = out / "kotlin"
    if not any(path.is_file() for path in kotlin.rglob("*.kt")):
        raise ValueError(f"{name}: missing Kotlin sources in {kotlin}")
    return kotlin


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("package", choices=["example-cbindgen", "perftest-kotlin"])
    args = parser.parse_args()
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--offline", "--no-deps", "--format-version=1"]))
    try:
        print(output_dir(args.package, metadata["packages"], map(json.loads, sys.stdin)))
    except ValueError as error:
        sys.exit(str(error))
