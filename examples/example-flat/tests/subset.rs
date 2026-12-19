use example_flat::*;

#[test]
fn entire_captured_surface_is_in_the_flat_subset() {
    // The capture contains mutually exclusive definitions of InsideFoo.
    for (target, has_inside_foo) in [
        ("x86_64-unknown-linux-gnu", true),
        ("aarch64-unknown-linux-gnu", true),
        ("i686-unknown-linux-gnu", false),
    ] {
        let source = prebindgen::Source::builder(PREBINDGEN_OUT_DIR)
            .enable_target_filtering(Some(target))
            .build();
        let flat = prebindgen_flat::Flat::<()>::parse(source.items_all()).unwrap();
        for name in ["inside_foo_default", "inside_foo_value"] {
            assert_eq!(
                flat.function(name).is_ok(),
                has_inside_foo,
                "{target} {name}"
            );
        }
        assert_eq!(
            flat.function("calculator_reset").is_ok(),
            cfg!(feature = "unstable"),
            "{target}"
        );
    }
}

#[test]
fn reduced_caption_retains_its_text() {
    let caption = caption_new(u64::MAX, "héllo\0world", true);
    assert_eq!(caption.text, "héllo\0world");
    assert_eq!(caption.id, u64::MAX);
    assert!(caption.emphatic);
}
