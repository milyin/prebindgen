use prebindgen_jni::{data_class, package, JniGen};
use prebindgen_registry::fun;

fn main() {
    let generated = JniGen::builder()
        .source(bench_flat::PREBINDGEN_OUT_DIR)
        .set_package_prefix("bench")
        .set_jni_native_init(r#"System.loadLibrary("callback_bench")"#)
        .package(
            package!()
                .class(data_class!(ObjectBoundaryLeaf))
                .class(data_class!(ObjectBoundary2))
                .class(data_class!(ObjectBoundary4))
                .class(data_class!(ObjectBoundary8))
                .class(data_class!(ObjectBoundary16))
                .class(data_class!(ObjectBoundary32))
                .class(data_class!(ObjectBoundary64))
                .class(data_class!(ObjectBoundary64Object).jobject_input())
                .fun(fun!(large_flat_input_sum))
                .fun(fun!(large_object_input_sum)),
        )
        .build()
        .expect("generate");
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    generated.write_rust(out.join("bindings.rs")).unwrap();
    generated.write_kotlin(&out.join("kotlin")).unwrap();
}
