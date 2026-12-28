#!/usr/bin/env python3
"""GNU ld control. Reorder existing functions on the same perftest-c link inputs."""
import os
from pathlib import Path
import subprocess
import sys


def orders(legacy):
    # These unrelated functions each occupy 16 bytes with the compiler's
    # usual function boundaries. Neither is called during a slice write.
    other = "perftest_free" if legacy else "perftest_primitive_f32"
    put = "_ZN13perftest_flat" + ("17storage_put_slice" if legacy else
                                 "16labelled_storage26labelled_storage_put_slice") + "17h*"
    return [(put, other), (other, put)]


def relink(cc, args, dest):
    for i, order in enumerate(orders(dest.name == "legacy")):
        folder = dest / str(i)
        folder.mkdir(parents=True, exist_ok=True)
        script = folder / "order.ld"
        sections = " ".join(f"*(.text.{name})" for name in order)
        script.write_text("SECTIONS { .probe : { " + sections + " } } INSERT BEFORE .text;\n")
        flags = args.copy()
        flags[flags.index("-o") + 1] = str(folder / "libperftest_c.so")
        subprocess.run([cc, *flags, "-Wl,-T," + str(script)], check=True)


if __name__ == "__main__":
    args = sys.argv[1:]
    cc = os.environ["REAL_CC"]
    if "-shared" in args and any(a.endswith("libperftest_c.so") for a in args):
        relink(cc, args, Path(os.environ["OUTPUT"]))
    os.execv(cc, [cc, *args])
