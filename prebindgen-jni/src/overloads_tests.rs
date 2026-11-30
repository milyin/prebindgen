use super::*;

fn builder() -> JniGenBuilder {
    let source = syn::parse_file(
        "pub type Item = i64;
         pub fn text(value: String) -> Item { 0 }
         pub fn try_text(value: String) -> Result<Item, String> { unimplemented!() }
         pub fn wrong_ok(value: String) -> Result<bool, String> { unimplemented!() }
         pub fn texts(value: Vec<String>) -> Item { 0 }
         pub fn numbers(value: Vec<i64>) -> Item { 0 }
         pub fn number(value: i64) -> Item { 0 }
         pub fn text_pair(values: Vec<String>, count: i64) -> Item { 0 }
         pub fn number_pair(values: Vec<i64>, count: i64) -> Item { 0 }
         pub fn empty() -> Item { 0 }
         pub fn unsigned(value: u64) -> Item { 0 }
         pub fn unsigned_size(value: usize) -> Item { 0 }
         pub fn unsigned_texts(bits: u64, values: Vec<String>) -> Item { 0 }
         pub fn unsigned_numbers(bits: u64, values: Vec<i64>) -> Item { 0 }
         pub fn nested_unsigned(values: Vec<u64>) -> Item { 0 }
         pub fn inspect(value: Item) {}
         pub fn inspect_optional(value: Option<Item>) {}
         pub fn inspect_pair(left: Item, right: Item) {}
         pub type Holder = String;
         pub fn inspect_member(other: Item, receiver: &Holder) {}",
    )
    .unwrap();
    JniGen::builder()
        .items(
            source
                .items
                .into_iter()
                .map(|item| (item, Default::default())),
        )
        .set_package_prefix("test")
}

#[test]
fn fallible_constructor_reuses_the_selector_abi_and_checks_its_ok_type() {
    let generate = |constructor: &str, split| {
        let f = fun!(inspect).expand_param(
            "value",
            expand_param!(Item)
                .variant(DeclJniFunction::new(syn::parse_str(constructor).unwrap()))
                .variant_self(),
        );
        builder()
            .package(package!().class(ptr_class!(Item)).fun(if split {
                f.split_on_param("value")
            } else {
                f
            }))
            .build()
    };
    let selector = generate("try_text", false).unwrap();
    let typed = generate("try_text", true).unwrap();
    assert_eq!(selector.rust, typed.rust);
    assert_eq!(
        selector.kotlin["test/JNINative.kt"],
        typed.kotlin["test/JNINative.kt"]
    );
    assert_eq!(
        typed.kotlin["test/Functions.kt"]
            .matches("public fun inspect(")
            .count(),
        3
    );
    let error = generate("wrong_ok", true).err().unwrap();
    assert!(error.contains("alternative 0: constructor `wrong_ok`"));
    assert!(
        error.contains("with Ok payload `bool`, expected `crate :: Item`"),
        "{error}"
    );
}

#[test]
fn typed_overloads_reuse_the_selector_abi() {
    let generate = |split| {
        let f = fun!(inspect).expand_param(
            "value",
            expand_param!(Item).variant(fun!(text)).variant_self(),
        );
        builder()
            .package(package!().class(ptr_class!(Item)).fun(if split {
                f.split_on_param("value")
            } else {
                f
            }))
            .build()
            .unwrap()
    };
    let selector = generate(false);
    let typed = generate(true);
    assert_eq!(selector.rust, typed.rust);
    assert_eq!(
        selector.kotlin["test/JNINative.kt"],
        typed.kotlin["test/JNINative.kt"]
    );
    let wrappers = &typed.kotlin["test/Functions.kt"];
    assert!(wrappers.starts_with(&selector.kotlin["test/Functions.kt"]));
    assert_eq!(wrappers.matches("public fun inspect(").count(), 3);
    assert!(
        wrappers.contains("valueVariant = 0, valueVariant0Value = `value`, valueVariant1 = null")
    );
    assert!(
        wrappers.contains("valueVariant = 1, valueVariant0Value = null, valueVariant1 = `value`")
    );
}

#[test]
fn erasure_and_no_split_diagnostics() {
    let generate = |opt_out, split| {
        let expansion = expand_param!(Item)
            .variant(fun!(texts))
            .variant(fun!(numbers));
        let f = fun!(inspect).expand_param(
            "value",
            if opt_out {
                expansion.no_split()
            } else {
                expansion
            },
        );
        builder()
            .package(package!().class(ptr_class!(Item)).fun(if split {
                f.split_on_param("value")
            } else {
                f
            }))
            .build()
    };
    let expected = "parameter `value`: alternatives 0 and 1 have the same erased JVM signature (java.util.List)";
    let error = generate(false, false).err().unwrap();
    assert!(
        error.contains(expected) && error.contains(".no_split()"),
        "{error}"
    );
    let selector = generate(true, false).unwrap();
    assert_eq!(
        selector.kotlin["test/Functions.kt"]
            .matches("public fun inspect(")
            .count(),
        1
    );
    let error = generate(true, true).err().unwrap();
    assert!(error.contains(expected), "{error}");
}

#[test]
fn optional_only_checks_erased_multi_value_arms_before_filtering_overloads() {
    let generate = |opt_out, split, include_identity| {
        let expansion = expand_param!(Item)
            .variant(fun!(text_pair))
            .variant(fun!(number_pair));
        let expansion = if include_identity {
            expansion.variant_self()
        } else {
            expansion
        };
        let function = fun!(inspect_optional);
        builder()
            .expand(if opt_out {
                expansion.no_split()
            } else {
                expansion
            })
            .package(package!().class(ptr_class!(Item)).fun(if split {
                function.split_on_param("value")
            } else {
                function
            }))
            .build()
    };

    for split in [false, true] {
        let error = generate(false, split, false)
            .err()
            .expect("optional-only expansion should collide");
        assert!(error.contains("inspectOptional"), "{error}");
        assert!(
            error.contains("parameter `value`: alternatives 0 and 1 have the same erased JVM signature (java.util.List, Long)")
                && error.contains(".no_split()"),
            "{error}"
        );
    }

    let selector = generate(true, false, false).unwrap();
    assert_eq!(
        selector.kotlin["test/Functions.kt"]
            .matches("public fun inspectOptional(")
            .count(),
        1
    );
    let error = generate(true, true, false).err().unwrap();
    assert!(error.contains("with a supported typed arm"), "{error}");

    let selector = generate(true, false, true).unwrap();
    let explicit = &selector.kotlin["test/Functions.kt"];
    assert_eq!(explicit.matches("public fun inspectOptional(").count(), 1);

    let split = generate(true, true, true).unwrap();
    let wrappers = &split.kotlin["test/Functions.kt"];
    assert_eq!(wrappers.matches("public fun inspectOptional(").count(), 2);
    assert!(wrappers.starts_with(explicit));
    assert!(wrappers.contains("public fun inspectOptional(`value`: test.Item?"));
    assert!(wrappers.contains("valuePresent = `value` != null, valueVariant = 2"));
    assert_eq!(split.rust, selector.rust);
    assert_eq!(
        split.kotlin["test/JNINative.kt"],
        selector.kotlin["test/JNINative.kt"]
    );
}

#[test]
fn product_collision_names_the_conflicting_combinations_in_source_order() {
    let generate = |reverse| {
        let f = fun!(inspect_pair);
        builder()
            .expand(
                expand_param!(Item)
                    .variant(fun!(empty))
                    .variant(fun!(number)),
            )
            .package(package!().class(ptr_class!(Item)).fun(if reverse {
                f.split_on_param("right").split_on_param("left")
            } else {
                f.split_on_param("left").split_on_param("right")
            }))
            .build()
            .err()
            .unwrap()
    };
    let error = generate(false);
    assert_eq!(error, generate(true));
    assert!(
        error
            .contains("[left=0, right=1] and [left=1, right=0] have the same erased JVM signature"),
        "{error}"
    );
}

#[test]
fn optional_and_member_overloads_route_to_the_original_wrapper() {
    let generated = builder()
        .expand(expand_param!(Item).variant(fun!(number)).variant_self())
        .package(
            package!()
                .class(ptr_class!(Item))
                .class(ptr_class!(Holder).method(fun!(inspect_member).split_on_param("other")))
                .fun(fun!(inspect_optional).split_on_param("value")),
        )
        .build()
        .unwrap();
    let package = &generated.kotlin["test/Functions.kt"];
    assert!(package.contains("public fun inspectOptional(`value`: Long?"));
    assert!(package.contains(
        "valuePresent = `value` != null, valueVariant = 0, valueVariant0Value = `value` ?: 0L"
    ));
    let member = &generated.kotlin["test/Holder.kt"];
    assert_eq!(member.matches("public fun inspectMember(").count(), 3);
    assert!(member.contains("= this.inspectMember(otherVariant = 0, otherVariant0Value = other, otherVariant1 = null, onError = onError)"));
}

#[test]
fn invalid_split_requests_name_the_parameter() {
    for (f, expected) in [
        (
            fun!(inspect).split_on_param("unknown"),
            "unknown Rust parameter `unknown`",
        ),
        (
            fun!(inspect)
                .split_on_param("value")
                .split_on_param("value"),
            "duplicate .split_on_param() for `value`",
        ),
        (
            fun!(inspect).split_on_param("value"),
            "requires an exposed multi-alternative selector",
        ),
    ] {
        let error = builder()
            .package(package!().class(ptr_class!(Item)).fun(f))
            .build()
            .err()
            .unwrap();
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn bulk_and_fluent_alternatives_preserve_the_selector_shape() {
    let expansion = JniInputConfig::from(
        expand_param!(Item)
            .variant(fun!(text))
            .variant(fun!(number)),
    )
    .variant("empty");
    for expansion in [expansion.clone(), expansion.bulk()] {
        let generated = builder()
            .package(
                package!().class(ptr_class!(Item)).fun(
                    fun!(inspect)
                        .expand_param("value", expansion)
                        .split_on_param("value"),
                ),
            )
            .build()
            .unwrap();
        let package = &generated.kotlin["test/Functions.kt"];
        assert_eq!(package.matches("public fun inspect(").count(), 4);
        assert!(package
            .contains("valueVariant = 2, valueVariant0Value = null, valueVariant1Value = 0L"));
        assert_eq!(
            generated.kotlin["test/JNINative.kt"]
                .matches("external fun call_inspect_")
                .count(),
            1
        );
    }
}

#[test]
fn unsigned_and_signed_arms_use_distinct_jvm_names() {
    let expansion = expand_param!(Item)
        .variant(fun!(number))
        .variant(fun!(unsigned));
    let generate = |split| {
        let function = fun!(inspect);
        builder()
            .expand(expansion.clone())
            .package(package!().fun(if split {
                function.split_on_param("value")
            } else {
                function
            }))
            .build()
    };
    let selector = generate(false).unwrap();
    let typed = generate(true).unwrap();
    let wrappers = &typed.kotlin["test/Functions.kt"];
    assert_eq!(wrappers.matches("public fun inspect(").count(), 3);
    assert!(wrappers.contains("public fun inspect(`value`: Long,"));
    assert!(wrappers.contains("public fun inspect(`value`: ULong,"));
    assert_eq!(selector.rust, typed.rust);
    assert_eq!(
        selector.kotlin["test/JNINative.kt"],
        typed.kotlin["test/JNINative.kt"]
    );
}

#[test]
fn unsigned_mangling_preserves_true_erasure_collisions() {
    for (expansion, erased) in [
        (
            expand_param!(Item)
                .variant(fun!(unsigned))
                .variant(fun!(unsigned_size)),
            "Long",
        ),
        (
            expand_param!(Item)
                .variant(fun!(unsigned_texts))
                .variant(fun!(unsigned_numbers)),
            "Long, java.util.List",
        ),
        (
            expand_param!(Item)
                .variant(fun!(numbers))
                .variant(fun!(nested_unsigned)),
            "java.util.List",
        ),
    ] {
        let error = builder()
            .expand(expansion)
            .package(package!().fun(fun!(inspect)))
            .build()
            .err()
            .unwrap();
        assert!(
            error.contains(&format!(
                "alternatives 0 and 1 have the same erased JVM signature ({erased})"
            )),
            "{error}"
        );
    }
}

#[test]
fn surface_report_includes_typed_overloads_without_changing_generation() {
    let configured = || {
        builder()
            .expand(expand_param!(Item).variant(fun!(number)).variant_self())
            .package(
                package!()
                    .class(ptr_class!(Item))
                    .class(ptr_class!(Holder).method(fun!(inspect_member).split_on_param("other")))
                    .fun(fun!(inspect_optional).split_on_param("value")),
            )
    };
    let ordinary = configured().build().unwrap();
    let (reported, surface) = configured().build_with_report(|_| false).unwrap();
    assert_eq!(ordinary.rust, reported.rust);
    assert_eq!(ordinary.kotlin, reported.kotlin);
    for (file, function) in [
        ("test/Functions.kt", "inspectOptional"),
        ("test/Holder.kt", "inspectMember"),
    ] {
        let signatures: Vec<_> = surface
            .markdown()
            .lines()
            .filter_map(|line| line.trim().strip_prefix("- Typed overload: `` "))
            .filter_map(|line| line.strip_suffix(" ``"))
            .filter(|line| line.contains(&format!("public fun {function}(")))
            .collect();
        assert_eq!(signatures.len(), 2);
        for signature in signatures {
            assert!(ordinary.kotlin[file].contains(signature), "{signature}");
        }
    }
}
