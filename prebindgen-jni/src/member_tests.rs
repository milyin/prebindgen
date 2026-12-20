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

#[test]
fn contracts_use_final_names_and_converted_instance_signatures() {
    let prepared = builder()
        .package(
            package!()
                .class(
                    ptr_class!(Key)
                        .interface()
                        .name("Token")
                        .implements("Managed")
                        .implements("sdk.Readable")
                        .method(fun!(key_consume).name("size"))
                        .constructor(fun!(key_new)),
                )
                .class(data_class!(Row).implements("sdk.Marker")),
        )
        .prepare()
        .unwrap();
    let generated = generate(&prepared).unwrap();
    let (api, class) = generated.kotlin["test/Token.kt"]
        .split_once("public class Token")
        .unwrap();
    assert!(api.contains("public interface TokenApi : AutoCloseable"));
    assert!(api.contains("public fun take(): Token"));
    assert!(api.contains("public fun size(onError: test.JniErrorHandler<ULong> = "));
    assert!(!api.contains("keyNew"));
    assert!(class.contains("test.NativeHandle(raw), TokenApi, Managed, sdk.Readable"));
    assert!(class.contains("public override fun size(onError: test.JniErrorHandler<ULong>): ULong"));
    assert!(class.contains("public fun keyNew(text: String, onError:"));
    let row = &generated.kotlin["test/Row.kt"];
    assert!(row.contains("public val `value`: kotlin.Long\n) : sdk.Marker"));
    assert!(!row.contains("RowApi"));
}

#[test]
fn interface_names_and_supertypes_are_checked_before_emission() {
    for (class, expected) in [
        (
            ptr_class!(Key).interface_name("model.Api"),
            "invalid Kotlin name",
        ),
        (ptr_class!(Key).interface_name("NativeHandle"), "reserved"),
        (ptr_class!(Key).interface_name("Key"), "self"),
        (
            ptr_class!(Key).implements("sdk..Marker"),
            "invalid Kotlin name",
        ),
        (ptr_class!(Key).implements("test.Key"), "self"),
        (
            ptr_class!(Key)
                .implements("AutoCloseable")
                .implements("java.lang.AutoCloseable"),
            "duplicate",
        ),
        (
            ptr_class!(Key).implements("Local").implements("test.Local"),
            "duplicate",
        ),
        (
            ptr_class!(Key).interface().implements("test.KeyApi"),
            "duplicate",
        ),
        (
            ptr_class!(Key).interface_name("Row"),
            "duplicate foreign name",
        ),
        (
            ptr_class!(Key).interface_name("RowApi"),
            "duplicate foreign name",
        ),
        (
            ptr_class!(Key).interface_name("wrongReturn"),
            "duplicate foreign function",
        ),
    ] {
        let error = builder()
            .package(
                package!()
                    .class(class)
                    .class(data_class!(Row).interface())
                    .fun(fun!(wrong_return)),
            )
            .build()
            .err()
            .unwrap();
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn interface_default_dispatch_counts_converted_jvm_slots() {
    for (count, accepted) in [(124, true), (125, false)] {
        let params = (0..count)
            .map(|i| format!("p{i}: i64"))
            .collect::<Vec<_>>()
            .join(", ");
        let source = syn::parse_file(&format!(
            "pub type Key = String; pub fn read(key: &Key, {params}) -> i64 {{ 0 }}"
        ))
        .unwrap();
        let result = JniGen::builder()
            .items(
                source
                    .items
                    .into_iter()
                    .map(|item| (item, Default::default())),
            )
            .set_package_prefix("test")
            .package(package!().class(ptr_class!(Key).interface().method(fun!(read))))
            .build();
        if accepted {
            result.unwrap();
        } else {
            let error = result.err().unwrap();
            assert!(
                error.contains("KeyApi.read") && error.contains("257 JVM"),
                "{error}"
            );
        }
    }
}

#[test]
fn interface_names_cannot_shadow_close_or_generated_file_facades() {
    for name in [
        "AutoCloseable",
        "KeyKt",
        "NativeHandleKt",
        "GcNativeHandleKt",
        "FunctionsKt",
    ] {
        let error = builder()
            .package(
                package!()
                    .class(
                        ptr_class!(Key)
                            .gc_managed()
                            .interface_name(name)
                            .method(fun!(key_consume).name("size")),
                    )
                    .fun(fun!(wrong_return)),
            )
            .build()
            .err()
            .unwrap();
        assert!(error.contains(name), "{error}");
        let expected = if name == "AutoCloseable" {
            "shadow"
        } else {
            "file facade"
        };
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn interface_facade_checks_follow_actual_wrappers_and_packages() {
    // A companion factory also needs a private file-level wrapper. Kotlin
    // capitalizes the first letter of the filename when naming its facade.
    let key = ptr_class!(Key).name("token").constructor(fun!(key_new));
    let row = data_class!(Row).interface_name("TokenKt");
    let error = builder()
        .package(package!().class(row.clone()).class(key.clone()))
        .build()
        .err()
        .unwrap();
    assert!(error.contains("test.TokenKt"), "{error}");

    builder()
        .package(package!().class(key))
        .package(package!("other").class(row))
        .build()
        .unwrap();
    builder()
        .package(package!().class(ptr_class!(Key).interface_name("KeyKt")))
        .build()
        .unwrap();
}
