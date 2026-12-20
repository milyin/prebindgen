//! Generate the compile-only JNI callback fixture (#269).
//!
//! Parse the same source that lib.rs compiles as `myflat`. Cargo builds the
//! generated Rust from OUT_DIR. The snapshot under generated/ is for review.
//!
//! `cargo test -p emitcheck` also checks that the export, projection and all
//! field accesses are present. Removing the registration below can otherwise
//! leave a valid but empty Rust file. No JVM or Kotlin code runs here.

use prebindgen_jni::{expand_return, fields, fun, package, JniGen};

const SOURCE_CRATE: &str = "myflat";

fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let myflat = std::path::Path::new(&manifest_dir)
        .join("src")
        .join("myflat.rs");
    println!("cargo:rerun-if-changed={}", myflat.display());

    let loc = prebindgen::SourceLocation {
        crate_name: Some(SOURCE_CRATE.to_string()),
        ..Default::default()
    };
    let source = std::fs::read_to_string(&myflat).expect("read src/myflat.rs");
    let items = syn::parse_file(&source)
        .expect("src/myflat.rs parses")
        .items
        .into_iter()
        // Exclude imports used only to compile the fixture.
        .filter(|item| {
            matches!(
                item,
                syn::Item::Fn(_) | syn::Item::Struct(_) | syn::Item::Enum(_) | syn::Item::Const(_)
            )
        })
        .map(|item| (item, loc.clone()));

    let jni = JniGen::builder()
        .items(items)
        .set_package_prefix("io.prebindgen.emitcheck")
        .package(package!().fun(fun!(z_sample_sub)))
        // ZSample leaves Rust through the callback. Derive every field
        // access from the record returned by the borrowing projection.
        .expand(expand_return!(ZKeyExpr).field(fun!(z_keyexpr_as_str)))
        .expand(expand_return!(ZSample).fields(fields!(z_sample_to_struct)));

    let generation = jni.build().unwrap_or_else(|err| {
        // A resolve failure names its own item; surface it as the build error
        // rather than letting a stale generated file compile.
        panic!("emitcheck: resolving the binding failed: {err}");
    });

    generation
        .write_rust("bindings.rs")
        .expect("write_rust failed");
}
