#!/usr/bin/env python3
"""Intercept only the disposable library link. Keep both entries fixed."""
import os
from pathlib import Path
import subprocess
import sys


def relink(cc, args):
    root = Path(os.environ["OUTPUT"])
    legacy = root.name == "legacy"
    entry = "storage_put_slice" if legacy else "labelled_storage_put_slice"
    writer = "_ZN13perftest_flat" + ("" if legacy else "16labelled_storage")
    writer += f"{len(entry)}{entry}17h*"
    base = "ADDR(.probe) + " if "-fuse-ld=lld" in args else ""
    for offset in os.environ["OFFSETS"].split(","):
        folder = root / offset
        folder.mkdir(parents=True)
        script = folder / "order.ld"
        script.write_text(f"""SECTIONS {{
  .probe ALIGN(64) : {{
    *(.text.direct_slice)
    . = {base}64; *(.text.{entry})
    . = {base}576 + {offset}; *(.text.{writer})
    . = {base}1280;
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
        relink(cc, args)
    os.execv(cc, [cc, *args])
