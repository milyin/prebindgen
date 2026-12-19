use prebindgen_c::COutputConfigExt;
use prebindgen_c::{expand_param, expand_return, fields, fun};
use prebindgen_c::{COutputConfig, COutputUnary};
use prebindgen_declarations::SequenceDelivery;
use syn::parse_quote as pq;

fn main() {
    let generation = prebindgen_c::Cbindgen::builder()
        .source(perftest_flat::PREBINDGEN_OUT_DIR)
        .prefix("bench")
        .opaque_ptr("storage", pq!(Storage))
        .opaque_ptr("label", pq!(Label))
        .expand(expand_return!(Payload).fields_into(fields!(unpack)))
        .expand(expand_param!(Payload).variant(fun!(borrow)))
        .function(
            fun!(storage_put_by_take)
                .expand_param("payload", expand_param!(Payload).variant(fun!(take))),
        )
        .panic()
        .function(
            fun!(storage_put_slice)
                .expand_param("payloads", expand_param!(&[Payload]).reconstruct()),
        )
        .panic()
        .output(COutputConfig::for_type(
            pq!(Vec<Payload>),
            COutputConfig::Unary {
                operation: COutputUnary::Sequence {
                    delivery: SequenceDelivery::Value,
                    mode: None,
                },
                child: Box::new(COutputConfig::auto()),
            },
        ))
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
