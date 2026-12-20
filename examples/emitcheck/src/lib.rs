//! Compile the generated JNI callback against the same source used by the
//! builder. No JVM is needed and the fixture functions never run.

#![allow(unused_variables)]
pub mod myflat;
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

#[test]
fn emits_sample_callback_projection() {
    // Guard coverage of the sole export. The include! above lets rustc check
    // the calls and field accesses even when building without tests.
    let rust = include_str!(concat!(env!("OUT_DIR"), "/bindings.rs"));
    for required in [
        "fn Java_io_prebindgen_emitcheck_JNINative_call_1z_1sample_1sub_1",
        "myflat::z_sample_sub(",
        "myflat::z_sample_to_struct(",
        "myflat::z_keyexpr_as_str(",
        ".opt_plain",
        ".opt_boxed",
        ".seq_cow",
        ".text_boxed",
        ".text_cow",
        ".seq_plain",
        ".text_plain",
    ] {
        assert!(
            rust.contains(required),
            "missing generated Rust: {required}"
        );
    }
}
