//! Exercise the same captured directories through both public adapters.
use prebindgen::{Record, RecordKind, Source};
use prebindgen_c::{self as c, Cbindgen};
use prebindgen_jni::{self as jni, package, JniGen};
use tempfile::TempDir;

fn capture(package: &str, text: &str) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("crate_name.txt"), package).unwrap();
    std::fs::write(dir.path().join("features.txt"), "active").unwrap();
    let records = syn::parse_file(text)
        .unwrap()
        .items
        .into_iter()
        .map(|item| {
            let (kind, name) = match &item {
                syn::Item::Fn(f) => (RecordKind::Function, &f.sig.ident),
                syn::Item::Struct(s) => (RecordKind::Struct, &s.ident),
                syn::Item::Const(c) => (RecordKind::Const, &c.ident),
                _ => unreachable!(),
            };
            Record::new(
                kind,
                name.to_string(),
                quote::quote!(#item).to_string(),
                Default::default(),
                None,
            )
        })
        .collect::<Vec<_>>();
    prebindgen::utils::write_to_jsonl_file(dir.path().join("default_items.jsonl"), &records)
        .unwrap();
    dir
}

#[test]
fn renamed_helpers_keep_paths_and_guards_in_both_orders() {
    let api = capture(
        "my-api",
        "pub struct Value { pub n: i64 } pub fn echo(v: Value) -> Value {} pub fn unused() {}",
    );
    let helpers = capture(
        "my-helpers",
        "pub fn make(n: i64) -> my_api::Value {}
         pub fn read(v: &Value) -> i64 {}
         pub fn unused() {}",
    );
    for reverse in [false, true] {
        let c = Cbindgen::builder();
        let jni = JniGen::builder().set_package_prefix("test");
        let (c, jni) = if reverse {
            (
                c.source_named(helpers.path(), "renamed").source(api.path()),
                jni.source_named(helpers.path(), "renamed")
                    .source(api.path()),
            )
        } else {
            (
                c.source(api.path()).source_named(helpers.path(), "renamed"),
                jni.source(api.path())
                    .source_named(helpers.path(), "renamed"),
            )
        };
        let c = c
            .convert(
                c::convert!(Value)
                    .input(c::fun!(make))
                    .output(c::fun!(read)),
            )
            .function(c::fun!(echo))
            .panic()
            .build()
            .unwrap();
        let jni = jni
            .convert(
                jni::convert!(Value)
                    .input(jni::fun!(make))
                    .output(jni::fun!(read)),
            )
            .package(package!().fun(jni::fun!(echo)))
            .build()
            .unwrap();
        for rust in [c.rust, jni.rust] {
            for path in [
                "renamed::make(",
                "my_api::echo(",
                "renamed::read(",
                "my_api::FEATURES",
                "renamed::FEATURES",
                "my-helpers/active",
                "my-api/active",
            ] {
                assert!(rust.contains(path), "missing {path} in {rust}");
            }
            assert!(!rust.contains("my_helpers::"));
        }
    }
}

#[test]
fn qualified_return_selects_the_record_from_a_hyphenated_package() {
    let api = capture("my-api", "pub struct Value { pub n: i64 }");
    let helpers = capture("helpers", "pub fn make() -> my_api::Value {}");
    let flat = Cbindgen::builder()
        .source(helpers.path())
        .source(api.path())
        .function(c::fun!(make))
        .configure()
        .unwrap();
    let result = &flat.function("make").unwrap().ret.ty;
    assert_eq!(flat.record(result).unwrap().fields[0].key(), "n");
}

#[test]
fn selected_names_and_normalized_crate_names_must_be_unique() {
    let a = capture("my-api", "pub fn echo() {} pub const LIMIT: i64 = 1;");
    let b = capture("other", "pub fn echo() {} pub const LIMIT: i64 = 2;");
    let raw = capture("raw", "pub fn r#echo() {} pub const r#LIMIT: i64 = 3;");
    for (first, second) in [(&a, &b), (&b, &a), (&a, &raw), (&raw, &a)] {
        let c = || {
            Cbindgen::builder()
                .source(first.path())
                .source(second.path())
        };
        let jni = || {
            JniGen::builder()
                .source(first.path())
                .source(second.path())
                .set_package_prefix("test")
        };
        for error in [
            c().function(c::fun!(echo)).configure().err().unwrap(),
            jni()
                .package(package!().fun(jni::fun!(echo)))
                .configure()
                .err()
                .unwrap(),
        ] {
            assert!(error.contains("duplicate flat name `echo`"), "{error}");
        }
        for error in [
            c().constant("LIMIT").configure().err().unwrap(),
            jni()
                .package(package!().constant(jni::constant!(LIMIT)))
                .configure()
                .err()
                .unwrap(),
        ] {
            assert!(error.contains("duplicate flat constant `LIMIT`"), "{error}");
        }
    }
    for alias in ["my_api", "r#my_api", "bad::path", ""] {
        let error = Cbindgen::builder()
            .source(a.path())
            .source_named(b.path(), alias)
            .configure()
            .err()
            .unwrap();
        assert!(error.contains("source crate name"), "{error}");
    }
}

#[test]
fn raw_identifiers_keep_their_paths_and_unused_duplicates_are_skipped() {
    let a = capture("api", "pub fn unused() {} pub const UNUSED: i64 = 1;");
    let b = capture(
        "helpers",
        "pub fn r#unused() {} pub const r#UNUSED: i64 = 2;
         pub fn r#echo() -> i64 { 7 } pub const r#LIMIT: i64 = 3;",
    );
    let c = Cbindgen::builder()
        .source(a.path())
        .source_named(b.path(), "renamed")
        .function(c::fun!(echo))
        .constant("LIMIT")
        .build()
        .unwrap();
    let jni = JniGen::builder()
        .source_named(b.path(), "renamed")
        .source(a.path())
        .set_package_prefix("test")
        .package(
            package!()
                .fun(jni::fun!(echo))
                .constant(jni::constant!(LIMIT)),
        )
        .build()
        .unwrap();
    for rust in [c.rust, jni.rust] {
        assert!(rust.contains("renamed::r#echo()"), "{rust}");
        assert!(rust.contains("renamed::r#LIMIT"), "{rust}");
    }
}

#[test]
fn manual_inputs_work_and_cannot_mix_with_directories() {
    let dir = capture("api", "pub fn answer() -> i64 {}");
    let source = Source::new(dir.path());
    let jni = || {
        JniGen::builder()
            .set_package_prefix("test")
            .package(package!().fun(jni::fun!(answer)))
    };
    let flat = || jni::JniBindings::parse(source.items_all()).unwrap();
    let expected = jni().source(dir.path()).build().unwrap().rust;
    assert_eq!(
        jni().items(source.items_all()).build().unwrap().rust,
        expected
    );
    assert_eq!(jni().flat(flat()).build().unwrap().rust, expected);
    assert!(jni()
        .items(source.items_all())
        .source_named(dir.path(), "other")
        .configure()
        .is_err());
    assert!(jni().flat(flat()).source(dir.path()).configure().is_err());
    let c = || {
        Cbindgen::new(c::CBindings::parse(source.items_all()).unwrap()).function(c::fun!(answer))
    };
    assert!(c().build().unwrap().rust.contains("api::answer("));
    assert!(c().source_named(dir.path(), "other").configure().is_err());
}

#[test]
fn c_applies_target_and_layout_checks_to_each_directory() {
    let api = capture(
        "api",
        r#"#[cfg(target_arch="aarch64")] pub fn run() {} #[cfg(target_arch="x86_64")] pub fn helper() {}"#,
    );
    let helpers = capture(
        "extras",
        r#"#[cfg(target_arch="aarch64")] pub fn helper() {} #[cfg(target_arch="x86_64")] pub fn run() {}"#,
    );
    let builder = || {
        Cbindgen::builder()
            .source(api.path())
            .source_named(helpers.path(), "renamed")
            .function(c::fun!(run))
            .function(c::fun!(helper))
            .target("aarch64-unknown-linux-gnu")
    };
    let mut layouts = c::OpaqueLayouts::from_json(
        r#"{
        "format_version": 1,
        "target": "aarch64-unknown-linux-gnu",
        "sources": {"api": {"features": ["active"]}, "renamed": {"features": ["active"]}},
        "layouts": {}
    }"#,
    )
    .unwrap();
    let flat = builder()
        .opaque_layouts(layouts.clone())
        .configure()
        .unwrap();
    for (name, origin) in [("run", "api"), ("helper", "renamed")] {
        assert_eq!(
            flat.function(name).unwrap().location.crate_name.as_deref(),
            Some(origin)
        );
    }
    layouts.sources.get_mut("renamed").unwrap().features.clear();
    let error = builder().opaque_layouts(layouts).configure().err().unwrap();
    assert!(error.contains("features for `renamed` differ"), "{error}");
}
