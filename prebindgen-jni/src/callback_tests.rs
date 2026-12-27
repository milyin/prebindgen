use super::*;
use crate::JniOutputLeafOp;

const SOURCE: &str = "
pub type Value=String;
pub type Handler=String;
pub fn number(value:&Value)->i64{}
pub fn positive(value:&Value)->bool{}
pub fn from_number(number:i64)->Value{}
pub fn from_flag(flag:bool)->Value{}
pub fn first(cb:impl Fn(Value,i64)->Value+Send+Sync+'static)->i64{}
pub fn second(cb:impl Fn(Value,i64)->Value)->i64{}
pub fn make(cb:impl Fn(Value,i64)->Value)->Handler{}
pub fn nested(handlers:Vec<Handler>)->i64{}
pub fn ordinary(value:Value)->i64{}
pub fn unselected(value:*const i64){}
";
fn builder() -> JniGenBuilder {
    let source = syn::parse_file(SOURCE).unwrap();
    JniGen::builder()
        .items(
            source
                .items
                .into_iter()
                .map(|item| (item, Default::default())),
        )
        .set_package_prefix("example")
}
fn declaration() -> DeclJniCallback {
    callback!(impl Fn(Value, i64) -> Value)
        .name("Handler")
        .expand_param(0, expand_return!(Value).field(fun!(number)))
        .expand_return(expand_param!(Value).variant(fun!(from_flag)))
}
fn error(builder: JniGenBuilder) -> String {
    builder.build().err().expect("expected invalid declaration")
}

#[test]
fn signature_defaults_and_local_overrides_are_independent() {
    let output = builder()
        .expand(expand_param!(Value).variant(fun!(from_number)))
        .package(package!("handlers").class(declaration()))
        .package(
            package!()
                .fun(fun!(first))
                .fun(
                    fun!(second).expand_param(
                        "cb",
                        callback!(impl Fn(Value, i64) -> Value)
                            .name("Local")
                            .expand_param(0, expand_return!(Value).field(fun!(positive))),
                    ),
                )
                .fun(fun!(ordinary)),
        )
        .build()
        .unwrap();
    let default = &output.kotlin["example/handlers/Handler.kt"];
    let local = &output.kotlin["example/handlers/Local.kt"];
    assert!(
        default.contains("Long, arg1_0: Long): Boolean"),
        "{default}"
    );
    assert!(local.contains("Boolean, arg1_0: Long): Boolean"), "{local}");
    assert!(output.kotlin["example/Functions.kt"].contains("example.handlers.Local,"));
    assert!(!output.rust.contains("fn unselected"));
    assert!(output.rust.contains("crate::positive"));
    assert!(output.rust.contains("crate::from_flag"));
    syn::parse_file(&output.rust).unwrap();
}

#[test]
fn local_result_and_nested_constructor_overrides_inherit_arguments() {
    let prepared = builder()
        .package(package!("handlers").class(declaration()))
        .package(
            package!()
                .class(ptr_class!(Handler).name("NativeHandler"))
                .fun(
                    fun!(first).expand_param(
                        "cb",
                        callback!(impl Fn(Value, i64) -> Value)
                            .name("NumberResult")
                            .expand_return(expand_param!(Value).variant(fun!(from_number))),
                    ),
                )
                .fun(
                    fun!(nested).expand_param(
                        "handlers",
                        JniInputConfig::for_type(
                            syn::parse_quote!(Handler),
                            JniInputConfig::constructor(
                                "make",
                                [callback!(impl Fn(Value, i64) -> Value)
                                    .name("Nested")
                                    .expand_param(0, expand_return!(Value).field(fun!(positive)))
                                    .into()],
                            ),
                        ),
                    ),
                ),
        )
        .prepare()
        .unwrap();
    let f = prepared.function("nested").unwrap();
    let mut parameters = prebindgen_conversions::boundary_wires(f.input_nodes().unwrap());
    assert!(matches!(
        parameters.next().unwrap().kind,
        JniWire::KRowArray { .. }
    ));
    assert!(parameters.next().is_none());
    let callbacks = prebindgen_conversions::wire_definitions(f.input_nodes().unwrap())
        .filter_map(|wire| match &wire.kind {
            JniWire::KCallback { callback } => Some(callback.fqn()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(callbacks, ["example.handlers.Nested"]);
    let output = generate(&prepared).unwrap();
    let rust = syn::parse_file(&output.rust).unwrap();
    let nested_wrapper = rust
        .items
        .iter()
        .find_map(|item| match item {
            syn::Item::Fn(f) if f.sig.ident.to_string().contains("_call_1nested_1") => Some(&f.sig),
            _ => None,
        })
        .unwrap();
    // Environment, class, row array and return sink.
    assert_eq!(nested_wrapper.inputs.len(), 4);
    let number = &output.kotlin["example/handlers/NumberResult.kt"];
    assert!(number.contains("Long, arg1_0: Long): Long"), "{number}");
    let nested = &output.kotlin["example/handlers/Nested.kt"];
    assert!(
        nested.contains("Boolean, arg1_0: Long): Boolean"),
        "{nested}"
    );
    assert!(output.kotlin["example/Functions.kt"].contains("List<example.handlers.Nested>"));
    assert!(output.rust.contains("crate::make"));
}

#[test]
fn callback_declarations_match_unexported_source_functions() {
    let output = builder()
        .package(package!("handlers").class(declaration()))
        .build()
        .unwrap();
    assert!(output.kotlin.contains_key("example/handlers/Handler.kt"));
    assert!(!output.kotlin.keys().any(|name| name.ends_with("Value.kt")));
}

#[test]
fn unmatched_callback_declarations_report_the_name_and_signature() {
    for declaration in [
        callback!(impl Fn(i64) -> bool),
        callback!(impl Fn(Value) -> Value),
        callback!(impl Fn(Value, i64) -> i64),
    ] {
        let result =
            error(builder().package(package!("handlers").class(declaration.name("TypoHandler"))));
        assert!(
            result.contains("callback declaration `TypoHandler`"),
            "{result}"
        );
        assert!(
            result.contains("does not match any source function parameter"),
            "{result}"
        );
        assert!(result.contains("impl Fn"), "{result}");
    }
    let source = syn::parse_file("").unwrap();
    let result = error(
        JniGen::builder()
            .items(
                source
                    .items
                    .into_iter()
                    .map(|item| (item, Default::default())),
            )
            .set_package_prefix("example")
            .package(package!().class(callback!(impl Fn()).name("Missing"))),
    );
    assert!(
        result.contains("callback declaration `Missing`"),
        "{result}"
    );
}

#[test]
fn matching_unexported_callbacks_do_not_force_validation_of_unselected_functions() {
    let source = syn::parse_file("pub fn unbound(cb:impl Fn(i64), ignored:*const i64){}").unwrap();
    let output = JniGen::builder()
        .items(
            source
                .items
                .into_iter()
                .map(|item| (item, Default::default())),
        )
        .set_package_prefix("example")
        .package(package!("handlers").class(callback!(impl Fn(i64) -> ()).name("Handler")))
        .build()
        .unwrap();
    assert!(output.kotlin.contains_key("example/handlers/Handler.kt"));
    assert!(!output.rust.contains("crate::unbound"));
}

#[test]
fn generic_type_parameters_do_not_match_concrete_types_with_the_same_name() {
    let source = syn::parse_file("pub type T=String; pub fn generic<T>(cb:impl Fn(T)){}").unwrap();
    let result = error(
        JniGen::builder()
            .items(
                source
                    .items
                    .into_iter()
                    .map(|item| (item, Default::default())),
            )
            .set_package_prefix("example")
            .package(package!().class(callback!(impl Fn(T)).name("ConcreteHandler"))),
    );
    assert!(
        result.contains("does not match any source function parameter"),
        "{result}"
    );
}

#[test]
fn callback_source_matching_preserves_opaque_alias_identity() {
    for use_flat in [false, true] {
        for alias_signature in [false, true] {
            let source =
                syn::parse_file("pub type Id=i64; pub fn unbound(cb:impl Fn(Id)){}").unwrap();
            let builder = JniGen::builder().set_package_prefix("example");
            let builder = if use_flat {
                builder.flat(
                    JniBindings::parse(
                        source
                            .items
                            .into_iter()
                            .map(|item| (item, Default::default())),
                    )
                    .unwrap(),
                )
            } else {
                builder.items(
                    source
                        .items
                        .into_iter()
                        .map(|item| (item, Default::default())),
                )
            };
            let declaration = if alias_signature {
                callback!(impl Fn(Id))
            } else {
                callback!(impl Fn(i64))
            };
            let result = builder
                .package(
                    package!()
                        .class(ptr_class!(Id))
                        .class(declaration.name("Handler")),
                )
                .build();
            if alias_signature {
                assert!(result.unwrap().kotlin.contains_key("example/Handler.kt"));
            } else {
                assert!(result
                    .err()
                    .unwrap()
                    .contains("does not match any source function parameter"));
            }
        }
    }
}

#[test]
fn callback_source_matching_works_with_flat_models_and_constructor_helpers() {
    for present in [false, true] {
        let source = if present {
            "pub fn unbound(cb:impl Fn(i64)+Send+Sync+'static){}"
        } else {
            ""
        };
        let source = syn::parse_file(source).unwrap();
        let flat = JniBindings::parse(
            source
                .items
                .into_iter()
                .map(|item| (item, Default::default())),
        )
        .unwrap();
        let result = JniGen::builder()
            .flat(flat)
            .set_package_prefix("example")
            .package(package!().class(callback!(impl Fn(i64) -> ()).name("Handler")))
            .build();
        assert_eq!(result.is_ok(), present);
        if !present {
            assert!(result
                .err()
                .unwrap()
                .contains("does not match any source function parameter"));
        }
    }
    let source = syn::parse_file("pub type Handler=String; pub fn make(cb:impl Fn(i64)+Send)->Handler{} pub fn run(handler:Handler){}").unwrap();
    let output = JniGen::builder()
        .items(
            source
                .items
                .into_iter()
                .map(|item| (item, Default::default())),
        )
        .set_package_prefix("example")
        .package(
            package!()
                .class(ptr_class!(Handler))
                .class(callback!(impl Fn(i64)).name("ConstructorCallback"))
                .fun(fun!(run).expand_param("handler", expand_param!(Handler).variant(fun!(make)))),
        )
        .build()
        .unwrap();
    assert!(output.kotlin.contains_key("example/ConstructorCallback.kt"));
}

#[test]
fn canonical_signatures_ignore_marker_bounds_and_omitted_unit_returns() {
    let error = error(
        builder().package(package!().class(declaration()).class(callback!(
            impl Fn(Value, i64) -> Value + Send + Sync + 'static
        ))),
    );
    assert!(error.contains("duplicate input expansion"), "{error}");
    let error = error_from_unit_defaults();
    assert!(error.contains("duplicate input expansion"), "{error}");
}
fn error_from_unit_defaults() -> String {
    error(
        builder().package(
            package!()
                .class(callback!(impl Fn(i64)))
                .class(callback!(impl Fn(i64) -> ())),
        ),
    )
}

#[test]
fn callback_overrides_validate_positions_types_and_foreign_names() {
    for (local, expected) in [
        (
            callback!(impl Fn(Value, i64) -> Value)
                .expand_param(2, JniOutputConfig::Leaf(JniOutputLeafOp::Value)),
            "out of range",
        ),
        (
            callback!(impl Fn(Value, i64) -> Value)
                .expand_param(0, expand_return!(bool).field_self()),
            "does not match",
        ),
        (
            callback!(impl Fn(Value, i64) -> Value)
                .expand_return(expand_param!(bool).variant_self()),
            "does not match",
        ),
        (callback!(impl Fn(bool)), "does not match"),
    ] {
        let result = error(
            builder()
                .package(package!("handlers").class(declaration()))
                .package(package!().fun(fun!(first).expand_param("cb", local))),
        );
        assert!(result.contains(expected), "{result}");
    }
    for name in ["JNINative", "invalid-name"] {
        let result = error(builder().package(package!().class(declaration().name(name))));
        assert!(result.contains("name"), "{result}");
    }
}

#[test]
fn incompatible_local_shapes_require_distinct_interface_names() {
    let result = error(
        builder()
            .package(package!("handlers").class(declaration()))
            .package(
                package!().fun(
                    fun!(first).expand_param(
                        "cb",
                        callback!(impl Fn(Value, i64) -> Value)
                            .expand_param(0, expand_return!(Value).field(fun!(positive))),
                    ),
                ),
            ),
    );
    assert!(
        result.contains("callback interface signature collision"),
        "{result}"
    );
    assert!(result.contains("name(...)"), "{result}");
}

#[test]
fn equal_kotlin_types_with_different_handle_ownership_require_distinct_names() {
    let source = syn::parse_file("pub type Value=String; pub fn f(cb:impl Fn(Value)){}").unwrap();
    let result = error(
        JniGen::builder()
            .items(
                source
                    .items
                    .into_iter()
                    .map(|item| (item, Default::default())),
            )
            .set_package_prefix("example")
            .package(
                package!()
                    .class(ptr_class!(Value))
                    .class(callback!(impl Fn(Value)).name("Handler"))
                    .fun(
                        fun!(f).expand_param(
                            "cb",
                            callback!(impl Fn(Value))
                                .expand_param(0, expand_return!(Value).field_self_into()),
                        ),
                    ),
            ),
    );
    assert!(
        result.contains("callback interface ownership collision"),
        "{result}"
    );
}

#[test]
fn recursive_callback_construction_is_a_preparation_error() {
    let source =
        syn::parse_file("pub type Value=String; pub fn make(cb:impl Fn()->Value)->Value{}")
            .unwrap();
    let result = error(
        JniGen::builder()
            .items(
                source
                    .items
                    .into_iter()
                    .map(|item| (item, Default::default())),
            )
            .set_package_prefix("example")
            .package(
                package!().class(
                    callback!(impl Fn() -> Value)
                        .expand_return(expand_param!(Value).variant(fun!(make))),
                ),
            ),
    );
    assert!(result.contains("recursive"), "{result}");
}

#[test]
fn derived_names_and_local_only_overrides_work_with_fold_variants() {
    let source = syn::parse_file("pub fn values(cb:impl Fn(i64)->i64)->Vec<i64>{}").unwrap();
    let output = JniGen::builder()
        .items(
            source
                .items
                .into_iter()
                .map(|item| (item, Default::default())),
        )
        .set_package_prefix("example")
        .package(package!("handlers").class(callback!(impl Fn(i64) -> i64)))
        .package(
            package!().fun(
                fun!(values).callback_return().expand_param(
                    "cb",
                    callback!(impl Fn(i64) -> i64)
                        .expand_param(0, expand_return!(i64).field_self())
                        .expand_return(expand_param!(i64).variant_self()),
                ),
            ),
        )
        .build()
        .unwrap();
    assert!(output
        .kotlin
        .contains_key("example/handlers/i64Toi64Callback.kt"));
    assert!(output.kotlin["example/Functions.kt"].contains("valuesFold"));
    assert_eq!(
        output.kotlin["example/Functions.kt"]
            .matches("example.handlers.i64Toi64Callback,")
            .count(),
        2
    );

    let source = syn::parse_file("pub fn f(cb:impl Fn(i64)->i64){}").unwrap();
    let output = JniGen::builder()
        .items(
            source
                .items
                .into_iter()
                .map(|item| (item, Default::default())),
        )
        .set_package_prefix("example")
        .package(package!().fun(fun!(f).expand_param("cb", callback!(impl Fn(i64) -> i64))))
        .build()
        .unwrap();
    assert!(output.kotlin.contains_key("example/i64Toi64Callback.kt"));
}

#[test]
fn callback_interfaces_cannot_shadow_handle_classes() {
    let result = error(
        builder().package(
            package!()
                .class(ptr_class!(Value).name("Handler"))
                .class(declaration()),
        ),
    );
    assert!(
        result.contains("duplicate foreign callback interface name"),
        "{result}"
    );
}

#[test]
fn c_preserves_automatic_callbacks_and_rejects_callback_specific_settings() {
    for configured in [false, true] {
        let source = syn::parse_file("pub fn f(cb:impl Fn(i64)->i64)->i64{}").unwrap();
        let flat = prebindgen_c::CBindings::parse(
            source
                .items
                .into_iter()
                .map(|item| (item, Default::default())),
        )
        .unwrap();
        let declaration = if configured {
            prebindgen_c::fun!(f).expand_param(
                "cb",
                prebindgen_c::callback!(impl Fn(i64) -> i64)
                    .expand_return(prebindgen_c::expand_param!(i64).variant_self()),
            )
        } else {
            prebindgen_c::fun!(f)
        };
        let result = prebindgen_c::Cbindgen::new(flat)
            .function(declaration)
            .panic()
            .build();
        if configured {
            assert!(result
                .err()
                .unwrap()
                .contains("configured callbacks are unsupported"));
        } else {
            let generated = result.unwrap();
            assert!(generated.header.contains("(*run)"));
            syn::parse_file(&generated.rust).unwrap();
        }
    }
}

#[test]
fn unit_callback_return_conversions_cannot_be_silently_ignored() {
    let source = syn::parse_file("pub fn make(value:i64){} pub fn f(cb:impl Fn()){}").unwrap();
    let result = error(
        JniGen::builder()
            .items(
                source
                    .items
                    .into_iter()
                    .map(|item| (item, Default::default())),
            )
            .set_package_prefix("example")
            .package(package!().fun(fun!(f).expand_param(
                "cb",
                callback!(impl Fn()).expand_return(expand_param!(()).variant(fun!(make))),
            ))),
    );
    assert!(result.contains("unit callback returns require"), "{result}");
}
