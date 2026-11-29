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
