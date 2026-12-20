"""Build a standalone release JNI fixture with either generator API."""
import json
import os
from pathlib import Path
import subprocess


def prepare(checkout, output, fixture, driver, extra_rust=""):
    project = output / "fixture"
    (project / "flat/src").mkdir(parents=True, exist_ok=True)
    (project / "src").mkdir(exist_ok=True)
    declarations = "prebindgen-declarations" if (checkout / "prebindgen-declarations").is_dir() else "prebindgen-registry"

    def dependencies(names):
        return "\n".join(f"{name}={{path={json.dumps(str(checkout / name))}}}" for name in names)

    manifest = '''[package]
name="callback-bench"
version="0.1.0"
edition="2021"
[lib]
name="callback_bench"
crate-type=["cdylib"]
[dependencies]
bench-flat={path="flat"}
jni="0.21.1"
konst="0.3.0"
tracing="0.1"
'''
    manifest += dependencies(["prebindgen", "prebindgen-jni-runtime"])
    if (checkout / "prebindgen-runtime").is_dir():
        manifest += "\n" + dependencies(["prebindgen-runtime"])
    manifest += '\n[build-dependencies]\nsyn={version="2.0",features=["full"]}\nbench-flat={path="flat"}\n'
    manifest += dependencies(["prebindgen-jni", declarations]) + "\n[workspace]\n"
    (project / "Cargo.toml").write_text(manifest)
    (project / "flat/Cargo.toml").write_text('''[package]
name="bench-flat"
version="0.1.0"
edition="2021"
[dependencies]
''' + dependencies(["prebindgen-proc-macro"]) + "\n[build-dependencies]\n" + dependencies(["prebindgen"]) + "\n")
    (project / "flat/src/lib.rs").write_text((fixture / "flat.rs").read_text() + extra_rust)
    (project / "flat/build.rs").write_text("fn main(){prebindgen::init_prebindgen_out_dir();}\n")
    (project / "src/lib.rs").write_text('include!(concat!(env!("OUT_DIR"),"/bindings.rs"));\n')
    # Develop needs the JNI-specific function options. 0.5.1 exposes fun! in the registry.
    fun_crate = "prebindgen_jni" if declarations == "prebindgen-declarations" else "prebindgen_registry"
    (project / "build.rs").write_text((fixture / "bindings.rs").read_text().replace("FUN_CRATE", fun_crate))
    env = dict(os.environ, CARGO_TARGET_DIR=str(output / "target"))
    print(f"Building {checkout}; results in {output}", flush=True)
    with (output / "cargo.jsonl").open("w") as log:
        subprocess.run(["cargo", "build", "--offline", "--release", "--message-format=json"], cwd=project, env=env, stdout=log, check=True)
    messages = [json.loads(line) for line in (output / "cargo.jsonl").read_text().splitlines()]
    out = next(Path(m["out_dir"]) for m in messages if m.get("reason") == "build-script-executed" and m["package_id"].endswith("#callback-bench@0.1.0"))
    jar = output / "bench.jar"
    subprocess.run([os.environ.get("KOTLINC", "kotlinc"), *map(str, sorted((out / "kotlin").rglob("*.kt"))), str(fixture / driver), "-include-runtime", "-d", str(jar)], check=True)
    return out, jar
