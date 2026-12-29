//! Build script generating Kotlin/JNI bindings for `perftest-flat` using the
//! separate `prebindgen-jni` crate's `JniGenBuilder` adapter. It produces:
//!   * `OUT_DIR/bindings.rs` for the native library
//!   * `OUT_DIR/kotlin/` for the smoke client
//!
//! Storage supports retained callbacks for individual payloads and whole batches.

use prebindgen_jni::{callback, data_class};
use prebindgen_jni::{expand_param, expand_return, fields, fun, ptr_class, JniGen};
use prebindgen_jni::{package, DeclJniConstant, DeclJniPackage};
use syn::parse_quote as pq;

fn encoding_constants() -> DeclJniPackage {
    let mut bytes = package!("bytes");
    for lower in ["demo_bytes", "demo_text"] {
        let upper = lower.to_uppercase();
        let factory: syn::Ident = syn::parse_str(&format!("encoding_const_{lower}")).unwrap();
        bytes = bytes
            .constant(
                DeclJniConstant::new(format!("ENCODING_{upper}"))
                    .expr(pq!(String), pq!(encoding_to_string(#factory()))),
            )
            .constant(
                DeclJniConstant::new(format!("ENCODING_{upper}_ID"))
                    .expr(pq!(u16), pq!(encoding_get_id(#factory()))),
            );
    }
    bytes
}

fn main() {
    let payload_fields = || expand_return!(Payload).fields(fields!(payload_to_struct));
    // Reads perftest-flat's `#[prebindgen]` output straight from its directory.
    let binding = JniGen::builder()
        .source(perftest_flat::PREBINDGEN_OUT_DIR)
        .set_package_prefix("io.prebindgen.perftest")
        // Trigger native-library loading from the generated `JNINative` static
        // init (the single choke point through which every JNI call routes).
        .set_jni_native_init("io.prebindgen.perftest.NativeLibrary.ensureLoaded()")
        // Base-package types.
        .package(
            package!()
                .class(data_class!(Payload))
                // Matched large-input micro-benchmark. Both roots contain the
                // same 64 Long leaves; only the JNI input representation differs.
                /* Unsupported: this class kind or its binding is not available yet.
                .class(data_class!(ObjectBoundaryLeaf))
                */
                                /* Unsupported: this class kind or its binding is not available yet.
                .class(data_class!(ObjectBoundary2))
                */
                                /* Unsupported: this class kind or its binding is not available yet.
                .class(data_class!(ObjectBoundary4))
                */
                                /* Unsupported: this class kind or its binding is not available yet.
                .class(data_class!(ObjectBoundary8))
                */
                                /* Unsupported: this class kind or its binding is not available yet.
                .class(data_class!(ObjectBoundary16))
                */
                                /* Unsupported: this class kind or its binding is not available yet.
                .class(data_class!(ObjectBoundary32))
                */
                                /* Unsupported: this class kind or its binding is not available yet.
                .class(data_class!(ObjectBoundary64))
                */
                                /* Unsupported: this class kind or its binding is not available yet.
                .class(data_class!(ObjectBoundary64Object).jobject_input())
                */
                                /* Unsupported: the signature or function options need unsupported conversions.
                .fun(fun!(large_flat_input_sum))
                */
                                /* Unsupported: the signature or function options need unsupported conversions.
                .fun(fun!(large_object_input_sum))
                */
                // `Storage` as an opaque Kotlin handle class (`NativeHandle`, closeable);
                // the functions read/write the payload it owns.
                .class(ptr_class!(Storage))
                .class(ptr_class!(PayloadHandler))
                .class(ptr_class!(PayloadVecHandler)),
            // Twin minimal handles for the LIFECYCLE benchmark: identical Rust
            // shape, one plain, one `.gc_managed()` — head-to-head rows in
            // `Bench.kt` price the GC-cleanup machinery (atomic cell, Cleaner
            // registration, CAS release ticket) per handle create/close/call.
            /* Unsupported: this class kind or its binding is not available yet.
            .class(
                                ptr_class!(Token)
                                    .constructor(fun!(token_new))
                                    .method(fun!(token_value)),
                            )
            */
                            /* Unsupported: this class kind or its binding is not available yet.
            .class(
                                ptr_class!(TokenGc)
                                    .gc_managed()
                                    .constructor(fun!(token_gc_new))
                                    .method(fun!(token_gc_value)),
                            )
            */
        )
        // Keep the 0.5.1 Kotlin call names in a separate package so these
        // nullable record results coexist with the four-field projections.
        .package(
            package!("labelled")
                .class(
                    data_class!(LabelledPayload)
                        .method(fun!(labelled_payload_label_len).name("labelLen")),
                )
                .class(ptr_class!(LabelledStorage))
                .class(ptr_class!(LabelledPayloadHandler))
                .class(ptr_class!(LabelledPayloadVecHandler))
                .fun(fun!(labelled_storage_new).name("storageNew"))
                .fun(fun!(labelled_storage_put_by_take).name("storagePutByTake"))
                .fun(
                    fun!(labelled_storage_put_by_read)
                        .name("storagePutByRead")
                        .expand_param("payload", expand_param!(&LabelledPayload).reconstruct()),
                )
                .fun(fun!(labelled_storage_put_slice).name("storagePutSlice"))
                .fun(fun!(labelled_storage_get).name("storageGet"))
                .fun(fun!(labelled_storage_get_vec).name("storageGetVec"))
                .fun(fun!(labelled_storage_labels).name("storageLabels"))
                .fun(fun!(labelled_storage_put_opt).name("storagePutOpt"))
                .fun(fun!(labelled_payload_handler_new).name("payloadHandlerNew"))
                .fun(fun!(labelled_storage_callback).name("storageCallback"))
                .fun(fun!(labelled_payload_vec_handler_new).name("payloadVecHandlerNew"))
                .fun(fun!(labelled_storage_callback_vec).name("storageCallbackVec")),
        )
        // Only the value/ref-input put forms map to JNI: `storage_put_by_take`
        // (by-value `Payload`) and `storage_put_by_read` (`&Payload`). The
        // `&mut Payload` / `&mut MaybeUninit<Payload>` out-param forms
        // (`storage_put_by_read_and_update`, `storage_get_into_*`) are C-only — a
        // Kotlin `data class` is an immutable value with no out-param/uninit
        // semantics — so they are left undeclared here.
        //
        // Keep scalar projections local so each batch element is one Payload.
        .package(
            package!("storage")
                .fun(fun!(storage_new))
                .fun(fun!(storage_get).expand_return(payload_fields()))
                .fun(
                    fun!(payload_handler_new).expand_param(
                        "f",
                        callback!(impl Fn(&Payload) + Send + Sync + 'static)
                            .expand_param(0, payload_fields()),
                    ),
                )
                .fun(fun!(storage_callback))
                .fun(fun!(payload_vec_handler_new))
                .fun(fun!(storage_callback_vec))
                .fun(fun!(storage_put_by_take))
                // Reconstruct a temporary Payload for the duration of the shared borrow.
                .fun(
                    fun!(storage_put_by_read)
                        .expand_param("payload", expand_param!(&Payload).reconstruct()),
                )
                .fun(fun!(storage_put_slice))
                .fun(fun!(storage_get_vec)),
        );

    /* Unsupported: source-tree artifact publishing and the old surface report.
        let crate_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();

        // Rust JNI wrappers → src/generated_bindings.rs (committed; included by lib.rs).
        let rust_dest = std::path::Path::new(&crate_dir)
            .join("src")
            .join("generated_bindings.rs");
        let jni = binding.build().expect("build failed");
        let rust_path = jni.write_rust(&rust_dest).expect("write_rust failed");
        println!(
            "cargo:warning=Generated bindings at: {}",
            rust_path.display()
        );

        // Kotlin classes → kotlin/generated/ ** (picked up by the Gradle source set).
        let kotlin_root = std::path::Path::new(&crate_dir)
            .join("kotlin")
            .join("generated");
        for path in jni.write_kotlin(&kotlin_root).expect("write_kotlin failed") {
            println!("cargo:warning=Wrote {}", path.display());
        }

    */
    let payload_input = || expand_param!(Payload).variant(fun!(payload_new));
    let binding = binding.package(
        package!()
            .fun(fun!(payload_new).expand_return(payload_fields()))
            .fun(fun!(storage_with_payload).expand_param("payload", payload_input()))
            .fun(fun!(storage_put_opt).expand_param("p", payload_input())),
    );
    let binding = binding.package(encoding_constants().fun(fun!(encoding_factory_calls)));
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let jni = binding.build().expect("build supported declarations");
    jni.write_rust("bindings.rs").unwrap();
    let kotlin = out.join("kotlin");
    if kotlin.exists() {
        std::fs::remove_dir_all(&kotlin).unwrap();
    }
    jni.write_kotlin(&kotlin).unwrap();
}

// Check declaration macros with only the language adapter as a generator dependency.
const _: fn() = || {
    let _ = prebindgen_jni::expand_param!(i64).variant_self();
    let _ = prebindgen_jni::expand_return!(i64).field_self();
    let _ = prebindgen_jni::callback!(impl Fn(i64));
};
