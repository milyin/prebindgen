use prebindgen_jni::{data_class, expand_param, fun, package, ptr_class, JniGen};

pub fn generate() -> prebindgen_flat::Result<JniGen> {
    let source = syn::parse_file(include_str!("../src/members.rs")).expect("member fixture source");
    JniGen::builder()
        .items(
            source
                .items
                .into_iter()
                .map(|item| (item, Default::default())),
        )
        .set_package_prefix("io.prebindgen.covertest.members")
        .set_jni_native_init("io.prebindgen.covertest.NativeLibrary.ensureLoaded()")
        .set_method_name_mangle(|package, class, name| {
            assert_eq!(package, "io.prebindgen.covertest.members.model");
            match (class, name) {
                ("Key", "keyAppend") => "append",
                ("Key", "keyConsume") => "consume",
                ("Row", "rowNew") => "fromText",
                ("Row", "rowOffset") => "offset",
                _ => panic!("unexpected member {class}.{name}"),
            }
            .into()
        })
        .package(
            package!("model")
                .class(
                    ptr_class!(Key)
                        .gc_managed()
                        .method(fun!(key_as_str).name("asStr"))
                        .method(fun!(key_append))
                        .method(fun!(key_consume))
                        .constructor(fun!(key_new).name("newKey")),
                )
                .class(
                    data_class!(MemberRow)
                        .interface()
                        .name("Row")
                        .method(fun!(row_offset))
                        .constructor(fun!(row_new).expand_param(
                            "value",
                            expand_param!(i64).variant(fun!(parse_member_value)),
                        )),
                )
                .fun(fun!(key_as_str).name("asStr"))
                .fun(fun!(row_new)),
        )
        .build()
}
