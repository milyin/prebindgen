use prebindgen_c::{fun, CInputConfig, CInputConfigExt, CInputUnary, OpaqueLayout};
use syn::parse_quote as pq;

fn main() {
    let generation = prebindgen_c::Cbindgen::builder()
        .source(perftest_flat::PREBINDGEN_OUT_DIR)
        .prefix("bench")
        .opaque_ptr("storage", pq!(Storage))
        .opaque_ptr("label", pq!(String))
        .repr_c_struct("payload", pq!(Payload))
        .opaque_owned_struct(
            "batch",
            pq!(Vec<Payload>),
            OpaqueLayout::auto::<Vec<perftest_flat::Payload>>(),
        )
        .function(fun!(storage_put_by_take))
        .panic()
        // Isolate owned results and take. Keep projected slice input on both builds.
        .function(
            fun!(storage_put_slice).input(
                "payloads",
                CInputConfig::Unary {
                    operation: CInputUnary::Sequence,
                    child: Box::new(CInputConfig::call("borrow")),
                }
                .reconstruct(),
            ),
        )
        .panic()
        .function(fun!(storage_get_vec))
        .panic()
        .function(fun!(storage_get))
        .panic()
        .function(fun!(storage_new))
        .panic()
        .function(fun!(string_new))
        .panic()
        .function(fun!(string_matches))
        .panic()
        .function(fun!(control))
        .panic()
        .build()
        .unwrap();
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    generation.write_rust(out.join("bindings.rs")).unwrap();
    generation.write_header(out.join("bindings.h")).unwrap();
}
