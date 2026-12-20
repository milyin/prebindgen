use super::*;

fn builder() -> JniGenBuilder {
    let source = syn::parse_file(
        "pub type Key = String;
         pub struct Row { pub value: i64 }
         pub fn key_new(text: String) -> Key { text }
         pub fn key_as_str(key: &Key) -> &str { key.as_str() }
         pub fn key_consume(key: Key) -> usize { key.len() }
         pub fn row_new(value: i64) -> Row { Row { value } }
         pub fn row_value(row: &Row) -> i64 { row.value }
         pub fn parse_number(text: String) -> i64 { text.parse().unwrap() }
         pub fn wrong_return() -> i64 { 0 }",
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
fn pointer_and_data_members_keep_independent_foreign_bindings() {
    let generated =
        builder()
            .set_method_name_mangle(|package, class, name| {
                assert_eq!(package, "test.model");
                match (class, name) {
                    ("Key", "keyConsume") => "consume",
                    ("RenamedRow", "rowNew") => "fromText",
                    ("RenamedRow", "rowValue") => "readValue",
                    _ => panic!("unexpected method-name request for {class}.{name}"),
                }
                .into()
            })
            .package(
                package!("model")
                    .class(
                        ptr_class!(Key)
                            .gc_managed()
                            .method(fun!(key_as_str).name("asStr"))
                            .method(fun!(key_consume))
                            .constructor(fun!(key_new).name("newKey")),
                    )
                    .class(
                        data_class!(Row)
                            .name("RenamedRow")
                            .method(fun!(row_value))
                            .constructor(fun!(row_new).expand_param(
                                "value",
                                expand_param!(i64).variant(fun!(parse_number)),
                            )),
                    )
                    .fun(fun!(key_as_str).name("asStr"))
                    .fun(fun!(row_new)),
            )
            .build()
            .unwrap();
    let key = &generated.kotlin["test/model/Key.kt"];
    assert!(key.contains("\n    public fun asStr(onError:"));
    assert!(key.contains("\n    public fun consume(onError:"));
    assert!(key.contains("public companion object {\n        public fun newKey(text:"));
    let row = &generated.kotlin["test/model/RenamedRow.kt"];
    assert!(row.contains("\n    public fun readValue(onError:"));
    assert!(row.contains("public companion object {\n        public fun fromText(`value`: String"));
    let package = &generated.kotlin["test/model/Functions.kt"];
    assert!(package.contains("\npublic fun asStr(key: test.model.Key,"));
    assert!(package.contains("\npublic fun rowNew(`value`: Long,"));
    assert!(!package.contains("parseNumber"));
    assert!(generated.rust.contains("crate::parse_number"));
}

#[test]
fn invalid_member_signatures_are_rejected() {
    for (class, expected) in [
        (ptr_class!(Key).method(fun!(row_value)), "receiver"),
        (
            ptr_class!(Key).constructor(fun!(wrong_return)),
            "must return",
        ),
    ] {
        let error = builder()
            .package(package!().class(class))
            .build()
            .err()
            .unwrap();
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn binding_local_paths_keep_captured_controls_and_member_naming() {
    let local = || fun!(crate::local::key_as_str).sig(sig!((key: &Key) -> &str));
    let generated = builder()
        .set_method_name_mangle(|_, class, name| {
            assert_eq!(class, "Key");
            match name {
                "keyAsStr" => "read",
                "keyNew" => "create",
                _ => panic!("unexpected member name {name}"),
            }
            .into()
        })
        .package(
            package!()
                .class(ptr_class!(Key).method(local()).constructor(
                    fun!(crate::local::key_new).sig(sig!((text: String) -> Result<Key, String>)),
                ))
                .fun(local().name("readKey"))
                .fun(fun!(key_as_str))
                .fun(
                    fun!(crate::other::key_as_str)
                        .sig(sig!((i64) -> i64))
                        .name("other"),
                )
                .fun(fun!(crate::local::key_size).sig(sig!((key: &Key) -> usize))),
        )
        .build()
        .unwrap();
    let key = &generated.kotlin["test/Key.kt"];
    assert!(key.contains("public fun read(onError:"));
    assert!(key.contains("public fun create(text: String"));
    let package = &generated.kotlin["test/Functions.kt"];
    for name in ["readKey", "keyAsStr", "keySize", "other"] {
        assert!(
            package.contains(&format!("public fun {name}(")),
            "{package}"
        );
    }
    let rust = generated.rust;
    assert_eq!(rust.matches("crate::local::key_as_str(").count(), 2);
    assert_eq!(
        rust.matches("const _: fn(&crate::Key) -> &str = crate::local::key_as_str;")
            .count(),
        1
    );
    assert!(rust.contains("crate::local::key_new("));
    assert!(rust.contains("crate::key_as_str("));
    assert!(rust.contains("crate::other::key_as_str("));
}

#[test]
fn binding_local_signatures_select_types_without_selecting_same_named_functions() {
    let items = syn::parse_file("pub type Item = String; pub unsafe fn local() {}").unwrap();
    let flat = JniGen::builder()
        .set_package_prefix("test")
        .items(
            items
                .items
                .into_iter()
                .map(|item| (item, Default::default())),
        )
        .package(package!().fun(fun!(crate::local).sig(sig!((x: &Item) -> Result<Item, String>))))
        .configure()
        .unwrap();
    assert_eq!(flat.functions.len(), 1);
    let local = flat.functions.values().next().unwrap();
    assert_eq!(local.params[0].ty.ty, syn::parse_quote!(&crate::Item));
    assert_eq!(
        local.ret.ty,
        syn::parse_quote!(::core::result::Result<crate::Item, String>)
    );
    flat.payload_enum(&local.ret.ty).unwrap();
}

#[test]
fn binding_local_invalid_declarations_fail_preparation() {
    for (decl, message) in [
        (fun!(crate::read), "explicit signature"),
        (fun!(crate::read).sig(sig!((x: Missing) -> i64)), "Missing"),
        (fun!(crate::read).sig(sig!(() -> Missing)), "Missing"),
        (
            fun!(crate::read).sig(sig!((x: i64, x: i64))),
            "duplicate parameter",
        ),
        (
            fun!(crate::read)
                .sig(sig!((x: i64)))
                .expand_param("other", expand_param!(i64).variant_self()),
            "unknown parameter",
        ),
    ] {
        let error = builder()
            .package(package!().fun(decl))
            .configure()
            .unwrap_err();
        assert!(error.contains(message), "{error}");
    }
    let error = builder()
        .package(
            package!()
                .fun(fun!(crate::read).sig(sig!(() -> i64)))
                .fun(fun!(crate::read).sig(sig!(() -> bool)).name("other")),
        )
        .configure()
        .unwrap_err();
    assert!(error.contains("conflicting signatures"), "{error}");
}
