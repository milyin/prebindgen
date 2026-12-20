use super::*;

fn items(source: &str) -> Vec<(syn::Item, prebindgen::SourceLocation)> {
    syn::parse_file(source)
        .unwrap()
        .items
        .into_iter()
        .map(|item| (item, Default::default()))
        .collect()
}

#[test]
fn cow_byte_outputs_use_the_scoped_byte_encoder() {
    let generated = JniGen::builder().items(items("pub type Owner=String;pub fn bytes(owner:&Owner)->Cow<'_,[u8]>{}pub fn optional(owner:&Owner)->Option<Cow<'_,[u8]>>{}pub fn register(callback:impl Fn(Cow<'_,[u8]>)+Send+Sync+'static){}"))
        .set_package_prefix("test")
        .package(package!().class(ptr_class!(Owner)).fun(fun!(bytes)).fun(fun!(optional)).fun(fun!(register)))
        .build().unwrap();
    syn::parse_file(&generated.rust).unwrap();
    let functions = &generated.kotlin["test/Functions.kt"];
    assert!(functions.contains("ByteArray"));
    assert!(generated.rust.contains("bytes_object"));
    assert!(!generated.rust.contains("into_owned"));
    assert!(!generated.rust.contains("to_vec"));
    assert!(!generated.rust.contains("Clone::clone"));
}

#[test]
fn cow_rows_use_byte_fields_in_both_collection_transports() {
    for bulk in [false, true] {
        let generated = JniGen::builder()
            .items(items("pub fn rows()->Vec<Cow<'static,[u8]>>{}"))
            .set_package_prefix("test")
            .set_bulk_collection_outputs(bulk)
            .package(package!().fun(fun!(rows)))
            .build()
            .unwrap();
        syn::parse_file(&generated.rust).unwrap();
        assert!(
            generated.kotlin["test/Functions.kt"].contains("List<kotlin.ByteArray>")
                || generated.kotlin["test/Functions.kt"].contains("List<ByteArray>")
        );
        assert_eq!(generated.rust.contains("append_buffer"), bulk);
        assert!(!generated.rust.contains("into_owned"));
    }
}

#[test]
fn cow_input_requires_an_explicit_constructor() {
    let error = JniGen::builder()
        .items(items("pub fn read(value:Cow<'_,[u8]>){}"))
        .set_package_prefix("test")
        .package(package!().fun(fun!(read)))
        .build()
        .err()
        .unwrap();
    assert!(error.contains("Cow byte inputs"), "{error}");
    assert!(error.contains("explicit source constructor"), "{error}");
    JniGen::builder().items(items("pub fn from_bytes(value:&[u8])->Cow<'_,[u8]>{}pub fn read(value:Cow<'_,[u8]>)->usize{}"))
        .set_package_prefix("test")
        .package(package!().fun(fun!(read).expand_param("value",expand_param!(std::borrow::Cow<'_,[u8]>)
            .variant(fun!(from_bytes)))))
        .build().unwrap();
}

#[test]
fn placeholder_signatures_share_callback_configuration_and_type_defaults() {
    let generated=JniGen::builder().items(items("pub type Owner=String;pub fn read(value:&'_ Owner)->&'_ str{}pub fn register(callback:impl Fn(&'_ Owner)+Send+Sync+'static){}"))
        .set_package_prefix("test")
        .expand(expand_param!(&Owner).variant_self())
        .package(package!().class(ptr_class!(Owner))
            .class(callback!(impl Fn(&Owner)).name("Observer").expand_param(0,expand_return!(Owner).field_self_cloned()))
            .fun(fun!(read)).fun(fun!(register)))
        .build().unwrap();
    syn::parse_file(&generated.rust).unwrap();
    assert!(generated.kotlin.contains_key("test/Observer.kt"));
    assert!(!generated.rust.contains("&'_"));
}

#[test]
fn mutable_value_inputs_report_the_missing_mutation_contract() {
    for ty in ["i64", "[u8]", "String"] {
        let error = JniGen::builder()
            .items(items(&format!("pub fn update(value:&mut {ty}){{}}")))
            .set_package_prefix("test")
            .package(package!().fun(fun!(update)))
            .build()
            .err()
            .unwrap();
        assert!(error.contains("mutable JNI input"), "{ty}: {error}");
        assert!(
            error.contains("native handle class") && error.contains("copy-back"),
            "{ty}: {error}"
        );
        assert!(!error.contains("no handle class"), "{ty}: {error}");
    }
    JniGen::builder()
        .items(items(
            "pub type Owner=String;pub fn update(value:&mut Owner){}",
        ))
        .set_package_prefix("test")
        .package(package!().class(ptr_class!(Owner)).fun(fun!(update)))
        .build()
        .unwrap();
}

#[test]
fn boxed_fields_and_cow_rows_reuse_payload_conversions() {
    for bulk in [false, true] {
        let generated = JniGen::builder()
            .items(items(
                "pub struct Row { pub label: Option<Box<String>> }
                pub fn echo(rows: Vec<Box<Row>>) -> Vec<Box<Row>> {}
                pub fn words() -> Vec<Box<Cow<'static, str>>> {}
                pub fn number() -> Cow<'static, i32> {}",
            ))
            .set_package_prefix("test")
            .set_bulk_collection_outputs(bulk)
            .package(
                package!()
                    .class(data_class!(Row))
                    .fun(fun!(echo))
                    .fun(fun!(words))
                    .fun(fun!(number)),
            )
            .build()
            .unwrap();
        syn::parse_file(&generated.rust).unwrap();
        assert!(generated.kotlin["test/Row.kt"].contains("String?"));
        assert!(generated.kotlin["test/Functions.kt"].contains("List<String>"));
        assert!(!generated.rust.contains("into_owned"));
        assert!(!generated.rust.contains("Clone::clone"));
        assert_eq!(generated.rust.contains("append_buffer"), bulk);
    }
}

#[test]
fn cow_properties_follow_the_shared_output_view() {
    let generated = JniGen::builder()
        .items(items("pub struct Summary { pub label: Box<Cow<'static,str>>, pub values: Cow<'static,[i32]> }
            pub fn read()->Summary {}"))
        .set_package_prefix("test")
        .package(package!().class(data_class!(Summary)).fun(fun!(read)))
        .build().unwrap();
    let class = &generated.kotlin["test/Summary.kt"];
    assert!(
        class.contains("label: kotlin.String") && class.contains("List<kotlin.Int>"),
        "{class}"
    );
    assert!(!generated.rust.contains("into_owned"));
}

#[test]
fn wrappers_cannot_hide_implicit_ownership_changes() {
    for (source, reason) in [
        (
            "pub fn check(value:Option<Box<Cow<'_,str>>>){}",
            "explicit source constructor",
        ),
        (
            "pub type Owner=String;pub fn check()->&'static Box<Owner>{}",
            "would clone",
        ),
        (
            "pub type Owner=String;pub fn check()->Cow<'static, Owner>{}",
            "would clone",
        ),
        (
            "pub fn check(values:Vec<Box<&str>>){}",
            "collection reference elements are unsupported",
        ),
        (
            "pub fn check(cb:impl Fn()->Box<&str> + Send + Sync){}",
            "borrowed returns",
        ),
    ] {
        let error = JniGen::builder()
            .items(items(source))
            .set_package_prefix("test")
            .package(package!().fun(fun!(check)))
            .build()
            .err()
            .unwrap();
        assert!(error.contains(reason), "{source}: {error}");
    }
}

#[test]
fn collection_inputs_cannot_borrow_row_storage() {
    for element in ["Box<Option<&str>>", "Option<Box<&[u8]>>"] {
        let source = format!("pub fn check(v: Vec<{element}>) {{}}");
        let error = JniGen::builder()
            .items(items(&source))
            .set_package_prefix("test")
            .package(package!().fun(fun!(check)))
            .build()
            .err()
            .expect("a row cannot return a reference to its decoded input");
        assert!(
            error.contains("collection reference elements"),
            "{element}: {error}"
        );
    }
}

#[test]
fn scoped_cow_constructor_needs_call_scoped_storage() {
    let source = "pub fn make(v: &str) -> Cow<'_, str> { Cow::Borrowed(v) }
        pub fn make_static(v: String) -> Cow<'static, str> { Cow::Owned(v) }
        pub fn owned(v: Vec<Box<Cow<'static, str>>>) {}
        pub fn check(v: Vec<Box<Cow<'_, str>>>) {}
        pub fn single(v: Box<Cow<'_, str>>) {}
        pub fn words(v: &str) -> Vec<Box<Cow<'_, str>>> {}";
    let input = || expand_param!(std::borrow::Cow<'_, str>).variant(fun!(make));
    let error = JniGen::builder()
        .items(items(source))
        .set_package_prefix("test")
        .package(package!().fun(fun!(check).expand_param("v", input())))
        .build()
        .err()
        .expect("the constructed Cow cannot outlive its row");
    assert!(
        error.contains("scoped Cow") && error.contains("row"),
        "{error}"
    );
    JniGen::builder()
        .items(items(source))
        .set_package_prefix("test")
        .package(
            package!()
                .fun(fun!(owned).expand_param(
                    "v",
                    expand_param!(Cow<'static, str>).variant(fun!(make_static)),
                ))
                .fun(fun!(single).expand_param("v", input()))
                .fun(fun!(words)),
        )
        .build()
        .unwrap();
}
