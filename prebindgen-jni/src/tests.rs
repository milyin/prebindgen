use super::*;

use crate::{
    JniInputBranch, JniInputLeafOp, JniInputUnary, JniOutputBranch, JniOutputLeafOp, JniOutputUnary,
};
use prebindgen_conversions::InputConversion;
fn flat(source: &str) -> JniBindings {
    Flat::parse(
        syn::parse_file(source)
            .unwrap()
            .items
            .into_iter()
            .map(|item| (item, Default::default())),
    )
    .unwrap()
}

#[test]
fn occurrence_diagnostics_keep_export_alias_and_source_result() {
    for name in ["read", "readRenamed"] {
        let error = JniGen::builder()
            .flat(flat("pub fn read()->i64{}"))
            .set_package_prefix("test")
            .package(package!().fun(fun!(read).name(name).expand_return(JniOutputConfig::None)))
            .build()
            .err()
            .unwrap();
        println!("{error}");
        assert_eq!(
            error,
            format!(
                "read (export `test.{name}`): function `read` result: None output requires unit"
            )
        );
    }
}

#[test]
fn occurrence_diagnostics_resolve_explicit_nested_children() {
    let mut flat = flat("pub fn read()->i64{}");
    let resolver = JniSourceResolver::new(&mut flat, vec![], vec![], vec![]).unwrap();
    for (ty, operation, label) in [
        (
            syn::parse_quote!(Option<i64>),
            JniInputUnary::Optional,
            "optional payload",
        ),
        (
            syn::parse_quote!(Vec<i64>),
            JniInputUnary::Sequence,
            "element",
        ),
    ] {
        let tree = JniInputConfig::Unary {
            operation,
            child: Box::new(JniInputConfig::None),
        };
        let error = resolver
            .resolve_input(&flat, &JniCodec::raw(), &ty, &tree, &())
            .unwrap_err();
        println!("{error}");
        assert_eq!(error, format!("{label}: None input requires unit"));
    }
    let tree = JniInputConfig::Branch {
        operation: JniInputBranch::Selector,
        children: vec![JniInputConfig::None],
    };
    let error = resolver
        .resolve_input(&flat, &JniCodec::raw(), &syn::parse_quote!(i64), &tree, &())
        .unwrap_err();
    println!("{error}");
    assert_eq!(error, "alternative 0: None input requires unit");
    for (ty, operation, label) in [
        (
            syn::parse_quote!(Option<i64>),
            JniOutputUnary::Optional,
            "optional payload",
        ),
        (
            syn::parse_quote!(Vec<i64>),
            JniOutputUnary::Sequence {
                delivery: prebindgen_declarations::SequenceDelivery::Value,
                mode: None,
            },
            "element",
        ),
    ] {
        let tree = JniOutputConfig::Unary {
            operation,
            child: Box::new(JniOutputConfig::None),
        };
        let error = resolver
            .resolve_output(&flat, &JniCodec::raw(), &ty, &tree, &())
            .unwrap_err();
        println!("{error}");
        assert_eq!(error, format!("{label}: None output requires unit"));
    }
    let tree = JniOutput::Unary {
        operation: JniOutputUnary::Optional,
        child: Box::new(JniOutput::None),
    };
    let error = prebindgen_declarations::compile_output_value(
        &flat,
        &JniCodec::raw(),
        &syn::parse_quote!(Option<i64>),
        &tree,
        &(),
    )
    .err()
    .unwrap();
    println!("{error}");
    assert_eq!(error, "optional payload: None output requires unit");
    for (children, label) in [
        (vec![JniOutputConfig::None, JniOutputConfig::value()], "Ok"),
        (vec![JniOutputConfig::value(), JniOutputConfig::None], "Err"),
    ] {
        let tree = JniOutputConfig::Branch {
            operation: JniOutputBranch::Result {
                handler: "test.ErrorHandler".into(),
                preserve_message_mapper: false,
            },
            children,
        };
        let error = resolver
            .resolve_output(
                &flat,
                &JniCodec::raw(),
                &syn::parse_quote!(Result<i64,i64>),
                &tree,
                &(),
            )
            .unwrap_err();
        println!("{error}");
        assert_eq!(error, format!("Result {label}: None output requires unit"));
    }
}

#[test]
fn kotlin_preflight_removes_native_row_staging_for_both_transports() {
    let source = "pub type Handle=String;pub enum Kind{A,B}pub struct Row{pub h:Handle,pub text:Option<String>,pub bytes:Option<Vec<u8>>,pub kind:Option<Kind>}pub fn rows(values:Vec<Row>)->usize{}";
    let recipe = JniInputConfig::Unary {
        operation: JniInputUnary::Sequence,
        child: Box::new(JniInputConfig::Branch {
            operation: JniInputBranch::Record,
            children: vec![JniInputConfig::Leaf(JniInputLeafOp::Value); 4],
        }),
    };
    for bulk in [false, true] {
        let input = if bulk {
            recipe.clone().bulk()
        } else {
            recipe.clone()
        };
        let generated = JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
            .package(
                package!()
                    .class(ptr_class!(Handle))
                    .class(data_class!(Row))
                    .class(enum_class!(Kind))
                    .fun(fun!(rows).expand_param("values", input)),
            )
            .build()
            .unwrap();
        syn::parse_file(&generated.rust).unwrap();
        assert!(!generated.rust.contains("_prepared"));
        if bulk {
            assert_eq!(generated.rust.matches("for p0_w").count(), 1);
            assert!(!generated.rust.contains("accept_group"));
        }
    }
}

#[test]
fn nested_bulk_modifiers_do_not_force_prepared_handle_rows() {
    let source = "pub type Handle=String;pub struct Row{pub h:Handle,pub tag:i64}pub fn make(h:Handle)->Handle{}pub fn nested(values:Vec<Vec<Row>>){}";
    for bulk in [false, true] {
        let handle = if bulk {
            JniInputConfig::Leaf(JniInputLeafOp::Value).bulk()
        } else {
            JniInputConfig::Leaf(JniInputLeafOp::Value)
        };
        let row = JniInputConfig::Branch {
            operation: JniInputBranch::Record,
            children: vec![
                JniInputConfig::Branch {
                    operation: JniInputBranch::Constructor {
                        function: "make".into(),
                    },
                    children: vec![handle],
                },
                JniInputConfig::Leaf(JniInputLeafOp::Value),
            ],
        };
        let input = JniInputConfig::Unary {
            operation: JniInputUnary::Sequence,
            child: Box::new(JniInputConfig::Unary {
                operation: JniInputUnary::Sequence,
                child: Box::new(row),
            }),
        };
        let input = if bulk { input.bulk() } else { input };
        let generated = JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
            .package(
                package!()
                    .class(ptr_class!(Handle))
                    .class(data_class!(Row))
                    .fun(fun!(nested).expand_param("values", input)),
            )
            .build()
            .unwrap();
        syn::parse_file(&generated.rust).unwrap();
        assert!(!generated.rust.contains("_prepared"));
        assert!(!generated.rust.contains("accept_group"));
        if bulk {
            struct Checks(usize);
            impl syn::visit_mut::VisitMut for Checks {
                fn visit_expr_for_loop_mut(&mut self, node: &mut syn::ExprForLoop) {
                    let body = quote::quote!(#node).to_string();
                    if node.body.stmts.iter().any(|stmt| {
                        matches!(stmt,
                        syn::Stmt::Local(local) if matches!(&local.pat,
                            syn::Pat::Ident(pat) if pat.ident == "checked"))
                    }) {
                        self.0 += 1;
                        assert!(!body.contains("_built"));
                        assert!(!body.contains("Box :: from_raw"));
                        assert!(!body.contains("make ("));
                        assert!(!body.contains("__prebindgen_input_aliases . access ("));
                    }
                    syn::visit_mut::visit_expr_for_loop_mut(self, node);
                }
            }
            let mut checks = Checks(0);
            syn::visit_mut::VisitMut::visit_file_mut(
                &mut checks,
                &mut syn::parse_file(&generated.rust).unwrap(),
            );
            assert_eq!(checks.0, 0); // Kotlin preflight replaces the native address pass.
        }
    }
}

#[test]
fn direct_scalar_calls_share_only_the_binding_error_sink() {
    let source = "pub fn echo(v:i64)->i64{}
        pub fn sum(a:i32, b:u16)->i64{}
        pub fn fallible(v:i64)->Result<i64,i32>{}
        pub fn label(v:String)->i64{}
        pub struct Pair { pub a:i64, pub b:i64 } pub fn pair(v:i64)->Pair{}";
    let generated = JniGen::builder()
        .flat(flat(source))
        .set_package_prefix("test")
        .package(
            package!()
                .class(data_class!(Pair))
                .fun(fun!(echo))
                .fun(fun!(sum))
                .fun(fun!(fallible))
                .fun(fun!(label))
                .fun(fun!(pair)),
        )
        .build()
        .unwrap();
    let native = &generated.kotlin["test/JNINative.kt"];
    for name in ["echo", "sum", "fallible", "label", "pair"] {
        let method = native
            .lines()
            .find(|line| line.contains(&format!("call_{name}_")))
            .unwrap();
        let wrapper = generated.kotlin["test/Functions.kt"]
            .split_once(&format!("public fun {name}("))
            .unwrap()
            .1
            .split("public fun ")
            .next()
            .unwrap();
        if matches!(name, "echo" | "sum") {
            assert!(
                method.contains("returns: HandleValidationFailure.Companion"),
                "{method}"
            );
            assert!(wrapper.contains("return@run onError.run(failure.message)"));
            assert!(!wrapper.contains("returnCapture"));
        } else {
            assert!(method.contains("returns: Return_"), "{method}");
            assert!(wrapper.contains("returnCapture.release()"));
        }
    }
}

#[test]
fn stateless_write_keeps_capture_for_domain_errors_and_owner_transfers() {
    let source = "pub type Store=String;
        pub fn put(s:&mut Store, key:i64, label:Option<Box<String>>){}
        pub fn fallible(s:&mut Store, key:i64)->Result<(),i32>{}
        pub fn replace(s:&mut Store, other:Store){}
        pub fn take(s:Store){}
        pub fn get(s:&mut Store)->Store{}";
    let generated = JniGen::builder()
        .flat(flat(source))
        .set_package_prefix("test")
        .package(
            package!()
                .class(ptr_class!(Store))
                .fun(fun!(put))
                .fun(fun!(fallible))
                .fun(fun!(replace))
                .fun(fun!(take))
                .fun(fun!(get)),
        )
        .build()
        .unwrap();
    let native = &generated.kotlin["test/JNINative.kt"];
    for name in ["put", "fallible", "replace", "take", "get"] {
        let line = native
            .lines()
            .find(|line| line.contains(&format!("call_{name}_")))
            .unwrap();
        assert_eq!(
            line.contains("returns: HandleValidationFailure.Companion"),
            name == "put",
            "{line}"
        );
    }
    let put = generated.kotlin["test/Functions.kt"]
        .split_once("public fun put(")
        .unwrap()
        .1
        .split("public fun ")
        .next()
        .unwrap();
    assert!(put.contains("withHandleLocks(__pb_handle0)"));
    assert!(put.contains("return@run onError.run(failure.message)"));
    assert!(!put.contains("returnCapture"));
}

#[test]
fn gc_managed_is_opt_in_and_preserves_native_call_generation() {
    let generate_handle = |managed: bool| {
        let class = ptr_class!(Handle).name("Resource");
        let class = if managed { class.gc_managed() } else { class };
        JniGen::builder()
            .flat(flat("pub type Handle=String;pub fn make()->Handle{}pub fn read(v:&Handle)->u64{}pub fn consume(v:Handle)->u64{}"))
            .set_package_prefix("example")
            .package(package!("objects").class(class))
            .package(package!().fun(fun!(make)).fun(fun!(read)).fun(fun!(consume)))
            .prepare().unwrap()
    };
    let plain = generate(&generate_handle(false)).unwrap();
    let managed_flat = generate_handle(true);
    let managed = generate(&managed_flat.clone()).unwrap();
    assert_eq!(plain.rust, managed.rust);
    let functions = &plain.kotlin["example/Functions.kt"];
    let read = functions
        .split_once("public fun read(")
        .unwrap()
        .1
        .split("public fun ")
        .next()
        .unwrap();
    assert!(read.contains("example.withHandleLocks(__pb_handle0)"));
    assert!(read.contains("try { example.HandleValidationFailure }"));
    assert!(read.contains("return@run onError.run(failure.message)"));
    assert!(!read.contains("returnCapture"));
    let native = &plain.kotlin["example/JNINative.kt"];
    assert_eq!(
        native
            .matches("returns: HandleValidationFailure.Companion")
            .count(),
        1
    );
    assert!(native
        .lines()
        .any(|line| line.contains("call_consume_") && line.contains("returns: Return_")));
    assert!(plain.rust.contains("validate_pointer"));
    assert!(managed.kotlin["example/GcNativeHandle.kt"]
        .contains("finally { Reference.reachabilityFence(handle) }"));
    assert_eq!(
        plain.kotlin["example/Functions.kt"],
        managed.kotlin["example/Functions.kt"].replace("withGcHandleLocks", "withHandleLocks")
    );
    assert_eq!(
        plain.kotlin["example/NativeHandle.kt"],
        managed.kotlin["example/NativeHandle.kt"].replace(
            "internal open fun markConsumed()",
            "internal fun markConsumed()"
        )
    );
    assert!(!plain
        .kotlin
        .keys()
        .any(|p| p.ends_with("/GcNativeHandle.kt")));
    assert!(!plain
        .kotlin
        .values()
        .any(|s| s.contains("java.lang.ref.Cleaner")));
    assert!(plain.kotlin["example/objects/Resource.kt"].contains("example.NativeHandle(raw)"));
    assert!(managed.kotlin["example/objects/Resource.kt"]
        .contains("example.GcNativeHandle(raw, { example.JNINative.drop"));
    let helper = &managed.kotlin["example/GcNativeHandle.kt"];
    assert!(helper.contains("register(this, release)"));
    assert!(helper.contains("internal class Release(raw: Long"));
    assert!(!helper.contains("inner class"));
    assert!(helper.contains("release.disarm()"));
    assert!(helper.contains("cleanable?.clean()"));
}

#[test]
fn gc_support_class_names_are_reserved() {
    for name in ["GcNativeHandle", "NativeCleaner"] {
        let error = JniGen::builder()
            .flat(flat("pub type Handle=String;"))
            .set_package_prefix("test")
            .package(package!().class(ptr_class!(Handle).name(name)))
            .build()
            .err()
            .unwrap();
        assert!(error.contains("reserved"), "{name}: {error}");
    }
}

#[test]
fn gc_managed_callback_returns_reject_borrowed_constructor_inputs() {
    use crate::callback;
    for managed in [false, true] {
        let class = ptr_class!(Handle);
        let class = if managed { class.gc_managed() } else { class };
        let generated = JniGen::builder()
            .flat(flat("pub type Handle=String;pub type Produced=String;pub fn construct(h:&Handle)->Produced{}pub fn call(cb:impl Fn()->Produced){}"))
            .set_package_prefix("test")
            .package(package!().class(class).fun(fun!(call).expand_param("cb",
                callback!(impl Fn()->Produced).expand_return(expand_param!(Produced).variant(fun!(construct))))))
            .build();
        if managed {
            assert!(generated
                .err()
                .unwrap()
                .contains("cannot borrow gc-managed handles"));
        } else {
            generated.unwrap();
        }
    }
}

#[test]
fn gc_managed_handles_in_borrowed_collection_constructors_are_kept_reachable() {
    let generated = JniGen::builder()
        .flat(flat("pub type Handle=String;pub type Item=String;pub fn item(value:&Handle)->Item{}pub fn read(values:Vec<Item>)->u64{}"))
        .set_package_prefix("test")
        .package(package!().class(ptr_class!(Handle).gc_managed())
            .fun(fun!(read).expand_param("values", expand_param!(Item).variant(fun!(item)))))
        .build().unwrap();
    assert!(generated.kotlin["test/Functions.kt"].contains("withGcInputHandleLocks("));
    assert!(!generated.kotlin["test/Functions.kt"].contains("markConsumed"));
}

#[test]
fn mutable_reference_returns_never_fall_back_to_cloned_jni_handles() {
    for returned in ["&mut Child", "Option<&mut Child>", "Result<&mut Child,i64>"] {
        let source=format!("pub type Owner=String;pub type Child=String;pub fn child(owner:&mut Owner)->{returned}{{}}");
        let error = JniGen::builder()
            .flat(flat(&source))
            .set_package_prefix("test")
            .package(
                package!()
                    .class(ptr_class!(Owner))
                    .class(ptr_class!(Child))
                    .fun(fun!(child)),
            )
            .build()
            .err()
            .unwrap();
        assert!(
            error.contains("mutable-reference outputs"),
            "{returned}: {error}"
        );
    }
}

#[test]
fn expanded_reference_to_option_keeps_jni_value_conversion() {
    let source = "pub type Child=String;pub type Owner=String;pub fn maybe(owner:&Owner)->&Option<Child>{}pub fn fallible(owner:&Owner)->Result<&Option<Child>,i64>{}pub fn length(child:&Child)->i64{}";
    let generated = JniGen::builder()
        .flat(flat(source))
        .set_package_prefix("test")
        .package(
            package!()
                .class(ptr_class!(Owner))
                .fun(fun!(maybe).expand_return(expand_return!(Child).field(fun!(length))))
                .fun(fun!(fallible).expand_return(expand_return!(Child).field(fun!(length)))),
        )
        .build()
        .unwrap();
    assert!(generated.kotlin["test/Functions.kt"].contains("Long?"));
    syn::parse_file(&generated.rust).unwrap();
}

#[test]
fn static_reference_outputs_keep_independent_jni_handles() {
    let generated = JniGen::builder()
        .flat(flat(
            "pub type Child=String;pub fn fixed()->&'static Child{}",
        ))
        .set_package_prefix("test")
        .package(
            package!()
                .class(ptr_class!(Child))
                .fun(fun!(fixed).expand_return(expand_return!(Child).field_self_cloned())),
        )
        .build()
        .unwrap();
    assert!(generated.rust.contains("Clone"));
    assert!(generated.kotlin["test/Functions.kt"].contains("Child"));
    syn::parse_file(&generated.rust).unwrap();
}

#[test]
fn borrowed_opaque_defaults_are_diagnosed_in_results_callbacks_and_rows() {
    for signature in [
        "pub fn f(v:&Handle)->&Handle{}",
        "pub fn f(v:&Handle)->Option<&Handle>{}",
        "pub fn f(cb:impl Fn(&Handle)){}",
        "pub fn f(cb:impl Fn(Option<&Handle>)){}",
        "pub fn f(cb:impl Fn(&[Row])){}",
    ] {
        let error = fail(
            JniGen::builder()
                .flat(flat(&format!(
                    "pub type Handle=String; pub struct Row {{pub owner:Handle}} {signature}"
                )))
                .set_package_prefix("test")
                .package(
                    package!()
                        .class(ptr_class!(Handle))
                        .class(data_class!(Row))
                        .fun(fun!(f)),
                ),
        );
        assert!(
            error.contains("would clone and allocate"),
            "{signature}: {error}"
        );
        assert!(error.contains("field_self_cloned()"));
    }
}

#[test]
fn reference_copy_defaults_and_callback_local_views_are_independent() {
    for local in [false, true] {
        let callback = if local {
            fun!(call).expand_param(
                "cb",
                callback!(impl Fn(&Handle))
                    .expand_param(0, expand_return!(Handle).field(fun!(length))),
            )
        } else {
            fun!(call)
        };
        let generated=JniGen::builder()
            .flat(flat("pub type Handle=String;pub fn read(v:&Handle)->&Handle{}pub fn call(cb:impl Fn(&Handle)){}pub fn length(v:&Handle)->i64{}"))
            .set_package_prefix("test")
            .expand(expand_return!(&Handle).field_self_cloned())
            .package(package!().class(ptr_class!(Handle)).fun(fun!(read)).fun(callback))
            .build().unwrap();
        assert_eq!(
            generated.rust.matches("Clone::clone").count(),
            if local { 1 } else { 2 }
        );
        syn::parse_file(&generated.rust).unwrap();
    }
}

#[test]
fn explicit_borrowed_record_and_collection_copies_work_in_bulk_and_ordinary_outputs() {
    for bulk in [false, true] {
        for container in [false, true] {
            let mut expansion = if container {
                expand_return!(&'static [Row]).field_self_cloned()
            } else {
                expand_return!(Row).field_self_cloned()
            };
            if bulk {
                expansion = expansion.bulk();
            }
            let generated=JniGen::builder()
                .flat(flat("pub type Handle=String;pub struct Row {pub owner:Handle,pub text:String,pub number:i64}pub fn rows()->&'static [Row]{}"))
                .set_package_prefix("test")
                .set_bulk_collection_outputs(false)
                .package(package!().class(ptr_class!(Handle)).class(data_class!(Row))
                    .fun(fun!(rows).expand_return(expansion)))
                .build().unwrap();
            assert!(generated.rust.contains("Clone::clone"));
            assert_eq!(generated.kotlin.contains_key("test/BulkLayouts.kt"), bulk);
            syn::parse_file(&generated.rust).unwrap();
        }
    }
}

#[test]
fn unrelated_declarations_and_reordering_preserve_existing_native_bindings() {
    fn generate_example(extra: bool, reverse: bool) -> JniGen {
        let source = "pub type Handle=String;pub type Added=String;pub type Error=String;pub fn code(e:&Error)->i64{}pub fn message(e:&Error)->String{}pub fn keep(value:&Handle)->i64{}pub fn values()->Result<Vec<i64>,Error>{}pub fn mapped()->Result<i64,Error>{}pub fn added()->Result<i64,i64>{}";
        let mut builder = JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
            .expand(expand_return!(Error).field(fun!(code)));
        if extra {
            builder = builder.package(package!("added").class(ptr_class!(Added)).fun(fun!(added)));
        }
        let mut functions = vec![
            fun!(keep),
            fun!(values).callback_return(),
            fun!(mapped).on_error(fun!(message)),
        ];
        if reverse {
            functions.reverse();
        }
        let mut api = package!("api").class(ptr_class!(Handle));
        for function in functions {
            api = api.fun(function);
        }
        builder.package(api).build().unwrap()
    }
    fn rust_functions(generation: &JniGen) -> BTreeMap<String, String> {
        syn::parse_file(&generation.rust)
            .unwrap()
            .items
            .into_iter()
            .filter_map(|item| {
                if let syn::Item::Fn(function) = item {
                    Some((
                        function.sig.ident.to_string(),
                        quote!(#function).to_string(),
                    ))
                } else {
                    None
                }
            })
            .collect()
    }
    let original = generate_example(false, false);
    let functions = rust_functions(&original);
    assert!(!original.rust.contains("__pb_jni_error_"));
    assert!(original.kotlin["test/JNINative.kt"].contains("SequenceSink_values_fold_"));
    assert!(original.kotlin["test/api/Handle.kt"].contains("JNINative.drop_Handle_"));
    for reverse in [false, true] {
        let extended = generate_example(true, reverse);
        for line in original.kotlin["test/JNINative.kt"].lines() {
            assert!(
                extended.kotlin["test/JNINative.kt"]
                    .lines()
                    .any(|candidate| candidate == line),
                "native declaration changed: {line}"
            );
        }
        let extended_functions = rust_functions(&extended);
        for (name, body) in &functions {
            assert_eq!(
                Some(body),
                extended_functions.get(name),
                "binding changed: {name}"
            );
        }
        for (path, text) in &original.kotlin {
            if path != "test/JNINative.kt" && !(reverse && path == "test/api/Functions.kt") {
                assert_eq!(
                    Some(text),
                    extended.kotlin.get(path),
                    "Kotlin changed: {path}"
                );
            }
        }
    }
}

#[test]
fn native_name_identity_has_a_fixed_encoding_and_ignores_destination_renaming() {
    let generate = |name: &str| {
        JniGen::builder()
            .flat(flat("pub fn read()->i64{}"))
            .set_package_prefix("test")
            .package(package!().fun(fun!(read).name(name)))
            .build()
            .unwrap()
    };
    let original = generate("read");
    let renamed = generate("readRenamed");
    assert!(original.kotlin["test/JNINative.kt"].contains("call_read_e42fa77bcd21ca1a("));
    assert!(original
        .rust
        .contains("Java_test_JNINative_call_1read_1e42fa77bcd21ca1a"));
    assert_eq!(original.rust, renamed.rust);
    assert_eq!(
        original.kotlin["test/JNINative.kt"],
        renamed.kotlin["test/JNINative.kt"]
    );
}
fn fail(builder: JniGenBuilder) -> String {
    match builder.build() {
        Ok(_) => panic!("expected generation error"),
        Err(e) => e,
    }
}
#[test]
fn rejects_unknown_parameter_override() {
    let b = JniGen::builder()
        .flat(flat("pub type Key=String;pub fn f(k:Key)->Key{}"))
        .set_package_prefix("test")
        .package(
            package!()
                .class(ptr_class!(Key))
                .fun(fun!(f).expand_param("missing", expand_param!(Key).variant_self())),
        );
    assert!(fail(b).contains("unknown parameter"));
}
#[test]
fn rejects_recursive_expansion() {
    let b = JniGen::builder()
        .flat(flat("pub type Key=String;pub fn f(k:Key)->Key{}"))
        .set_package_prefix("test")
        .expand(expand_param!(Key).variant(fun!(f)))
        .package(package!().class(ptr_class!(Key)).fun(fun!(f)));
    assert!(fail(b).contains("recursive input"));
}
#[test]
fn rejects_missing_handle_class() {
    let b = JniGen::builder()
        .flat(flat("pub type Key=String;pub fn f(k:Key)->Key{}"))
        .set_package_prefix("test")
        .package(package!().fun(fun!(f)));
    assert!(fail(b).contains("no handle class"));
}
#[test]
fn rejects_jvm_signature_overflow() {
    let params = (0..128)
        .map(|i| format!("k{i}:Key"))
        .collect::<Vec<_>>()
        .join(",");
    let source = format!("pub type Key=String;pub fn f({params})->Key{{}}");
    let b = JniGen::builder()
        .flat(flat(&source))
        .set_package_prefix("test")
        .package(package!().class(ptr_class!(Key)).fun(fun!(f)));
    assert!(fail(b).contains("limit is 255"));
}

#[test]
fn scalar_jvm_slots_include_wide_numeric_carriers() {
    for ty in ["i64", "u32", "u64", "isize", "usize", "f64"] {
        for (count, accepted) in [(127, true), (128, false)] {
            let params = (0..count)
                .map(|i| format!("p{i}:{ty}"))
                .collect::<Vec<_>>()
                .join(",");
            let source = format!("pub fn f({params}){{}}");
            let result = JniGen::builder()
                .flat(flat(&source))
                .set_package_prefix("test")
                .package(package!().fun(fun!(f)))
                .build();
            assert_eq!(result.is_ok(), accepted, "{ty}: {count}");
        }
    }
}

#[test]
fn data_classes_resolve_forward_declarations_and_keep_overrides() {
    let generated = JniGen::builder()
        .flat(flat("pub struct Inner { pub bytes: Vec<u8> } pub struct Outer { pub inner: Inner, pub id: u64 } pub fn echo(x: Outer) -> Outer {} pub fn make(id: u64) -> Outer {} pub fn id(x: &Outer) -> u64 {}"))
        .set_package_prefix("test")
        .package(package!().class(data_class!(Outer).name("Envelope"))
            .fun(fun!(echo))
            .fun(fun!(make).expand_return(expand_return!(Outer).field(fun!(id)))))
        .package(package!("model").class(data_class!(Inner)))
        .build().unwrap();
    assert!(generated.kotlin["test/Envelope.kt"].contains("val `inner`: test.model.Inner"));
    let functions = &generated.kotlin["test/Functions.kt"];
    assert!(functions.contains("x: test.Envelope"));
    assert!(functions.contains("x.`inner`.bytes"));
    assert!(functions.contains("test.Envelope(test.model.Inner("));
    assert!(functions.contains("public fun make(id: ULong, onError: test.JniErrorHandler<ULong>"));
    assert!(!generated.rust.contains("drop_pointer"));
    assert!(generated.kotlin["test/model/Inner.kt"].contains("contentEquals"));
}

#[test]
fn data_class_byte_lists_enable_content_operators_without_direct_bytes() {
    let generated = JniGen::builder()
        .flat(flat(
            "pub struct Batch {
                 pub chunks: Vec<Vec<u8>>, pub score: f64, pub f: Option<f32>,
                 pub d: Option<f64>, pub kotlin: i32, pub names: Vec<String>
             }
             pub struct Names { pub names: Vec<String> }",
        ))
        .set_package_prefix("test")
        .package(
            package!()
                .class(data_class!(Batch))
                .class(data_class!(Names)),
        )
        .build()
        .unwrap();
    let batch = &generated.kotlin["test/Batch.kt"];
    for expression in [
        "this.chunks.size == other.chunks.size",
        ".contentEquals(",
        "this.chunks.fold(1)",
        ".contentHashCode()",
        "this.chunks.joinToString(",
        ".contentToString()",
        "this.score.compareTo(other.score) == 0",
        "this.f?.equals(other.f)",
        "this.d?.equals(other.d)",
        "other.chunks.iterator().let",
        "this.names == other.names",
        "this.names.hashCode()",
    ] {
        assert!(
            batch.contains(expression),
            "{expression} missing in {batch}"
        );
    }
    assert!(!generated.kotlin["test/Names.kt"].contains("override fun"));
}

#[test]
fn data_class_selector_validates_receiver_before_list_snapshot() {
    let generated = JniGen::builder()
        .flat(flat(
            "pub struct Batch { pub chunks: Vec<Vec<u8>> }
             pub fn empty() -> Batch {}
             pub fn choose(value: Batch) -> Batch {}",
        ))
        .set_package_prefix("test")
        .package(
            package!()
                .class(data_class!(Batch))
                .fun(fun!(choose).expand_param(
                    "value",
                    expand_param!(Batch).variant_self().variant(fun!(empty)),
                )),
        )
        .build()
        .unwrap();
    let functions = &generated.kotlin["test/Functions.kt"];
    let snapshot = "if (valueVariant == 0) test.InputValidation.value { \
                    requireNotNull(valueVariant0) }.chunks?.toList()";
    assert!(functions.contains(snapshot), "{functions}");
}

#[test]
fn primitive_arrays_are_single_jni_values_and_explicit_elements_still_use_lists() {
    for (element, kotlin, method) in [
        ("i8", "ByteArray", "byte"),
        ("i16", "ShortArray", "short"),
        ("u16", "ShortArray", "short"),
        ("i32", "IntArray", "int"),
        ("u32", "IntArray", "int"),
        ("i64", "LongArray", "long"),
        ("u64", "LongArray", "long"),
        ("f32", "FloatArray", "float"),
        ("f64", "DoubleArray", "double"),
        ("bool", "BooleanArray", "boolean"),
    ] {
        let generated = JniGen::builder()
            .flat(flat(&format!(
                "pub const WIDTH: usize = 4;
                pub fn echo(v: [core::primitive::{element}; WIDTH]) -> [{element}; WIDTH] {{}}"
            )))
            .set_package_prefix("test")
            .package(package!().fun(fun!(echo)))
            .build()
            .unwrap();
        let functions = &generated.kotlin["test/Functions.kt"];
        assert!(
            functions.contains(&format!("fun echo(v: {kotlin},")),
            "{functions}"
        );
        assert!(functions.contains(&format!("): {kotlin} =")), "{functions}");
        assert!(generated
            .rust
            .contains(&format!("get_{method}_array_region")));
        assert!(generated
            .rust
            .contains(&format!("set_{method}_array_region")));
    }

    let generated = JniGen::builder()
        .flat(flat("pub fn echo(v: [i32; 4]) -> [i32; 4] {}"))
        .set_package_prefix("test")
        .package(
            package!().fun(
                fun!(echo)
                    .expand_param(
                        "v",
                        expand_param!([i32; 4]).element(expand_param!(i32).variant_self()),
                    )
                    .expand_return(
                        expand_return!([i32; 4]).element_objects(expand_return!(i32).field_self()),
                    ),
            ),
        )
        .build()
        .unwrap();
    let functions = &generated.kotlin["test/Functions.kt"];
    assert!(
        functions.contains("fun echo(v: kotlin.collections.List<Int>,"),
        "{functions}"
    );
    assert!(
        functions.contains("): kotlin.collections.List<Int> ="),
        "{functions}"
    );
}

#[test]
fn data_class_array_fields_preserve_primitive_arrays_inside_lists() {
    let source = syn::parse_file(
        "pub const WIDTH: usize = 16;
         pub struct NodeId { pub bytes: [u8; WIDTH], pub samples: Option<[[i64; 2]; 3]> }
         pub fn echo(value: NodeId) -> NodeId {}",
    )
    .unwrap();
    let generated = JniGen::builder()
        .items(
            source
                .items
                .into_iter()
                .map(|item| (item, Default::default())),
        )
        .set_package_prefix("test")
        .package(package!().class(data_class!(NodeId)).fun(fun!(echo)))
        .build()
        .unwrap();
    let node = &generated.kotlin["test/NodeId.kt"];
    assert!(node.contains("bytes: kotlin.ByteArray"), "{node}");
    assert!(
        node.contains("kotlin.collections.List<kotlin.LongArray>?"),
        "{node}"
    );
    assert!(generated.rust.contains("wrong fixed array length"));
}

#[test]
fn data_classes_reject_unsupported_shapes_before_emission() {
    for (source, expected) in [
        ("pub type Value = String;", "requires a record"),
        ("pub struct Value {}", "at least one field"),
        (
            "pub type Handle = String; pub struct Value { pub handle: Handle }",
            "field `handle` has unsupported type",
        ),
        (
            "pub struct Value { pub child: Value }",
            "recursive data class",
        ),
        (
            "pub struct Value { pub item: &i64 }",
            "cannot be a reference",
        ),
        (
            "pub struct Value { pub r#class: i64 }",
            "invalid Kotlin name",
        ),
        (
            "pub struct Value { pub x: i64, pub X: i64 }",
            "conflicting JVM getter",
        ),
        (
            "pub struct Value { pub Class: i64 }",
            "conflicting JVM getter",
        ),
    ] {
        let error = fail(
            JniGen::builder()
                .flat(flat(source))
                .set_package_prefix("test")
                .package(package!().class(data_class!(Value))),
        );
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn data_classes_reject_borrowed_occurrences_and_duplicate_representations() {
    for signature in [
        "pub fn f(v: &Value) {}",
        "pub fn f(v: &mut Value) {}",
        "pub fn f() -> &Value {}",
    ] {
        let source = format!("pub struct Value {{ pub n: i64 }} {signature}");
        assert!(fail(
            JniGen::builder()
                .flat(flat(&source))
                .set_package_prefix("test")
                .package(package!().class(data_class!(Value)).fun(fun!(f)))
        )
        .contains("owned occurrences only"));
    }
    assert!(fail(
        JniGen::builder()
            .flat(flat("pub struct Value { pub n: i64 }"))
            .set_package_prefix("test")
            .package(
                package!()
                    .class(data_class!(Value))
                    .class(ptr_class!(Value).name("Handle"))
            )
    )
    .contains("duplicate class"));
}

#[test]
fn borrowed_getter_outputs_reject_moves_and_mutable_views() {
    for returned in ["&Child", "Option<&Child>", "&Option<Child>"] {
        let source = format!("pub type Owner=String;pub type Child=String;pub fn child(v:&Owner)->{returned}{{}}pub fn read()->Owner{{}}");
        let error = fail(
            JniGen::builder()
                .flat(flat(&source))
                .set_package_prefix("test")
                .expand(expand_return!(Child).field_self_into())
                .package(
                    package!()
                        .class(ptr_class!(Owner))
                        .class(ptr_class!(Child))
                        .fun(fun!(read).expand_return(expand_return!(Owner).field(fun!(child)))),
                ),
        );
        assert!(error.contains("owned projection cannot consume"), "{error}");
    }
    let error = fail(JniGen::builder()
        .flat(flat("pub type Owner=String;pub type Child=String;pub fn child(v:&Owner)->&mut Child{}pub fn read()->Owner{}"))
        .set_package_prefix("test")
        .package(package!().class(ptr_class!(Owner)).class(ptr_class!(Child))
            .fun(fun!(read).expand_return(expand_return!(Owner).field(fun!(child))))));
    assert!(
        error.contains("mutable-reference getter results are unsupported"),
        "{error}"
    );
}

#[test]
fn explicit_shared_data_outputs_resolve_ordinary_record_defaults() {
    let generated = JniGen::builder()
        .flat(flat(
            "pub struct Value { pub n:i64,pub text:String }pub fn read()->&Value{}",
        ))
        .set_package_prefix("test")
        .package(
            package!()
                .class(data_class!(Value))
                .fun(fun!(read).expand_return(expand_return!(Value).field_self_cloned())),
        )
        .build()
        .unwrap();
    assert!(generated.kotlin["test/Functions.kt"].contains(": test.Value"));
    syn::parse_file(&generated.rust).unwrap();
}

#[test]
fn borrowed_handles_require_explicit_copies_while_views_can_expand() {
    let generated = JniGen::builder()
        .flat(flat("pub type Handle=String;pub fn label(v:&Handle)->&str{}pub fn plain()->Option<&Handle>{}pub fn projected()->&Handle{}"))
        .set_package_prefix("test")
        .expand(expand_return!(Handle).field(fun!(label)))
        .package(package!().class(ptr_class!(Handle)).fun(fun!(plain)
            .expand_return(expand_return!(Handle).field_self_cloned()))
            .fun(fun!(projected).expand_return(expand_return!(Handle).field(fun!(label)))))
        .build().unwrap();
    let kotlin = &generated.kotlin["test/Functions.kt"];
    assert!(kotlin.contains(": test.Handle?"), "{kotlin}");
    assert!(kotlin.contains(": String"), "{kotlin}");
}

#[test]
fn data_classes_check_copy_and_flattened_call_parameter_limits() {
    let fields = (0..126)
        .map(|i| format!("pub f{i}: i64"))
        .collect::<Vec<_>>()
        .join(",");
    let source = format!("pub struct Value {{ {fields} }}");
    assert!(fail(
        JniGen::builder()
            .flat(flat(&source))
            .set_package_prefix("test")
            .package(package!().class(data_class!(Value)))
    )
    .contains("copy method"));
    let source = "pub struct Value { pub n: i64 }".to_owned()
        + &format!(
            "pub fn f({}) {{}}",
            (0..128)
                .map(|i| format!("v{i}: Value"))
                .collect::<Vec<_>>()
                .join(",")
        );
    assert!(fail(
        JniGen::builder()
            .flat(flat(&source))
            .set_package_prefix("test")
            .package(package!().class(data_class!(Value)).fun(fun!(f)))
    )
    .contains("limit is 255"));
}

#[test]
fn explicit_data_expansion_replaces_a_configured_handle_slot() {
    for replace in [false, true] {
        let mut function = fun!(echo);
        if replace {
            function = function.input("value", expand_param!(Value).variant_self());
        }
        let mut model =
            flat("pub struct Value { pub n: i64 } pub fn echo(value: Value) -> Value {}");
        crate::bind_input(
            &mut model,
            &JniCodec::raw(),
            "echo",
            "value",
            &JniInputConfig::value(),
            &(),
        )
        .unwrap();
        let result = JniGen::builder()
            .flat(model)
            .set_package_prefix("test")
            .package(package!().class(data_class!(Value)).fun(function))
            .build();
        if replace {
            assert!(result.unwrap().kotlin["test/Functions.kt"].contains("`value`: test.Value"));
        } else {
            assert!(result.err().unwrap().contains("no handle class"));
        }
    }
}

#[test]
fn data_class_properties_and_operators_use_qualified_standard_types() {
    let generated = JniGen::builder()
        .flat(flat("pub struct Value { pub n: i64, pub bytes: Vec<u8> }"))
        .set_package_prefix("test")
        .package(package!().class(data_class!(Value).name("Long")))
        .build()
        .unwrap();
    let class = &generated.kotlin["test/Long.kt"];
    assert!(class.contains("val n: kotlin.Long"));
    assert!(class.contains("equals(other: kotlin.Any?): kotlin.Boolean"));
    assert!(class.contains("hashCode(): kotlin.Int"));
    assert!(class.contains("toString(): kotlin.String"));
}

#[test]
fn borrowed_reply_sample_rejects_the_subscriber_move() {
    let source = "
        pub type Sample = SampleImpl;
        pub type Reply = ReplyImpl;
        pub struct Parts { pub payload: i64 }
        pub fn sample_into_struct(sample: Sample) -> Parts {}
        pub fn reply_get_sample(reply: &Reply) -> Option<&Sample> {}
        pub fn subscriber_emit(callback: impl Fn(Sample)) {}
        pub fn reply_emit(callback: impl Fn(Reply)) {}
    ";
    let error = fail(
        JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
            .expand(expand_return!(Sample).fields_into(fields!(sample_into_struct)))
            .expand(expand_return!(Reply).field(fun!(reply_get_sample)))
            .package(package!().fun(fun!(subscriber_emit)).fun(fun!(reply_emit))),
    );
    assert!(error.contains("optional payload"), "{error}");
    assert!(
        error.contains("consuming accessor cannot consume a shared-reference occurrence"),
        "{error}"
    );
}

#[test]
fn query_fields_and_methods_each_require_an_explicit_copy() {
    let source = "
        pub type Query = QueryImpl;
        pub type KeyExpr = KeyExprImpl;
        pub type Encoding = EncodingImpl;
        pub enum ReplyKeyExpr { Any = 0, MatchingQuery = 1 }
        pub fn keyexpr_as_str(key: &KeyExpr) -> &str {}
        pub fn encoding_get_id(encoding: &Encoding) -> u16 {}
        pub fn encoding_get_schema(encoding: &Encoding) -> Option<Vec<u8>> {}
        pub fn query_get_key_expr(query: &Query) -> &KeyExpr {}
        pub fn query_get_parameters(query: &Query) -> String {}
        pub fn query_get_encoding(query: &Query) -> Option<&Encoding> {}
        pub fn query_get_accepts_replies(query: &Query) -> ReplyKeyExpr {}
        pub type ZBytes = ZBytesImpl;
        pub fn query_get_payload(query: &Query) -> Option<&ZBytes> {}
        pub fn query_get_attachment(query: &Query) -> Option<&ZBytes> {}
        pub fn query_emit(callback: impl Fn(Query) + Send + Sync + 'static) {}
    ";
    for bare in [
        ("field", "query_get_payload"),
        ("field", "query_get_attachment"),
        ("method", "query_get_key_expr"),
        ("method", "query_get_encoding"),
        ("method", "query_get_payload"),
        ("method", "query_get_attachment"),
    ] {
        let copy = |site, getter: DeclJniFunction, output: DeclJniExpandReturn| {
            if (site, getter.name.as_str()) == bare {
                getter
            } else {
                getter.expand_return(output.field_self_cloned())
            }
        };
        let bytes = |site, getter| copy(site, getter, expand_return!(ZBytes));
        let error = fail(
            JniGen::builder()
                .flat(flat(source))
                .set_package_prefix("test")
                .expand(expand_return!(ZBytes).field_self())
                .expand(expand_return!(KeyExpr).field(fun!(keyexpr_as_str)))
                .expand(
                    expand_return!(Encoding)
                        .field(fun!(encoding_get_id))
                        .field(fun!(encoding_get_schema)),
                )
                .expand(
                    expand_return!(Query)
                        .field(fun!(query_get_key_expr))
                        .field(fun!(query_get_parameters))
                        .field(bytes("field", fun!(query_get_payload)))
                        .field(fun!(query_get_encoding))
                        .field(bytes("field", fun!(query_get_attachment)))
                        .field(fun!(query_get_accepts_replies))
                        .field_self(),
                )
                .package(
                    package!()
                        .class(ptr_class!(ZBytes))
                        .class(ptr_class!(KeyExpr))
                        .class(ptr_class!(Encoding))
                        .class(enum_class!(ReplyKeyExpr))
                        .class(
                            ptr_class!(Query)
                                .gc_managed()
                                .method(copy(
                                    "method",
                                    fun!(query_get_key_expr),
                                    expand_return!(KeyExpr),
                                ))
                                .method(copy(
                                    "method",
                                    fun!(query_get_encoding),
                                    expand_return!(Encoding),
                                ))
                                .method(bytes("method", fun!(query_get_payload)))
                                .method(bytes("method", fun!(query_get_attachment))),
                        )
                        .fun(fun!(query_emit)),
                ),
        );
        assert!(error.contains(bare.1), "{bare:?}: {error}");
        assert!(
            error.contains("borrowed opaque JNI output"),
            "{bare:?}: {error}"
        );
    }
}

#[test]
fn borrowed_reply_buffers_each_require_an_explicit_copy() {
    let source = "
        pub type Reply = ReplyImpl;
        pub type Sample = SampleImpl;
        pub type ReplyError = ReplyErrorImpl;
        pub type ZBytes = ZBytesImpl;
        pub fn reply_get_sample(reply: &Reply) -> Option<&Sample> {}
        pub fn sample_get_attachment(sample: &Sample) -> Option<&ZBytes> {}
        pub fn reply_get_err(reply: &Reply) -> Option<&ReplyError> {}
        pub fn reply_error_get_payload(error: &ReplyError) -> &ZBytes {}
        pub fn reply_emit(callback: impl Fn(Reply)) {}
    ";
    for bare in ["sample_get_attachment", "reply_error_get_payload"] {
        let mut attachment = fun!(sample_get_attachment);
        let mut payload = fun!(reply_error_get_payload);
        if bare == "sample_get_attachment" {
            payload = payload.expand_return(expand_return!(ZBytes).field_self_cloned());
        } else {
            attachment = attachment.expand_return(expand_return!(ZBytes).field_self_cloned());
        }
        let error = fail(
            JniGen::builder()
                .flat(flat(source))
                .set_package_prefix("test")
                .expand(expand_return!(ZBytes).field_self())
                .expand(
                    expand_return!(Reply)
                        .field(
                            fun!(reply_get_sample)
                                .expand_return(expand_return!(Sample).field(attachment)),
                        )
                        .field(
                            fun!(reply_get_err)
                                .expand_return(expand_return!(ReplyError).field(payload)),
                        ),
                )
                .package(package!().class(ptr_class!(ZBytes)).fun(fun!(reply_emit))),
        );
        assert!(error.contains(bare), "{error}");
        assert!(error.contains("borrowed opaque JNI output"), "{error}");
    }
}

#[test]
fn held_reply_methods_each_require_an_explicit_copy() {
    let source = "
        pub type Reply = ReplyImpl;
        pub type Sample = SampleImpl;
        pub type ReplyError = ReplyErrorImpl;
        pub type ZBytes = ZBytesImpl;
        pub fn reply_get_sample(reply: &Reply) -> Option<&Sample> {}
        pub fn reply_get_err(reply: &Reply) -> Option<&ReplyError> {}
        pub fn sample_get_payload(sample: &Sample) -> &ZBytes {}
        pub fn sample_get_attachment(sample: &Sample) -> Option<&ZBytes> {}
        pub fn reply_error_get_payload(error: &ReplyError) -> &ZBytes {}
    ";
    for old in [
        "reply_get_sample",
        "reply_get_err",
        "sample_get_payload",
        "sample_get_attachment",
        "reply_error_get_payload",
    ] {
        let arm = |getter: DeclJniFunction, output: DeclJniExpandReturn| {
            let output = if getter.name == old {
                output.field_self()
            } else {
                output.field_self_cloned()
            };
            getter.expand_return(output)
        };
        let bytes = |getter: DeclJniFunction| {
            if getter.name == old {
                getter
            } else {
                getter.expand_return(expand_return!(ZBytes).field_self_cloned())
            }
        };
        let error = fail(
            JniGen::builder()
                .flat(flat(source))
                .set_package_prefix("test")
                .expand(expand_return!(ZBytes).field_self())
                .package(
                    package!()
                        .class(ptr_class!(ZBytes))
                        .class(
                            ptr_class!(Reply)
                                .method(arm(fun!(reply_get_sample), expand_return!(Sample)))
                                .method(arm(fun!(reply_get_err), expand_return!(ReplyError))),
                        )
                        .class(
                            ptr_class!(Sample)
                                .method(bytes(fun!(sample_get_payload)))
                                .method(bytes(fun!(sample_get_attachment))),
                        )
                        .class(ptr_class!(ReplyError).method(bytes(fun!(reply_error_get_payload)))),
                ),
        );
        assert!(error.contains(old), "{error}");
        assert!(error.contains("borrowed opaque JNI output"), "{error}");
    }
}

#[test]
fn handle_records_require_owned_returns_and_reject_duplicate_consumption() {
    let source = "pub struct Handle { pub id: i64 } pub struct Inner { pub handle: Handle } pub struct Bundle { pub inner: Inner, pub label: String } pub fn make() -> Bundle {} pub fn echo(value: Bundle) -> Bundle {} pub struct Outer { pub value: Bundle } pub fn outer() -> Outer {} pub fn outer_fields(value: &Outer) -> Outer {}";
    let base = || {
        JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
            .package(
                package!()
                    .class(data_class!(Bundle))
                    .class(data_class!(Inner))
                    .class(ptr_class!(Handle)),
            )
    };
    let generated = base().package(package!().fun(fun!(make))).build().unwrap();
    assert!(generated.kotlin["test/Inner.kt"].contains("test.Handle"));
    assert!(generated.kotlin["test/Functions.kt"].contains(".close()"));
    assert!(!generated.rust.contains("Clone::clone"));
    assert!(fail(base().package(package!().fun(fun!(echo))))
        .contains("cannot be passed into Rust as a record"));
    assert!(fail(base().package(package!().fun(
        fun!(make).expand_return(expand_return!(Bundle).field_self_into().field_self_into())
    )))
    .contains("consume the same value twice"));
    assert!(fail(
        base()
            .expand(expand_return!(Bundle).field_self_into())
            .package(package!().fun(
                fun!(outer).expand_return(expand_return!(Outer).fields(fields!(outer_fields)))
            ))
    )
    .contains("shared-reference occurrence"));
}

#[test]
fn explicit_projection_checks_fields_and_never_moves_from_a_borrow() {
    let source = "pub struct Point { pub x:i64 } pub struct Outer { pub point:Point } pub fn make()->Outer {}";
    let base = || {
        JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
            .package(
                package!()
                    .class(data_class!(Outer))
                    .class(data_class!(Point)),
            )
    };
    for projection in [
        Projection::owned(),
        Projection::borrowed(),
        Projection::owned().field("point", Projection::borrowed()),
    ] {
        base()
            .package(
                package!()
                    .fun(fun!(make).expand_return(expand_return!(Outer).project_self(projection))),
            )
            .build()
            .unwrap();
    }
    assert!(fail(
        base().package(
            package!().fun(
                fun!(make)
                    .expand_return(expand_return!(Outer).project_self(
                        Projection::owned().field("missing", Projection::borrowed())
                    ))
            )
        )
    )
    .contains("unknown projection field"));
    assert!(fail(
        base().package(
            package!().fun(
                fun!(make).expand_return(
                    expand_return!(Outer)
                        .project_self(Projection::borrowed().field("point", Projection::owned()))
                )
            )
        )
    )
    .contains("cannot consume a shared-reference"));
    assert!(fail(base().package(package!().fun(fun!(make).expand_return(
        expand_return!(Outer).project_self(Projection::owned().field(
            "point",
            Projection::owned().field(
                "x",
                Projection::borrowed().field("bad", Projection::borrowed())
            )
        ))
    ))))
    .contains("does not support field projection overrides"));
}

fn summary_return_wrappers(bulk: bool) -> (String, String) {
    let source = "
        pub struct Summary { pub count: i64, pub total: f64 }
        pub fn count(s: &Summary) -> i64 {}
        pub fn total(s: &Summary) -> f64 {}
        pub fn latest() -> Box<Option<Summary>> {}
        pub fn other() -> Summary {}
    ";
    let summary = expand_return!(Summary)
        .field(fun!(count))
        .field(fun!(total));
    let mut model = JniGen::builder()
        .flat(flat(source))
        .set_package_prefix("test")
        .expand(if bulk { summary.bulk() } else { summary })
        .package(package!().fun(fun!(latest)).fun(fun!(other)))
        .prepare()
        .unwrap();
    let render = |model: &JniBindings| generate(model).unwrap().kotlin["test/Functions.kt"].clone();
    let ordinary = render(&model);
    let output = &mut model.function_mut("latest").unwrap().metadata[0]
        .call_mut()
        .unwrap()
        .output;
    *output = output.clone().packet_only();
    (ordinary, render(&model))
}

#[test]
fn optional_builder_uses_outer_presence_before_delivering_required_fields() {
    let (kt, packet) = summary_return_wrappers(false);
    assert!(
        kt.contains("latest(onError: test.JniErrorHandler<R?>"),
        "{kt}"
    );
    assert!(kt.contains("build: (Long, Double) -> R): R?"), "{kt}");
    let (_, present) = kt
        .split_once("if (!(returnCapture.s0 == 1)) return@run null")
        .unwrap();
    assert!(
        present
            .trim_start()
            .starts_with("build(returnCapture.s1, returnCapture.s2)"),
        "{kt}"
    );
    assert!(kt.contains("build: (Long, Double) -> R): R "), "{kt}");

    assert!(
        packet.contains("if (!(result[1] == 1)) return@run null"),
        "{packet}"
    );
    assert!(
        packet.contains("build(result[2] as Long, result[3] as Double)"),
        "{packet}"
    );
}

#[test]
fn bulk_optional_builder_checks_presence_after_opening_the_frame() {
    let (direct, packet) = summary_return_wrappers(true);
    for (kt, reader) in [(direct, "nativeResult"), (packet, "result[1]")] {
        assert!(kt.contains("build: (Long, Double) -> R): R "), "{kt}");
        let (_, latest) = kt.split_once("build: (Long, Double) -> R): R?").unwrap();
        let (_, frame) = latest
            .split_once(&format!("test.BulkReader({reader} as ByteArray)"))
            .unwrap();
        let (guard, present) = frame.split_once("return@run null").unwrap();
        assert!(guard.contains("offsets[0]"), "{kt}");
        assert!(present.trim_start().starts_with("build("), "{kt}");
    }
}

#[test]
fn optional_builder_keeps_inner_nullability_and_guards_owner_cleanup() {
    let source = "
        pub struct Summary { pub total: Option<f64> }
        pub fn total(s: &Summary) -> Option<f64> {}
        pub fn read() -> Result<Option<Summary>, i64> {}
    ";
    let generated = JniGen::builder()
        .flat(flat(source))
        .set_package_prefix("test")
        .package(
            package!().class(ptr_class!(Summary)).fun(
                fun!(read).expand_return(
                    expand_return!(Summary)
                        .field(fun!(total).name("total"))
                        .field_self(),
                ),
            ),
        )
        .build()
        .unwrap();
    let kt = &generated.kotlin["test/Functions.kt"];
    assert!(
        kt.contains("build: (total: Double?, test.Summary) -> R): R?"),
        "{kt}"
    );
    // The total's flag reserves -1 for an absent Summary. Zero means
    // a present Summary with no total, which still transfers its owner.
    assert!(
        kt.contains("if (!(returnCapture.s0 != -1)) return@run null"),
        "{kt}"
    );
    assert!(
        kt.contains("build(if (returnCapture.s0 == 1) returnCapture.s1 else null,"),
        "{kt}"
    );
    // Both failed transfer and a thrown builder must guard cleanup.
    assert_eq!(
        kt.matches("if (returnCapture.s0 != -1) {").count(),
        2,
        "{kt}"
    );
    assert_eq!(kt.matches("owner.close()").count(), 2, "{kt}");
}

#[test]
fn optional_niches_and_nested_presence_preserve_distinct_states() {
    let source=flat("pub type Handle=String; pub fn h(x:Option<Handle>)->Option<Handle>{} pub fn n(x:Option<Option<Handle>>)->Option<Option<Handle>>{} pub fn scalar(x:Option<i64>)->Option<i64>{} pub fn ch(x:Option<char>)->Option<char>{}");
    let generated = JniGen::builder()
        .flat(source)
        .set_package_prefix("test")
        .package(
            package!()
                .class(ptr_class!(Handle))
                .fun(fun!(h))
                .fun(fun!(n))
                .fun(fun!(scalar))
                .fun(fun!(ch)),
        )
        .build()
        .unwrap();
    let kt = &generated.kotlin["test/Functions.kt"];
    assert!(
        kt.contains("public fun h(x: test.Handle?, onError: test.JniErrorHandler<test.Handle?>")
    );
    assert!(kt.contains("build: (Boolean, test.Handle?) -> R"));
    assert!(kt.contains("invalid option payload"));
    assert!(kt.contains("if (nativeResult != 0L)"));
    assert!(kt.contains("if (returnCapture.s0 == 1)"));
    // Validate raw widths independently from the Kotlin nullable surface.
    let mut flat=flat("pub type Handle=String;pub fn h(x:Option<Handle>)->Option<Handle>{}pub fn n(x:Option<Option<Handle>>)->Option<Option<Handle>>{}pub fn ch2(x:Option<Option<char>>)->Option<Option<char>>{}pub fn u2(x:Option<Option<u32>>)->Option<Option<u32>>{}");
    let d = crate::JniSourceResolver::new(&mut flat, vec![], vec![], vec![]).unwrap();
    for (name, count) in [("h", 1), ("n", 2), ("ch2", 1), ("u2", 1)] {
        d.fill(
            &mut flat,
            &JniCodec::raw(),
            &DeclJniFunction::new(syn::parse_str(name).unwrap()),
            &(),
        )
        .unwrap();
        let f = flat.function(name).unwrap();
        assert_eq!(
            f.input_conversions().unwrap()[0]
                .input_node()
                .boundary_wires()
                .count(),
            count
        );
        assert_eq!(
            (f.output_conversion().unwrap())
                .output_outcomes()
                .success
                .boundary_wires()
                .count(),
            count
        );
    }
}

#[test]
fn owned_optional_projection_cannot_move_a_reference_payload() {
    let error =
        fail(
            JniGen::builder()
                .flat(flat(
                    "pub type Handle=String;pub fn view(x:&Handle)->Option<&Handle>{}",
                ))
                .set_package_prefix("test")
                .package(package!().class(ptr_class!(Handle)).fun(
                    fun!(view).expand_return(expand_return!(Option<&Handle>).field_self_into()),
                )),
        );
    assert!(
        error.contains("owned projection cannot consume a reference payload"),
        "{error}"
    );
}

#[test]
fn scalar_niches_exhaust_at_the_carrier_limit() {
    for (primitive, min) in [
        (Primitive::Char, i32::MIN as i64),
        (Primitive::U32, i64::MIN),
    ] {
        let wire: JniWire = JniWire::scalar(primitive);
        assert!(optional::remaining(&wire, &JniNiche::Integer(min)).is_none());
        assert!(matches!(
            optional::remaining(&wire, &JniNiche::Integer(-1)),
            Some(JniNiche::Integer(-2))
        ));
    }
}

#[test]
fn optional_unannotated_fields_keep_outer_presence_in_both_directions() {
    use crate::bind_input;
    use crate::JniInputConfig as JniInput;
    let mut source = flat("pub struct Wrapped { pub value: Option<i64> } pub fn wrapped_fields(x: &Wrapped) -> Wrapped {} pub fn echo(value: Option<Wrapped>) -> Option<Wrapped> {}");
    let input = JniInput::Unary {
        operation: JniInputUnary::Optional,
        child: Box::new(JniInput::Branch {
            operation: JniInputBranch::Fields,
            children: vec![JniInput::Unary {
                operation: JniInputUnary::Optional,
                child: Box::new(JniInput::Leaf(JniInputLeafOp::Value)),
            }],
        }),
    };
    bind_input(&mut source, &JniCodec::raw(), "echo", "value", &input, &()).unwrap();
    let generated =
        JniGen::builder()
            .flat(source)
            .set_package_prefix("test")
            .package(package!().fun(
                fun!(echo).expand_return(expand_return!(Wrapped).fields(fields!(wrapped_fields))),
            ))
            .build()
            .unwrap();
    let kt = &generated.kotlin["test/Functions.kt"];
    assert!(kt.contains(": Boolean,"), "{kt}");
    assert!(kt.contains(": Long?"), "{kt}");
    assert!(kt.contains("build: (Boolean, Long?) -> R"), "{kt}");
}

#[test]
fn reference_and_presence_flag_niches_keep_nested_wire_counts_bounded() {
    use prebindgen_conversions::WireNode;
    fn reservations<
        Chain: group::ChainMetadata,
        Branch: group::BranchMetadata,
        Annotation: group::AnnotationMetadata,
        Container: group::ContainerMetadata,
    >(
        layout: &JniWireNode<Chain, Branch, Annotation, Container>,
    ) -> Vec<Option<JniNiche>> {
        let mut result = vec![];
        match layout {
            WireNode::Chain {
                child: element,
                meta: encoding,
                ..
            } if (encoding.optional().is_some()) => {
                let metadata = encoding.optional().expect("matched metadata");

                result.push(metadata.niche().cloned());
                result.extend(reservations(element));
            }
            WireNode::Branch {
                children: elements, ..
            } => {
                for child in elements {
                    result.extend(reservations(child));
                }
            }
            _ => {}
        }
        result
    }
    for base in ["String", "Vec<u8>", "i64", "()"] {
        for depth in 1..=6 {
            let mut ty = base.to_string();
            for _ in 0..depth {
                ty = format!("Option<{ty}>");
            }
            let mut source = flat(&format!("pub fn echo(x:{ty})->{ty}{{}}"));
            let declarations =
                crate::JniSourceResolver::new(&mut source, vec![], vec![], vec![]).unwrap();
            declarations
                .fill(&mut source, &JniCodec::raw(), &fun!(echo), &())
                .unwrap();
            let function = source.function("echo").unwrap();
            let input = function.input_conversions().unwrap()[0];
            let output = function.output_conversion().unwrap();
            let reference = base == "String" || base == "Vec<u8>";
            let count = if base == "()" || (reference && depth == 1) {
                1
            } else {
                2
            };
            assert_eq!(
                input.input_node().boundary_wires().count(),
                count,
                "input {ty}"
            );
            assert_eq!(
                output.output_outcomes().success.boundary_wires().count(),
                count,
                "output {ty}"
            );
            let mut expected = if reference {
                vec![Some(JniNiche::Null)]
            } else {
                vec![None]
            };
            for i in 1..depth {
                expected.push(if reference && i == 1 {
                    None
                } else {
                    Some(JniNiche::Integer(-((i - usize::from(reference)) as i64)))
                });
            }
            expected.reverse();
            assert_eq!(reservations(input.input_node()), expected, "input {ty}");
            assert_eq!(
                reservations(&output.output_outcomes().success),
                expected,
                "output {ty}"
            );
        }
    }
}

#[test]
fn nested_optional_selectors_reserve_distinct_tags_and_disable_arm_niches() {
    use crate::bind_input;
    use crate::JniInputConfig as JniInput;
    let mut source = flat("pub fn echo(x:Option<Option<char>>)->char {} pub fn first(x:char)->char{} pub fn second(x:char)->char{}");
    let selector = JniInput::selector([
        JniInput::constructor("first", [JniInput::Leaf(JniInputLeafOp::Value)]),
        JniInput::constructor("second", [JniInput::Leaf(JniInputLeafOp::Value)]),
    ]);
    bind_input(
        &mut source,
        &JniCodec::raw(),
        "echo",
        "x",
        &JniInput::Unary {
            operation: JniInputUnary::Optional,
            child: Box::new(JniInput::Unary {
                operation: JniInputUnary::Optional,
                child: Box::new(selector),
            }),
        },
        &(),
    )
    .unwrap();
    let prebindgen_declarations::BindingState::Configured(call) =
        &source.function("echo").unwrap().metadata[0].state
    else {
        panic!()
    };
    let prebindgen_declarations::ConfiguredSlot::Prepared(input) = &call.inputs[0] else {
        panic!()
    };
    assert_eq!(input.input_node().boundary_wires().count(), 3); // one tag + two arm payloads, no option flags
    assert_eq!(
        input
            .input_node()
            .boundary_wires()
            .next()
            .unwrap()
            .kind
            .available_niche(),
        Some(JniNiche::Integer(-3))
    );
    assert!(input
        .input_node()
        .boundary_wires()
        .skip(1)
        .all(|w| w.kind.available_niche().is_none()));
}

#[test]
fn result_callbacks_support_explicit_message_mapping_and_optional_throwing_defaults() {
    let source = "pub type E=String; pub fn message(e:&E)->String{} pub fn read()->Result<i64,E>{}";
    let builder = || {
        JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
            .package(package!().fun(fun!(read)))
            .error_mapper(syn::parse_quote!(E), fun!(message))
    };
    let callback = builder().build().unwrap();
    assert!(callback.kotlin["test/Functions.kt"].contains("onError: test.EMessageHandler<Long>"));
    for class in ["", "bad/name", "bad.Errors$", "bad.Errors$$Nested"] {
        assert!(builder()
            .error_class(syn::parse_quote!(E), class)
            .build()
            .is_err());
    }
    assert!(builder()
        .error_class(syn::parse_quote!(E), "java.io.IOException")
        .error_class(syn::parse_quote!(E), "java.lang.Exception")
        .build()
        .is_err());
    assert!(builder()
        .error_class(syn::parse_quote!(E), "java.lang.IllegalArgumentException")
        .build()
        .is_ok());
    let nested = builder()
        .error_class(syn::parse_quote!(E), "test.Errors$Nested")
        .build()
        .unwrap();
    assert!(!nested.rust.contains("test/Errors$Nested"));
    assert!(nested
        .kotlin
        .values()
        .any(|s| s.contains("test.Errors.Nested::class")));
    let output = builder()
        .error_class(syn::parse_quote!(E), "java.io.IOException")
        .build()
        .unwrap();
    let kotlin = output.kotlin.values().cloned().collect::<String>();
    assert!(kotlin.contains("@kotlin.jvm.Throws(java.io.IOException::class)"));
    assert!(!output.rust.contains("java/io/IOException"));
    assert!(kotlin.contains("throw java.io.IOException(message)"));
    syn::parse_file(&output.rust).unwrap();
}

#[test]
fn collections_reject_unsupported_element_and_view_contracts() {
    for source in [
        "pub fn f(x:&mut Vec<i64>) {}",
        "pub fn f(x:Vec<&i64>) {}",
        "pub fn f(x:Vec<()>) {}",
        "pub fn f(x:Vec<Result<i64,i64>>) {}",
        "pub fn f()->Vec<Result<i64,i64>> {}",
        "pub fn f()->Vec<&i64> {}",
    ] {
        let b = JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
            .package(package!().fun(fun!(f)));
        assert!(!fail(b).is_empty());
    }
    // Unit rows have a bulk representation, but no ordinary object-array element.
    let units = JniGen::builder()
        .flat(flat("pub fn f()->Vec<()> {}"))
        .set_package_prefix("test")
        .set_bulk_collection_outputs(false)
        .package(package!().fun(fun!(f)));
    assert!(!fail(units).is_empty());
    let borrowed = JniGen::builder()
        .flat(flat("pub type Handle=String; pub fn f(x:&[Handle]) {}"))
        .set_package_prefix("test")
        .package(package!().class(ptr_class!(Handle)).fun(fun!(f)));
    assert!(fail(borrowed).contains("cannot consume elements"));
}

#[test]
fn explicit_collection_projection_cannot_move_borrowed_values() {
    let b = JniGen::builder()
        .flat(flat("pub fn f()->&Vec<i64> {}"))
        .set_package_prefix("test")
        .package(
            package!().fun(fun!(f).expand_return(expand_return!(&Vec<i64>).field_self_into())),
        );
    assert!(fail(b).contains("cannot consume a borrowed collection"));
}

#[test]
fn result_errors_use_declared_typed_output_projections_without_a_mapper() {
    let generated = JniGen::builder()
        .flat(flat("pub struct E { pub code: i64, pub message: Option<String> } pub fn parts(e:E)->E{} pub fn read()->Result<i64,E>{} pub fn another()->Result<i64,E>{}"))
        .set_package_prefix("test")
        .expand(expand_return!(E).fields_into(fields!(parts)))
        .package(package!().fun(fun!(read)).fun(fun!(another)))
        .build().unwrap();
    let handler = &generated.kotlin["test/EHandler.kt"];
    assert!(handler.contains("v0: Long, v1: String?"));
    let functions = &generated.kotlin["test/Functions.kt"];
    assert!(functions.contains("onError: test.EHandler<Long>"));
    assert!(functions.contains("onBindingError: test.JniErrorHandler<Long>"));
    syn::parse_file(&generated.rust).unwrap();
}

#[test]
fn result_unit_error_has_a_zero_argument_domain_handler() {
    let generated = JniGen::builder()
        .flat(flat("pub fn empty()->Result<i64,()>{}"))
        .set_package_prefix("test")
        .package(package!().fun(fun!(empty)))
        .build()
        .unwrap();
    let handler = generated
        .kotlin
        .iter()
        .find(|(path, _)| path.starts_with("test/ErrorHandler_Unit_typed_"))
        .unwrap();
    assert!(handler.1.contains("run(): R"));
    syn::parse_file(&generated.rust).unwrap();
}

#[test]
fn sequence_callback_variants_are_explicit_and_support_decomposed_elements() {
    let source="pub struct Item { pub n:i64, pub text:String } pub fn parts(v:Item)->Item{} pub fn values()->Vec<Item>{}";
    let generated = JniGen::builder()
        .flat(flat(source))
        .set_package_prefix("test")
        .package(
            package!().fun(
                fun!(values)
                    .callback_return_only()
                    .expand_return(expand_return!(Item).fields_into(fields!(parts))),
            ),
        )
        .build()
        .unwrap();
    let kotlin = &generated.kotlin["test/Functions.kt"];
    assert!(kotlin.contains("valuesFold"));
    assert!(kotlin.contains("fold: (A, Long, String) -> A"));
    assert!(!kotlin.contains("values("));
    assert!(generated.rust.contains("call_method_unchecked"));
    assert!(generated.rust.contains("(JLjava/lang/String;)V"));
    syn::parse_file(&generated.rust).unwrap();
    let both = JniGen::builder()
        .flat(flat("pub fn values()->Vec<i64>{}"))
        .set_package_prefix("test")
        .package(package!().fun(fun!(values).callback_return()))
        .build()
        .unwrap();
    assert!(both.kotlin["test/Functions.kt"].contains("values("));
    assert!(both.kotlin["test/Functions.kt"].contains("valuesFold("));
    {
        let source = "pub fn f()->i64{}";
        assert!(JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
            .package(package!().fun(fun!(f).callback_return()))
            .build()
            .is_err());
    }
}

#[test]
fn callback_returns_do_not_guess_prebound_or_extra_output_projections() {
    let mut model = flat("pub fn values()->Vec<i64>{}");
    crate::bind_output(
        &mut model,
        &JniCodec::raw(),
        "values",
        &crate::JniOutputConfig::Unary {
            operation: JniOutputUnary::Sequence {
                delivery: prebindgen_declarations::SequenceDelivery::Value,
                mode: None,
            },
            child: Box::new(crate::JniOutputConfig::Leaf(JniOutputLeafOp::Value)),
        },
        &(),
    )
    .unwrap();
    assert!(fail(
        JniGen::builder()
            .flat(model)
            .set_package_prefix("test")
            .package(package!().fun(fun!(values).callback_return()))
    )
    .contains("prebound"));
    let source="pub fn values()->Option<Vec<i64>>{} pub fn number(v:&Option<Vec<i64>>)->i64{} pub fn view(v:&Option<Vec<i64>>)->Vec<i64>{}";
    assert!(fail(
        JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
            .package(
                package!().fun(
                    fun!(values).callback_return().expand_return(
                        expand_return!(Option<Vec<i64>>)
                            .field(fun!(number))
                            .field(fun!(view))
                    )
                )
            )
    )
    .contains("additional return"));
}

#[test]
fn callback_return_uses_projected_sequence_presence_from_the_tree() {
    let source="pub struct Batch { pub values: Vec<i64> } pub fn read()->Batch{} pub fn view(v:&Batch)->Option<Vec<i64>>{}";
    let generated = JniGen::builder()
        .flat(flat(source))
        .set_package_prefix("test")
        .package(
            package!().fun(
                fun!(read)
                    .callback_return_only()
                    .expand_return(expand_return!(Batch).field(fun!(view))),
            ),
        )
        .build()
        .unwrap();
    let kotlin = &generated.kotlin["test/Functions.kt"];
    assert!(kotlin.contains("readFold"));
    assert!(kotlin.contains("fold: (A, Long) -> A): A?"));
}

#[test]
fn callback_collection_presence_is_a_direct_integer_without_a_jvm_marker() {
    let generated = JniGen::builder()
        .flat(flat(
            "pub fn rows()->Vec<i64>{} pub fn optional()->Option<Vec<i64>>{}",
        ))
        .set_package_prefix("test")
        .package(
            package!()
                .fun(fun!(rows).callback_return_only())
                .fun(fun!(optional).callback_return_only()),
        )
        .build()
        .unwrap();
    let mut checked = 0;
    for item in syn::parse_file(&generated.rust).unwrap().items {
        if let syn::Item::Fn(function) = item {
            if function.sig.ident.to_string().contains("call_1") {
                assert_eq!(function.sig.output, syn::parse_quote!(-> i32));
                let block = &function.block;
                let body = quote!(#block).to_string();
                assert!(!body.contains("prebindgen_jni_runtime :: array"));
                assert!(!body.contains("new_local_ref"));
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 2);
    let kotlin = &generated.kotlin["test/Functions.kt"];
    assert!(kotlin.contains("if (nativeResult == 0)"));
    assert!(!kotlin.contains("if (nativeResult != null)"));
    // Keep the pre-existing diagnostic instead of collapsing two absent states
    // into the fold's one nullable accumulator.
    assert!(fail(
        JniGen::builder()
            .flat(flat("pub fn nested()->Option<Option<Vec<i64>>>{}"))
            .set_package_prefix("test")
            .package(package!().fun(fun!(nested).callback_return_only()))
    )
    .contains("additional return"));
}

#[test]
fn logical_outcomes_keep_typed_errors_and_match_both_jni_sequence_deliveries() {
    use crate::fun;
    use crate::{expand_return, fields, JniSourceResolver};

    let mut flat=flat("pub struct Failure {pub code:i64,pub info:Option<String>} pub fn parts(e:Failure)->Failure{} pub fn f(v:Option<Vec<i64>>)->Result<Option<Vec<Option<i64>>>,Failure>{}");
    let defaults = JniSourceResolver::new(
        &mut flat,
        vec![],
        vec![expand_return!(Failure).fields_into(fields!(parts)).into()],
        vec![],
    )
    .unwrap();
    let codec = JniCodec::declared();
    let decl = fun!(f).callback_return();
    flat.metadata.package = "test".into();
    bindings::install(&mut flat, decl, None).unwrap();
    bindings::resolve_with(&mut flat, &defaults, &codec, &()).unwrap();
    codec.compile_declarations(&mut flat, &()).unwrap();
    bindings::compile_with(&mut flat, &codec, &()).unwrap();
    assert_eq!(flat.functions.len(), 2); // f plus its explicit error accessor
    assert!(flat.function("f").unwrap().metadata[0]
        .call()
        .unwrap()
        .output
        .domain_error()
        .is_some());
    let ordinary = test_export(&flat, "f");
    let output = ordinary.output_conversion().unwrap();
    let prebindgen_conversions::Outcomes {
        success,
        source_error: Some(error),
        binding_failure: Some(binding_failure),
    } = output.output_outcomes()
    else {
        panic!("all three completion channels must be declared")
    };

    assert_eq!(success.wire_definitions().count(), 3);

    assert_eq!(error.wire_definitions().count(), 2);
    assert!(matches!(
        error.wire_definitions().next().unwrap().kind,
        JniWire::RScalar {
            primitive: Primitive::I64,
            ..
        }
    ));
    assert!(matches!(
        error.wire_definitions().nth(1).unwrap().kind,
        JniWire::KString { .. }
    ));
    assert_eq!(binding_failure.wire_definitions().count(), 1);
    assert_eq!(
        prebindgen_conversions::wire_definitions([success, error, binding_failure]).count(),
        6
    );
    assert_eq!(output.output_outcomes().success.boundary_wires().count(), 1);
    let shape = |layout: &JniOutputWireNode| {
        prebindgen_conversions::wire_definitions_with_paths(std::iter::once(layout))
            .map(|e| (e.path, prebindgen_flat::type_key(&e.wire.rust_type())))
            .collect::<Vec<_>>()
    };
    let expected = shape(&output.output_outcomes().success);
    sequence::callback_target(&(test_export(&flat, "f").ret.slot).output_outcomes().success)
        .unwrap();
    let callback_shape = shape(
        &test_export(&flat, "f_fold")
            .output_conversion()
            .unwrap()
            .output_outcomes()
            .success,
    );
    // Both deliveries retain the logical scopes and row fields. Only the
    // collection carrier changes from an array to scalar presence status.
    assert_eq!(callback_shape.len(), expected.len());
    assert_eq!(callback_shape[0].0, expected[0].0);
    assert_eq!(
        callback_shape[0].1,
        prebindgen_flat::type_key(&syn::parse_quote!(i32))
    );
    assert_ne!(callback_shape[0].1, expected[0].1);
    assert_eq!(callback_shape[1..], expected[1..]);
}

#[test]
fn manual_jni_plans_share_one_tree_through_flat_and_configuration_hooks() {
    fn install(model: &mut JniBindings, binding_failure: bool) -> Result<()> {
        let mut input = JniCodec::raw().input_leaf(prebindgen_declarations::InputLeaf::new(
            &JniBindings::parse([]).unwrap(),
            &syn::parse_quote!(i64),
            &(),
            syn::parse_quote!(native_input),
            syn::parse_quote!(value),
            &Default::default(),
        ))?;
        JniCodec::raw().finish_input(&mut input, &())?;

        let mut output = JniCodec::raw().output_leaf(prebindgen_declarations::OutputLeaf::new(
            &JniBindings::parse([]).unwrap(),
            &syn::parse_quote!(i64),
            &(),
            syn::parse_quote!(native_output),
            prebindgen_conversions::source_result_expr(),
            prebindgen_declarations::ValueAccess::Owned,
        ))?;
        JniCodec::raw().finish_output(&mut output, &())?;

        if binding_failure {
            output.outcomes.binding_failure =
                Some(JniCodec::raw().binding_failure_layout(&())?.unwrap());
        }
        if model.function("echo")?.metadata.is_empty() {
            bindings::install(model, fun!(echo), None)?;
        }
        model.function_mut("echo")?.metadata[0].state =
            prebindgen_declarations::BindingState::Prepared(prebindgen_conversions::PreparedCall {
                inputs: vec![input.into()],
                output: output.into(),
            });
        let function = model.function("echo")?;
        let input = function.input_conversions()?[0];
        assert!(std::ptr::eq(
            input.input_node().wire_definitions().next().unwrap(),
            input.input_node().boundary_wires().next().unwrap()
        ));
        let output = function.output_conversion()?;
        assert!(std::ptr::eq(
            output
                .output_outcomes()
                .success
                .wire_definitions()
                .next()
                .unwrap(),
            output
                .output_outcomes()
                .success
                .boundary_wires()
                .next()
                .unwrap()
        ));
        assert_eq!(
            function.input_conversions()?[0]
                .input_node()
                .wire_definitions()
                .next()
                .expect("logical wire index out of range")
                .name,
            "native_input"
        );
        assert_eq!(
            function
                .output_conversion()?
                .output_outcomes()
                .success
                .wire_definitions()
                .next()
                .expect("logical wire index out of range")
                .name,
            "native_output"
        );
        assert_eq!(
            function
                .output_conversion()?
                .output_outcomes()
                .success
                .boundary_wires()
                .next()
                .unwrap()
                .name,
            "native_output"
        );
        Ok(())
    }
    for configure in [false, true] {
        let mut model = flat("pub fn echo(value:i64)->i64{}");
        if !configure {
            install(&mut model, true).unwrap();
        }
        let mut builder = JniGen::builder()
            .flat(model)
            .set_package_prefix("test")
            .package(package!().fun(fun!(echo)));
        if configure {
            builder = builder.on_configure(|flat| install(flat, true));
        }
        let generated = builder.build().unwrap();
        assert!(generated.kotlin["test/Functions.kt"].contains("`value`: Long"));
    }
    let builder = JniGen::builder()
        .flat(flat("pub fn echo(value:i64)->i64{}"))
        .set_package_prefix("test")
        .on_configure(|flat| install(flat, false))
        .package(package!().fun(fun!(echo)));
    assert!(fail(builder).contains("binding-failure schema"));
}

#[test]
fn emission_reads_only_the_prepared_flat_and_shared_source_metadata() {
    let prepared = JniGen::builder()
        .flat(flat("pub enum E { A, B } pub struct R{pub e:E,pub text:Option<String>} pub fn echo(r:R)->Result<R,String>{}"))
        .set_package_prefix("test")
        .set_jni_native_init("// configured initializer")
        .package(package!("model").class(enum_class!(E)).class(data_class!(R)).fun(fun!(echo)))
        .prepare().unwrap();
    assert!(prepared
        .type_info(&syn::parse_quote!(crate::R))
        .unwrap()
        .metadata
        .class
        .is_some());
    assert_eq!(
        prepared.record_by_key("crate :: R").unwrap().fields[1]
            .metadata
            .kotlin_type,
        "kotlin.String?"
    );
    let error = prepared.function("echo").unwrap().metadata[0]
        .call()
        .unwrap()
        .output
        .domain_error()
        .unwrap();
    assert_eq!(error.handler(), "test.StringHandler");
    let first = generate(&prepared).unwrap();
    let second = generate(&prepared.clone()).unwrap();
    assert_eq!(first.rust, second.rust);
    assert_eq!(first.kotlin, second.kotlin);
    assert!(first.kotlin["test/JNINative.kt"].contains("// configured initializer"));
    assert!(first.kotlin.contains_key("test/model/R.kt"));
}

#[test]
fn public_emission_rejects_invalid_settings_and_unplaced_bindings() {
    let mut prepared = JniGen::builder()
        .flat(flat("pub fn f()->i64{}"))
        .set_package_prefix("test")
        .package(package!().fun(fun!(f)))
        .prepare()
        .unwrap();
    prepared.metadata.package = "invalid-package".into();
    assert!(generate(&prepared).is_err());
    prepared.metadata.package = "test".into();
    prepared.function_mut("f").unwrap().metadata.clear();
    let generated = generate(&prepared).unwrap();
    assert!(!generated.kotlin.contains_key("test/Functions.kt"));
}

#[test]
fn production_declarations_write_direct_trees_and_preserve_named_error_views() {
    let input: DeclJniExpandParam = expand_param!(Key).variant(fun!(new_key)).variant_self();
    let output: DeclJniExpandReturn = expand_return!(Key)
        .fields(fields!(key_parts).field("value", expand_return!(i64).field_self()));
    let prepared = JniGen::builder()
        .flat(flat("pub type Key=String;pub struct Parts{pub value:i64}pub fn new_key(v:i64)->Key{}pub fn key_parts(k:&Key)->Parts{}pub fn err_message(e:&Key)->String{}pub fn echo(k:Key)->Result<Key,Key>{}"))
        .set_package_prefix("test")
        .expand(input)
        .expand(output)
        .package(package!().class(ptr_class!(Key)).fun(fun!(echo)
            .expand_param("k",expand_param!(Key).variant_self())
            .expand_return(expand_return!(Key).field_self())))
        .expand(DeclJniError::new(syn::parse_quote!(Key),fun!(err_message)))
        .prepare().unwrap();
    let input = prepared
        .function("echo")
        .unwrap()
        .input_conversions()
        .unwrap()[0];
    assert!(matches!(
        input.input_node(),
        prebindgen_conversions::WireNode::Leaf(_)
    ));
    let generated = generate(&prepared).unwrap();
    assert!(generated.kotlin["test/Functions.kt"].contains("test.Key"));

    let prepared = JniGen::builder()
        .flat(flat(
            "pub type E=String;pub fn message(e:&E)->String{}pub fn fail()->Result<i64,E>{}",
        ))
        .set_package_prefix("test")
        .expand(expand_return!(E).field(fun!(message).name("message")))
        .package(package!().fun(fun!(fail)))
        .prepare()
        .unwrap();
    let files = generate(&prepared).unwrap().kotlin;
    assert!(files["test/EHandler.kt"].contains("run(message: String)"));
}

#[test]
fn explicit_view_names_reach_builders_and_duplicate_parameters_are_rejected() {
    let source="pub type E=String;pub fn code(e:&E)->i64{}pub fn text(e:&E)->String{}pub fn read()->E{}pub fn fail()->Result<i64,E>{}";
    let build = |second: &str| {
        JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
            .expand(
                expand_return!(E)
                    .field(fun!(code).name("code"))
                    .field(fun!(text).name(second)),
            )
            .package(package!().fun(fun!(read)).fun(fun!(fail)))
            .build()
    };
    let generated = build("message").unwrap();
    assert!(
        generated.kotlin["test/Functions.kt"].contains("build: (code: Long, message: String) -> R")
    );
    assert!(generated.kotlin["test/EHandler.kt"].contains("run(code: Long, message: String)"));
    assert!(build("code")
        .err()
        .unwrap()
        .contains("duplicate output parameter"));
    let positional = JniGen::builder()
        .flat(flat(source))
        .set_package_prefix("test")
        .expand(
            expand_return!(E)
                .field(fun!(code).name("v1"))
                .field(fun!(text)),
        )
        .package(package!().fun(fun!(read)))
        .build();
    assert!(positional
        .err()
        .unwrap()
        .contains("duplicate output parameter"));
    assert!(std::panic::catch_unwind(
        || JniGen::builder().error_mapper(syn::parse_quote!(E), fun!(text).name("renamed"))
    )
    .is_err());
}

#[test]
fn preparation_uses_module_placement_and_error_selection_from_flat() {
    let source="pub type E=String;pub fn code(e:&E)->i64{}pub fn message(e:&E)->String{}pub fn rows()->Result<Vec<i64>,E>{}pub fn mapped()->Result<i64,E>{}";
    let prepared = JniGen::builder()
        .flat(flat(source))
        .set_package_prefix("initial")
        .expand(expand_return!(E).field(fun!(code)))
        .package(
            package!()
                .fun(fun!(rows).callback_return_only())
                .fun(fun!(mapped).on_error(fun!(message))),
        )
        .on_configure(|flat| {
            assert_eq!(flat.metadata.package, "initial");
            assert_eq!(flat.function("rows")?.metadata[0].metadata.name, "rowsFold");
            flat.metadata.package = "canonical".into();
            flat.metadata.native_init = "/* canonical init */".into();
            for f in flat.functions.values_mut() {
                for binding in &mut f.metadata {
                    binding.metadata.package = "canonical".into();
                }
            }
            flat.function_mut("mapped")?.metadata[0].metadata.name = "renamed".into();
            Ok(())
        })
        .prepare()
        .unwrap();
    let rows_binding = test_export(&prepared, "rows_fold");
    let rows = rows_binding
        .output_conversion()
        .unwrap()
        .domain_error()
        .unwrap();
    let mapped = prepared.function("mapped").unwrap().metadata[0]
        .call()
        .unwrap()
        .output
        .domain_error()
        .unwrap();
    assert_eq!(rows.handler(), "canonical.EHandler");
    assert_eq!(mapped.handler(), "canonical.EMessageHandler");
    assert!(!prepared
        .functions
        .keys()
        .any(|name| name.starts_with("__pb_jni_error_")));
    let generated = generate(&prepared).unwrap();
    assert!(generated.kotlin["canonical/Functions.kt"].contains("renamed"));
    assert!(generated.kotlin["canonical/Functions.kt"].contains("rowsFold"));
    assert!(!generated.kotlin["canonical/Functions.kt"].contains("rows("));
    assert!(generated.kotlin["canonical/JNINative.kt"].contains("canonical init"));
    assert!(generated.kotlin.contains_key("canonical/EHandler.kt"));
    assert!(generated
        .kotlin
        .contains_key("canonical/EMessageHandler.kt"));
    assert!(!generated.kotlin.contains_key("initial/EHandler.kt"));
}

#[test]
fn error_exception_policy_is_available_in_flat_before_preparation() {
    let mut prepared = JniGen::builder()
        .flat(flat(
            "pub type E=String;pub fn message(e:&E)->String{}pub fn f()->Result<i64,E>{}",
        ))
        .set_package_prefix("test")
        .error_class(syn::parse_quote!(E), "java.lang.IllegalStateException")
        .package(package!().fun(fun!(f).on_error(fun!(message))))
        .on_configure(|flat| {
            let ty = flat.resolve_type(&syn::parse_quote!(E))?;
            let metadata = flat.type_metadata_mut(&ty)?;
            assert_eq!(
                metadata.error_class.as_deref(),
                Some("java.lang.IllegalStateException")
            );
            metadata.error_class = Some("java.lang.IllegalArgumentException".into());
            Ok(())
        })
        .prepare()
        .unwrap();
    let generated = generate(&prepared).unwrap();
    let function = &generated.kotlin["test/Functions.kt"];
    assert!(function.contains("java.lang.IllegalArgumentException"));
    assert!(!function.contains("java.lang.IllegalStateException"));
    let ty = prepared.resolve_type(&syn::parse_quote!(E)).unwrap();
    prepared.type_metadata_mut(&ty).unwrap().error_class =
        Some("java.lang.RuntimeException".into());
    let regenerated = generate(&prepared).unwrap();
    assert!(regenerated.kotlin["test/Functions.kt"].contains("java.lang.RuntimeException"));
    assert!(!regenerated.kotlin["test/Functions.kt"].contains("java.lang.IllegalArgumentException"));
}

#[test]
fn configured_function_names_are_validated_from_flat() {
    let error = JniGen::builder()
        .flat(flat("pub fn first()->i64{}pub fn second()->i64{}"))
        .set_package_prefix("test")
        .package(package!().fun(fun!(first)).fun(fun!(second)))
        .on_configure(|flat| {
            flat.function_mut("second")?.metadata[0].metadata.name = "first".into();
            Ok(())
        })
        .prepare()
        .err()
        .unwrap();
    assert!(error.contains("duplicate foreign function name"));
}

#[test]
fn completing_flat_again_preserves_prepared_enum_overrides() {
    let mut prepared = JniGen::builder()
        .flat(flat("pub enum E{A,B}pub fn f(x:E)->E{}"))
        .set_package_prefix("test")
        .package(
            package!()
                .class(enum_class!(E).variant_name("A", "Renamed"))
                .fun(fun!(f)),
        )
        .prepare()
        .unwrap();
    let before = generate(&prepared).unwrap();
    let guard_count = prepared.guards.len();
    data::resolve_declarations(&mut prepared).unwrap();
    let after = generate(&prepared).unwrap();
    assert_eq!(before.rust, after.rust);
    assert_eq!(before.kotlin, after.kotlin);
    assert_eq!(guard_count, prepared.guards.len());
    assert!(after.kotlin["test/E.kt"].contains("Renamed"));
}

#[test]
fn extending_prepared_flat_keeps_error_outputs_independent_and_existing_projections() {
    let source="pub type E=String;pub type F=String;pub fn code(e:&E)->i64{}pub fn message(f:&F)->String{}pub fn first()->Result<i64,E>{}pub fn second()->Result<i64,F>{}";
    let initial = JniGen::builder()
        .flat(flat(source))
        .set_package_prefix("test")
        .expand(expand_return!(E).field(fun!(code)))
        .package(package!().fun(fun!(first)))
        .prepare()
        .unwrap();
    let original = initial.function("first").unwrap().metadata[0]
        .call()
        .unwrap()
        .output
        .domain_error()
        .unwrap()
        .clone();
    let extended = JniGen::builder()
        .flat(initial)
        .set_package_prefix("test")
        .expand(expand_return!(F).field(fun!(message)))
        .package(package!().fun(fun!(second)))
        .prepare()
        .unwrap();
    let first = extended.function("first").unwrap().metadata[0]
        .call()
        .unwrap()
        .output
        .domain_error()
        .unwrap();
    let second = extended.function("second").unwrap().metadata[0]
        .call()
        .unwrap()
        .output
        .domain_error()
        .unwrap();
    assert_eq!(first.handler, original.handler);
    assert_ne!(first.handler, second.handler);
    let generated = generate(&extended).unwrap();
    assert!(generated.kotlin["test/EHandler.kt"].contains("Long"));
    assert!(generated.kotlin["test/FHandler.kt"].contains("String"));
}

#[test]
fn removing_exports_in_configuration_and_invalid_package_edits() {
    for source in ["pub fn f()->Result<i64,String>{}", "pub fn f()->Vec<i64>{}"] {
        let prepared = JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
            .package(package!().fun(fun!(f).callback_return()))
            .on_configure(|flat| {
                flat.function_mut("f")?.metadata.clear();
                Ok(())
            })
            .prepare()
            .unwrap();
        assert_eq!(prepared.functions.len(), 1);
        assert!(!generate(&prepared)
            .unwrap()
            .kotlin
            .contains_key("test/Functions.kt"));
    }
    let error = JniGen::builder()
        .flat(flat("pub fn f()->i64{}"))
        .set_package_prefix("test")
        .package(package!().fun(fun!(f)))
        .on_configure(|flat| {
            flat.metadata.package = "bad package".into();
            Ok(())
        })
        .prepare()
        .err()
        .unwrap();
    assert!(error.contains("package"));
}

#[test]
fn emission_rejects_placed_functions_with_missing_converters() {
    let mut prepared = JniGen::builder()
        .flat(flat("pub fn f()->i64{}"))
        .set_package_prefix("test")
        .package(package!().fun(fun!(f)))
        .prepare()
        .unwrap();
    prepared.function_mut("f").unwrap().metadata[0].state =
        prebindgen_declarations::BindingState::Configured(
            prebindgen_declarations::ConfiguredCall::from_declaration(
                prepared.function("f").unwrap(),
                fun!(f),
                None,
            )
            .unwrap(),
        );
    assert!(generate(&prepared).is_err());
}

#[test]
fn retained_callback_names_follow_source_types_and_prepared_placement() {
    let model = flat("pub type Original=String; pub fn first(cb: impl Fn(Original) + Send + Sync + 'static) {} pub fn second(cb: impl Fn(&Original)) {} pub fn empty(cb: impl Fn()) {}");
    let prepared = JniGen::builder()
        .flat(model)
        .set_package_prefix("example")
        .package(package!("values").class(ptr_class!(Original).name("Renamed")))
        .package(
            package!("calls")
                .fun(fun!(first))
                .fun(
                    fun!(second).expand_param(
                        "cb",
                        callback!(impl Fn(&Original))
                            .name("OriginalBorrowedCopy")
                            .expand_param(0, expand_return!(Original).field_self_cloned()),
                    ),
                )
                .fun(fun!(empty)),
        )
        .prepare()
        .unwrap();
    let output = generate(&prepared).unwrap();
    assert!(output.kotlin["example/values/OriginalCallback.kt"]
        .contains("arg0_0: example.values.Renamed"));
    assert!(output.kotlin["example/VoidCallback.kt"].contains("public fun run()"));
    assert!(
        output.kotlin["example/calls/Functions.kt"].contains("example.values.OriginalCallback,")
    );
    syn::parse_file(&output.rust).unwrap();
}

#[test]
fn callback_rejections_are_preparation_errors() {
    for (source, message) in [
        (
            "pub fn f(cb:impl Fn(Result<i64,String>)) {}",
            "requires sealed_class",
        ),
        ("pub fn f(cb:impl Fn(&mut i64)) {}", "mutable callback"),
    ] {
        let builder = JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test");
        let error = fail(builder.package(package!().fun(fun!(f))));
        assert!(error.contains(message), "{error}");
    }
    let error = fail(
        JniGen::builder()
            .flat(flat("pub fn f(cb:impl Fn()) {}"))
            .set_package_prefix("test")
            .package(package!().fun(fun!(f).expand_param("cb", expand_param!(i64).variant_self()))),
    );
    assert!(
        error.contains("input expansion type does not match occurrence"),
        "{error}"
    );
}

#[test]
fn callback_instance_signature_counts_receiver_slots() {
    for (count, accepted) in [(127, true), (128, false)] {
        let args = std::iter::repeat_n("i64", count)
            .collect::<Vec<_>>()
            .join(",");
        let source = format!("pub fn f(cb: impl Fn({args})) {{}}");
        let result = JniGen::builder()
            .flat(flat(&source))
            .set_package_prefix("test")
            .package(package!().fun(fun!(f)))
            .build();
        assert_eq!(result.is_ok(), accepted);
        if let Err(error) = result {
            assert!(error.contains("callback exceeds JVM parameter limit"));
        }
    }
}

#[test]
fn retained_callbacks_choose_frames_from_jni_arguments_and_return() {
    for (signature, method) in [
        ("()", "with_primitive_args"),
        ("(i64)", "with_primitive_args"),
        ("(&Record)", "with_primitive_args"),
        ("(Owner)", "with_primitive_args"),
        ("(i64, String)", "with_text_arg"),
        ("(&Labelled)", "with_text_arg"),
        ("(Option<String>, Option<String>)", "with_env"),
        ("(String, Vec<u8>)", "with_env"),
        ("(String) -> i64", "with_env_result"),
        ("(Vec<u8>)", "with_env"),
        ("(i128)", "with_env"),
        ("(Vec<Record>)", "with_env"),
        ("(i64) -> i64", "with_env_result"),
        ("() -> String", "with_env_result"),
    ] {
        let generated = JniGen::builder()
            .flat(flat(&format!(
                "pub type Owner=String; pub struct Record {{pub x:i64,pub y:i64}}
                 pub struct Labelled {{pub id:i64,pub label:Option<Box<String>>}}
                 pub fn register(cb:impl Fn{signature}) {{}}"
            )))
            .set_package_prefix("test")
            .package(
                package!()
                    .class(ptr_class!(Owner))
                    .class(data_class!(Record))
                    .class(data_class!(Labelled))
                    .fun(fun!(register)),
            )
            .build()
            .unwrap();
        assert!(
            generated.rust.contains(&format!(".{method}("))
                && (method != "with_text_arg"
                    || generated.rust.contains("CallbackText::new")
                        && !generated.rust.contains("::text_object(")),
            "{signature}"
        );
    }
}

#[test]
fn callback_signature_markers_distinguish_options_and_sequence_elements() {
    let source = "pub fn a(cb:impl Fn(i64)){} pub fn b(cb:impl Fn(Option<i64>)){} pub fn c(cb:impl Fn(Vec<i64>)){} pub fn d(cb:impl Fn(Vec<String>)){}";
    let output = JniGen::builder()
        .flat(flat(source))
        .set_package_prefix("test")
        .package(
            package!()
                .fun(fun!(a))
                .fun(fun!(b))
                .fun(fun!(c))
                .fun(fun!(d)),
        )
        .build()
        .unwrap();
    for name in [
        "i64Callback",
        "Optionali64Callback",
        "i64VecCallback",
        "StringVecCallback",
    ] {
        assert!(output.kotlin.contains_key(&format!("test/{name}.kt")));
    }
}
#[test]
fn callback_signature_limit_counts_handle_slots() {
    for (count, accepted) in [(126, true), (127, false)] {
        let scalars = std::iter::repeat_n("i64", count)
            .collect::<Vec<_>>()
            .join(",");
        let source = format!("pub type Handle=String; pub fn f(cb:impl Fn(Handle,{scalars})) {{}}");
        let result = JniGen::builder()
            .flat(flat(&source))
            .set_package_prefix("test")
            .package(package!().class(ptr_class!(Handle)).fun(fun!(f)))
            .build();
        assert_eq!(result.is_ok(), accepted);
    }
}

#[test]
fn callback_constructor_is_resolved_without_exporting_the_helper() {
    let source = "pub type Handler=String; pub fn make(cb:impl Fn(i64))->Handler{} pub fn use_handler(value:Handler){} pub fn pair(first:Handler,second:Handler){} pub fn unused(cb:impl Fn(Vec<Handler>)){}";
    let prepared = JniGen::builder()
        .flat(flat(source))
        .set_package_prefix("test")
        .expand(expand_param!(Handler).variant(fun!(make)))
        .package(
            package!()
                .class(ptr_class!(Handler))
                .fun(fun!(use_handler))
                .fun(fun!(pair)),
        )
        .prepare()
        .expect("callback-taking helpers must compose with input defaults");
    assert!(prepared.function("make").unwrap().metadata.is_empty());
    let generated = generate(&prepared).unwrap();
    assert!(generated.kotlin.contains_key("test/i64Callback.kt"));
    assert!(!generated.kotlin["test/Functions.kt"].contains("make("));
    syn::parse_file(&generated.rust).unwrap();
}

#[test]
fn callback_constructor_can_also_be_exported_and_selected_in_alternatives() {
    let prepared = JniGen::builder()
        .flat(flat("pub type Handler=String; pub fn make(cb:impl Fn(i64))->Handler{} pub fn use_handler(value:Handler){}"))
        .set_package_prefix("test")
        .package(package!().class(ptr_class!(Handler)).fun(fun!(make)).fun(
            fun!(use_handler).expand_param("value",expand_param!(Handler).variant(fun!(make)).variant_self()),
        ))
        .prepare()
        .expect("callback conversion must have a fresh occurrence in each constructor");
    let generated = generate(&prepared).unwrap();
    assert_eq!(
        generated
            .kotlin
            .keys()
            .filter(|p| p.ends_with("i64Callback.kt"))
            .count(),
        1
    );
    syn::parse_file(&generated.rust).unwrap();
}

#[test]
fn c_supports_callbacks_in_direct_and_constructor_parameters() {
    for constructor in [false, true] {
        let source = syn::parse_file("pub type Handler=String; pub fn make(cb:impl Fn(i64))->Handler{} pub fn use_handler(value:Handler){}").unwrap();
        let model = prebindgen_c::CBindings::parse(
            source
                .items
                .into_iter()
                .map(|item| (item, Default::default())),
        )
        .unwrap();
        let declaration = if constructor {
            prebindgen_c::fun!(use_handler).expand_param(
                "value",
                prebindgen_c::expand_param!(Handler).variant(prebindgen_c::fun!(make)),
            )
        } else {
            prebindgen_c::fun!(make)
        };
        let generated = prebindgen_c::Cbindgen::new(model)
            .opaque_ptr("handler", syn::parse_quote!(Handler))
            .function(declaration)
            .panic()
            .build()
            .unwrap();
        assert!(generated
            .header
            .contains("(*run)(void *context, int64_t arg0)"));
        syn::parse_file(&generated.rust).unwrap();
    }
}

#[test]
fn callback_constructor_rejects_a_selector_for_the_callable_itself() {
    let recipe: JniInputConfig = JniInputConfig::constructor(
        "make",
        [JniInputConfig::selector([
            JniInputConfig::Leaf(JniInputLeafOp::Value),
            JniInputConfig::Leaf(JniInputLeafOp::Value),
        ])],
    );
    let error = fail(JniGen::builder()
        .flat(flat("pub type Handler=String; pub fn make(cb:impl Fn(i64))->Handler{} pub fn use_handler(value:Handler){}"))
        .set_package_prefix("test")
        .package(package!().class(ptr_class!(Handler)).fun(fun!(use_handler).input("value", recipe))));
    assert!(
        error.contains("callback parameters only support leaf inputs"),
        "{error}"
    );
}

#[test]
fn wrapped_callable_source_types_are_rejected_before_callback_preparation() {
    for callback in ["Option<impl Fn(i64)>", "Vec<impl Fn(i64)>"] {
        for constructor in [false, true] {
            let source = syn::parse_file(&format!("pub type Handler=String; pub fn make(cb:{callback})->Handler{{}} pub fn use_handler(value:Handler){{}}" )).unwrap();
            let declaration = if constructor {
                fun!(use_handler).expand_param("value", expand_param!(Handler).variant(fun!(make)))
            } else {
                fun!(make)
            };
            let error = fail(
                JniGen::builder()
                    .items(
                        source
                            .items
                            .into_iter()
                            .map(|item| (item, Default::default())),
                    )
                    .set_package_prefix("test")
                    .package(package!().class(ptr_class!(Handler)).fun(declaration)),
            );
            assert!(error.contains("unsupported source type"), "{error}");
        }
    }
}

#[test]
fn callbacks_accept_handle_containing_sequence_arguments() {
    let generated = JniGen::builder()
        .flat(flat("pub type Handle=String; pub struct Row { pub handle:Handle, pub optional:Option<Handle>, pub label:String } pub fn owned(cb:impl Fn(Vec<Row>)){} pub fn borrowed(cb:impl Fn(&[Row])){} pub fn nested(cb:impl Fn(Option<Vec<Option<Row>>>)){} pub fn handles(cb:impl Fn(Vec<Handle>)){}"))
        .set_package_prefix("test")
        .package(package!("rows").class(ptr_class!(Handle)).class(data_class!(Row)))
        .package(package!().fun(fun!(owned)).fun(fun!(borrowed).expand_param("cb",callback!(impl Fn(&[Row]))
            .expand_param(0,expand_return!(Row).field_self_cloned())))
            .fun(fun!(nested)).fun(fun!(handles)))
        .build().unwrap();
    assert!(generated.kotlin["test/RowVecCallback.kt"]
        .contains("kotlin.collections.List<test.rows.Row>"));
    assert!(generated.kotlin["test/RowListCallback.kt"]
        .contains("kotlin.collections.List<test.rows.Row>"));
    assert!(generated.kotlin["test/OptionalOptionalRowVecCallback.kt"]
        .contains("kotlin.collections.List<test.rows.Row?>?"));
    assert!(generated.kotlin["test/HandleVecCallback.kt"]
        .contains("kotlin.collections.List<test.rows.Handle>"));
    syn::parse_file(&generated.rust).unwrap();
}

#[test]
fn callbacks_return_typed_values_and_keep_unit_interfaces() {
    let generated=JniGen::builder().flat(flat("pub fn unit(cb:impl Fn(i64)) {} pub fn number(cb:impl Fn(i64)->i64)->i64{} pub fn flag(cb:impl Fn(i64)->bool)->bool{} pub fn zero(cb:impl Fn()->String)->String{}"))
        .set_package_prefix("test").package(package!().fun(fun!(unit)).fun(fun!(number)).fun(fun!(flag)).fun(fun!(zero))).build().unwrap();
    assert!(generated.kotlin["test/i64Callback.kt"].contains("public fun run(arg0_0: Long)"));
    assert!(generated.kotlin["test/i64Toi64Callback.kt"].contains(": Long"));
    assert!(generated.kotlin["test/i64ToboolCallback.kt"].contains(": Boolean"));
    assert!(generated.kotlin["test/VoidToStringCallback.kt"].contains("run(): String\n"));
    assert!(generated.rust.contains("invoke_return"));
    syn::parse_file(&generated.rust).unwrap();
}
#[test]
fn callback_returns_reject_borrows_and_unrepresented_results_in_preparation() {
    for (source, message) in [
        ("pub fn f(cb:impl Fn(&i64)->&i64) {}", "must be owned"),
        (
            "pub fn f(cb:impl Fn()->Result<i64,String>) {}",
            "requires sealed_class",
        ),
    ] {
        let error = fail(
            JniGen::builder()
                .flat(flat(source))
                .set_package_prefix("test")
                .package(package!().fun(fun!(f))),
        );
        assert!(error.contains(message), "{error}");
    }
}

#[test]
fn trusted_c_callback_inputs_need_no_validation_error_policy() {
    let source = syn::parse_file("pub fn f(cb:impl Fn(i64)->i64)->i64{}").unwrap();
    let model = prebindgen_c::CBindings::parse(
        source
            .items
            .into_iter()
            .map(|item| (item, Default::default())),
    )
    .unwrap();
    let generated = prebindgen_c::Cbindgen::new(model)
        .function(prebindgen_c::fun!(f))
        .build()
        .unwrap();
    assert!(!generated.rust.contains("null callback function"));
}

#[test]
fn unnamed_error_handlers_are_independent_of_their_first_caller() {
    let source = "pub fn first()->Result<i64,()>{}pub fn second()->Result<i64,()>{}";
    let generate = |reverse| {
        let package = if reverse {
            package!().fun(fun!(second)).fun(fun!(first))
        } else {
            package!().fun(fun!(first)).fun(fun!(second))
        };
        JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
            .package(package)
            .build()
            .unwrap()
    };
    let original = generate(false);
    let reordered = generate(true);
    let (name, text) = original
        .kotlin
        .iter()
        .find(|(path, _)| path.starts_with("test/ErrorHandler_Unit_typed_"))
        .unwrap();
    assert_eq!(Some(text), reordered.kotlin.get(name));
    assert!(!original
        .kotlin
        .keys()
        .any(|path| path.contains("FirstError") || path.contains("SecondError")));
}

#[test]
fn generic_error_types_get_distinct_readable_handlers() {
    let generated = JniGen::builder()
        .flat(flat(
            "pub fn first()->Result<i64,Vec<i64>>{}pub fn second()->Result<i64,Vec<String>>{}",
        ))
        .set_package_prefix("test")
        .package(package!().fun(fun!(first)).fun(fun!(second)))
        .build()
        .unwrap();
    assert!(generated
        .kotlin
        .keys()
        .any(|name| name.starts_with("test/ErrorHandler_Vec_i64_typed_")));
    assert!(generated
        .kotlin
        .keys()
        .any(|name| name.starts_with("test/ErrorHandler_Vec_String_typed_")));
}

#[test]
fn default_record_outputs_follow_source_ownership_and_allow_copy_overrides() {
    let records="pub struct Handle {pub id:i64}pub struct Inner {pub handle:Handle}pub struct Bundle {pub inner:Inner,pub text:String,pub bytes:Vec<u8>,pub maybe:Option<Handle>}";
    let classes = || {
        package!()
            .class(data_class!(Bundle))
            .class(data_class!(Inner))
            .class(ptr_class!(Handle))
    };
    for returned in [
        "Bundle",
        "Option<Bundle>",
        "Vec<Bundle>",
        "Result<Bundle,i64>",
    ] {
        let source = format!("{records}pub fn make()->{returned}{{}}");
        let generated = JniGen::builder()
            .flat(flat(&source))
            .set_package_prefix("test")
            .package(classes().fun(fun!(make)))
            .build()
            .unwrap();
        assert!(
            !generated.rust.contains("Clone::clone"),
            "{returned}: {}",
            generated.rust
        );
    }
    let source = format!("{records}pub fn make()->Bundle{{}}");
    for local in [0, 1, 2] {
        let function = match local {
            1 => fun!(make).expand_return(expand_return!(Bundle).field_self_into()),
            2 => fun!(make).expand_return(expand_return!(Bundle).field_self()),
            _ => fun!(make),
        };
        let generated = JniGen::builder()
            .flat(flat(&source))
            .set_package_prefix("test")
            .expand(expand_return!(Bundle).field_self_cloned())
            .package(classes().fun(function))
            .build()
            .unwrap();
        assert_eq!(generated.rust.contains("Clone::clone"), local == 0);
    }
    let error = fail(
        JniGen::builder()
            .flat(flat(&source))
            .set_package_prefix("test")
            .package(classes().fun(
                fun!(make).expand_return(expand_return!(Bundle).field_self().field_self_into()),
            )),
    );
    assert!(error.contains("field_self_cloned()"));
    // Two views of optional references are observations, never two moves.
    let source =
        format!("{records}pub type Owner=String;pub fn maybe(owner:&Owner)->Option<&Bundle>{{}}");
    let view = crate::JniOutputConfig::Unary {
        operation: JniOutputUnary::Optional,
        child: Box::new(crate::JniOutputConfig::Branch {
            operation: JniOutputBranch::Record {
                mode: Some(prebindgen_declarations::ProjectionMode::Borrowed),
            },
            children: vec![crate::JniOutputConfig::Leaf(JniOutputLeafOp::Value); 4],
        }),
    };
    JniGen::builder()
        .flat(flat(&source))
        .set_package_prefix("test")
        .package(
            classes()
                .class(ptr_class!(Owner))
                .fun(fun!(maybe).output(crate::JniOutputConfig::combine([view.clone(), view]))),
        )
        .build()
        .unwrap();
}

#[test]
fn owned_buffer_identity_views_move_and_independent_copies_are_explicit() {
    for bytes in [false, true] {
        let ty = if bytes { "Vec<u8>" } else { "String" };
        let source = format!("pub fn make()->{ty}{{}}pub fn observe(value:&{ty})->usize{{}}");
        for copy in [false, true] {
            let expansion = match (bytes, copy) {
                (false, false) => expand_return!(String).field_self().field(fun!(observe)),
                (true, false) => expand_return!(Vec<u8>).field_self().field(fun!(observe)),
                (false, true) => expand_return!(String).field_self_cloned().field_self(),
                (true, true) => expand_return!(Vec<u8>).field_self_cloned().field_self(),
            };
            let c_expansion = match (bytes, copy) {
                (false, false) => prebindgen_c::expand_return!(String)
                    .field_self()
                    .field(prebindgen_c::fun!(observe)),
                (true, false) => prebindgen_c::expand_return!(Vec<u8>)
                    .field_self()
                    .field(prebindgen_c::fun!(observe)),
                (false, true) => prebindgen_c::expand_return!(String)
                    .field_self_cloned()
                    .field_self(),
                (true, true) => prebindgen_c::expand_return!(Vec<u8>)
                    .field_self_cloned()
                    .field_self(),
            };
            let jni = JniGen::builder()
                .flat(flat(&source))
                .set_package_prefix("test")
                .package(package!().fun(fun!(make).expand_return(expansion.clone())))
                .build()
                .unwrap();
            let c = prebindgen_c::Cbindgen::new(
                prebindgen_flat::Flat::parse(
                    syn::parse_file(&source)
                        .unwrap()
                        .items
                        .into_iter()
                        .map(|i| (i, Default::default())),
                )
                .unwrap(),
            )
            .function(prebindgen_c::fun!(make).expand_return(c_expansion))
            .panic()
            .build()
            .unwrap();
            // Independent JVM views need independent JVM objects, without an
            // intermediate Rust clone even for an explicit borrowing view.
            assert!(!jni.rust.contains("Clone::clone"), "JNI {ty}");
            assert_eq!(c.rust.contains("Clone::clone"), copy, "C {ty}");
            let declaration = c
                .header
                .lines()
                .find(|line| line.contains("_make("))
                .unwrap();
            assert!(declaration.contains("_owned_"), "{declaration}");
        }
        for mixed in [false, true] {
            let expansion = match (bytes, mixed) {
                (false, false) => expand_return!(String).field_self().field_self(),
                (true, false) => expand_return!(Vec<u8>).field_self().field_self(),
                (false, true) => expand_return!(String).field_self().field_self_into(),
                (true, true) => expand_return!(Vec<u8>).field_self().field_self_into(),
            };
            let c_expansion = match (bytes, mixed) {
                (false, false) => prebindgen_c::expand_return!(String)
                    .field_self()
                    .field_self(),
                (true, false) => prebindgen_c::expand_return!(Vec<u8>)
                    .field_self()
                    .field_self(),
                (false, true) => prebindgen_c::expand_return!(String)
                    .field_self()
                    .field_self_into(),
                (true, true) => prebindgen_c::expand_return!(Vec<u8>)
                    .field_self()
                    .field_self_into(),
            };
            let error = fail(
                JniGen::builder()
                    .flat(flat(&source))
                    .set_package_prefix("test")
                    .package(package!().fun(fun!(make).expand_return(expansion.clone()))),
            );
            assert!(error.contains("field_self_cloned()"), "{error}");
            let c = prebindgen_c::Cbindgen::new(
                prebindgen_flat::Flat::parse(
                    syn::parse_file(&source)
                        .unwrap()
                        .items
                        .into_iter()
                        .map(|i| (i, Default::default())),
                )
                .unwrap(),
            )
            .function(prebindgen_c::fun!(make).expand_return(c_expansion))
            .panic()
            .build()
            .err()
            .unwrap();
            assert!(c.contains("field_self_cloned()"), "{c}");
        }
        let source = format!(
            "pub fn make()->Option<{ty}>{{}}pub fn observe(value:&Option<{ty}>)->usize{{}}"
        );
        let expansion = if bytes {
            expand_return!(Option<Vec<u8>>)
                .field_self()
                .field(fun!(observe))
        } else {
            expand_return!(Option<String>)
                .field_self()
                .field(fun!(observe))
        };
        let c_expansion = if bytes {
            prebindgen_c::expand_return!(Option<Vec<u8>>)
                .field_self()
                .field(prebindgen_c::fun!(observe))
        } else {
            prebindgen_c::expand_return!(Option<String>)
                .field_self()
                .field(prebindgen_c::fun!(observe))
        };
        let jni = JniGen::builder()
            .flat(flat(&source))
            .set_package_prefix("test")
            .package(package!().fun(fun!(make).expand_return(expansion.clone())))
            .build()
            .unwrap();
        let c = prebindgen_c::Cbindgen::new(
            prebindgen_flat::Flat::parse(
                syn::parse_file(&source)
                    .unwrap()
                    .items
                    .into_iter()
                    .map(|i| (i, Default::default())),
            )
            .unwrap(),
        )
        .function(prebindgen_c::fun!(make).expand_return(c_expansion))
        .panic()
        .build()
        .unwrap();
        assert!(!jni.rust.contains("Clone::clone"));
        assert!(!c.rust.contains("Clone::clone"));
    }
}

#[test]
fn callback_return_handles_use_direct_locks_and_collections_keep_dynamic_locks() {
    for returned in ["Handle", "Option<Handle>", "Vec<Handle>"] {
        let source=format!("pub struct Handle {{pub n:i64}}pub fn call(callback:impl Fn()->{returned}+Send+Sync+'static)->i64{{}}");
        let generated = JniGen::builder()
            .flat(flat(&source))
            .set_package_prefix("test")
            .package(package!().class(ptr_class!(Handle)).fun(fun!(call)))
            .build()
            .unwrap();
        let wrapper = &generated.kotlin["test/Functions.kt"];
        if returned == "Vec<Handle>" {
            assert!(wrapper.contains("test.withInputHandleLocks("));
            assert!(wrapper.contains(".handles.orEmpty()"));
            assert!(!wrapper.contains("kotlin.Triple("));
        } else {
            assert!(wrapper.contains("test.withHandleLocks("));
            assert!(!wrapper.contains("listOfNotNull"), "{returned}: {wrapper}");
            assert!(!wrapper.contains("emptyList"), "{returned}: {wrapper}");
        }
    }
}

#[test]
fn buffer_outputs_prepare_jvm_objects_without_native_staging() {
    for ty in [
        "String",
        "Vec<u8>",
        "&'static str",
        "&'static String",
        "&'static [u8]",
        "&'static Vec<u8>",
    ] {
        for optional in [false, true] {
            let returned = if optional {
                format!("Option<Option<{ty}>>")
            } else {
                ty.into()
            };
            let generated = JniGen::builder()
                .flat(flat(&format!("pub fn make()->{returned}{{}}")))
                .set_package_prefix("test")
                .package(package!().fun(fun!(make)))
                .build()
                .unwrap();
            for staging in ["Clone::clone", ").to_string()", ").to_vec()"] {
                assert!(!generated.rust.contains(staging), "{returned}: {staging}");
            }
            // Ordinary small results must not gain a capacity JNI call.
            assert!(!generated.rust.contains("ensure_local_capacity"));
            syn::parse_file(&generated.rust).unwrap();
        }
    }
}

#[test]
fn wide_buffer_outputs_reserve_capacity_without_small_call_overhead() {
    for count in [1, 13, 14, 48] {
        let views = (0..count).fold(expand_return!(String), |views, _| views.field(fun!(view)));
        let generated = JniGen::builder()
            .flat(flat(
                "pub fn make()->String{}pub fn view(value:&String)->&str{}",
            ))
            .set_package_prefix("test")
            .package(package!().fun(fun!(make).expand_return(views)))
            .build()
            .unwrap();
        assert_eq!(generated.rust.contains("ensure_local_capacity"), count > 13);
        assert!(!generated.rust.contains("Clone::clone"));
        syn::parse_file(&generated.rust).unwrap();
    }
}

#[test]
fn reference_capacity_counts_row_carriers_and_domain_error_payloads() {
    for error in [false, true] {
        let source = if error {
            "pub type Owner=String;pub fn make()->Result<i64,Owner>{}pub fn text(owner:&Owner)->&str{}pub fn rows(owner:&Owner)->Vec<i64>{}"
        } else {
            "pub type Owner=String;pub fn make()->Owner{}pub fn text(owner:&Owner)->&str{}pub fn rows(owner:&Owner)->Vec<i64>{}"
        };
        let views = (0..14)
            .fold(expand_return!(Owner), |views, _| views.field(fun!(text)))
            .field(fun!(rows));
        let generated = JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
            .expand(views)
            .package(package!().fun(fun!(make)))
            .build()
            .unwrap();
        // Fourteen buffers + row array + packet, boxing class and temporary.
        assert!(
            generated.rust.contains("ensure_local_capacity(18"),
            "error={error}"
        );
    }
}

#[test]
fn primitive_before_buffer_fields_has_capacity_for_boxing_class_and_value() {
    for count in [13, 14] {
        let views = (0..count).fold(expand_return!(Owner).field(fun!(number)), |views, _| {
            views.field(fun!(text))
        });
        let generated = JniGen::builder()
            .flat(flat("pub type Owner=String;pub fn make()->Owner{}pub fn number(owner:&Owner)->i64{}pub fn text(owner:&Owner)->&str{}"))
            .set_package_prefix("test")
            .package(package!().fun(fun!(make).expand_return(views)))
            .build().unwrap();
        assert_eq!(
            generated.rust.contains("ensure_local_capacity"),
            count == 14
        );
    }
}

#[test]
fn bulk_expansions_share_target_layouts_and_local_overrides_replace_defaults() {
    let generated=JniGen::builder().flat(flat("#[repr(C)] pub struct Row {pub tag:i32,pub number:i64} pub fn bulk(value:Vec<Row>)->Vec<Row>{} pub fn plain(value:Row)->Row{}"))
        .set_package_prefix("test")
        .expand(expand_param!(Row).variant_self().bulk())
        .expand(expand_return!(Row).field_self_into().bulk())
        .package(package!().class(data_class!(Row)).fun(fun!(bulk)).fun(fun!(plain).expand_param("value",expand_param!(Row).variant_self()).expand_return(expand_return!(Row).field_self_into())))
        .build().unwrap();
    syn::parse_file(&generated.rust).unwrap();
    assert!(generated.rust.contains("offset_of!(__PbBulk_"));
    assert!(!generated.rust.contains("get_object_array_element"));
    assert!(!generated.rust.contains("new_object_array"));
    assert!(generated.kotlin["test/BulkLayouts.kt"].contains("JNINative.bulkLayouts()"));
    assert!(generated.kotlin["test/Functions.kt"].contains("List<test.Row>"));
    let native = &generated.kotlin["test/JNINative.kt"];
    let plain = native
        .lines()
        .find(|line| line.contains("call_plain_"))
        .unwrap();
    assert!(!plain.contains("ByteArray"), "{plain}");
    let bulk = native
        .lines()
        .find(|line| line.contains("call_bulk_"))
        .unwrap();
    assert!(bulk.contains("ByteArray"), "{bulk}");
}

#[test]
fn bulk_selector_and_empty_expansion_generate_valid_boundaries() {
    for source in [
        "pub fn identity(x:i64)->i64{} pub fn call(x:i64)->i64{}",
        "pub fn identity(){} pub fn call(){}",
    ] {
        let is_unit = source.contains("identity()");
        let mut builder = JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test");
        let call = if is_unit {
            fun!(call).output(JniOutputConfig::auto().bulk())
        } else {
            fun!(call)
                .expand_param(
                    "x",
                    expand_param!(i64)
                        .variant(fun!(identity))
                        .variant_self()
                        .no_split()
                        .bulk(),
                )
                .expand_return(expand_return!(i64).field_self().bulk())
        };
        builder = builder.package(package!().fun(call));
        let generated = builder.build().unwrap();
        syn::parse_file(&generated.rust).unwrap();
        assert!(generated.kotlin.contains_key("test/BulkRuntime.kt"));
    }
}

#[test]
fn bulk_rejects_callback_objects_and_conflicting_collection_delivery() {
    let callback = JniGen::builder()
        .set_package_prefix("test")
        .flat(flat("pub fn call(callback:impl Fn(i64)){}"))
        .package(package!().fun(fun!(call).expand_param("callback", JniInputConfig::auto().bulk())))
        .build()
        .err()
        .unwrap();
    assert!(callback.contains("callback"), "{callback}");
    let delivery = JniGen::builder()
        .set_package_prefix("test")
        .flat(flat("pub fn call()->Vec<i64>{}"))
        .package(
            package!().fun(
                fun!(call)
                    .expand_return(expand_return!(Vec<i64>).field_self().bulk())
                    .callback_return(),
            ),
        )
        .build()
        .err()
        .unwrap();
    assert!(
        delivery.contains("bulk cannot enclose callback delivery")
            && delivery.contains("callback element"),
        "{delivery}"
    );
}

#[test]
fn bulk_runtime_filename_is_reserved_for_all_class_kinds() {
    for class in [
        DeclJniClass::from(data_class!(Row).name("BulkRuntime")),
        DeclJniClass::from(ptr_class!(Row).name("BulkRuntime")),
        DeclJniClass::from(enum_class!(Kind).name("BulkRuntime")),
        DeclJniClass::from(callback!(impl Fn(i64)).name("BulkRuntime")),
    ] {
        let error = JniGen::builder()
            .flat(flat(
                "pub struct Row{pub number:i64} pub enum Kind{A,B} pub fn call(value:Row)->Row{} pub fn install(value:impl Fn(i64)){}",
            ))
            .set_package_prefix("test")
            .package(
                package!().class(class).fun(fun!(install)).fun(
                    fun!(call)
                        .expand_param("value", expand_param!(Row).variant_self().bulk())
                        .expand_return(expand_return!(Row).field_self_into().bulk()),
                ),
            )
            .build()
            .err()
            .unwrap();
        assert!(error.contains("reserved generated class name"), "{error}");
    }
}

#[test]
fn bulk_collections_require_the_same_single_value_elements_as_ordinary_collections() {
    for bulk in [false, true] {
        for input in [false, true] {
            let mut model=String::from("pub struct Row{pub number:i64,pub text:String} pub fn from(number:i64,text:String)->Row{} pub fn number(value:&Row)->i64{} pub fn text(value:&Row)->&str{}");
            model.push_str(if input {
                "pub fn call(value:Vec<Row>){}"
            } else {
                "pub fn call()->Vec<Row>{}"
            });
            let mut builder = JniGen::builder()
                .flat(flat(&model))
                .set_package_prefix("test");
            if input {
                let mut expansion = expand_param!(Row).variant(fun!(from));
                if bulk {
                    expansion = expansion.bulk();
                }
                builder = builder.expand(expansion);
            } else {
                let mut expansion = expand_return!(Row).field(fun!(number)).field(fun!(text));
                if bulk {
                    expansion = expansion.bulk();
                }
                builder = builder.expand(expansion);
            }
            let error = builder
                .package(package!().fun(fun!(call)))
                .build()
                .err()
                .unwrap();
            assert!(
                error.contains("declare a data class"),
                "bulk={bulk}, input={input}: {error}"
            );
        }
    }
}

#[test]
fn type_derived_bulk_runtime_names_are_also_reserved() {
    for (source, class) in [
        (
            "pub struct BulkRuntime{pub value:i64}",
            DeclJniClass::from(data_class!(BulkRuntime)),
        ),
        (
            "pub struct BulkRuntime{pub value:i64}",
            DeclJniClass::from(ptr_class!(BulkRuntime)),
        ),
        (
            "pub enum BulkRuntime{A,B}",
            DeclJniClass::from(enum_class!(BulkRuntime)),
        ),
    ] {
        let source = format!("{source} pub fn call(value:i64)->i64{{}}");
        let error = JniGen::builder()
            .flat(flat(&source))
            .set_package_prefix("test")
            .package(
                package!().class(class).fun(
                    fun!(call)
                        .expand_param("value", expand_param!(i64).variant_self().bulk())
                        .expand_return(expand_return!(i64).field_self().bulk()),
                ),
            )
            .build()
            .err()
            .unwrap();
        assert!(error.contains("reserved generated class name"), "{error}");
    }
}

fn bulk_result(model: &JniBindings, name: &str) -> bool {
    let output = test_export(model, name).ret.slot;
    output
        .output_outcomes()
        .success
        .boundary_wires()
        .any(|wire| matches!(wire.kind, JniWire::KBulkBytes { .. }))
}

#[test]
fn automatic_bulk_collections_pack_record_inputs_and_keep_direct_buffers_ordinary() {
    let source = "pub struct Row { pub x:i64, pub y:f64 } pub struct TextRow { pub n:i64, pub text:String } pub struct BytesRow { pub n:i64, pub bytes:Vec<u8> } pub type Handle=String; pub fn numbers()->Vec<i64>{} pub fn rows()->Vec<Row>{} pub fn optional()->Option<Vec<Row>>{} pub fn array()->[Row;2]{} pub fn single()->Row{} pub fn bytes()->Vec<u8>{} pub fn texts()->Vec<TextRow>{} pub fn payloads()->Vec<BytesRow>{} pub fn handles()->Vec<Handle>{} pub fn echo(value:Vec<Row>)->Vec<Row>{}";
    let model = JniGen::builder()
        .flat(flat(source))
        .set_package_prefix("test")
        .package(
            package!()
                .class(data_class!(Row))
                .class(data_class!(TextRow))
                .class(data_class!(BytesRow))
                .class(ptr_class!(Handle))
                .fun(fun!(numbers))
                .fun(fun!(rows))
                .fun(fun!(optional))
                .fun(fun!(array))
                .fun(fun!(single))
                .fun(fun!(bytes))
                .fun(fun!(texts))
                .fun(fun!(payloads))
                .fun(fun!(handles))
                .fun(fun!(echo)),
        )
        .prepare()
        .unwrap();
    for name in [
        "numbers", "rows", "optional", "array", "echo", "texts", "payloads", "handles",
    ] {
        assert!(bulk_result(&model, name), "{name}");
    }
    for name in ["single", "bytes"] {
        assert!(!bulk_result(&model, name), "{name}");
    }
    let input = model.function("echo").unwrap().input_conversions().unwrap()[0];
    assert!(matches!(
        input.input_node(),
        prebindgen_conversions::WireNode::Container {
            meta: JniInputWireContainer::BulkFrame,
            ..
        }
    ));
}

#[test]
fn bulk_record_inputs_reuse_one_snapshot_for_optional_text() {
    let source = "pub struct Row { pub x: i32, pub a: Option<String>, pub b: Option<String> }
                  pub struct Required { pub a: String, pub b: Option<String> }
                  pub fn take(values: Vec<Row>) {}
                  pub fn required(values: Vec<Required>) {}";
    let generated = JniGen::builder()
        .flat(flat(source))
        .set_package_prefix("test")
        .package(
            package!()
                .class(data_class!(Row))
                .class(data_class!(Required))
                .fun(fun!(take))
                .fun(fun!(required)),
        )
        .build()
        .unwrap();
    let functions = &generated.kotlin["test/Functions.kt"];
    let body = |name: &str| {
        functions
            .split(&format!("fun {name}("))
            .nth(1)
            .unwrap()
            .split("public fun")
            .next()
            .unwrap()
    };
    let take = body("take");
    assert_eq!(take.matches("values?.toList()").count(), 1);
    assert!(take.contains("BulkWriter.forRows("));
    assert_eq!(take.matches(".forEachIndexed").count(), 2);
    let (_, text) = take.split_once("_hasText) ").unwrap();
    assert_eq!(text.matches(".text(").count(), 2);
    assert_eq!(body("required").matches(".forEachIndexed").count(), 1);
}

#[test]
fn only_direct_borrowed_records_lease_writers_in_argument_order() {
    let source = "pub struct Row { pub key: i64, pub a: Option<String>, pub b: Option<String> }
                  pub struct Required { pub text: String }
                  pub fn pair(first: &[Row], second: &[Row]) {}
                  pub fn owned(rows: Vec<Row>) {}
                  pub fn required(rows: &[Required]) {}";
    let generated = JniGen::builder()
        .flat(flat(source))
        .set_package_prefix("test")
        .package(
            package!()
                .class(data_class!(Row))
                .class(data_class!(Required))
                .fun(fun!(pair))
                .fun(fun!(owned))
                .fun(fun!(required)),
        )
        .build()
        .unwrap();
    let functions = &generated.kotlin["test/Functions.kt"];
    assert_eq!(functions.matches("BulkWriter.borrowRows(").count(), 2);
    assert_eq!(functions.matches("BulkWriter.forRows(").count(), 2);
    assert_eq!(functions.matches(".toTypedArray()").count(), 2);
    let pair = functions
        .split_once("fun pair(")
        .unwrap()
        .1
        .split("public fun")
        .next()
        .unwrap();
    let mut rest = pair;
    for part in [
        "first?.toTypedArray()",
        "BulkWriter.borrowRows(",
        "try {",
        "second?.toTypedArray()",
        "BulkWriter.borrowRows(",
        "try {",
        "JNINative.call_",
        "finally { p1_w1_writer.release() }",
        "finally { p0_w1_writer.release() }",
    ] {
        rest = rest
            .split_once(part)
            .unwrap_or_else(|| panic!("missing {part} in {pair}"))
            .1;
    }
}

#[test]
fn boxed_record_fields_pack_only_direct_values() {
    use prebindgen_declarations::convert;

    let source = "pub struct Value { pub n: i64 }
                  pub fn make(n: i64) -> Value {}
                  pub fn read(v: &Value) -> i64 {}
                  pub struct Row { pub key: Box<i32>, pub text: Option<Box<String>> }
                  pub struct Converted { pub data: Option<Box<Value>> }
                  pub fn borrow(rows: &[Row]) {}
                  pub fn take(rows: Vec<Row>) {}
                  pub fn plain(rows: &[Row]) {}
                  pub fn converted(rows: &[Converted]) {}";
    let model = JniGen::builder()
        .flat(flat(source))
        .set_package_prefix("test")
        .convert(convert!(Value).input(fun!(make)).output(fun!(read)))
        .package(
            package!()
                .class(data_class!(Row))
                .class(data_class!(Converted))
                .fun(fun!(borrow))
                .fun(fun!(take))
                .fun(fun!(plain).expand_param("rows", expand_param!(Row).variant_self()))
                .fun(fun!(converted)),
        )
        .prepare()
        .unwrap();
    for name in ["borrow", "take", "plain", "converted"] {
        let input = model.function(name).unwrap().input_conversions().unwrap()[0];
        let wires = input.input_node().boundary_wires().collect::<Vec<_>>();
        if matches!(name, "borrow" | "take") {
            assert!(
                matches!(wires[0].kind, JniWire::KBulkBytes { .. }),
                "{name}"
            );
        } else {
            assert!(matches!(wires[0].kind, JniWire::KRowArray { .. }), "{name}");
        }
    }
    let generated = generate(&model).unwrap();
    // Only the borrowed packed slice can lend temporary rows. The owned
    // input must still build a Vec, and ordinary rows release local frames.
    assert_eq!(generated.rust.matches("InputFrame::read").count(), 1);
    assert_eq!(generated.rust.matches("InputBuffer::default").count(), 1);
    assert_eq!(generated.rust.matches("LocalFrame::new").count(), 2);
    assert_eq!(generated.rust.matches("drop(p0_w1_frame)").count(), 2);
}

#[test]
fn automatic_record_input_packing_respects_overrides_and_slot_limits() {
    use std::fmt::Write;

    let mut extra = String::new();
    for i in 0..127 {
        write!(extra, ", n{i}: i64").unwrap();
    }
    let source = format!(
        "pub struct Row {{ pub n:i64, pub label:Option<String> }}
        pub fn take(values:Vec<Row>){{}}
        pub fn plain(values:Vec<Row>){{}}
        pub fn wide(values:Vec<Row>{extra}){{}}"
    );
    let builder = || {
        JniGen::builder()
            .flat(flat(&source))
            .set_package_prefix("test")
            .package(
                package!()
                    .class(data_class!(Row))
                    .fun(fun!(take))
                    .fun(fun!(plain).expand_param("values", expand_param!(Row).variant_self()))
                    .fun(fun!(wide)),
            )
    };
    let packed = |model: &JniBindings, name: &str| {
        let input = model.function(name).unwrap().input_conversions().unwrap()[0];
        matches!(
            input.input_node(),
            prebindgen_conversions::WireNode::Container {
                meta: JniInputWireContainer::BulkFrame,
                ..
            }
        )
    };
    let model = builder().prepare().unwrap();
    assert!(packed(&model, "take"));
    assert!(!packed(&model, "plain"));
    assert!(!packed(&model, "wide"));
    generate(&model).unwrap();
    let ordinary_outputs = builder()
        .set_bulk_collection_outputs(false)
        .prepare()
        .unwrap();
    assert!(packed(&ordinary_outputs, "take"));
    assert!(!packed(&ordinary_outputs, "plain"));
    let explicit = builder()
        .expand(expand_param!(Row).variant_self())
        .prepare()
        .unwrap();
    assert!(!packed(&explicit, "take"));
}

#[test]
fn bulk_array_default_respects_project_type_and_local_transport_choices() {
    let source = "pub struct Row { pub x:i64 } pub fn rows()->Vec<Row>{} pub fn plain()->Vec<Row>{} pub fn explicit()->Vec<Row>{}";
    let base = || {
        JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
    };
    let functions = || {
        package!()
            .class(data_class!(Row))
            .fun(fun!(rows))
            .fun(fun!(plain).expand_return(expand_return!(Vec<Row>).field_self()))
            .fun(fun!(explicit).expand_return(expand_return!(Vec<Row>).field_self().bulk()))
    };
    let model = base().package(functions()).prepare().unwrap();
    assert!(bulk_result(&model, "rows"));
    assert!(!bulk_result(&model, "plain"));
    assert!(bulk_result(&model, "explicit"));
    let model = base()
        .set_bulk_collection_outputs(false)
        .package(functions())
        .prepare()
        .unwrap();
    assert!(!bulk_result(&model, "rows"));
    assert!(!bulk_result(&model, "plain"));
    assert!(bulk_result(&model, "explicit"));
    let model = base()
        .expand(expand_return!(Vec<Row>).field_self())
        .package(functions())
        .prepare()
        .unwrap();
    assert!(!bulk_result(&model, "rows"));
    assert!(bulk_result(&model, "explicit"));
}

#[test]
fn automatic_bulk_collections_preserve_fold_and_callback_local_overrides() {
    let generated=JniGen::builder().flat(flat("pub struct Row {pub x:i64} pub fn rows()->Vec<Row>{} pub fn only()->Vec<Row>{} pub fn receive(cb:impl Fn(Vec<Row>)){} pub fn receive_plain(cb:impl Fn(Vec<Row>)){}"))
        .set_package_prefix("test")
        .package(package!().class(data_class!(Row))
            .fun(fun!(rows).callback_return()).fun(fun!(only).callback_return_only())
            .fun(fun!(receive).expand_param("cb",callback!(impl Fn(Vec<Row>)).name("PackedRows")))
            .fun(fun!(receive_plain).expand_param("cb",callback!(impl Fn(Vec<Row>)).name("PlainRows")
                .expand_param(0,expand_return!(Vec<Row>).field_self()))))
        .build().unwrap();
    let kotlin = &generated.kotlin["test/Functions.kt"];
    assert!(kotlin.contains("rows("));
    assert!(kotlin.contains("rowsFold("));
    assert!(kotlin.contains("onlyFold("));
    assert!(!kotlin.contains("only("));
    assert!(kotlin.contains("fun run(raw0: ByteArray?)"));
    assert!(kotlin.contains("fun run(raw0: Array<Any?>?)"), "{kotlin}");
    assert!(kotlin.contains("SequenceCollector_rows_fold_"));
}

#[test]
fn automatic_bulk_uses_the_resolved_projection_instead_of_the_source_field_types() {
    let source="pub struct Row {pub x:i64} pub fn text(row:&Row)->String{} pub fn number(row:&Row)->i64{} pub fn rows()->Vec<Row>{}";
    let build = |projection: DeclJniExpandReturn| {
        JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
            .expand(projection)
            .package(package!().class(data_class!(Row)).fun(fun!(rows)))
            .prepare()
            .unwrap()
    };
    assert!(bulk_result(
        &build(expand_return!(Row).field(fun!(text))),
        "rows"
    ));
    assert!(bulk_result(
        &build(expand_return!(Row).field(fun!(number))),
        "rows"
    ));
    let local = JniGen::builder()
        .flat(flat(source))
        .set_package_prefix("test")
        .package(
            package!()
                .class(data_class!(Row))
                .fun(fun!(rows).expand_return(expand_return!(Row).field(fun!(text)))),
        )
        .prepare()
        .unwrap();
    assert!(bulk_result(&local, "rows"));
}

#[test]
fn automatic_bulk_canonicalizes_collection_spellings_and_preserves_explicit_defaults() {
    let source="pub struct Row {pub x:i64} pub fn first()->Vec<Row>{} pub fn second()->std::vec::Vec<crate::Row>{} pub fn borrowed()->&'static [Row]{}";
    let base = || {
        JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
    };
    let functions = || {
        package!()
            .class(data_class!(Row))
            .fun(fun!(first))
            .fun(fun!(second))
            .fun(fun!(borrowed))
    };
    let model = base().package(functions()).prepare().unwrap();
    for name in ["first", "second", "borrowed"] {
        assert!(bulk_result(&model, name), "{name}");
    }
    let model = base()
        .expand(expand_return!(std::vec::Vec<crate::Row>).field_self())
        .package(functions())
        .prepare()
        .unwrap();
    assert!(!bulk_result(&model, "first"));
    assert!(!bulk_result(&model, "second"));
    assert!(bulk_result(&model, "borrowed"));
}

#[test]
fn default_nested_numeric_outputs_share_one_frame() {
    let generated = JniGen::builder()
        .flat(flat("pub fn nested()->Vec<Vec<i64>>{}"))
        .set_package_prefix("test")
        .package(package!().fun(fun!(nested)))
        .build()
        .unwrap();
    assert_eq!(generated.rust.matches("byte_array_from_slice").count(), 1);
    assert_eq!(generated.rust.matches("bulk::Writer::new").count(), 1);
    assert!(!generated.rust.contains("set_object_array_element"));
    assert!(generated.kotlin["test/Functions.kt"].contains("List<kotlin.collections.List<Long>>"));
}

#[test]
fn expanded_result_uses_bulk_for_automatic_collection_without_packing_string_sibling() {
    let model=JniGen::builder()
        .flat(flat("pub struct Outer {pub rows:Vec<i64>,pub label:String} pub fn parts(value:Outer)->Outer{} pub fn make()->Outer{}"))
        .set_package_prefix("test")
        .package(package!().fun(fun!(make).expand_return(expand_return!(Outer).fields_into(fields!(parts)))))
        .prepare().unwrap();
    let plan = model.function("make").unwrap().output_conversion().unwrap();
    let fields = plan
        .output_outcomes()
        .success
        .boundary_wires()
        .collect::<Vec<_>>();
    assert_eq!(fields.len(), 2);
    assert!(matches!(fields[0].kind, JniWire::KBulkBytes { .. }));
    assert!(matches!(fields[1].kind, JniWire::KString { .. }));
}

#[test]
fn nested_ordinary_overrides_do_not_inherit_implicit_inner_bulk_defaults() {
    let source="pub fn nested()->Vec<Vec<i64>>{} pub fn numbers()->Vec<i64>{} pub fn plain()->Vec<Vec<i64>>{} pub fn receive(cb:impl Fn(Vec<Vec<i64>>,Vec<Vec<i64>>)){}";
    let functions = || {
        package!()
            .fun(fun!(nested))
            .fun(fun!(numbers))
            .fun(fun!(plain).expand_return(expand_return!(Vec<Vec<i64>>).field_self()))
            .fun(
                fun!(receive).expand_param(
                    "cb",
                    callback!(impl Fn(Vec<Vec<i64>>, Vec<Vec<i64>>))
                        .expand_param(0, expand_return!(Vec<Vec<i64>>).field_self()),
                ),
            )
    };
    let base = || {
        JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
    };
    let model = base().package(functions()).prepare().unwrap();
    assert!(bulk_result(&model, "nested"));
    assert!(bulk_result(&model, "numbers"));
    assert!(!bulk_result(&model, "plain"));
    let kotlin = generate(&model).unwrap().kotlin;
    assert!(kotlin["test/Functions.kt"].contains("fun run(raw0: Array<Any?>?, raw1: ByteArray?)"));
    let model = base()
        .expand(expand_return!(Vec<Vec<i64>>).field_self())
        .package(functions())
        .prepare()
        .unwrap();
    assert!(!bulk_result(&model, "nested"));
    assert!(bulk_result(&model, "numbers"));
}

#[test]
fn nested_folds_remain_available_and_primitive_array_types_do_not_change() {
    for only in [false, true] {
        let declaration = if only {
            fun!(rows).callback_return_only()
        } else {
            fun!(rows).callback_return()
        };
        let generated = JniGen::builder()
            .flat(flat("pub fn rows()->Vec<Vec<i64>>{}"))
            .set_package_prefix("test")
            .package(package!().fun(declaration))
            .build()
            .unwrap();
        assert!(generated.kotlin["test/Functions.kt"].contains("rowsFold("));
    }
    for (ty, kotlin, bulk) in [
        ("[i64;4]", "LongArray", false),
        ("[u8;16]", "ByteArray", false),
    ] {
        for enabled in [false, true] {
            let generated = JniGen::builder()
                .flat(flat(&format!("pub fn array()->{ty}{{}}")))
                .set_bulk_collection_outputs(enabled)
                .set_package_prefix("test")
                .package(package!().fun(fun!(array)))
                .build()
                .unwrap();
            assert!(generated.kotlin["test/Functions.kt"].contains(&format!(": {kotlin}")));
            assert_eq!(
                generated.rust.contains("bulk::Writer::new"),
                enabled && bulk
            );
        }
    }
}

#[test]
fn explicit_nested_outputs_have_no_hidden_bulk_frames_in_rows_or_callbacks() {
    let plain = JniGen::builder()
        .flat(flat("pub fn plain()->Vec<Vec<i64>>{}"))
        .set_package_prefix("test")
        .package(
            package!().fun(fun!(plain).expand_return(expand_return!(Vec<Vec<i64>>).field_self())),
        )
        .build()
        .unwrap();
    assert!(!plain.rust.contains("byte_array_from_slice"));
    assert!(!plain.rust.contains("bulk::Writer::new"));
    for (argument, tree) in [
        ("Vec<Vec<i64>>", expand_return!(Vec<Vec<i64>>).field_self()),
        ("&Vec<Vec<i64>>", expand_return!(Vec<Vec<i64>>).field_self()),
        ("&[Vec<i64>]", expand_return!(&[Vec<i64>]).field_self()),
    ] {
        let source = format!("pub fn receive(cb:impl Fn({argument})){{}}");
        let callback = syn::parse_str::<syn::Type>(&format!("impl Fn({argument})")).unwrap();
        let generated = JniGen::builder()
            .flat(flat(&source))
            .set_package_prefix("test")
            .package(package!().fun(fun!(receive).expand_param(
                "cb",
                crate::DeclJniCallback::new(callback).expand_param(0, tree),
            )))
            .build()
            .unwrap();
        assert!(
            !generated.rust.contains("byte_array_from_slice"),
            "{argument}"
        );
        assert!(!generated.rust.contains("bulk::Writer::new"), "{argument}");
    }
    let fallible = JniGen::builder()
        .flat(flat("pub fn rows()->Result<Vec<Vec<i64>>,()>{}"))
        .set_package_prefix("test")
        .package(
            package!().fun(fun!(rows).expand_return(expand_return!(Vec<Vec<i64>>).field_self())),
        )
        .build()
        .unwrap();
    assert!(!fallible.rust.contains("bulk::Writer::new"));
}

#[test]
fn resource_free_callback_folds_omit_cleanup_bookkeeping() {
    for ty in ["i64", "String", "Row", "Option<Vec<Option<Row>>>"] {
        let generated = JniGen::builder()
            .flat(flat(&format!("pub struct Row {{pub id:i64,pub text:String}}pub fn values()->Option<Vec<{ty}>>{{}}")))
            .set_package_prefix("test")
            .package(package!().class(data_class!(Row)).fun(fun!(values).callback_return_only()))
            .build().unwrap();
        let text = &generated.kotlin["test/Functions.kt"];
        for bookkeeping in [
            "__pb_pending",
            "__pb_processed",
            "__pb_discard",
            "CollectionOwners",
            "cleanup: Throwable",
        ] {
            assert!(!text.contains(bookkeeping), "{ty}: {text}");
        }
        assert!(text.contains("current = fold("));
    }
}

#[test]
fn fixed_handle_callback_rows_use_lexical_cleanup_without_a_journal() {
    let generated = JniGen::builder()
        .flat(flat("pub type Owner=String;pub struct Row {pub first:Option<Owner>,pub second:Owner}pub fn values()->Vec<Row>{}"))
        .set_package_prefix("test")
        .package(package!().class(ptr_class!(Owner)).class(data_class!(Row)).fun(fun!(values).callback_return_only()))
        .build().unwrap();
    let text = &generated.kotlin["test/Functions.kt"];
    assert!(!text.contains("__pb_pending"));
    assert!(!text.contains("CollectionOwners"));
    assert!(text.contains("owner.close()"));
    assert!(text.contains("__pb_discard(failure, __pb_processed)"));
    assert!(text.contains("current = fold("));
}

#[test]
fn nested_callback_rows_reuse_one_owner_journal() {
    for bulk in [false, true] {
        let mut declaration = fun!(values).callback_return_only();
        if bulk {
            declaration = declaration
                .expand_return(expand_return!(Vec<Option<Owner>>).field_self_into().bulk());
        }
        let generated = JniGen::builder()
            .flat(flat(
                "pub type Owner=String;pub fn values()->Option<Vec<Option<Vec<Option<Owner>>>>>{}",
            ))
            .set_package_prefix("test")
            .set_bulk_collection_outputs(false)
            .package(package!().class(ptr_class!(Owner)).fun(declaration))
            .build()
            .unwrap();
        let text = &generated.kotlin["test/Functions.kt"];
        assert_eq!(
            text.matches("= test.CollectionOwners()").count(),
            1,
            "{text}"
        );
        assert!(text.contains("__pb_foldOwners).own("), "{text}");
        assert!(text.contains("__pb_foldOwners!!.release()"));
        assert!(text.contains("__pb_foldOwners?.close(failure)"));
        assert!(!text.contains("__pb_pending"));
    }
}

#[test]
fn collection_output_owners_are_shared_without_row_cleanup_closures() {
    for bulk in [false, true] {
        let mut declaration = fun!(values);
        if bulk {
            declaration = declaration.expand_return(expand_return!(Owner).field_self_into().bulk());
        }
        let generated = JniGen::builder()
            .flat(flat(
                "pub type Owner=String;pub fn values()->Vec<Option<Vec<Option<Owner>>>>{}",
            ))
            .set_package_prefix("test")
            .set_bulk_collection_outputs(false)
            .package(package!().class(ptr_class!(Owner)).fun(declaration))
            .build()
            .unwrap();
        let text = &generated.kotlin["test/Functions.kt"];
        assert_eq!(
            text.matches("= test.CollectionOwners()").count(),
            1,
            "{text}"
        );
        assert!(text.contains(".own("));
        assert!(!text.contains("cleanups"));
        assert!(!text.contains("bulkActions"));
        assert!(!text.contains("MutableList<("));
    }
}

#[test]
fn resource_free_collection_outputs_have_no_cleanup_bookkeeping() {
    let generated = JniGen::builder()
        .flat(flat(
            "pub struct Row {pub number:i64,pub text:String}pub fn values()->Vec<Option<Row>>{}",
        ))
        .set_package_prefix("test")
        .set_bulk_collection_outputs(false)
        .package(package!().class(data_class!(Row)).fun(fun!(values)))
        .build()
        .unwrap();
    let text = &generated.kotlin["test/Functions.kt"];
    assert!(!text.contains("CollectionOwners"));
    assert!(!text.contains("cleanups"));
    assert!(!text.contains("cleanupError"));
    assert!(text.contains("kotlin.collections.ArrayList("));
}

#[test]
fn jni_collection_outputs_transfer_rows_without_native_commit_queues() {
    for callback in [false, true] {
        let function = if callback {
            fun!(values).callback_return_only()
        } else {
            fun!(values)
        };
        let generated = JniGen::builder()
            .flat(flat(
                "pub type Owner=String;pub fn values()->Vec<Option<Vec<Owner>>>{}",
            ))
            .set_package_prefix("test")
            .set_bulk_collection_outputs(false)
            .package(package!().class(ptr_class!(Owner)).fun(function))
            .build()
            .unwrap();
        assert!(!generated.rust.contains("_commits"), "{}", generated.rust);
        assert!(generated.rust.contains("OutputRows::new"));
        assert!(generated.rust.contains("complete_row"));
        syn::parse_file(&generated.rust).unwrap();
    }
    let generated = JniGen::builder()
        .flat(flat("pub fn values()->Vec<i64>{}"))
        .set_package_prefix("test")
        .set_bulk_collection_outputs(false)
        .package(package!().fun(fun!(values).callback_return()))
        .build()
        .unwrap();
    assert!(!generated.rust.contains("_commits"));
    assert!(!generated.rust.contains("OutputRows::new"));
}

#[test]
fn cleanup_helpers_share_resolved_shapes_across_functions_callbacks_and_nested_rows() {
    fn generate(reverse: bool) -> JniGen {
        let mut functions = vec![
            fun!(first),
            fun!(second),
            fun!(nested),
            fun!(callback),
            fun!(projected).expand_return(expand_return!(Row).field(fun!(row_owner))),
            fun!(swapped),
            fun!(bulk_first).expand_return(expand_return!(Row).field_self_into().bulk()),
            fun!(bulk_second).expand_return(expand_return!(Row).field_self_into().bulk()),
        ];
        if reverse {
            functions.reverse();
        }
        let mut package = package!()
            .class(ptr_class!(Owner))
            .class(ptr_class!(Other))
            .class(data_class!(Row))
            .class(data_class!(Swapped));
        for function in functions {
            package = package.fun(function);
        }
        JniGen::builder()
            .flat(flat(
                "
            pub type Owner=String; pub type Other=String;
            pub struct Row { pub owner:Owner, pub value:i64, pub other:Other }
            pub struct Swapped { pub other:Other, pub value:i64, pub owner:Owner }
            pub fn first()->Vec<Row>{} pub fn second()->Vec<Row>{}
            pub fn nested()->Vec<Option<Vec<Row>>>{}
            pub fn callback(callback:impl Fn(Vec<Row>)){}
            pub fn projected()->Vec<Row>{} pub fn row_owner(row:&Row)->&Owner{}
            pub fn swapped()->Vec<Swapped>{}
            pub fn bulk_first()->Vec<Row>{} pub fn bulk_second()->Vec<Row>{}
        ",
            ))
            .set_package_prefix("test")
            .expand(expand_return!(&Owner).field_self_cloned())
            .set_bulk_collection_outputs(false)
            .package(package)
            .build()
            .unwrap()
    }
    fn helpers(generated: &JniGen) -> BTreeMap<String, String> {
        use quote::ToTokens;
        syn::parse_file(&generated.rust)
            .unwrap()
            .items
            .into_iter()
            .filter_map(|item| {
                let syn::Item::Fn(function) = item else {
                    return None;
                };
                let name = function.sig.ident.to_string();
                name.starts_with("__pb_cleanup_")
                    .then(|| (name, function.to_token_stream().to_string()))
            })
            .collect()
    }
    let generated = generate(false);
    let definitions = helpers(&generated);
    // Original Row, swapped handle types, a local single-owner projection and
    // the enclosing optional nested-array row each have one object helper.
    assert_eq!(
        definitions
            .keys()
            .filter(|name| name.starts_with("__pb_cleanup_typed_"))
            .count(),
        4
    );
    assert_eq!(
        definitions
            .keys()
            .filter(|name| name.starts_with("__pb_cleanup_native_"))
            .count(),
        1
    );
    assert_eq!(definitions, helpers(&generate(true)));
}

#[test]
fn input_collections_and_callback_results_do_not_emit_output_cleanup_helpers() {
    let generated=JniGen::builder()
        .flat(flat("pub type Owner=String;pub fn consume(values:Vec<Owner>)->i64{}pub fn run(callback:impl Fn()->Vec<Owner>)->i64{}"))
        .set_package_prefix("test")
        .set_bulk_collection_outputs(false)
        .package(package!().class(ptr_class!(Owner)).fun(fun!(consume)).fun(fun!(run)))
        .build().unwrap();
    assert!(!generated.rust.contains("__pb_cleanup_"));
}

// A callback element is one boundary argument even when it expands into many
// Kotlin values or contains its own dynamic collection.
fn callback_element_is_bulk(model: &JniBindings, function: &str) -> bool {
    let output = test_export(model, function).ret.slot;
    let (_, element, delivery) =
        sequence::return_sequence(&output.output_outcomes().success).unwrap();
    assert!(matches!(delivery, JniOutputWireContainer::KCallbackRows));
    let fields = element.boundary_wires().collect::<Vec<_>>();
    matches!(fields.as_slice(), [wire] if matches!(wire.kind, JniWire::KBulkBytes { .. }))
}

#[test]
fn bulk_row_expansions_compose_with_additional_and_only_callback_delivery() {
    for only in [false, true] {
        for global in [false, true] {
            let mut builder = JniGen::builder()
                .flat(flat(
                    "pub struct Row {pub n:i64,pub text:String}pub fn rows()->Vec<Row>{}",
                ))
                .set_package_prefix("test")
                .set_bulk_collection_outputs(false);
            let expansion = expand_return!(Row).field_self_into().bulk();
            let mut function = if only {
                fun!(rows).callback_return_only()
            } else {
                fun!(rows).callback_return()
            };
            if global {
                builder = builder.expand(expansion);
            } else {
                function = function.expand_return(expansion);
            }
            let model = builder
                .package(package!().class(data_class!(Row)).fun(function))
                .prepare()
                .unwrap();
            assert!(callback_element_is_bulk(&model, "rows_fold"));
            if !only {
                assert!(bulk_result(&model, "rows"));
            }
            let generated = generate(&model).unwrap();
            assert!(generated.kotlin["test/Functions.kt"].contains("fold: (A, test.Row) -> A"));
            assert!(generated.kotlin["test/JNINative.kt"].contains("fun run(v0: ByteArray?)"));
            syn::parse_file(&generated.rust).unwrap();
        }
    }
}

#[test]
fn bulk_callback_batches_and_optional_elements_keep_their_scopes() {
    for (source, expansion, signature) in [
        (
            "pub struct Row {pub n:i64}pub fn batches()->Vec<Vec<Row>>{}",
            expand_return!(Vec<Row>).field_self_into().bulk(),
            "fold: (A, kotlin.collections.List<test.Row>) -> A",
        ),
        (
            "pub struct Row {pub n:i64}pub fn batches()->Option<Vec<Option<Vec<Row>>>>{}",
            expand_return!(Vec<Row>).field_self_into().bulk(),
            "fold: (A, kotlin.collections.List<test.Row>?) -> A",
        ),
        (
            "pub struct Row {pub n:i64}pub fn batches()->&'static [Row]{}",
            expand_return!(Row).field_self_cloned().bulk(),
            "fold: (A, test.Row) -> A",
        ),
    ] {
        let model = JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
            .package(
                package!().class(data_class!(Row)).fun(
                    fun!(batches)
                        .expand_return(expansion)
                        .callback_return_only(),
                ),
            )
            .prepare()
            .unwrap();
        assert!(callback_element_is_bulk(&model, "batches_fold"));
        let generated = generate(&model).unwrap();
        assert!(
            generated.kotlin["test/Functions.kt"].contains(signature),
            "{}",
            generated.kotlin["test/Functions.kt"]
        );
        syn::parse_file(&generated.rust).unwrap();
    }
}

#[test]
fn local_callback_output_overrides_replace_bulk_defaults_and_order_is_irrelevant() {
    let source = "pub struct Row {pub n:i64}pub fn packed()->Vec<Row>{}pub fn plain()->Vec<Row>{}";
    let build = |reverse| {
        let local = expand_return!(Row).field_self_into();
        let plain = if reverse {
            fun!(plain).expand_return(local).callback_return_only()
        } else {
            fun!(plain).callback_return_only().expand_return(local)
        };
        JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
            .set_bulk_collection_outputs(false)
            .expand(expand_return!(Row).field_self_into().bulk())
            .package(
                package!()
                    .class(data_class!(Row))
                    .fun(fun!(packed).callback_return())
                    .fun(plain),
            )
            .prepare()
            .unwrap()
    };
    let first = build(false);
    assert!(bulk_result(&first, "packed"));
    assert!(callback_element_is_bulk(&first, "packed_fold"));
    assert!(!callback_element_is_bulk(&first, "plain_fold"));
    let first = generate(&first).unwrap();
    let second = generate(&build(true)).unwrap();
    assert_eq!(first.rust, second.rust);
    assert_eq!(first.kotlin, second.kotlin);
}

#[test]
fn bulk_callback_elements_work_through_getters_and_consuming_field_expansions() {
    let model=JniGen::builder()
        .flat(flat("pub struct Row {pub n:i64,pub text:String}pub struct Batch {pub unused:i64}pub fn rows()->Vec<Row>{}pub fn batch()->Batch{}pub fn items(b:&Batch)->Vec<Row>{}pub fn parts(row:Row)->Row{}"))
        .set_package_prefix("test")
        .expand(expand_return!(Row).field_self_into().bulk())
        .package(package!().class(data_class!(Row))
            .fun(fun!(batch).expand_return(expand_return!(Batch).field(fun!(items))).callback_return())
            .fun(fun!(rows).callback_return_only().expand_return(expand_return!(Row).fields_into(crate::fields!(parts)).bulk())))
        .prepare().unwrap();
    assert!(bulk_result(&model, "batch"));
    assert!(callback_element_is_bulk(&model, "batch_fold"));
    assert!(callback_element_is_bulk(&model, "rows_fold"));
    let generated = generate(&model).unwrap();
    assert!(generated.kotlin["test/Functions.kt"].contains("fold: (A, Long, String) -> A"));
    syn::parse_file(&generated.rust).unwrap();
}

#[test]
fn whole_collection_bulk_defaults_cannot_enclose_callback_delivery() {
    let error = JniGen::builder()
        .flat(flat("pub struct Row {pub n:i64}pub fn rows()->Vec<Row>{}"))
        .set_package_prefix("test")
        .expand(expand_return!(Vec<Row>).field_self_into().bulk())
        .package(
            package!()
                .class(data_class!(Row))
                .fun(fun!(rows).callback_return_only()),
        )
        .build()
        .err()
        .unwrap();
    assert!(
        error.contains("bulk cannot enclose callback delivery"),
        "{error}"
    );
}

#[test]
fn resolved_callback_elements_can_keep_optional_presence_outside_a_bulk_frame() {
    use crate::operations::{JniOutput, JniOutputLeafOp, JniOutputUnary};

    use prebindgen_declarations::SequenceDelivery;
    let mut model = JniGen::builder()
        .flat(flat(
            "pub type Owner=String;pub fn rows()->Vec<Option<Vec<Owner>>>{}",
        ))
        .set_package_prefix("test")
        .package(
            package!()
                .class(ptr_class!(Owner))
                .fun(fun!(rows).callback_return_only()),
        )
        .prepare()
        .unwrap();
    // Preserve support for direct resolved trees as well as the public
    // declaration spelling, which normalizes this to Bulk(Optional(...)).
    let recipe = JniOutput::Unary {
        operation: JniOutputUnary::Sequence {
            delivery: SequenceDelivery::Callback,
            mode: None,
        },
        child: Box::new(JniOutput::Unary {
            operation: JniOutputUnary::Optional,
            child: Box::new(
                JniOutput::Unary {
                    operation: JniOutputUnary::Sequence {
                        delivery: SequenceDelivery::Value,
                        mode: None,
                    },
                    child: Box::new(JniOutput::Leaf(JniOutputLeafOp::Value)),
                }
                .bulk(),
            ),
        }),
    };
    let conversion =
        prebindgen_declarations::compile_output(&model, &JniCodec::raw(), "rows", &recipe, &())
            .unwrap();
    let (_, element, _) = sequence::return_sequence(&conversion.output_outcomes().success).unwrap();
    let fields = element.boundary_wires().collect::<Vec<_>>();
    // The optional uses a null frame, so presence stays outside its payload
    // without adding a separate discriminator argument.
    assert!(
        matches!(element, prebindgen_conversions::WireNode::Chain {meta:JniOutputWireChain::ROption { .. },child,..} if matches!(child.as_ref(),prebindgen_conversions::WireNode::Container {meta:JniOutputWireContainer::BulkFrame,..}))
    );
    assert_eq!(fields.len(), 1);
    assert_eq!(
        fields
            .iter()
            .filter(|w| matches!(w.kind, JniWire::KBulkBytes { .. }))
            .count(),
        1
    );
    model
        .function_mut("rows")
        .unwrap()
        .metadata
        .iter_mut()
        .find(|b| b.name == "rows_fold")
        .unwrap()
        .call_mut()
        .unwrap()
        .output = conversion;
    let generated = generate(&model).unwrap();
    assert!(generated.kotlin["test/Functions.kt"]
        .contains("fold: (A, kotlin.collections.List<test.Owner>?) -> A"));
    syn::parse_file(&generated.rust).unwrap();
}

#[test]
fn primitive_callback_rows_omit_local_frames_including_handle_and_enum_wires() {
    let generated=JniGen::builder()
        .flat(flat("pub enum Code {Zero,Seven} pub struct Row {pub flag:bool,pub byte:i8,pub unsigned_byte:u8,pub short:i16,pub unsigned_short:u16,pub number:i32,pub unsigned_number:u32,pub long:i64,pub unsigned_long:u64,pub signed_size:isize,pub size:usize,pub float:f32,pub double:f64,pub character:char,pub code:Code}pub fn rows()->Vec<Row>{}"))
        .set_package_prefix("test")
        .set_bulk_collection_outputs(false)
        .package(package!().class(data_class!(Row)).class(enum_class!(Code)).fun(fun!(rows).callback_return_only()))
        .build().unwrap();
    assert!(!generated.rust.contains("LocalFrame::new"));
    assert!(!generated.rust.contains("callback_frame"));
    assert!(generated.rust.contains("call_method_unchecked"));
    syn::parse_file(&generated.rust).unwrap();
    let generated=JniGen::builder()
        .flat(flat("pub type Owner=String;pub struct Row {pub first:Option<Owner>,pub second:Owner}pub fn rows()->Vec<Row>{}"))
        .set_package_prefix("test")
        .set_bulk_collection_outputs(false)
        .package(package!().class(ptr_class!(Owner)).class(data_class!(Row)).fun(fun!(rows).callback_return_only()))
        .build().unwrap();
    assert!(!generated.rust.contains("LocalFrame::new"));
    assert!(generated.rust.contains("call_method_unchecked"));
    assert!(!generated.rust.contains("callback_frame"));
    syn::parse_file(&generated.rust).unwrap();
}

#[test]
fn callback_rows_keep_local_frames_for_every_reference_encoding() {
    for ty in ["String", "Vec<u8>", "i128", "u128", "Vec<i64>", "Row"] {
        let generated = JniGen::builder()
            .flat(flat(&format!(
                "pub struct Row {{pub n:i64,pub text:Option<String>}}pub fn rows()->Vec<{ty}>{{}}"
            )))
            .set_package_prefix("test")
            .set_bulk_collection_outputs(false)
            .package(
                package!()
                    .class(data_class!(Row))
                    .fun(fun!(rows).callback_return_only()),
            )
            .build()
            .unwrap();
        syn::parse_file(&generated.rust).unwrap();
        assert!(generated.rust.contains("let ret_w0_callback_frame"), "{ty}");
        assert!(
            generated.rust.contains("drop(ret_w0_callback_frame)"),
            "{ty}"
        );
    }
    // A Rust primitive packed into a bulk frame is a ByteArray on this boundary.
    let generated = JniGen::builder()
        .flat(flat("pub fn rows()->Vec<i64>{}"))
        .set_package_prefix("test")
        .package(
            package!().fun(
                fun!(rows)
                    .callback_return_only()
                    .expand_return(expand_return!(i64).field_self_into().bulk()),
            ),
        )
        .build()
        .unwrap();
    syn::parse_file(&generated.rust).unwrap();
    assert!(generated.rust.contains("let ret_w0_callback_frame"));
    assert!(generated.rust.contains("drop(ret_w0_callback_frame)"));
}

#[test]
fn callback_capture_rows_share_jvm_shapes_without_boxing() {
    let generated=JniGen::builder().flat(flat("pub type Owner=String;pub fn signed()->Vec<i64>{}pub fn unsigned()->Vec<u64>{}pub fn owners()->Vec<Owner>{}"))
        .set_package_prefix("test")
        .package(package!().class(ptr_class!(Owner)).fun(fun!(signed).callback_return_only()).fun(fun!(unsigned).callback_return_only()).fun(fun!(owners).callback_return_only()))
        .build().unwrap();
    let native = &generated.kotlin["test/JNINative.kt"];
    assert_eq!(native.matches("internal class SequenceRow_").count(), 1);
    assert!(native.contains("(@JvmField val c0: Long)"));
    let text = &generated.kotlin["test/Functions.kt"];
    assert!(text.contains("(__pb_fold_row.c0).toULong()"), "{text}");
    assert!(text.contains("drop_Owner_") && text.contains("__pb_fold_row.c0"));
    assert!(!text.contains("__pb_rows.add(kotlin.arrayOf"));
    assert!(!text.contains("__pb_fold_row["));
    assert!(!text.contains("rawRow"));
    syn::parse_file(&generated.rust).unwrap();
}

#[test]
fn callback_capture_rows_use_all_jvm_carriers_and_keep_nested_cleanup() {
    let generated=JniGen::builder().flat(flat("pub type Owner=String;pub struct Row {pub b:bool,pub byte:i8,pub short:i16,pub number:i32,pub long:i64,pub float:f32,pub double:f64,pub text:Option<String>,pub bytes:Vec<u8>,pub wide:i128,pub owner:Option<Owner>}pub fn rows()->Option<Vec<Row>>{} pub fn bulk()->Vec<Row>{}pub fn nested()->Vec<Vec<i64>>{}"))
        .set_package_prefix("test").set_bulk_collection_outputs(false)
        .package(package!().class(ptr_class!(Owner)).class(data_class!(Row)).fun(fun!(rows).callback_return_only()).fun(fun!(nested).callback_return_only()).fun(fun!(bulk).callback_return_only().expand_return(expand_return!(Row).field_self_into().bulk())))
        .build().unwrap();
    let native = &generated.kotlin["test/JNINative.kt"];
    let records = native
        .lines()
        .filter(|line| line.contains("internal class SequenceRow_"))
        .collect::<Vec<_>>()
        .join("\n");
    for ty in [
        "Boolean",
        "Byte",
        "Short",
        "Int",
        "Long",
        "Float",
        "Double",
        "String?",
        "ByteArray?",
        "Array<Any?>?",
    ] {
        assert!(records.contains(&format!(": {ty}")), "{ty}: {records}");
    }
    assert_eq!(native.matches("internal class SequenceRow_").count(), 4);
    let text = &generated.kotlin["test/Functions.kt"];
    assert!(!text.contains("__pb_fold_row["));
    assert!(text.contains("__pb_discard(failure, __pb_processed)"));
    assert!(text.contains("for (__pb_rowIndex in 0 until __pb_rows.size)"));
    syn::parse_file(&generated.rust).unwrap();
}

#[test]
fn typed_output_remapping_preserves_nullable_and_longer_cast_types() {
    let wire = prebindgen_conversions::Wire {
        name: syn::parse_quote!(value),
        kind: JniWire::scalar(Primitive::I64),
    };
    let mut output = KotlinOutput {
        delivered: vec![
            "row[0] as Long".into(),
            "row[0] as Long?".into(),
            "row[0] as Long ?".into(),
            "row[0] as LongExtra".into(),
            "(row[0] as Long).toULong()".into(),
            "row[0] as Long\nval other = 0".into(),
        ],
        ..Default::default()
    };
    returns::remap(&mut output, "row", &[&wire], 0, &["column[index]".into()]);
    assert_eq!(
        output.delivered,
        [
            "column[index]",
            "column[index] as Long?",
            "column[index] as Long ?",
            "column[index] as LongExtra",
            "(column[index]).toULong()",
            "column[index]\nval other = 0"
        ]
    );
}

#[test]
fn ordinary_output_rows_share_capture_classes_and_use_unboxed_constructors() {
    let generated=JniGen::builder()
        .flat(flat("pub type Owner=String;pub fn signed()->Vec<i64>{}pub fn unsigned()->Vec<u64>{}pub fn owners()->Vec<Owner>{}pub fn fold()->Vec<i64>{}pub fn callback(cb:impl Fn(Vec<i64>)){}"))
        .set_package_prefix("test").set_bulk_collection_outputs(false)
        .package(package!().class(ptr_class!(Owner)).fun(fun!(signed)).fun(fun!(unsigned)).fun(fun!(owners)).fun(fun!(fold).callback_return_only()).fun(fun!(callback)))
        .build().unwrap();
    let native = &generated.kotlin["test/JNINative.kt"];
    assert_eq!(native.matches("internal class SequenceRow_").count(), 1);
    assert_eq!(
        generated.proguard_rules(),
        "-keep class test.JNINative { *; }\n-keep class test.JNINative$SequenceRow_* { *; }\n-keep class test.JNINative$SequenceSink_* { *; }\n-keep class test.JNINative$SequenceCollector_* { *; }\n-keep interface test.JNINative$SequenceCapacity { *; }\n"
    );
    assert_eq!(generated.rust.matches("static __pb_row_type_").count(), 1);
    assert!(native.contains("::class.java"));
    assert!(generated.rust.contains(".construct("));
    assert!(!generated.rust.contains("handle_object"));
    assert!(!generated.rust.contains("valueOf"));
    assert!(!generated.rust.contains("LocalFrame::new"));
    let text = &generated.kotlin["test/Functions.kt"];
    assert!(text.contains(".c0).toULong()"));
    assert!(generated.rust.contains("OutputRows::new_objects"));
    assert!(generated.rust.contains("get_field_unchecked"));
    syn::parse_file(&generated.rust).unwrap();
}

#[test]
fn ordinary_output_rows_respect_jvm_constructor_slot_limit() {
    for (longs, ints, typed) in [
        (127, 0, true),
        (127, 1, false),
        (128, 0, false),
        (126, 2, true),
    ] {
        let fields = (0..longs)
            .map(|i| (format!("n{i}"), Primitive::I64))
            .chain((0..ints).map(|i| (format!("x{i}"), Primitive::I32)))
            .map(|(name, primitive)| prebindgen_conversions::Wire {
                name: syn::parse_str(&name).unwrap(),
                kind: JniWire::scalar(primitive),
            })
            .collect::<Vec<_>>();
        let values = fields
            .iter()
            .map(|w| {
                let name = &w.name;
                (name.clone(), quote!(#name))
            })
            .collect::<Vec<_>>();
        let element = prebindgen_conversions::WireNode::Leaf(fields);
        let output = sequence::output(
            syn::parse_quote!(rows),
            syn::parse_quote!(length),
            syn::parse_quote!(index),
            &element,
            &values,
            &BTreeMap::new(),
        )
        .unwrap();
        assert!(if typed {
            matches!(output.metadata, JniOutputWireContainer::KListClassRows)
        } else {
            matches!(output.metadata, JniOutputWireContainer::KListArrayRows)
        });
        assert_eq!(output.store.to_string().contains("construct"), typed);
        assert_eq!(output.store.to_string().contains("valueOf"), !typed);
    }
}

#[test]
fn legacy_buffered_schema_keeps_array_decoder_and_input_only_skips_registration() {
    let node = prebindgen_conversions::WireNode::Container {
        wires: vec![prebindgen_conversions::Wire {
            name: syn::parse_quote!(rows),
            kind: JniWire::KRowArray {
                condition: "true".into(),
                null_niche_available: true,
            },
        }],
        child: Box::new(prebindgen_conversions::WireNode::Leaf(vec![
            prebindgen_conversions::Wire {
                name: syn::parse_quote!(value),
                kind: JniWire::scalar(Primitive::I64),
            },
        ])),
        meta: JniOutputWireContainer::KListArrayRows,
    };
    let context = KotlinContext {
        harness: naming::DEFAULT_HARNESS,
        package: "test",
        source_types: &BTreeMap::new(),
        bulk: false,
        result: "packet",
        failure: "failure",
        cleanup_failure: None,
        output_prefix: "result_",
    };
    let output = kotlin::output_kotlin_scoped(&node, &context, None).unwrap();
    assert!(output.materialize.contains("as kotlin.Array<*>"));
    assert!(output.materialize.contains("_row[0] as Long"));
    assert!(!output.materialize.contains("SequenceRow_"));
    let generated = JniGen::builder()
        .flat(flat("pub fn input(values:Vec<i64>)->i64{}"))
        .set_package_prefix("test")
        .package(package!().fun(fun!(input)))
        .build()
        .unwrap();
    assert!(generated.proguard_rules().is_empty());
    assert!(!generated.rust.contains("OutputRowType"));
    assert!(!generated.kotlin["test/JNINative.kt"].contains("init_OutputRows_"));
}

#[test]
fn callback_collectors_reserve_once_before_rows_without_changing_row_signatures() {
    let generated = JniGen::builder()
        .flat(flat("pub fn rows()->Vec<i64>{}"))
        .set_package_prefix("test")
        .set_bulk_collection_outputs(false)
        .package(package!().fun(fun!(rows).callback_return_only()))
        .build()
        .unwrap();
    let native = &generated.kotlin["test/JNINative.kt"];
    assert!(native.contains("interface SequenceCapacity { fun reserve(capacity: Int) }"));
    assert!(native.contains(": SequenceCapacity { fun run(v0: Long)"));
    assert!(native.contains("rows.ensureCapacity(capacity)"));
    assert!(native.contains("override fun run(v0: Long) { rows.add("));
    assert!(!native.contains("capacity: Int, v0"));
    let text = &generated.kotlin["test/Functions.kt"];
    assert!(text.contains("val __pb_rows = __pb_sink.rows"));
    assert!(!text.contains("ArrayList<"));
    let row = prebindgen_conversions::WireNode::Leaf(vec![prebindgen_conversions::Wire {
        name: syn::parse_quote!(value),
        kind: JniWire::scalar(Primitive::I64),
    }]);
    let transport = sequence_callback::transport(
        syn::parse_quote!(rows),
        syn::parse_quote!(length),
        &row,
        &[(syn::parse_quote!(value), quote!(value))],
    )
    .unwrap();
    assert!(transport.begin.to_string().contains("if length >= 64"));
    assert!(transport.begin.to_string().contains("reserve"));
    assert!(!transport.store.to_string().contains("reserve"));
    assert!(!transport.store.to_string().contains("length"));
    assert!(transport
        .begin
        .to_string()
        .contains("__PB_SEQUENCE_CAPACITY"));
    assert!(!transport.begin.to_string().contains(r#""reserve""#));
    assert_eq!(generated.rust.matches(r#""reserve""#).count(), 1);
    syn::parse_file(&generated.rust).unwrap();
}

#[test]
fn bulk_only_collections_need_no_collector_keep_rules() {
    let generated = JniGen::builder()
        .flat(flat("pub fn rows()->Vec<i64>{}"))
        .set_package_prefix("test")
        .package(package!().fun(fun!(rows)))
        .build()
        .unwrap();
    assert!(!generated.proguard_rules().contains("SequenceSink_"));
    assert!(!generated.proguard_rules().contains("SequenceCollector_"));
    assert!(!generated.proguard_rules().contains("SequenceCapacity"));
    assert!(!generated.rust.contains("__PB_SEQUENCE_CAPACITY"));
    assert!(!generated.kotlin["test/JNINative.kt"].contains("SequenceCapacity"));
}

#[test]
fn collector_capacity_registration_is_shared_and_follows_the_library_loader() {
    let generated = JniGen::builder()
        .flat(flat(
            "pub fn rows()->Vec<i64>{}pub fn text()->Vec<String>{}",
        ))
        .set_package_prefix("test")
        .set_jni_native_init("System.loadLibrary(\"example\")")
        .package(
            package!()
                .fun(fun!(rows).callback_return_only())
                .fun(fun!(text).callback_return_only()),
        )
        .build()
        .unwrap();
    let native = &generated.kotlin["test/JNINative.kt"];
    assert_eq!(
        native
            .matches("internal interface SequenceCapacity ")
            .count(),
        1
    );
    assert_eq!(native.matches("init { init_SequenceCapacity_").count(), 1);
    assert_eq!(
        generated
            .rust
            .matches("static __PB_SEQUENCE_CAPACITY")
            .count(),
        1
    );
    assert!(
        native.find("System.loadLibrary").unwrap()
            < native.find("init { init_SequenceCapacity_").unwrap()
    );
    assert!(generated
        .proguard_rules()
        .contains("JNINative$SequenceCapacity"));
}

#[test]
fn kotlin_identifiers_only_escape_keywords_and_nonidentifier_characters() {
    for name in ["packetId", "_packet2", "type", "数据", "é", "n١"] {
        assert_eq!(kotlin_identifier(name), name);
    }
    for name in [
        "when",
        "value",
        "field",
        "get",
        "set",
        "suspend",
        "context",
        "constructor",
        "init",
        "class",
        "in",
        "fun",
        "x\u{301}",
        "value-name",
        "2nd",
        "a²",
        "Ⅷ",
    ] {
        assert_eq!(kotlin_identifier(name), format!("`{name}`"));
    }
}

#[test]
fn required_inputs_are_nonnull_and_options_preserve_nullable_containers() {
    let source = "pub type Handle=String; pub enum Choice { A,B } pub fn required(h:&Handle,text:&str,bytes:&[u8],wide:i128,choice:Choice,callback:impl Fn()->String)->i64{} pub fn optional(h:Option<&Handle>,text:Option<&str>,bytes:Option<&[u8]>,wide:Option<i128>,choice:Option<Choice>)->i64{} pub fn rows(input:Vec<Handle>)->i64{} pub fn maybe_rows(input:Option<Vec<Handle>>)->i64{}";
    for bulk in [false, true] {
        let mut rows = fun!(rows);
        let mut maybe_rows = fun!(maybe_rows);
        if bulk {
            rows = rows.expand_param("input", expand_param!(Vec<Handle>).variant_self().bulk());
            maybe_rows = maybe_rows.expand_param(
                "input",
                expand_param!(Option<Vec<Handle>>).variant_self().bulk(),
            );
        }
        let g = JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
            .package(
                package!()
                    .class(ptr_class!(Handle))
                    .class(enum_class!(Choice))
                    .fun(fun!(required))
                    .fun(fun!(optional))
                    .fun(rows)
                    .fun(maybe_rows),
            )
            .build()
            .unwrap();
        let functions = &g.kotlin["test/Functions.kt"];
        let required = functions
            .lines()
            .find(|l| l.starts_with("public fun required("))
            .unwrap();
        for ty in [
            "h: test.Handle,",
            "text: String,",
            "bytes: ByteArray,",
            "wide: java.math.BigInteger,",
            "choice: test.Choice,",
            "callback: test.VoidToStringCallback,",
        ] {
            assert!(required.contains(ty), "{required}");
        }
        let optional = functions
            .lines()
            .find(|l| l.starts_with("public fun optional("))
            .unwrap();
        for ty in [
            "h: test.Handle?",
            "text: String?",
            "bytes: ByteArray?",
            "wide: java.math.BigInteger?",
            "choice: test.Choice?",
        ] {
            assert!(optional.contains(ty), "{optional}");
        }
        assert!(functions.contains("input: kotlin.collections.List<test.Handle>,"));
        assert!(functions.contains("input: kotlin.collections.List<test.Handle>?,"));
        assert!(!functions.contains("List<test.Handle?>"));
        assert!(g.kotlin["test/VoidToStringCallback.kt"].contains("run(): String\n"));
    }
}

#[test]
fn selector_reference_slots_are_nullable_for_plain_and_bulk_inputs() {
    let source="pub type Handle=String;pub enum Choice{A,B}pub struct Value{pub text:String}pub fn from_fields(text:String,bytes:Vec<u8>,wide:i128,choice:Choice,h:&Handle)->Value{}pub fn choose(value:Value)->i64{}";
    for bulk in [false, true] {
        let expansion = expand_param!(Value)
            .variant_self()
            .variant(fun!(from_fields));
        let expansion = if bulk { expansion.bulk() } else { expansion };
        let g = JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
            .package(
                package!()
                    .class(ptr_class!(Handle))
                    .class(enum_class!(Choice))
                    .class(data_class!(Value))
                    .fun(fun!(choose).expand_param("value", expansion)),
            )
            .build()
            .unwrap();
        let signature = g.kotlin["test/Functions.kt"]
            .lines()
            .find(|l| l.starts_with("public fun choose("))
            .unwrap();
        for ty in [
            "valueVariant0: test.Value?",
            "valueVariant1Text: String?",
            "valueVariant1Bytes: ByteArray?",
            "valueVariant1Wide: java.math.BigInteger?",
            "valueVariant1Choice: test.Choice?",
            "valueVariant1H: test.Handle?",
        ] {
            assert!(signature.contains(ty), "{signature}");
        }
    }
}

#[test]
fn kotlin_preflight_is_required_and_uses_retained_handles() {
    let generated = JniGen::builder()
        .flat(flat("pub struct A{pub n:i64}pub struct B{pub n:i64}pub fn call(read:&A,write:&mut A,other:&B){}"))
        .set_package_prefix("test")
        .package(package!().class(ptr_class!(A)).class(ptr_class!(B)).fun(fun!(call)))
        .build().unwrap();
    let kotlin = &generated.kotlin["test/Functions.kt"];
    assert!(!generated.rust.contains("__prebindgen_input_aliases"));
    assert!(kotlin.contains("conflicting input aliases"));
    assert!(kotlin.contains("__pb_handle0?.raw ?: 0L"));
    assert!(kotlin.contains("__pb_handle1?.raw ?: 0L"));
    assert!(!kotlin.contains("read.raw"));
}

#[test]
fn raw_borrowed_leaf_composes_with_declared_inputs_using_wire_access() {
    let mut model = JniGen::builder()
        .flat(flat(
            "pub struct A{pub n:i64}pub fn call(first:&mut A,second:&A){}",
        ))
        .set_package_prefix("test")
        .package(package!().class(ptr_class!(A)).fun(fun!(call)))
        .prepare()
        .unwrap();
    let ty = model.function("call").unwrap().params[0].ty.ty.clone();
    let plan = JniCodec::raw()
        .input_leaf(prebindgen_declarations::InputLeaf::new(
            &model,
            &ty,
            &(),
            syn::parse_quote!(raw_wire),
            syn::parse_quote!(raw_value),
            &Default::default(),
        ))
        .unwrap();
    bindings::set_input(&mut model, "call", "first", plan.into()).unwrap();
    let generated = generate(&model).unwrap();
    assert!(generated
        .kotlin
        .values()
        .any(|code| code.contains("withHandleLocks")));
}

#[test]
fn callback_results_and_arguments_omit_all_native_alias_history() {
    for bulk in [false, true] {
        let rows = JniInputConfig::Unary {
            operation: JniInputUnary::Sequence,
            child: Box::new(JniInputConfig::Branch {
                operation: JniInputBranch::Record,
                children: vec![JniInputConfig::Leaf(JniInputLeafOp::Value); 2],
            }),
        };
        let rows = if bulk { rows.bulk() } else { rows };
        let generated = JniGen::builder()
            .flat(flat("pub struct A{pub n:i64}pub struct B{pub n:i64}pub struct Row{pub a:A,pub b:B}pub fn call(values:Vec<Row>,cb:impl Fn()->Vec<Row>){}"))
            .set_package_prefix("test")
            .package(package!().class(ptr_class!(A)).class(ptr_class!(B)).class(data_class!(Row))
                .fun(fun!(call).expand_param("values", rows.clone())
                    .expand_param("cb", callback!(impl Fn() -> Vec<Row>).expand_return(rows))))
            .build().unwrap();
        for history in [
            "__prebindgen_input_aliases",
            "DynamicInputs",
            "FixedInputs",
            "SharedInputs",
            "conflicting input aliases",
        ] {
            assert!(!generated.rust.contains(history), "{history}");
        }
        let kotlin = &generated.kotlin["test/Functions.kt"];
        assert!(kotlin.matches("prepareInputHandles(").count() >= 2);
        assert!(kotlin.contains("callbackReturnWire"));
    }
}

#[test]
fn callback_results_defer_ownership_tracking_through_ordinary_result_trees() {
    let source="pub type Handle=String; pub struct Reply{pub first:Handle,pub optional:Option<Handle>,pub marker:char,pub last:Handle} pub fn fixed(cb:impl Fn()->Reply){} pub fn rows(cb:impl Fn()->Vec<Reply>){}pub fn nested(cb:impl Fn()->Vec<Vec<Reply>>){}";
    for (function, returned, deferred) in [
        (
            "fixed",
            JniInputConfig::Branch {
                operation: JniInputBranch::Record,
                children: vec![JniInputConfig::Leaf(JniInputLeafOp::Value); 4],
            },
            true,
        ),
        (
            "rows",
            JniInputConfig::Unary {
                operation: JniInputUnary::Sequence,
                child: Box::new(JniInputConfig::Branch {
                    operation: JniInputBranch::Record,
                    children: vec![JniInputConfig::Leaf(JniInputLeafOp::Value); 4],
                }),
            },
            true,
        ),
        (
            "nested",
            JniInputConfig::Unary {
                operation: JniInputUnary::Sequence,
                child: Box::new(JniInputConfig::Unary {
                    operation: JniInputUnary::Sequence,
                    child: Box::new(JniInputConfig::Branch {
                        operation: JniInputBranch::Record,
                        children: vec![JniInputConfig::Leaf(JniInputLeafOp::Value); 4],
                    }),
                }),
            },
            true,
        ),
    ] {
        let ty = if function == "fixed" {
            syn::parse_quote!(impl Fn() -> Reply)
        } else if function == "rows" {
            syn::parse_quote!(impl Fn() -> Vec<Reply>)
        } else {
            syn::parse_quote!(impl Fn() -> Vec<Vec<Reply>>)
        };
        let callback = crate::DeclJniCallback::new(ty).expand_return(returned);
        let generated = JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
            .package(
                package!()
                    .class(ptr_class!(Handle))
                    .class(data_class!(Reply))
                    .fun(
                        crate::DeclJniFunction::new(syn::parse_str(function).unwrap())
                            .expand_param("cb", callback),
                    ),
            )
            .build()
            .unwrap();
        let syntax = syn::parse_file(&generated.rust).unwrap();
        assert_eq!(
            generated.rust.contains("CallbackReturnCleanup::new"),
            function == "fixed"
        );
        assert_eq!(
            generated.rust.contains("callback_return_decoded.is_err()"),
            deferred && function != "fixed"
        );
        assert_eq!(
            generated.rust.contains("callback_return_owners.check()?"),
            !deferred
        );
        assert_eq!(generated.rust.contains("_ownership_row"), !deferred);
        assert!(!syntax.items.is_empty());
    }
}

#[test]
fn ordinary_callback_with_a_packed_child_uses_failure_only_cleanup() {
    let returned = JniInputConfig::Unary {
        operation: JniInputUnary::Sequence,
        child: Box::new(JniInputConfig::Branch {
            operation: JniInputBranch::Record,
            children: vec![
                JniInputConfig::Leaf(JniInputLeafOp::Value),
                JniInputConfig::Unary {
                    operation: JniInputUnary::Sequence,
                    child: Box::new(JniInputConfig::Branch {
                        operation: JniInputBranch::Record,
                        children: vec![JniInputConfig::Leaf(JniInputLeafOp::Value); 4],
                    }),
                }
                .bulk(),
            ],
        }),
    };
    let generated = JniGen::builder()
        .flat(flat("pub type Handle=String;pub struct Reply{pub first:Handle,pub optional:Option<Handle>,pub marker:char,pub last:Handle}pub struct Batch{pub first:Handle,pub packed:Vec<Reply>}pub fn mixed(cb:impl Fn()->Vec<Batch>){}"))
        .set_package_prefix("test")
        .package(package!().class(ptr_class!(Handle)).class(data_class!(Reply)).class(data_class!(Batch))
            .fun(fun!(mixed).expand_param("cb",callback!(impl Fn()->Vec<Batch>).expand_return(returned))))
        .build().unwrap();
    syn::parse_file(&generated.rust).unwrap();
    assert!(!generated.rust.contains("callback_return_owners.check()?"));
    assert!(!generated.rust.contains("_ownership_row"));
    assert!(generated.rust.contains("callback_return_decoded.is_err()"));
    assert!(!generated.rust.contains("cached_bytes"));
}

#[test]
fn data_class_collection_fields_reuse_logical_types_and_check_recursion() {
    let generated = JniGen::builder()
        .flat(flat("pub type Handle=String;pub enum Kind{A,B}pub struct Row{pub handle:Handle}pub struct Batch{pub rows:Vec<Option<Vec<Row>>>,pub bytes:Vec<u8>,pub nested_bytes:Vec<Vec<u8>>,pub kinds:Vec<Kind>,pub numbers:Vec<u64>}"))
        .set_package_prefix("test")
        .package(package!().class(ptr_class!(Handle)).class(enum_class!(Kind)).class(data_class!(Row)).class(data_class!(Batch)))
        .build().unwrap();
    let kotlin = &generated.kotlin["test/Batch.kt"];
    assert!(kotlin.contains("rows: kotlin.collections.List<kotlin.collections.List<test.Row>?>"));
    assert!(kotlin.contains("bytes: kotlin.ByteArray"));
    assert!(kotlin.contains("nested_bytes: kotlin.collections.List<kotlin.ByteArray>"));
    assert!(kotlin.contains("kinds: kotlin.collections.List<test.Kind>"));
    assert!(kotlin.contains("numbers: kotlin.collections.List<kotlin.ULong>"));
    for (source, reason) in [
        (
            "pub struct Node{pub children:Vec<Node>}",
            "recursive data class",
        ),
        (
            "pub struct Node{pub children:Vec<&i64>}",
            "cannot be references",
        ),
        (
            "pub struct Node{pub children:Vec<Option<Option<i64>>>}",
            "nested Option",
        ),
    ] {
        let error = JniGen::builder()
            .flat(flat(source))
            .set_package_prefix("test")
            .package(package!().class(data_class!(Node)))
            .build()
            .err()
            .unwrap();
        assert!(error.contains(reason), "{error}");
    }
}

#[test]
fn mixed_callback_rows_reject_multi_argument_constructor_alternatives() {
    let returned = JniInputConfig::Unary {
        operation: JniInputUnary::Sequence,
        child: Box::new(JniInputConfig::Branch {
            operation: JniInputBranch::Record,
            children: vec![
                JniInputConfig::Branch {
                    operation: JniInputBranch::Selector,
                    children: vec![
                        JniInputConfig::Leaf(JniInputLeafOp::Value),
                        JniInputConfig::Leaf(JniInputLeafOp::Value),
                    ],
                },
                JniInputConfig::Unary {
                    operation: JniInputUnary::Sequence,
                    child: Box::new(JniInputConfig::Branch {
                        operation: JniInputBranch::Record,
                        children: vec![JniInputConfig::Leaf(JniInputLeafOp::Value); 2],
                    }),
                }
                .bulk(),
            ],
        }),
    };
    let error = JniGen::builder()
        .flat(flat("pub type Handle=String;pub struct Row{pub h:Handle,pub tag:i64}pub struct Batch{pub first:Handle,pub packed:Vec<Row>}pub fn mixed(cb:impl Fn()->Vec<Batch>){}"))
        .set_package_prefix("test")
        .package(package!().class(ptr_class!(Handle)).class(data_class!(Row)).class(data_class!(Batch))
            .fun(fun!(mixed).expand_param("cb", callback!(impl Fn()->Vec<Batch>).expand_return(returned))))
        .build().err().unwrap();
    assert!(
        error.contains("data-class input") || error.contains("exactly one"),
        "{error}"
    );
}

#[test]
fn named_output_chains_keep_name_validation_in_both_codec_policies() {
    use crate::operations::{JniOutput, JniOutputLeafOp, JniOutputUnary};

    let model = flat("pub fn value()->i64{}");
    for codec in [JniCodec::raw(), JniCodec::declared()] {
        for name in ["", "1bad", "bad-name", "line\nbreak"] {
            let recipe = JniOutput::Unary {
                operation: JniOutputUnary::Named { name: name.into() },
                child: Box::new(JniOutput::Leaf(JniOutputLeafOp::Value)),
            };
            assert!(
                prebindgen_declarations::compile_output(&model, &codec, "value", &recipe, &())
                    .is_err(),
                "accepted {name:?}"
            );
        }
        assert!(codec.output_named("count").is_ok());
    }
}

#[test]
fn inactive_record_fields_keep_intrinsic_nullability_contracts() {
    for selected in [false, true] {
        let record = expand_param!(Row).variant_record(param_fields!().field(
            "text",
            expand_param!(Option<String>).variant(fun!(required_text)),
        ));
        let mapping = if selected {
            record.variant(fun!(empty_row))
        } else {
            record
        };
        let error = JniGen::builder()
            .flat(flat("pub struct Row { pub text:Option<String> } pub fn required_text(text:String)->Option<String>{} pub fn empty_row()->Row{} pub fn take_row(row:Row){}"))
            .set_package_prefix("test")
            .package(package!().class(data_class!(Row))
                .fun(fun!(take_row).expand_param("row", mapping)))
            .build().err().expect("nullable source property must not feed a required conversion");
        assert!(
            error.contains("Kotlin property") && error.contains("String?"),
            "{error}"
        );
    }
}

#[test]
fn resolved_callback_owns_its_conversions_and_cleanup_policy() {
    use crate::operations::JniInput;

    use crate::{DeclJniCallback, JniSourceResolver};
    use prebindgen_declarations::{BindingState, ResolvedSlot};
    let mut source =
        flat("pub fn scoped(cb:impl Fn(i64)->i64){} pub fn owned(cb:impl Fn(i64)->i64){}");
    source.metadata.package = "example".into();
    let _resolver = JniSourceResolver::new(&mut source, vec![], vec![], vec![]).unwrap();
    let declarations = vec![
        fun!(scoped),
        fun!(owned).expand_param(
            "cb",
            DeclJniCallback::new(syn::parse_quote!(impl Fn(i64) -> i64))
                .expand_param(0, crate::JniOutputConfig::value()),
        ),
    ];
    for declaration in declarations {
        bindings::install(&mut source, declaration, None).unwrap();
    }
    let mut resolved = crate::resolve(source).unwrap();
    for (name, scoped) in [("scoped", true), ("owned", false)] {
        let BindingState::Resolved(prebindgen_declarations::ResolvedCall { inputs, .. }) =
            &resolved.function(name).unwrap().metadata[0].state
        else {
            panic!("not resolved")
        };
        let ResolvedSlot::Tree(JniInput::Arrow {
            operation,
            domain,
            codomain,
        }) = &inputs[0]
        else {
            panic!("expected arrow")
        };
        let _ = operation;
        let (ownership, _) = domain.argument_nodes().unwrap()[0]
            .callback_argument_parts()
            .unwrap();
        assert_eq!(
            ownership == prebindgen_declarations::CallbackArgumentOwnership::Scoped,
            scoped
        );
        assert_eq!(domain.argument_nodes().unwrap().len(), 1);
        assert!(matches!(codomain.as_ref(), JniInput::Leaf(_)));
    }
    JniCodec::declared()
        .compile_declarations(&mut resolved, &())
        .unwrap();
    bindings::compile_with(&mut resolved, &JniCodec::declared(), &()).unwrap();
    for name in ["scoped", "owned"] {
        assert_eq!(
            resolved
                .function(name)
                .unwrap()
                .input_conversions()
                .unwrap()
                .len(),
            1
        );
    }
}

fn callback_output_recipe(
    model: &mut JniBindings,
    resolver: &JniSourceResolver,
    codec: &JniCodec,
    declaration: DeclJniFunction,
) -> JniOutput {
    let name = declaration.name.clone();
    bindings::install(model, declaration, None).unwrap();
    bindings::resolve_with(model, resolver, codec, &()).unwrap();
    let prebindgen_declarations::BindingState::Resolved(call) = &model
        .function(&name)
        .unwrap()
        .metadata
        .last()
        .unwrap()
        .state
    else {
        panic!("expected resolved callback")
    };
    let prebindgen_declarations::ResolvedSlot::Tree(tree) = &call.output else {
        panic!("expected recipe")
    };
    tree.clone()
}
#[test]
fn callback_variant_selects_delivery_before_wires_exist() {
    use crate::operations::{JniOutput, JniOutputUnary};
    use crate::JniSourceResolver;
    use prebindgen_declarations::SequenceDelivery;

    let mut flat = flat("pub fn f()->Option<Vec<i64>>{}");
    let defaults = JniSourceResolver::new(&mut flat, vec![], vec![], vec![]).unwrap();
    let tree = callback_output_recipe(
        &mut flat,
        &defaults,
        &JniCodec::raw(),
        fun!(f).callback_return_only(),
    );
    assert_eq!(flat.functions.len(), 1);
    assert_eq!(flat.function("f").unwrap().metadata.len(), 1);
    let JniOutput::Unary {
        operation: JniOutputUnary::Optional,
        child,
    } = tree
    else {
        panic!("missing callback description")
    };
    assert!(matches!(
        *child,
        JniOutput::Unary {
            operation: JniOutputUnary::Sequence {
                delivery: SequenceDelivery::Callback,
                ..
            },
            ..
        }
    ));
}
#[test]
fn callback_delivery_is_selected_before_bulk_promotion() {
    use crate::operations::{JniOutput, JniOutputUnary};
    use crate::JniSourceResolver;
    use prebindgen_declarations::SequenceDelivery;

    let mut flat = flat("pub fn values()->Option<Vec<i64>>{}");
    let defaults = JniSourceResolver::new(
        &mut flat,
        vec![],
        vec![expand_return!(i64).field_self().bulk().into()],
        vec![],
    )
    .unwrap();
    let ty = flat.function("values").unwrap().ret.ty.clone();
    let ordinary = defaults
        .resolve_output(
            &flat,
            &JniCodec::raw(),
            &ty,
            &crate::JniOutputConfig::auto(),
            &(),
        )
        .unwrap();
    assert!(matches!(
        ordinary,
        JniOutput::Unary {
            operation: JniOutputUnary::Bulk,
            child: _
        }
    ));
    let callback = callback_output_recipe(
        &mut flat,
        &defaults,
        &JniCodec::raw(),
        fun!(values).callback_return_only(),
    );
    let JniOutput::Unary {
        operation: JniOutputUnary::Optional,
        child,
    } = callback
    else {
        panic!("callback presence moved into a whole-collection bulk frame")
    };
    assert!(
        matches!(*child,JniOutput::Unary { operation: JniOutputUnary::Sequence { delivery: SequenceDelivery::Callback, .. }, child: element, .. } if matches!(*element,JniOutput::Unary { operation: JniOutputUnary::Bulk, child: _ }))
    );
}
#[test]
fn callback_return_preserves_defaults_for_the_full_reference_type() {
    use crate::{JniOutputLeafOp, JniSourceResolver};
    let mut model = flat("pub fn values()->&Vec<i64>{}");
    let defaults = JniSourceResolver::new(
        &mut model,
        vec![],
        vec![expand_return!(&Vec<i64>)
            .view(JniOutputConfig::Leaf(JniOutputLeafOp::Discard))
            .into()],
        vec![],
    )
    .unwrap();
    let codec = JniCodec::raw();
    bindings::install(&mut model, fun!(values).callback_return_only(), None).unwrap();
    let error = bindings::resolve_with(&mut model, &defaults, &codec, &()).unwrap_err();
    assert!(
        error.contains("requires exactly one outer sequence"),
        "{error}"
    );
}

use prebindgen_conversions::FunctionConversions as _;

#[test]
fn stage_transitions_need_only_the_configured_flat() {
    let configured = JniGen::builder()
        .flat(flat("pub fn send(value:i64)->Result<i64,i64>{}"))
        .set_package_prefix("test")
        .package(package!().fun(fun!(send)))
        .configure()
        .unwrap();
    assert!(generate(&configured).is_err());
    let resolved = crate::resolve(configured).unwrap();
    assert!(matches!(
        resolved.function("send").unwrap().metadata[0].state,
        prebindgen_declarations::BindingState::Resolved(_)
    ));
    let prepared = crate::compile(resolved).unwrap();
    assert!(generate(&prepared)
        .unwrap()
        .kotlin
        .contains_key("test/i64Handler.kt"));
    assert_eq!(prepared.functions.len(), 1);
}

#[test]
fn input_only_reconfiguration_preserves_mapped_and_custom_error_outputs() {
    for custom in [false, true] {
        let mut prepared=JniGen::builder()
            .flat(flat("pub type Failure=String;pub fn message(e:&Failure)->String{}pub fn send(value:i64)->Result<i64,Failure>{}"))
            .set_package_prefix("test")
            .package(package!().fun(fun!(send).on_error(fun!(message))))
            .prepare().unwrap();
        if custom {
            let output = prepared.function("send").unwrap().metadata[0]
                .call()
                .unwrap()
                .output
                .domain_error()
                .unwrap()
                .output()
                .clone()
                .packet_only();
            bind_error_output(&mut prepared, "send", output).unwrap();
        }
        let previous = prepared.function("send").unwrap().metadata[0]
            .call()
            .unwrap()
            .output
            .domain_error()
            .unwrap()
            .clone();
        let prepared = JniGen::builder()
            .flat(prepared)
            .set_package_prefix("test")
            .package(
                package!().fun(fun!(send).expand_param("value", expand_param!(i64).variant_self())),
            )
            .prepare()
            .unwrap();
        let current = prepared.function("send").unwrap().metadata[0]
            .call()
            .unwrap()
            .output
            .domain_error()
            .unwrap();
        assert_eq!(previous.handler, current.handler);
        let generated = generate(&prepared).unwrap();
        assert!(generated.kotlin["test/Functions.kt"].contains(&current.handler));
    }
}

#[test]
fn callback_exports_preserve_native_inputs_without_cloning_source_functions() {
    for only in [false, true] {
        let mut prepared = JniGen::builder()
            .flat(flat("pub fn rows(count:i64)->Vec<i64>{}"))
            .set_package_prefix("test")
            .package(package!().fun(fun!(rows)))
            .prepare()
            .unwrap();
        let input = JniCodec::raw()
            .input_leaf(InputLeaf::new(
                &prepared,
                &syn::parse_quote!(i64),
                &(),
                syn::parse_quote!(native_count),
                syn::parse_quote!(native_value),
                &Default::default(),
            ))
            .unwrap();
        bindings::set_input(&mut prepared, "rows", "count", input.into()).unwrap();
        let declaration = if only {
            fun!(rows).callback_return_only()
        } else {
            fun!(rows).callback_return()
        };
        let prepared = JniGen::builder()
            .flat(prepared)
            .set_package_prefix("test")
            .package(
                package!().fun(declaration.expand_return(expand_return!(Vec<i64>).field_self())),
            )
            .prepare()
            .unwrap();
        assert_eq!(prepared.functions.len(), 1);
        assert_eq!(
            prepared.function("rows").unwrap().metadata.len(),
            if only { 1 } else { 2 }
        );
        for binding in &prepared.function("rows").unwrap().metadata {
            let view = binding
                .prepared(prepared.function("rows").unwrap())
                .unwrap();
            assert!(std::ptr::eq(
                view.path,
                &prepared.function("rows").unwrap().path
            ));
            assert_eq!(
                prebindgen_conversions::boundary_wires(view.input_nodes().unwrap())
                    .next()
                    .unwrap()
                    .name,
                "native_count"
            );
        }
        generate(&prepared).unwrap();
    }
}

#[test]
fn callback_native_labels_do_not_claim_other_source_function_names() {
    let prepared = JniGen::builder()
        .flat(flat("pub fn rows()->Vec<i64>{}pub fn rows_fold()->i64{}"))
        .set_package_prefix("test")
        .package(
            package!()
                .fun(fun!(rows).callback_return_only())
                .fun(fun!(rows_fold).name("other")),
        )
        .prepare()
        .unwrap();
    assert_eq!(prepared.functions.len(), 2);
    let names = bindings::views(&prepared)
        .unwrap()
        .into_iter()
        .map(|f| f.name.to_string())
        .collect::<BTreeSet<_>>();
    assert_eq!(names.len(), 2);
    let generated = generate(&prepared).unwrap();
    assert!(generated.rust.contains("crate::rows_fold()"));
    assert!(generated.kotlin["test/Functions.kt"].contains("other("));
}

#[test]
fn prebound_converters_are_adopted_by_nested_or_renamed_exports() {
    for nested in [false, true] {
        let mut source = flat("pub fn echo(value:i64)->i64{}");
        let input = JniCodec::raw()
            .input_leaf(InputLeaf::new(
                &source,
                &syn::parse_quote!(i64),
                &(),
                syn::parse_quote!(custom_wire),
                syn::parse_quote!(custom_value),
                &Default::default(),
            ))
            .unwrap();
        bindings::set_input(&mut source, "echo", "value", input.into()).unwrap();
        let package = if nested {
            package!("api").fun(fun!(echo))
        } else {
            package!().fun(fun!(echo).name("renamed"))
        };
        let prepared = JniGen::builder()
            .flat(source)
            .set_package_prefix("test")
            .package(package)
            .prepare()
            .unwrap();
        assert_eq!(prepared.function("echo").unwrap().metadata.len(), 1);
        assert_eq!(
            prebindgen_conversions::boundary_wires(
                prepared.function("echo").unwrap().input_nodes().unwrap()
            )
            .next()
            .unwrap()
            .name,
            "custom_wire"
        );
        let output = generate(&prepared).unwrap();
        if nested {
            assert!(output.kotlin["test/api/Functions.kt"].contains("echo("));
        } else {
            assert!(output.kotlin["test/Functions.kt"].contains("renamed("));
        }
    }
}

#[test]
fn standalone_callback_preparation_is_owned_by_its_source_type() {
    use prebindgen_conversions::BindingState;
    let source = flat("pub fn accept(cb:impl Fn(i64)->i64){}pub fn echo(value:i64)->i64{}");
    let configured = JniGen::builder()
        .flat(source)
        .set_package_prefix("test")
        .package(package!("callbacks").class(callback!(impl Fn(i64) -> i64).name("NumberCallback")))
        .configure()
        .unwrap();
    let ty = configured
        .resolve_parameter_type(&syn::parse_quote!(impl Fn(i64) -> i64))
        .unwrap();
    assert!(matches!(
        configured.type_info(&ty).unwrap().metadata.callback,
        Some(BindingState::Configured(()))
    ));
    assert!(generate(&configured).is_err());
    let resolved = crate::resolve(configured).unwrap();
    assert!(matches!(
        resolved.type_info(&ty).unwrap().metadata.callback,
        Some(BindingState::Resolved(_))
    ));
    let prepared = crate::compile(resolved).unwrap();
    assert!(matches!(
        prepared.type_info(&ty).unwrap().metadata.callback,
        Some(BindingState::Prepared(_))
    ));
    assert!(generate(&prepared)
        .unwrap()
        .kotlin
        .contains_key("test/callbacks/NumberCallback.kt"));
    let extended = JniGen::builder()
        .flat(prepared)
        .set_package_prefix("test")
        .package(package!().fun(fun!(echo)))
        .prepare()
        .unwrap();
    assert!(generate(&extended)
        .unwrap()
        .kotlin
        .contains_key("test/callbacks/NumberCallback.kt"));
    assert_eq!(extended.function("accept").unwrap().metadata.len(), 0);
}

#[test]
fn standalone_callback_and_defaults_use_one_normalized_type_owner() {
    for declaration in [
        syn::parse_quote!(impl Fn(i64)),
        syn::parse_quote!(impl Fn(i64) + Send + Sync + 'static),
    ] {
        let configured = JniGen::builder()
            .flat(flat("pub fn accept(cb:impl Fn(i64)+Send+Sync+'static){}"))
            .set_package_prefix("test")
            .package(package!().class(DeclJniCallback::new(declaration).name("Notice")))
            .configure()
            .unwrap();
        let owners = configured
            .types
            .values()
            .filter(|t| matches!(t.ty, syn::Type::ImplTrait(_)))
            .collect::<Vec<_>>();
        assert_eq!(owners.len(), 1);
        assert!(owners[0].metadata.defaults.input.is_some());
        assert!(owners[0].metadata.callback.is_some());
        assert!(generate(&crate::prepare(configured).unwrap())
            .unwrap()
            .kotlin
            .contains_key("test/Notice.kt"));
    }
}
