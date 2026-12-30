#!/usr/bin/env python3
"""Run the standalone Rust adapter and the C and Kotlin/JNI smoke clients."""
import json
import os
import re
import signal
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parent.parent
os.chdir(ROOT)
subprocess.run([sys.executable, "-B", "docs/test_migration.py"], check=True)
metadata = json.loads(subprocess.check_output(["cargo", "metadata", "--offline", "--no-deps", "--format-version=1"]))
ids = {p["id"]: p["name"] for p in metadata["packages"]}
build = Path(metadata["target_directory"]) / "boundary-tests"
build.mkdir(parents=True, exist_ok=True)

lib = Path(metadata["target_directory"]) / "debug"
cc = [os.environ.get("CC", "cc"), "-std=c11", "-Wall", "-Wextra", "-Werror"]
if os.environ.get("SANITIZE") == "1":
    cc += ["-fsanitize=address,undefined", "-fno-omit-frame-pointer"]


def cargo_build(*arguments, features=()):
    # Cargo reports the exact output paths for this feature set.
    command = ["cargo", "build", "--offline", "--message-format=json", *arguments]
    if features:
        command += ["--features", ",".join(features)]
    outputs = {}
    process = subprocess.Popen(command, stdout=subprocess.PIPE, text=True)
    for line in process.stdout:
        message = json.loads(line)
        name = ids.get(message.get("package_id"))
        if message["reason"] == "build-script-executed" and name:
            outputs[name] = Path(message["out_dir"])
        elif message["reason"] == "compiler-message":
            print(message["message"]["rendered"], file=sys.stderr)
        elif message["reason"] == "compiler-artifact" and name == "example-flat":
            # internal has no separate C export. Check the actual source features.
            if set(message["features"]) != set(features):
                raise RuntimeError(f"example-flat expected {features}, got {message['features']}")
    if process.wait():
        sys.exit(process.returncode)
    return outputs


def run_c(name, directory, flags=(), *, client="smoke"):
    executable = build / (name if client == "smoke" else client)
    subprocess.run(cc + [*flags, "-I" + str(directory), f"examples/{name}/c/{client}.c",
                         "-L" + str(lib), "-l" + name.replace("-", "_"), "-ldl",
                         "-Wl,-rpath," + str(lib), "-o", str(executable)], check=True)
    subprocess.run([str(executable)], check=True)
    return executable


# Each build replaces the native library. Run its caller immediately, leaving
# the default workspace artifacts in place for the remaining checks.
for features in [("internal",), ("unstable",), ("internal", "unstable"), ()]:
    if features:
        outputs = cargo_build("-p", "example-cbindgen", features=features)
    else:
        outputs = cargo_build("--workspace")
    directory = outputs["example-cbindgen"]
    unstable = "unstable" in features
    if ("example_calculator_reset" in (directory / "bindings.h").read_text()) != unstable:
        raise RuntimeError(f"unexpected reset declaration for {features}")
    flags = ["-DEXAMPLE_UNSTABLE"] if unstable else []
    run_c("example-cbindgen", directory, flags)
    run_c("example-cbindgen", directory, [*flags, "-O2", "-DNDEBUG"])
    print("example-cbindgen features PASS:", ",".join(features) or "default", flush=True)

# Inspect the actual compiled wrappers. The default echo binding also exists,
# so require all three calls in order within the same wrapper.
for name in ["perftest-c", "covertest-kotlin"]:
    rust = (outputs[name] / "bindings.rs").read_text()
    wrapper = rust.partition("cov_helpers::millis_from_seconds(")[2].partition("\n}")[0]
    _, echo, output = wrapper.partition("perftest_flat::canonical_millis_echo(")
    if not echo or "cov_helpers::millis_to_micros(" not in output:
        raise RuntimeError(f"{name} missing the renamed conversion helpers around the flat echo")

kotlin_rust = (outputs["covertest-kotlin"] / "bindings.rs").read_text()
for helper in ["summary_total_opt", "summary_prefer"]:
    if f"cov_helpers::{helper}(" not in kotlin_rust:
        raise RuntimeError(f"covertest-kotlin missing call to cov_helpers::{helper}")

# The Kotlin clone counter checks the live calls. Check the actual owner allocation
# too, including the absence of a transfer action on the empty path.
probe = next((body for body in kotlin_rust.split("\n}") if "crate::summary_if_nonempty(" in body), "")
before, _, branch = probe.partition("if let Some(")
present, _, absent = branch.partition("} else {")
if ("perftest_flat::storage_summary(" not in before
        or probe.count("Box::new(") != 1 or "Box::new(" not in present
        or "Clone::clone(" not in present or "Box::into_raw(" not in present
        or "std::ptr::null_mut()" not in absent or "None" not in absent.partition("};")[0]):
    raise RuntimeError("storageSummaryProbe must allocate and transfer only a present Summary")

# This independent workspace is outside the root build and has its own dependencies.
adapter = ROOT / "examples/adapter-minimal"
subprocess.run(["cargo", "fetch"], cwd=adapter, check=True)
subprocess.run(["cargo", "tree", "--offline"], cwd=adapter, check=True)
subprocess.run(["cargo", "run", "--offline", "--", build / "adapter-minimal"],
               cwd=adapter, check=True)

run_c("query-c", outputs["query-c"], ["-O2", "-DNDEBUG"])

run_c("perftest-c", outputs["perftest-c"])
run_c("perftest-c", outputs["perftest-c"], ["-O2", "-DNDEBUG"])
# The combined smoke client hides unused helpers in the standalone examples.
for example in ("retained_items", "retained_batch"):
    source = f'#include "{example}.h"\nint main(void) {{ check_{example}(); return 0; }}\n'
    subprocess.run(cc + ["-I" + str(outputs["perftest-c"]), "-Iexamples/perftest-c/c",
                         "-x", "c", "-c", "-o", os.devnull, "-"], input=source, text=True, check=True)

# The combined smoke client enables assertions. Exercise each release client in isolation.
run_c("perftest-c", outputs["perftest-c"], ["-O2", "-DNDEBUG"], client="labelled_storage")
retained = run_c("perftest-c", outputs["perftest-c"], ["-O2", "-DNDEBUG"], client="retained_labelled")
missing = subprocess.run([str(retained), "--missing"], capture_output=True, text=True)
if missing.returncode != -signal.SIGABRT or "Missing first row after retained callbacks" not in missing.stderr:
    raise RuntimeError(f"expected a stop at the missing first row, got {missing}")
# Public headers remain usable from C++, including aligned inline owners.
for name, header in [("example-cbindgen","bindings.h"),("perftest-c","bindings.h"),("perftest-c","owners.h"),("perftest-c","labelled.h")]:
    subprocess.run([os.environ.get("CXX","c++"),"-std=c++11","-Wall","-Wextra","-Werror","-fsyntax-only","-x","c++","-include",str(outputs[name]/header),"/dev/null"],check=True)
# Exercise policy-selected public names in standalone C and C++ headers.
# The workspace build may leave dev-dependencies undownloaded.
subprocess.run(["cargo", "test", "-p", "prebindgen-c",
                "naming::tests::naming_policy_headers_compile", "--", "--ignored"], check=True)
# Borrowed views cannot be passed to the owning buffer destructor.
wrong_view=build/"wrong-view-drop.c"
wrong_view.write_text('#include "bindings.h"\nvoid wrong(perftest_buffer_view view) { perftest_free_buffer(view); }\n')
rejected=subprocess.run(cc+["-fsyntax-only","-I"+str(outputs["perftest-c"]),str(wrong_view)],capture_output=True,text=True)
if rejected.returncode==0 or "incompatible" not in rejected.stderr:
    raise RuntimeError("C compiler did not reject destroying a borrowed view: "+rejected.stderr)
# Writable loans have their own carrier and cannot use the owning destructor.
mutable_drop=build/"mutable-view-drop.c"
mutable_drop.write_text('#include "bindings.h"\nvoid wrong(perftest_buffer_view_mut view) { perftest_free_buffer(view); }\n')
rejected=subprocess.run(cc+["-fsyntax-only","-I"+str(outputs["perftest-c"]),str(mutable_drop)],capture_output=True,text=True)
if rejected.returncode==0 or "incompatible" not in rejected.stderr:
    raise RuntimeError("C compiler did not reject destroying a mutable borrowed view: "+rejected.stderr)
# Neither numeric carrier can be passed to a destructor. Shared views reject writes.
for carrier, expression in [
    ("perftest_i64_slice_view", "perftest_free_buffer(view)"),
    ("perftest_i64_slice_view", "view.data[0] = 1"),
    ("perftest_i64_slice_view_mut", "perftest_free_buffer(view)"),
]:
    invalid_view = build / "wrong-numeric-view.c"
    invalid_view.write_text('#include "bindings.h"\nvoid wrong('+carrier+' view) { '+expression+'; }\n')
    rejected = subprocess.run(cc+["-fsyntax-only", "-I"+str(outputs["perftest-c"]), str(invalid_view)], capture_output=True, text=True)
    if rejected.returncode == 0:
        raise RuntimeError("C compiler accepted invalid numeric view access: "+expression)
# The C compiler must reject crossing distinct opaque pointer types.
wrong_type = build / "wrong-pointer.c"
wrong_type.write_text('#include "bindings.h"\nvoid wrong(perftest_storage *p) { perftest_drop_blob(p); }\n')
rejected = subprocess.run(cc + ["-fsyntax-only", "-I" + str(outputs["perftest-c"]), str(wrong_type)], capture_output=True, text=True)
if rejected.returncode == 0 or "incompatible" not in rejected.stderr:
    raise RuntimeError("C compiler did not diagnose incompatible opaque pointers: " + rejected.stderr)
# Loans cannot be passed to the owning destructor without discarding const.
borrowed_drop = build / "borrowed-pointer-drop.c"
borrowed_drop.write_text('#include "bindings.h"\nvoid wrong(const perftest_getter_child *p) { perftest_drop_getter_child(p); }\n')
rejected = subprocess.run(cc + ["-fsyntax-only", "-I" + str(outputs["perftest-c"]), str(borrowed_drop)], capture_output=True, text=True)
if rejected.returncode == 0 or "const" not in rejected.stderr:
    raise RuntimeError("C compiler did not diagnose destroying a borrowed pointer: " + rejected.stderr)
def run_java(arguments, *, timeout=None):
    completed = subprocess.run(["java", "-Xcheck:jni", *arguments],
                               stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=timeout)
    print(completed.stdout, end="")
    completed.check_returncode()
    for line in completed.stdout.splitlines():
        if "WARNING in native method" in line or ("JNI local refs:" in line and "exceeds capacity" in line):
            raise RuntimeError("JNI boundary warning: " + line)
    return completed.stdout


for name in ["covertest-kotlin", "perftest-kotlin"]:
    kotlin = sorted(outputs[name].joinpath("kotlin").rglob("*.kt"))
    kotlin += sorted(Path(f"examples/{name}/kotlin").rglob("*.kt"))
    jar = build / (name + ".jar")
    subprocess.run([os.environ.get("KOTLINC", "kotlinc"), *map(str, kotlin), "-include-runtime", "-d", str(jar)], check=True)
    result = run_java(["-Djava.library.path=" + str(lib), "-jar", str(jar)])
    if (
        name == "perftest-kotlin"
        and "java.lang.IllegalStateException: expected retained Payload callback failure" not in result
    ):
        raise RuntimeError("The retained Payload callback exception was not reported")
    if name == "perftest-kotlin":
        for row in (0, 1):
            if f"java.lang.IllegalStateException: expected labelled failure {row}" not in result:
                raise RuntimeError(f"Missing retained callback failure for labelled row {row}")
    if name == "covertest-kotlin":
        for callback in ("Lookup", "Ledger", "retained Storage"):
            if f"java.lang.IllegalStateException: expected {callback} callback failure" not in result:
                raise RuntimeError(f"The {callback} callback exception was not reported")
        # Kotlin emits distinct JVM names even when primitive carriers match.
        bytecode = subprocess.check_output(
            ["javap", "-s", "-classpath", str(jar), "io.prebindgen.covertest.scopedinputs.FunctionsKt"],
            text=True,
        )
        handler = "Lio/prebindgen/covertest/JniErrorHandler;"
        methods = re.findall(r"(?m)^  public static final long (scopedUnsignedSelect[-\w]*)\([^\n]*\);\n"
                             r"    descriptor: (\S+)$", bytecode)
        for function, arguments, count in [("scopedUnsignedSelect", "J", 2), ("scopedUnsignedSelectProduct", "JJ", 4)]:
            names = {method for method, descriptor in methods
                     if (method == function or method.startswith(function + "-")) and descriptor == f"({arguments}{handler})J"}
            if len(names) != count or function not in names:
                raise RuntimeError(f"{function}: unexpected JVM names for identical carriers: {sorted(names)}")
        print("unsigned selector bytecode PASS: distinct JVM names for identical descriptors")
        run_java(["-Xint", "-Djava.library.path=" + str(lib), "-jar", str(jar), "selector-allocations"])
        # A separate cold JVM makes the lock stack limit independent of earlier JIT warmup.
        run_java(["-Xss1m", "-Djava.library.path=" + str(lib), "-jar", str(jar), "handle-lock-stack"])
        # Only the Java launcher is on the system classpath in this JVM.
        launcher = build / "isolated-worker-launcher"
        launcher.mkdir(exist_ok=True)
        subprocess.run(["javac", "-d", str(launcher),
                        "examples/covertest-kotlin/java/IsolatedWorkerJava.java"], check=True)
        result = run_java(["-Djava.library.path=" + str(lib), "-cp", str(launcher),
                           "IsolatedWorkerJava", str(jar)], timeout=60)
        if "java.lang.IllegalStateException: expected isolated worker callback failure" not in result:
            raise RuntimeError("The isolated worker callback exception was not reported")

# Java callers can recover through the same typed domain-error callback.
java_test = build / "ResultJava.java"
java_test.write_text("""public class ResultJava {
    public static void main(String[] args) {
        long recovered = io.prebindgen.covertest.results.FunctionsKt.resultScalar(
            -7L, message -> { throw new AssertionError(message); }, code -> -code);
        if (recovered != 7L) throw new AssertionError(recovered);
    }
}
""")
classpath = str(build / "covertest-kotlin.jar")
subprocess.run(["javac", "-encoding", "UTF-8", "-cp", classpath, "-d", str(build), str(java_test)], check=True)
run_java(["-Djava.library.path=" + str(lib), "-cp", classpath + os.pathsep + str(build), "ResultJava"])

# Required Kotlin inputs reject null in source, including nested collection
# elements. SDK contracts must also reject the old or unconverted signatures.
negative = ROOT / "examples/covertest-kotlin/compile-fail"
fixtures = {"RequiredInputs.kt": "REQUIRED_NULL", "Contracts.kt": "INVALID_CONTRACT"}
rejected = subprocess.run([os.environ.get("KOTLINC", "kotlinc"), "-cp", classpath,
                           *(str(negative / name) for name in fixtures), "-d", str(build / "invalid.jar")],
                          capture_output=True, text=True)
for name, marker in fixtures.items():
    expected = {i for i, line in enumerate((negative / name).read_text().splitlines(), 1) if marker in line}
    errors = {int(i) for i in re.findall(re.escape(name) + r":(\d+):\d+: error:", rejected.stdout + rejected.stderr)}
    if rejected.returncode == 0 or not expected or not expected.issubset(errors):
        raise RuntimeError(f"Kotlin did not reject each marked call in {name}:\n" + rejected.stdout + rejected.stderr)
java_nullability = ROOT / "examples/covertest-kotlin/java/InputNullabilityJava.java"
subprocess.run(["javac", "-encoding", "UTF-8", "-cp", classpath, "-d", str(build), str(java_nullability)], check=True)
run_java(["-Djava.library.path=" + str(lib), "-cp", classpath + os.pathsep + str(build), "InputNullabilityJava"])
