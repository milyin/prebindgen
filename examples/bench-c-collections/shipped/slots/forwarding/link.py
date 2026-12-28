#!/usr/bin/env python3
"""Diagnostic cc wrapper for the two disposable perftest-c builds."""
from itertools import product
import os
from pathlib import Path
import subprocess
import sys

# Keep each symbol in its own fixed-size region. Moving either entry must
# leave the writer in place, and moving the writer must leave both entries.
OFFSETS = tuple(product((0, 32), repeat=2))


def relink(cc, args, dest):
    legacy = dest.name == "legacy"
    entry = "storage_put_by_read" if legacy else "labelled_storage_put_by_read"
    writer = "_ZN13perftest_flat" + ("" if legacy else "16labelled_storage")
    writer += f"{len(entry)}{entry}17h*"
    for front, body in OFFSETS:
        folder = dest / f"{front}-{body}"
        folder.mkdir(parents=True, exist_ok=True)
        script = folder / "order.ld"
        script.write_text(f"""SECTIONS {{
  .probe ALIGN(64) : {{
    . = {front}; *(.text.direct_read)
    . = 64 + {front}; *(.text.{entry})
    . = 576 + {body}; *(.text.{writer})
    . = 1152;
  }}
}} INSERT BEFORE .text;
""")
        flags = args.copy()
        flags[flags.index("-o") + 1] = str(folder / "libperftest_c.so")
        subprocess.run([cc, *flags, "-Wl,-T," + str(script)], check=True)


if __name__ == "__main__":
    args = sys.argv[1:]
    cc = os.environ["REAL_CC"]
    if "-shared" in args and any(a.endswith("libperftest_c.so") for a in args):
        relink(cc, args, Path(os.environ["OUTPUT"]))
    os.execv(cc, [cc, *args])
