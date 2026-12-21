use super::*;

fn builder(source: &str) -> JniGenBuilder {
    JniGen::builder().set_package_prefix("sdk").items(
        syn::parse_file(source)
            .unwrap()
            .items
            .into_iter()
            .map(|item| (item, Default::default())),
    )
}

fn exports(binding: &JniGen) -> BTreeSet<String> {
    syn::parse_file(&binding.rust)
        .unwrap()
        .items
        .into_iter()
        .filter_map(|item| {
            let syn::Item::Fn(function) = item else {
                return None;
            };
            let name = function.sig.ident.to_string();
            name.starts_with("Java_").then_some(name)
        })
        .collect()
}

#[test]
fn hooks_see_final_placement_in_either_order() {
    fn policy(binding: JniGenBuilder) -> JniGenBuilder {
        binding
            .set_ptr_class_name_mangle(|pkg, name| {
                assert_eq!((pkg, name), ("sdk.model", "Key"));
                "Token".into()
            })
            .set_data_class_name_mangle(|pkg, name| {
                assert_eq!((pkg, name), ("sdk.model", "Row"));
                "Record".into()
            })
            .set_enum_name_mangle(|pkg, name| {
                assert_eq!(pkg, "sdk.codes");
                format!("Wire{name}")
            })
            .set_interface_name_mangle(|pkg, class| {
                assert_eq!(pkg, "sdk.model");
                assert!(matches!(class, "Token" | "Literal"));
                format!("Read{class}")
            })
            .set_method_name_mangle(|pkg, class, name| {
                assert_eq!((pkg, class), ("sdk.model", "Token"));
                match name {
                    "keyNew" => "create",
                    "keyRead" => "read",
                    _ => panic!("unexpected member {name}"),
                }
                .into()
            })
            .set_fun_name_mangle(|pkg, name| {
                assert_eq!(name, "keyRead");
                match pkg {
                    "sdk.model" => "inspect",
                    "sdk.codes" => "decode",
                    _ => panic!("unexpected package {pkg}"),
                }
                .into()
            })
    }

    let generate = |reverse| {
        let binding = builder(
            "pub type Key = String;
             pub type Other = String;
             pub enum Kind { One, Two }
             pub struct Row { pub kind: Kind }
             pub fn key_new() -> Key {}
             pub fn key_read(k: &Key) -> Row {}
             pub fn key_len(k: &Key) -> i64 {}",
        );
        let model = package!("model")
            .class(
                ptr_class!(Key)
                    .interface()
                    .constructor(fun!(key_new))
                    .method(fun!(key_read))
                    .method(fun!(key_len).name("exactLen")),
            )
            .class(ptr_class!(Other).name("Literal").interface())
            .class(data_class!(Row).interface_name("ExactApi"))
            .fun(fun!(key_read))
            .fun(fun!(key_len).name("exactLength"));
        let codes = package!("codes")
            .class(enum_class!(Kind))
            .fun(fun!(key_read));
        if reverse {
            policy(binding.package(codes).package(model))
        } else {
            policy(binding).package(model).package(codes)
        }
        .build()
        .unwrap()
    };
    let a = generate(false);
    let b = generate(true);
    for generated in [&a, &b] {
        let key = &generated.kotlin["sdk/model/Token.kt"];
        for text in [
            "interface ReadToken",
            "fun create(",
            "fun read(",
            "fun exactLen(",
            "sdk.model.Record",
        ] {
            assert!(key.contains(text), "{text}");
        }
        assert!(generated.kotlin["sdk/model/Literal.kt"].contains("interface ReadLiteral"));
        let row = &generated.kotlin["sdk/model/Record.kt"];
        assert!(row.contains("interface ExactApi") && row.contains("sdk.codes.WireKind"));
        let model = &generated.kotlin["sdk/model/Functions.kt"];
        assert!(model.contains("fun inspect(") && model.contains("fun exactLength("));
        assert!(
            generated.kotlin["sdk/codes/Functions.kt"].contains("fun decode(k: sdk.model.Token")
        );
    }
    // Output order follows declarations, the native identities do not.
    assert!(!exports(&a).is_empty());
    assert_eq!(exports(&a), exports(&b));
    for (path, text) in &a.kotlin {
        if path != "sdk/JNINative.kt" {
            assert_eq!(text, &b.kotlin[path], "{path}");
        }
    }
}

#[test]
fn harness_rename_reaches_all_exports_cleanup_and_keep_rules() {
    let generate = |rename| {
        let binding = builder(
            "pub type Owner = String;
             pub enum Event { Empty, Value(i64) }
             #[repr(C)] pub struct Row { pub n: i64 }
             pub fn event() -> Event {}
             pub fn owners() -> Vec<Owner> {}
             pub fn numbers() -> Vec<i64> {}
             pub fn packed() -> Vec<Row> {}",
        )
        .set_bulk_collection_outputs(false)
        .package(
            package!()
                .class(ptr_class!(Owner).gc_managed())
                .class(sealed_class!(Event))
                .class(data_class!(Row))
                .fun(fun!(event))
                .fun(fun!(owners))
                .fun(fun!(numbers).callback_return_only())
                .fun(fun!(packed).expand_return(expand_return!(Row).field_self_into().bulk())),
        );
        if rename {
            binding.set_harness_name_mangle(|default| {
                assert_eq!(default, "JNINative");
                "Cov_Native".into()
            })
        } else {
            binding
        }
        .build()
        .unwrap()
    };
    let default = generate(false);
    let renamed = generate(true);
    let native = &default.kotlin["sdk/JNINative.kt"];
    for name in [
        "drop_Owner_",
        "call_owners_",
        "init_OutputRows_",
        "init_SequenceCapacity_",
        "bulkLayouts",
        "payloadEnumSchema",
    ] {
        assert!(native.contains(name), "{name}");
    }
    assert_eq!(exports(&default).len(), 9);
    assert!(default
        .proguard_rules()
        .contains("sdk.JNINative$SequenceCapacity"));
    assert_eq!(
        renamed.proguard_rules(),
        default.proguard_rules().replace("JNINative", "Cov_Native")
    );
    assert_eq!(
        exports(&renamed),
        exports(&default)
            .iter()
            .map(|symbol| symbol.replace("Java_sdk_JNINative_", "Java_sdk_Cov_1Native_"))
            .collect()
    );
    assert_eq!(renamed.kotlin.len(), default.kotlin.len());
    for (path, text) in default.kotlin {
        assert_eq!(
            renamed.kotlin[&path.replace("JNINative", "Cov_Native")],
            text.replace("JNINative", "Cov_Native"),
            "{path}"
        );
    }
}

#[test]
fn naming_conflicts_fail_before_writing_files() {
    let base = || builder("pub type Key = String; pub fn read() -> i64 {} pub fn write() {}");
    let handle = || {
        base().package(
            package!()
                .class(ptr_class!(Key).interface())
                .fun(fun!(read)),
        )
    };
    for (binding, expected) in [
        (
            handle().set_harness_name_mangle(|_| "Key".into()),
            "sdk.Key",
        ),
        (
            handle().set_harness_name_mangle(|_| "KeyApi".into()),
            "sdk.KeyApi",
        ),
        (
            handle().set_harness_name_mangle(|_| "read".into()),
            "sdk.read",
        ),
        (
            handle().set_harness_name_mangle(|_| "FunctionsKt".into()),
            "file facade",
        ),
        (
            handle().set_harness_name_mangle(|_| "bad.name".into()),
            "invalid Kotlin name",
        ),
        (
            handle().set_harness_name_mangle(|_| "NativeHandle".into()),
            "reserved",
        ),
        (handle().set_interface_name_mangle(|_, n| n.into()), "self"),
        (
            handle().set_ptr_class_name_mangle(|_, _| "class".into()),
            "invalid Kotlin name",
        ),
        (
            base()
                .package(package!().fun(fun!(read)).fun(fun!(write)))
                .set_fun_name_mangle(|_, _| "same".into()),
            "duplicate foreign function",
        ),
    ] {
        let error = binding.build().err().unwrap();
        assert!(error.contains(expected), "{error}");
    }
    base()
        .set_harness_name_mangle(|_| "Key".into())
        .package(package!("other").class(ptr_class!(Key)))
        .build()
        .unwrap();
}

#[test]
fn shared_source_exports_keep_their_native_names_under_each_policy() {
    fn generate(reverse: bool, class: bool, method: bool, function: bool) -> JniGen {
        let handle = package!().class(ptr_class!(Key).interface().method(fun!(key_read)));
        let read = package!().fun(fun!(key_read));
        let binding = builder("pub type Key = String; pub fn key_read(k: &Key) -> i64 {}");
        let mut binding = if reverse {
            binding.package(read).package(handle)
        } else {
            binding.package(handle).package(read)
        };
        if class {
            binding = binding.set_ptr_class_name_mangle(|_, _| "Token".into());
        }
        if method {
            binding = binding.set_method_name_mangle(|_, _, _| "read".into());
        }
        if function {
            binding = binding.set_fun_name_mangle(|_, _| "inspect".into());
        }
        binding.build().unwrap()
    }
    let baseline = generate(false, false, false, false);
    let native = |binding: &JniGen| {
        binding.kotlin["sdk/JNINative.kt"]
            .lines()
            .filter(|line| line.contains("external fun "))
            .map(str::to_owned)
            .collect::<BTreeSet<_>>()
    };
    let expected = exports(&baseline);
    assert_eq!(expected.len(), 3); // Package, member and destructor.
    let member = "call_binding_key_read_259598bfe549d7ad_c6cab573821f7abd";
    for reverse in [false, true] {
        for (class, method, function) in [
            (false, false, false),
            (true, false, false),
            (false, true, false),
            (false, false, true),
            (true, true, true),
        ] {
            let actual = generate(reverse, class, method, function);
            assert_eq!(native(&actual), native(&baseline));
            assert_eq!(exports(&actual), expected);
            let owner = if class { "Token" } else { "Key" };
            let wrapper = &actual.kotlin[&format!("sdk/{owner}.kt")];
            assert!(wrapper.contains(&format!("JNINative.{member}(")));
            assert!(!actual.kotlin["sdk/Functions.kt"].contains(member));
        }
    }
}

#[test]
fn literal_aliases_and_colliding_fold_labels_remain_distinct() {
    let aliases = builder("pub fn key_read() -> i64 {}")
        .package(
            package!()
                .fun(fun!(key_read))
                .fun(fun!(key_read).name("keyRead")),
        )
        .set_fun_name_mangle(|_, _| "inspect".into())
        .build()
        .unwrap();
    assert_eq!(exports(&aliases).len(), 2);

    let folds = || {
        builder("pub fn rows() -> Vec<i64> {} pub fn rows_fold() -> i64 {}").package(
            package!()
                .fun(fun!(rows).callback_return())
                .fun(fun!(rows_fold).name("other")),
        )
    };
    let default = folds().build().unwrap();
    let renamed = folds()
        .set_fun_name_mangle(|_, _| "readRows".into())
        .build()
        .unwrap();
    assert_eq!(exports(&default), exports(&renamed));
    assert_eq!(
        default.kotlin["sdk/JNINative.kt"],
        renamed.kotlin["sdk/JNINative.kt"]
    );
}

#[test]
fn policies_cannot_overwrite_tag_files_shadow_close_or_duplicate_facades() {
    let events = || {
        builder("pub enum Event { Empty, Value(i64) } pub fn event() -> Event {}")
            .package(package!().class(sealed_class!(Event)).fun(fun!(event)))
    };
    let keys = || {
        builder("pub type Key = String; pub fn key_read(k: &Key) -> i64 {}").package(
            package!()
                .class(ptr_class!(Key).interface().method(fun!(key_read)))
                .fun(fun!(key_read)),
        )
    };
    for (binding, expected) in [
        (
            events().set_enum_name_mangle(|_, _| "PayloadTags".into()),
            "file collision for `sdk.PayloadTags`",
        ),
        (
            keys().set_harness_name_mangle(|_| "AutoCloseable".into()),
            "`AutoCloseable` would shadow",
        ),
        (
            keys().set_ptr_class_name_mangle(|_, _| "AutoCloseable".into()),
            "`AutoCloseable` would shadow",
        ),
        (
            keys().set_ptr_class_name_mangle(|_, _| "functions".into()),
            "file facade `sdk.FunctionsKt`",
        ),
    ] {
        let error = binding.build().err().unwrap();
        assert!(error.contains(expected), "{error}");
    }

    let ok = events()
        .set_enum_name_mangle(|_, _| "WireEvent".into())
        .build()
        .unwrap();
    assert!(ok.kotlin["sdk/WireEvent.kt"].contains("sealed interface WireEvent"));
    assert!(ok.kotlin["sdk/PayloadTags.kt"].contains("EVENT_VALUE_TAG"));

    // Class files without top-level wrappers do not emit JVM file facades.
    builder("pub type Key = String; pub fn read() -> i64 {}")
        .package(package!().class(ptr_class!(Key)).fun(fun!(read)))
        .set_ptr_class_name_mangle(|_, _| "functions".into())
        .build()
        .unwrap();
}

#[test]
fn callback_only_keeps_independent_ordinary_exports() {
    fn generate(member: bool, reverse: bool, hook: bool) -> JniGen {
        let mut declarations = [fun!(rows).name("read"), fun!(rows).callback_return_only()];
        if reverse {
            declarations.reverse();
        }
        let [first, second] = declarations;
        let mut binding = if member {
            builder("pub type Key = String; pub fn rows(k: &Key) -> Vec<i64> {}")
                .package(package!().class(ptr_class!(Key).method(first).method(second)))
        } else {
            builder("pub fn rows() -> Vec<i64> {}").package(package!().fun(first).fun(second))
        };
        if hook {
            binding = binding
                .set_fun_name_mangle(|_, _| "read".into())
                .set_method_name_mangle(|_, _, _| "read".into());
        }
        binding.build().unwrap()
    }

    for member in [false, true] {
        let baseline = generate(member, false, false);
        let file = if member {
            "sdk/Key.kt"
        } else {
            "sdk/Functions.kt"
        };
        let expected = exports(&baseline);
        assert_eq!(expected.len(), if member { 5 } else { 4 });
        for hook in [false, true] {
            let forward = generate(member, false, hook);
            let reverse = generate(member, true, hook);
            let wrappers = &forward.kotlin[file];
            assert!(wrappers.contains("fun read("));
            assert!(wrappers.contains(if hook { "readFold(" } else { "rowsFold(" }));
            assert_eq!(wrappers, &reverse.kotlin[file]);
            for actual in [&forward, &reverse] {
                assert_eq!(
                    actual.kotlin["sdk/JNINative.kt"],
                    baseline.kotlin["sdk/JNINative.kt"]
                );
                assert_eq!(exports(actual), expected);
            }
        }
    }
}

#[test]
fn callback_only_does_not_inherit_a_prepared_literal_alias() {
    let flat = builder("pub fn rows() -> Vec<i64> {}")
        .package(package!().fun(fun!(rows).name("read")))
        .prepare()
        .unwrap();
    let binding = JniGen::builder()
        .flat(flat)
        .set_package_prefix("sdk")
        .set_fun_name_mangle(|_, _| "read".into())
        .package(package!().fun(fun!(rows).callback_return_only()))
        .build()
        .unwrap();
    let wrappers = &binding.kotlin["sdk/Functions.kt"];
    assert!(wrappers.contains("fun read("));
    assert!(wrappers.contains("readFold("));
}

#[test]
fn callback_only_and_ordinary_declarations_can_share_the_same_base() {
    let binding = builder("pub fn rows() -> Vec<i64> {}")
        .package(
            package!()
                .fun(fun!(rows))
                .fun(fun!(rows).callback_return_only()),
        )
        .build()
        .unwrap();
    let wrappers = &binding.kotlin["sdk/Functions.kt"];
    assert!(wrappers.contains("fun rows("));
    assert!(wrappers.contains("rowsFold("));
}
