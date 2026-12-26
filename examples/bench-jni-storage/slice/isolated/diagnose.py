"""Diagnostic launches only. Run after building the release jars."""
import csv
from pathlib import Path
import resource
from statistics import median
import subprocess
import sys

from measure import FLAGS

root = Path(sys.argv[1])
out = csv.writer(sys.stdout, lineterminator="\n")
out.writerow(["trial", "build", "mode", "pretouch", "minor_faults", "young_gc",
              "null_ns", "text_ns"])
for trial in range(1, 4):
    for mode in ("slice", "time"):
        for side in sys.argv[2:]:
            for pre in (False, True):
                args = FLAGS + ["-Xlog:gc"]
                if pre:
                    args.append("-XX:+AlwaysPreTouch")
                args += ["-Djava.library.path=target/release", "-jar", "bench.jar", mode]
                before = resource.getrusage(resource.RUSAGE_CHILDREN).ru_minflt
                lines = subprocess.check_output(args, cwd=root / side, text=True).splitlines()
                faults = resource.getrusage(resource.RUSAGE_CHILDREN).ru_minflt - before
                times = []
                for case in ("slice-null", "slice-text"):
                    samples = [int(s.split(",")[2]) for s in lines if s.startswith(case + ",1000,")]
                    assert len(samples) == 9
                    times.append(median(samples) / 1000)
                out.writerow([trial, side, mode, int(pre), faults,
                              sum("Pause Young" in s for s in lines), *times])
