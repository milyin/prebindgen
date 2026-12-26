use super::*;

fn model(source: &str) -> CBindings {
    Flat::parse(
        syn::parse_file(source)
            .unwrap()
            .items
            .into_iter()
            .map(|item| (item, Default::default())),
    )
    .unwrap()
}

#[test]
fn cow_bytes_need_an_explicit_c_representation() {
    for (source, name) in [
        ("pub fn bytes()->Cow<'static,[u8]>{}", "bytes"),
        ("pub fn read(value:Cow<'_,[u8]>){}", "read"),
    ] {
        let result = Cbindgen::new(model(source))
            .function(DeclCFunction::new(syn::parse_str(name).unwrap()))
            .panic()
            .build();
        let error = result.err().unwrap();
        assert!(error.contains("C Cow byte"), "{error}");
        assert!(error.contains("explicit native owner"), "{error}");
    }
    Cbindgen::new(model(
        "pub type ByteCow=std::borrow::Cow<'static,[u8]>;pub fn bytes()->ByteCow{}",
    ))
    .opaque_ptr("cow", syn::parse_quote!(ByteCow))
    .function(fun!(bytes))
    .panic()
    .build()
    .unwrap();
    Cbindgen::new(model(
        "pub fn from_bytes(value:&[u8])->Cow<'_,[u8]>{}pub fn read(value:Cow<'_,[u8]>)->usize{}",
    ))
    .function(fun!(read).expand_param(
        "value",
        expand_param!(std::borrow::Cow<'_, [u8]>).variant(fun!(from_bytes)),
    ))
    .panic()
    .build()
    .unwrap();
}

#[test]
fn placeholder_reference_spelling_preserves_direct_c_loans() {
    let prepared = Cbindgen::new(model(
        "pub type Owner=String;pub fn view(owner:&'_ Owner)->&'_ Owner{}",
    ))
    .opaque_ptr("owner", syn::parse_quote!(Owner))
    .function(fun!(view))
    .panic()
    .prepare()
    .unwrap();
    let output = test_output(&prepared, "view");
    assert!(
        crate::group::result_packet_fields(&output.outcomes.success).all(
            |wire| matches!(&wire.kind,CWire::Pointer{pointer,..} if pointer.access==Access::Shared)
        )
    );
    assert!(!output.statements.to_string().contains("Clone"));
}

#[test]
fn cow_constructor_temporaries_cannot_back_escaping_c_loans() {
    Cbindgen::new(model(
        "pub fn static_cow()->Cow<'static,[u8]>{}pub fn loan(value:Cow<'static,[u8]>)->&[u8]{}",
    ))
    .function(fun!(loan).expand_param(
        "value",
        expand_param!(std::borrow::Cow<'static, [u8]>).variant(fun!(static_cow)),
    ))
    .panic()
    .build()
    .unwrap();
    let source="pub fn borrow(value:&Vec<u8>)->Cow<'_,[u8]>{}pub fn loan(value:Cow<'_,[u8]>)->&[u8]{}pub fn fixed(value:Cow<'_,[u8]>)->&'static [u8]{}";
    let input = || {
        expand_param!(std::borrow::Cow<'_, [u8]>)
            .variant(fun!(borrow).expand_param("value", expand_param!(&Vec<u8>).reconstruct()))
    };
    let result = Cbindgen::new(model(source))
        .function(fun!(loan).expand_param("value", input()))
        .panic()
        .build();
    let error = result.err().unwrap();
    assert!(
        error.contains("Cow input `value`") && error.contains("backing storage may expire"),
        "{error}"
    );
    Cbindgen::new(model(source))
        .function(fun!(fixed).expand_param("value", input()))
        .panic()
        .build()
        .unwrap();
    Cbindgen::new(model(source))
        .function(
            fun!(loan)
                .expand_param("value", input())
                .expand_return(expand_return!(&[u8]).field_self_cloned()),
        )
        .panic()
        .build()
        .unwrap();
}

#[test]
fn boxed_loans_keep_their_source_lifetime() {
    let source = "pub type Owner=String;
        pub fn view(owner:Box<&Owner>)->Box<&Owner>{}
        pub fn from_text(value:&str)->Cow<'_,str>{}
        pub fn temporary(value:Box<Cow<'_, str>>)->&str{}";
    let prepared = Cbindgen::new(model(source))
        .opaque_ptr("owner", syn::parse_quote!(Owner))
        .function(fun!(view))
        .panic()
        .prepare()
        .unwrap();
    let output = test_output(&prepared, "view");
    assert!(
        crate::group::result_packet_fields(&output.outcomes.success).any(
            |wire| matches!(&wire.kind,CWire::Pointer{pointer,..} if pointer.access==Access::Shared)
        )
    );
    let error = Cbindgen::new(model(source))
        .function(fun!(temporary).expand_param(
            "value",
            expand_param!(Cow<'_, str>).variant(fun!(from_text)),
        ))
        .panic()
        .build()
        .err()
        .unwrap();
    assert!(error.contains("backing storage may expire"), "{error}");
}

#[test]
fn cow_text_has_no_implicit_c_buffer() {
    let error = Cbindgen::new(model("pub fn output()->Box<Cow<'static,str>>{}"))
        .function(fun!(output))
        .panic()
        .build()
        .err()
        .unwrap();
    assert!(error.contains("explicit native owner"), "{error}");
}

#[test]
fn collection_inputs_cannot_borrow_row_storage() {
    for element in ["Box<Option<&str>>", "Option<Box<&[u8]>>"] {
        let source = format!("pub fn check(v: Vec<{element}>) {{}}");
        let error = Cbindgen::new(model(&source))
            .function(fun!(check))
            .panic()
            .build()
            .err()
            .expect("a row cannot return a reference to its decoded input");
        assert!(
            error.contains("collection reference elements"),
            "{element}: {error}"
        );
    }
}

#[test]
fn scoped_cow_constructor_needs_call_scoped_storage() {
    let source = "pub fn make(v: &str) -> Cow<'_, str> { Cow::Borrowed(v) }
        pub fn make_static(v: String) -> Cow<'static, str> { Cow::Owned(v) }
        pub fn owned(v: Vec<Box<Cow<'static, str>>>) {}
        pub fn check(v: Vec<Box<Cow<'_, str>>>) {}
        pub fn single(v: Box<Cow<'_, str>>) {}";
    let input = || expand_param!(std::borrow::Cow<'_, str>).variant(fun!(make));
    let error = Cbindgen::new(model(source))
        .function(fun!(check).expand_param("v", input()))
        .panic()
        .build()
        .err()
        .expect("the constructed Cow cannot outlive its row");
    assert!(
        error.contains("scoped Cow") && error.contains("row"),
        "{error}"
    );
    Cbindgen::new(model(source))
        .function(fun!(owned).expand_param(
            "v",
            expand_param!(Cow<'static, str>).variant(fun!(make_static)),
        ))
        .panic()
        .function(fun!(single).expand_param("v", input()))
        .panic()
        .build()
        .unwrap();
}

#[test]
fn shared_box_cannot_lend_a_mutable_byte_view() {
    let error = Cbindgen::new(model(
        "pub type Owner = Box<&'static mut [u8]>;
         pub fn check(v: &Owner) -> &Box<&'static mut [u8]> { v }",
    ))
    .opaque_ptr("owner", syn::parse_quote!(Owner))
    .function(fun!(check))
    .panic()
    .build()
    .err()
    .expect("a shared box cannot grant exclusive access");
    assert!(
        error.contains("mutable reference") && error.contains("shared"),
        "{error}"
    );
}

#[test]
fn mutable_numeric_inputs_and_outputs_use_writable_views() {
    for element in [
        "i8", "i16", "i32", "i64", "isize", "u8", "u16", "u32", "u64", "usize", "f32", "f64",
    ] {
        let source = format!(
            "pub fn slice(v:&mut [{element}])->&mut [{element}]{{}}
            pub fn fixed(v:&mut [{element};3])->&mut [{element};3]{{}}"
        );
        let generated = Cbindgen::new(model(&source))
            .function(fun!(slice))
            .panic()
            .function(fun!(fixed))
            .panic()
            .build()
            .unwrap();
        let numeric = format!("pb_{element}_slice_view_mut");
        let slice = if element == "u8" {
            "pb_buffer_view_mut"
        } else {
            &numeric
        };
        assert!(generated
            .header
            .contains(&format!("{slice} pb_slice({slice} ")));
        assert!(generated
            .header
            .contains(&format!("{numeric} pb_fixed({numeric} ")));
        assert!(!generated.rust.contains("OutputRows"));
        assert!(!generated.header.contains("rows_free"));
    }
}

#[test]
fn incompatible_mutable_collection_inputs_and_outputs_remain_rejected() {
    for ty in ["[bool]", "[char; 2]", "[i128]", "[u128; 2]", "[Item]"] {
        let source =
            format!("pub struct Item{{pub id:i64}} pub fn loan(v:&mut {ty})->&mut {ty}{{}}");
        assert!(
            Cbindgen::new(model(&source))
                .function(fun!(loan))
                .panic()
                .build()
                .is_err(),
            "{ty}"
        );
        let source = format!("pub struct Item{{pub id:i64}} pub fn loan()->&'static mut {ty}{{}}");
        assert!(
            Cbindgen::new(model(&source))
                .function(fun!(loan))
                .panic()
                .build()
                .is_err(),
            "{ty}"
        );
    }
    let input: syn::Item = syn::parse_quote!(
        pub fn loan(v: &'static mut [i64]) {}
    );
    let error = CBindings::parse([(input, Default::default())])
        .err()
        .unwrap();
    assert!(error.contains("explicit reference lifetimes"), "{error}");
    let source = "pub fn loan()->&'static mut [i64]{}";
    assert!(Cbindgen::new(model(source))
        .function(fun!(loan).expand_return(expand_return!(&mut [i64]).field_self_cloned()))
        .panic()
        .build()
        .is_err());
}

#[test]
fn mutable_opaque_callback_arguments_use_direct_pointers() {
    let source =
        "pub struct Item{pub id:i64} pub fn emit(cb:impl Fn(&mut Item, Option<&mut Item>)){}";
    let generated = Cbindgen::new(model(source))
        .opaque_ptr("item", syn::parse_quote!(Item))
        .function(fun!(emit))
        .panic()
        .build()
        .unwrap();
    assert!(generated
        .header
        .contains("void (*run)(void *context, pb_item * arg0, pb_item * arg1)"));
    assert!(generated
        .header
        .contains("exclusive access for the duration of run"));
    assert!(!generated.rust.contains("Box::new("));

    for arg in ["&mut i64", "&mut [i64]", "Vec<&mut Item>"] {
        let source = format!("pub struct Item{{pub id:i64}} pub fn emit(cb:impl Fn({arg})){{}}");
        assert!(
            Cbindgen::new(model(&source))
                .opaque_ptr("item", syn::parse_quote!(Item))
                .function(fun!(emit))
                .panic()
                .build()
                .is_err(),
            "{arg}"
        );
    }
}

#[test]
fn mutable_fixed_array_header_documents_the_parameter_extent() {
    let source = "
        pub fn fixed(values: &mut [f64; 3]) {}
        pub fn empty(values: &mut [f64; 0]) {}
        pub fn slice(values: &mut [f64]) {}
        pub fn optional(values: Option<&mut [f64; 2]>) {}
    ";
    let header = Cbindgen::new(model(source))
        .function(fun!(fixed))
        .panic()
        .function(fun!(empty))
        .panic()
        .function(fun!(slice))
        .panic()
        .function(fun!(optional))
        .panic()
        .build()
        .unwrap()
        .header;
    let storage = "If len is nonzero, data must be non-null and point to len initialized, correctly aligned elements.";
    for (name, extent) in [("fixed", 3), ("empty", 0)] {
        assert!(
            header.contains(&format!(
                "/* p0_w1 (values): Fixed-array input requires len == {extent}. {storage} */\nvoid pb_{name}(pb_f64_slice_view_mut p0_w1);"
            )),
            "{header}"
        );
    }
    assert!(header.contains(&format!(
        "When present, fixed-array input requires len == 2. {storage}"
    )));
    assert!(header.contains("\nvoid pb_slice(pb_f64_slice_view_mut p0_w1);"));
    assert!(!header.contains(&format!("{storage} */\nvoid pb_slice(")));
    assert!(header.contains("A null input data pointer is valid only for len zero."));
}

#[test]
fn mutable_fixed_array_constructor_argument_keeps_its_extent() {
    let source = "
        pub struct Item { pub id: i64 }
        pub fn make(values: &mut [i64; 4]) -> Item {}
        pub fn consume(item: Item) {}
    ";
    let header = Cbindgen::new(model(source))
        .function(fun!(consume).expand_param("item", expand_param!(Item).variant(fun!(make))))
        .panic()
        .build()
        .unwrap()
        .header;
    assert!(header.contains("requires len == 4."), "{header}");
}

#[test]
fn mutable_fixed_array_inputs_print_decimal_lengths() {
    // Rust reads 010 as ten, while C reads it as octal eight.
    let source = "
        pub fn direct(v: &mut [i64; 010]) {}
        pub struct Item { pub id: i64 }
        pub fn make(v: &mut [i64; 010]) -> Item {}
        pub fn consume(item: Item) {}
    ";
    let header = Cbindgen::new(model(source))
        .function(fun!(direct))
        .panic()
        .function(fun!(consume).expand_param("item", expand_param!(Item).variant(fun!(make))))
        .panic()
        .build()
        .unwrap()
        .header;
    for name in ["direct", "consume"] {
        let declaration = format!("void pb_{name}(");
        let comment = header
            .split_once(&declaration)
            .unwrap()
            .0
            .lines()
            .last()
            .unwrap();
        assert!(comment.contains("requires len == 10."), "{comment}");
    }
}

#[test]
fn mutable_fixed_array_direct_input_rejects_symbolic_length() {
    let error = Cbindgen::new(model("pub fn direct(v: &mut [i64; WIDTH]) {}"))
        .function(fun!(direct))
        .panic()
        .build()
        .err()
        .expect("direct input must specify an exact length");
    assert!(
        error.contains("WIDTH") && error.contains("integer literal"),
        "{error}"
    );
}

#[test]
fn mutable_fixed_array_constructor_input_rejects_symbolic_length() {
    let source = "
        pub struct Item { pub id: i64 }
        pub fn make(v: &mut [i64; WIDTH]) -> Item {}
        pub fn consume(item: Item) {}
    ";
    let error = Cbindgen::new(model(source))
        .function(fun!(consume).expand_param("item", expand_param!(Item).variant(fun!(make))))
        .panic()
        .build()
        .err()
        .expect("constructor input must specify an exact length");
    assert!(
        error.contains("WIDTH") && error.contains("integer literal"),
        "{error}"
    );
}

#[test]
fn qualified_mutable_byte_slice_has_matching_input_and_output_types() {
    let generated = Cbindgen::new(model(
        "pub fn echo(v: &mut [::core::primitive::u8]) -> &mut [::core::primitive::u8] {}",
    ))
    .function(fun!(echo))
    .panic()
    .build()
    .unwrap();
    assert!(generated
        .header
        .contains("pb_u8_slice_view_mut pb_echo(pb_u8_slice_view_mut "));
}

#[test]
fn shared_box_cannot_lend_a_mutable_numeric_view() {
    let error = Cbindgen::new(model(
        "pub type Owner = Box<&'static mut [i64]>;
         pub fn check(v: &Owner) -> &Box<&'static mut [i64]> { v }",
    ))
    .opaque_ptr("owner", syn::parse_quote!(Owner))
    .function(fun!(check))
    .panic()
    .build()
    .err()
    .expect("a shared box cannot grant exclusive access");
    assert!(error.contains("shared"), "{error}");
}

#[test]
fn mutable_opaque_callbacks_borrow_inline_owners_and_reject_copy_projections() {
    let source = "pub struct Item{pub id:i64} pub fn emit(cb:impl Fn(&mut Item)){}";
    let generated = Cbindgen::new(model(source))
        .opaque_owned_struct("item", syn::parse_quote!(Item), OpaqueLayout::auto::<i64>())
        .function(fun!(emit))
        .panic()
        .build()
        .unwrap();
    assert!(generated
        .header
        .contains("void (*run)(void *context, pb_item * arg0)"));
    assert!(Cbindgen::new(model(source))
        .opaque_ptr("item", syn::parse_quote!(Item))
        .expand(expand_return!(&mut Item).field_self_cloned())
        .function(fun!(emit))
        .panic()
        .build()
        .is_err());
}

#[test]
fn callback_result_documents_the_constructor_array_extent() {
    let generate = |length| {
        let source = format!("
            pub struct Item {{ pub id: i64 }}
            pub fn make(v: &mut [i64; {length}]) -> Item {{ v[{length}-1] = 1; Item {{ id: v[0] }} }}
            pub fn emit(cb: impl Fn() -> Item) {{ cb(); }}
        ");
        Cbindgen::new(model(&source))
            .expand(expand_param!(Item).variant(fun!(make)))
            .function(fun!(emit))
            .panic()
            .build()
            .unwrap()
            .header
    };
    let four = generate(4);
    let eight = generate(8);
    assert_ne!(four, eight);
    for (header, length) in [(four, 4), (eight, 8)] {
        assert!(
            header.contains(&format!(
                "requires len == {length}. */\n    pb_i64_slice_view_mut (*run)(void *context);"
            )),
            "{header}"
        );
    }
}

#[test]
fn callback_array_requirement_follows_the_tagged_result_member() {
    let source = "
        pub struct Item { pub id: i64 }
        pub fn make(v: &mut [i64; 0x10usize]) -> Item {}
        pub enum Reply { Ready { item: Item }, Empty }
        pub fn emit(cb: impl Fn() -> Reply) {}
    ";
    let header = Cbindgen::new(model(source))
        .expand(
            expand_param!(Reply).variant_with(CInputConfig::enum_variants(
                vec![vec![CInputConfig::call("make")], vec![]],
                true,
            )),
        )
        .tagged_union("reply", syn::parse_quote!(Reply))
        .function(fun!(emit))
        .panic()
        .build()
        .unwrap()
        .header;
    assert!(
        header.contains("requires len == 16. */\n        pb_i64_slice_view_mut item;"),
        "{header}"
    );
}

#[test]
fn callback_result_cannot_hide_a_symbolic_array_length() {
    let source = "
        pub struct Item { pub id: i64 }
        pub fn make(v: &mut [i64; WIDTH]) -> Item {}
        pub fn emit(cb: impl Fn() -> Item) {}
    ";
    let error = Cbindgen::new(model(source))
        .expand(expand_param!(Item).variant(fun!(make)))
        .function(fun!(emit))
        .panic()
        .build()
        .err()
        .expect("the C caller needs an exact element count");
    assert!(error.contains("integer literal"), "{error}");
}

#[test]
fn callback_array_requirements_follow_the_result_fields_and_rows() {
    let source = "
        pub struct Item { pub id: i64 }
        pub fn make(a: &mut [i64; 2], b: &mut [i64], c: &mut [i64; 7]) -> Item {}
        pub fn one(cb: impl Fn() -> Item) {}
        pub fn many(cb: impl Fn() -> Vec<Item>) {}
    ";
    let header = Cbindgen::new(model(source))
        .expand(expand_param!(Item).variant(fun!(make)))
        .function(fun!(one))
        .panic()
        .function(fun!(many))
        .panic()
        .build()
        .unwrap()
        .header;
    for (field, length) in [(0, 2), (2, 7)] {
        let declaration =
            format!("requires len == {length}. */\n    pb_i64_slice_view_mut v{field};");
        assert_eq!(header.matches(&declaration).count(), 2, "{header}");
    }
    assert_eq!(header.matches("requires len ==").count(), 4);
}
