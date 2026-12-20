use prebindgen_jni::{package, ptr_class, JniGen};
use FUN_CRATE::fun;

fn main() {
    let generated = JniGen::builder()
        .source(bench_flat::PREBINDGEN_OUT_DIR)
        .set_package_prefix("bench")
        .set_jni_native_init(r#"System.loadLibrary("callback_bench")"#)
        .package(
            package!()
                .class(
                    ptr_class!(Token)
                        .constructor(fun!(token_new))
                        .method(fun!(token_value)),
                )
                .class(
                    ptr_class!(TokenGc)
                        .gc_managed()
                        .constructor(fun!(token_gc_new))
                        .method(fun!(token_gc_value)),
                ),
        )
        .build()
        .expect("generate");
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    generated.write_rust(out.join("bindings.rs")).unwrap();
    generated.write_kotlin(&out.join("kotlin")).unwrap();
}
