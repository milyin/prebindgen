"""Check the frozen lock against Cargo's offline resolution in clean Git archives."""
import argparse
from hashlib import sha256
import os
from pathlib import Path
import subprocess
import tempfile

from integrated import PINS, lockfile, measure, run

MEASURED = "0752535cc3b7aa77285a70e9485dc65b69980c69"
REPLY = "9e2c07b1aff08ff1f0cf4d06668eef1ab8793e2c"


def check(fetch):
    previous = measure.lockfile()
    integrated = lockfile()
    reference = None
    for pin, lock in ((PINS["legacy"], measure.compare.LOCKS["legacy"].read_text()),
                      (MEASURED, previous), (REPLY, previous), (PINS["develop"], integrated)):
        with tempfile.TemporaryDirectory(dir=os.environ["ROOT"]) as tmp:
            with subprocess.Popen(["git", "archive", pin], cwd=run.ROOT, stdout=subprocess.PIPE) as archive:
                subprocess.run(["tar", "-x", "-C", tmp], stdin=archive.stdout, check=True)
                assert archive.wait() == 0
            path = Path(tmp) / "Cargo.lock"
            path.write_text(lock)
            if fetch:
                subprocess.run(["cargo", "fetch", "--locked", "--target", "x86_64-unknown-linux-gnu"],
                               cwd=tmp, check=True)
            tree = ["cargo", "tree", "--offline", "-p", "perftest-c"]
            if pin == PINS["develop"]:
                # Permit resolution only on this throwaway copy of the old lock.
                path.write_text(previous)
                subprocess.run(tree, cwd=tmp, check=True, stdout=subprocess.DEVNULL)
                assert path.read_bytes() == integrated.encode()
            output = subprocess.check_output([*tree, "--locked"], cwd=tmp, text=True)
            normalized = output.replace(tmp, "SOURCE").strip()
            if pin != PINS["legacy"]:
                if reference is None:
                    reference = normalized
                assert normalized == reference
            print(pin, len(normalized.splitlines()), sha256(normalized.encode()).hexdigest())


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    measure.clean_environment()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fetch", action="store_true", help="populate the cache before checking offline")
    check(parser.parse_args().fetch)
