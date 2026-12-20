"""One diagnostic pass outside the paired protocol, using untraced artifacts."""
import argparse
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess
import xml.etree.ElementTree as ET


def artifacts(root, name):
    manifest = json.loads((root / "artifacts.json").read_text())
    hashes = manifest["builds"][name]["checked_jni"]["timed"]["sha256"]
    jar = root / name / "bench.jar"
    native = root / name / "target/release/libcallback_bench.so"
    for label, path in (("native", native), ("jar", jar)):
        if hashlib.sha256(path.read_bytes()).hexdigest() != hashes[label]:
            raise ValueError(f"{label} differs from timing artifact")
    return jar, native.parent


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=False)
    builds = {"baseline": artifacts(args.before, "A"),
              "develop": artifacts(args.before, "B"),
              "candidate": artifacts(args.after, "B")}
    stage = args.output / "stages.jar"
    jar = builds["develop"][0].resolve()
    subprocess.run([os.environ.get("KOTLINC", "kotlinc"), "-cp", jar, f"-Xfriend-paths={jar}",
                    Path(__file__).with_name("Stages.kt"), "-d", stage], check=True)

    os.sched_setaffinity(0, {min(os.sched_getaffinity(0))})
    java = ["java", "-Xms256m", "-Xmx256m", "-XX:+UseG1GC", "-Xbatch"]
    for name in ("develop", "candidate"):
        jar, lib = builds[name]
        output = subprocess.check_output([*java, f"-Djava.library.path={lib}",
                                          "-cp", f"{stage}:{jar}", "bench.StagesKt"], text=True)
        (args.output / f"{name}.csv").write_text("batch,stage,count,ns,bytes\n" + output)

    with (args.output / "jit.csv").open("w") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        writer.writerow(["jar", "native", "compilation", "eliminated", "case",
                         *[f"ns{i}" for i in range(9)]])
        for caller, library in [("baseline", "baseline"), ("develop", "develop"),
                                ("candidate", "develop"), ("develop", "candidate"),
                                ("candidate", "candidate")]:
            log = args.output / f"{caller}-{library}.xml"
            output = subprocess.check_output([
                *java, "-XX:+UnlockDiagnosticVMOptions", "-XX:+LogCompilation",
                f"-XX:LogFile={log}", f"-Djava.library.path={builds[library][1]}",
                "-jar", builds[caller][0], "10", "9", "250000", "50000"], text=True)
            tasks = [t for t in ET.parse(log).iter("task")
                     if t.get("method", "").startswith("BenchKt main ") and t.get("osr_bci") == "336"]
            task = tasks[-1]
            token = task.find(".//klass[@name='bench.Token']").attrib["id"]
            eliminated = task.find(f".//eliminate_allocation[@type='{token}']") is not None
            rows = [list(map(int, row.split(","))) for row in output.splitlines()]
            for case in range(4):
                samples = [row[-1] for row in rows if row[1] == case]
                if len(samples) != 9:
                    raise ValueError("missing batch")
                writer.writerow([caller, library, task.get("compile_id"), eliminated, case, *samples])


if __name__ == "__main__":
    main()
