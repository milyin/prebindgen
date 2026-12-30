use prebindgen_c::{fun, Cbindgen};
use syn::parse_quote as pq;

fn main() {
    let mut builder = Cbindgen::builder()
        .source(perftest_flat::PREBINDGEN_OUT_DIR)
        .prefix("z")
        .opaque_ptr("query", pq!(Query))
        .opaque_ptr("keyexpr", pq!(KeyExpr))
        .opaque_ptr("encoding", pq!(Encoding))
        .opaque_ptr("zbytes", pq!(ZBytes))
        .enum_type("reply_key_expr", pq!(ReplyKeyExpr));
    for function in [
        fun!(query_emit),
        fun!(query_get_key_expr),
        fun!(keyexpr_as_str),
        fun!(query_get_payload),
        fun!(query_get_attachment),
        fun!(z_bytes_id),
        fun!(query_get_encoding),
        fun!(encoding_get_id),
        fun!(query_get_accepts_replies),
        fun!(query_drops),
        fun!(query_key_drops),
        fun!(query_key_clones),
        fun!(query_encoding_drops),
        fun!(query_encoding_clones),
        fun!(projection_drops),
        fun!(projection_clones),
    ] {
        builder = builder.function(function).panic();
    }
    let binding = builder.build().unwrap();
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    binding.write_rust(out.join("bindings.rs")).unwrap();
    binding.write_header(out.join("bindings.h")).unwrap();
}
