//! Migrated from main; unsupported declarations remain commented in place.
use prebindgen_c::fun;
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
    cbindgen = cbindgen.opaque_ptr("calculator", pq!(Calculator));

    // `Error` is opaque (a boxed std error), marshalled to C as a `char*` message
    // via `error_get_message(&e)`; each fallible wrapper gains a `char **e` out-param.
    // `error_get_message` is consumed only as that message fn, so it is not also
    // declared as an exported `.function` — mark it ignored to silence the
    // "skipping undeclared" notice.
    /* Unsupported: this declaration requires unsupported conversions or builder options.
    cbindgen = cbindgen
            .opaque_error(pq!(Error), pq!(error_get_message))
            .ignore_function(pq!(error_get_message));
    */

    // String is opaque both in direct Box fields and as calculator_to_string's return.
    cbindgen = cbindgen
        .opaque_ptr("string", pq!(String))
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

    // The history-replay callback signature -> a `closure_value_t` closure struct
    // (`.base_name` gives the otherwise `f64`-derived struct a descriptive name).
    /* Unsupported: this declaration requires unsupported conversions or builder options.
    cbindgen = cbindgen
            .callback(pq!(impl Fn(f64) + Send + Sync + 'static))
            .base_name("value");
    */

    for function in [
        fun!(calculator_new),
        fun!(calculator_new_clone),
        fun!(calculator_get_value),
        fun!(calculator_get_count),
        fun!(calculator_to_string),
        fun!(labelled_new),
        fun!(labelled_echo),
        fun!(labelled_read),
        fun!(labelled_flip),
        fun!(labelled_rows),
        fun!(labelled_text),
        fun!(drawing_new),
        fun!(drawing_get_shape),
        fun!(shape_new_labeled),
        fun!(note_new_titled),
        fun!(note_new_sketched),
        fun!(note_new_after),
        fun!(note_value),
        fun!(note_emphatic),
        fun!(caption_new),
        // Unsupported signature: pq!(calculator_new_from_str),
        // Unsupported signature: pq!(calculator_apply),
        // Two consumed handles of one type, and one consumed beside one
        // borrowed: the two shapes the alias preflight covers. Both return
        // `Result`, so the rejection reaches the caller through `char **e`
        // rather than aborting.
        // Unsupported signature: pq!(calculator_merge),
        // Unsupported signature: pq!(calculator_absorb),
        fun!(foo_new),
        fun!(foo_get_id),
    ] {
        cbindgen = cbindgen.function(function).panic();
    }
    if cfg!(feature = "unstable") {
        cbindgen = cbindgen.function(fun!(calculator_reset)).panic();
    }

    /* Unsupported: these signatures require unsupported conversions.
    for function in [
            pq!(shape_area),
            pq!(shape_get_label),
            pq!(calculator_is),
            pq!(calculator_get_history),
            pq!(calculator_for_each),
        ] {
            cbindgen = cbindgen.function(function).panic();
        }
    */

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
