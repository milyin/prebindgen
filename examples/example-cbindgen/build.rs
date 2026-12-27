//! Migrated from main; unsupported declarations remain commented in place.
use prebindgen_c::{fun, COutputConfig, COutputConfigExt, COutputUnary};
use prebindgen_declarations::{ProjectionMode, SequenceDelivery};
use syn::parse_quote as pq;

fn main() {
    // The C / cbindgen adapter. Name-mangling rules turn each Rust type/function
    // into its C name, so no per-item `.name(...)` is needed.
    let mut cbindgen = prebindgen_c::Cbindgen::builder()
        .source(example_flat::PREBINDGEN_OUT_DIR)
        /* Unsupported: old C output naming or memory policy.
        .source_module(pq!(example_flat))
        */
                // Single universal freer for the `char*` data the layer hands out
                // (the `String` returns). Opaque handles keep their typed `*_drop`.
                /* Unsupported: old C output naming or memory policy.
        .free_memory_function("example_free")
        */
                // `Calculator` -> `calculator_t` / `calculator_drop`; the base defaults to
                // the snake_case of the Rust short name (no `mangle_rust_type` override).
                /* Unsupported: old C output naming or memory policy.
        .mangle_type_name(|base| format!("{base}_t"))
        */
                /* Unsupported: old C output naming or memory policy.
        .mangle_destructor(|base| format!("{base}_drop"))
        */
                /* Unsupported: old C output naming or memory policy.
        .mangle_callback(|bases| format!("closure_{}_t", bases.join("_")))
        */
                // Keep the Rust function names verbatim as the exported C symbols.
                /* Unsupported: old C output naming or memory policy.
        .mangle_function(|n| n.to_string())
        */
        .prefix("example");

    // The opaque `Calculator` handle (Box-owned; `example_drop_calculator` generated).
    cbindgen = cbindgen
        .opaque_ptr("calculator", pq!(Calculator))
        // Copy straight into owned C rows. An empty slice needs no storage.
        .function(fun!(calculator_get_history).output(COutputConfig::Unary {
            operation: COutputUnary::Sequence {
                delivery: SequenceDelivery::Value,
                mode: Some(ProjectionMode::Borrowed),
            },
            child: Box::new(COutputConfig::auto()),
        }))
        .panic();

    // String is opaque both in direct Box fields and as calculator_to_string's return.
    cbindgen = cbindgen
        .opaque_ptr("string", pq!(String))
        .opaque_error(pq!(Error), fun!(error_get_message))
        .enum_type("operation", pq!(Operation))
        .repr_c_struct("foo", pq!(Foo))
        .repr_c_struct("labelled", pq!(Labelled))
        .data_struct("drawing", pq!(Drawing))
        .data_struct("caption", pq!(Caption))
        .tagged_union("shape", pq!(Shape))
        .tagged_union("note", pq!(Note))
        .convert(
            prebindgen_c::convert!(Millis)
                .input(fun!(millis_from_raw))
                .output(fun!(millis_to_raw)),
        );

    // Select declarations for the binding target, including when a test
    // deliberately requests a target different from Cargo's.
    println!("cargo:rerun-if-env-changed=PREBINDGEN_BINDING_TARGET");
    let target = std::env::var("PREBINDGEN_BINDING_TARGET")
        .unwrap_or_else(|_| std::env::var("TARGET").unwrap());
    // Match the source's target_arch cfg even for triples such as aarch64_be.
    let triple = prebindgen::TargetTriple::parse(&target).expect("parse binding target");
    if matches!(triple.arch(), Some("x86_64" | "aarch64")) {
        cbindgen = cbindgen
            .enum_type("inside_foo", pq!(InsideFoo))
            .function(fun!(inside_foo_default))
            .panic()
            .function(fun!(inside_foo_value))
            .panic();
    }

    for function in [
        fun!(calculator_new),
        fun!(calculator_new_clone),
        fun!(calculator_get_value),
        fun!(calculator_get_count),
        fun!(calculator_is),
        fun!(calculator_to_string),
        fun!(calculator_for_each),
        fun!(labelled_new),
        fun!(labelled_echo),
        fun!(labelled_read),
        fun!(labelled_flip),
        fun!(labelled_rows),
        fun!(labelled_text),
        fun!(drawing_new),
        fun!(drawing_get_shape),
        fun!(shape_new_empty),
        fun!(shape_new_circle),
        fun!(shape_new_rect),
        fun!(shape_new_labeled),
        fun!(shape_area),
        fun!(shape_get_label),
        fun!(note_new_silent),
        fun!(note_new_flagged),
        fun!(note_new_titled),
        fun!(note_new_sketched),
        fun!(note_new_after),
        fun!(note_value),
        fun!(note_emphatic),
        fun!(caption_new),
        fun!(foo_new),
        fun!(foo_get_id),
    ] {
        cbindgen = cbindgen.function(function).panic();
    }
    for function in [
        fun!(calculator_new_from_str),
        fun!(calculator_apply),
        fun!(calculator_merge),
        fun!(calculator_absorb),
        fun!(shape_try_area),
    ] {
        cbindgen = cbindgen.function(function);
    }
    if cfg!(feature = "unstable") {
        cbindgen = cbindgen.function(fun!(calculator_reset)).panic();
    }

    cbindgen = cbindgen
        .opaque_ptr("local_counter", pq!(LocalCounter))
        .function(fun!(local_counter_new))
        .panic()
        .function(fun!(local_counter_value))
        .panic()
        .function(fun!(local_counter_label))
        .panic();

    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let generation = cbindgen
        .target(target)
        .build()
        .expect("build supported declarations");
    generation.write_rust(out.join("bindings.rs")).unwrap();
    generation.write_header(out.join("bindings.h")).unwrap();
}

// Check that declaration macros work without a direct prebindgen-declarations dependency.
const _: fn() = || {
    let _ = prebindgen_c::expand_param!(i64).variant_self();
    let _ = prebindgen_c::expand_return!(i64).field_self();
    let _ = prebindgen_c::callback!(impl Fn(i64));
};
