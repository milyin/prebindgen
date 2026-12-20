use super::*;
#[derive(Clone, Debug, PartialEq)]
struct TestInput(u8);
#[derive(Clone, Debug, PartialEq)]
struct TestOutput(u32);
struct TestSchema;
impl Schema for TestSchema {
    type Parameter = Option<TestInput>;
    type Return = Option<TestOutput>;
    type Module = ();
    type Function = ();
    type Type = ();
    type Field = ();
    type Variant = ();
    type Record = ();
    type Enum = ();
    type PayloadEnum = ();
}
fn parse(text: &str) -> Result<Flat<TestSchema>> {
    let items = syn::parse_file(text).unwrap().items;
    Flat::parse(items.into_iter().map(|i| {
        (
            i,
            SourceLocation {
                crate_name: Some("source-crate".into()),
                ..Default::default()
            },
        )
    }))
}
#[test]
fn qualifies_names_without_merging_occurrences() {
    let flat = parse("pub type Key = crate::Inner; pub fn f(x:Key,y:Key)->Key{}").unwrap();
    let mut flat = flat
        .map_slots(
            |_, _| Ok(Some(TestInput(0))),
            |_, _| Ok(Some(TestOutput(0))),
        )
        .unwrap();
    let f = flat.function_mut("f").unwrap();
    f.params[0].ty.slot = Some(TestInput(1));
    f.params[1].ty.slot = Some(TestInput(2));
    f.ret.slot = Some(TestOutput(3));
    assert_eq!(f.params[0].ty.slot, Some(TestInput(1)));
    assert_eq!(f.params[1].ty.slot, Some(TestInput(2)));
    assert_eq!(f.ret.slot, Some(TestOutput(3)));
    assert_eq!(type_key(&f.ret.ty), "source_crate :: Key");
    assert_eq!(f.path.to_token_stream().to_string(), "source_crate :: f");
}
#[test]
fn tuple_fields_retain_indices_and_qualified_types() {
    let flat = parse("pub struct Pair(pub Millis, pub i32); pub struct Millis(pub u64);").unwrap();
    let pair = flat.record_by_key("source_crate :: Pair").unwrap();
    assert_eq!(pair.fields.len(), 2);
    for (index, field) in pair.fields.iter().enumerate() {
        assert_eq!(field.member, syn::Member::from(index));
        assert_eq!(field.key(), index.to_string());
        assert_eq!(field.property(), format!("v{index}"));
    }
    assert_eq!(type_key(&pair.fields[0].ty), "source_crate :: Millis");
    assert_eq!(type_key(&pair.fields[1].ty), "i32");
    let millis = flat.record(&pair.fields[0].ty).unwrap();
    assert_eq!(millis.fields[0].member, syn::Member::from(0));
    assert_eq!(type_key(&millis.fields[0].ty), "u64");
}

#[test]
fn rejects_duplicates_and_unknown_types() {
    assert!(parse("pub type Key=String; pub fn Key(){}").is_err());
    assert!(parse("pub fn f(x:Undeclared){}").is_err());
}

#[test]
fn static_references_are_allowed_only_in_source_returns() {
    parse("pub type Child=String;pub fn fixed()->Option<&'static Child>{}").unwrap();
    for source in [
        "pub type Child=String;pub fn keep(value:&'static Child){}",
        "pub fn keep(value:Option<&'static str>){}",
        "pub fn keep(callback:impl Fn(&'static str)){}",
        "pub fn keep(callback:impl Fn()->&'static str){}",
        "pub struct Row{pub value:&'static str}",
        "pub struct Row(pub &'static str);",
    ] {
        let error = parse(source).unwrap_err();
        assert!(
            error.contains("explicit reference lifetimes"),
            "{source}: {error}"
        );
    }
}

#[test]
fn placeholder_reference_lifetimes_normalize_in_signatures() {
    let model = parse("pub type Owner=String;pub fn ordinary(value:&Owner)->Option<&Owner>{}pub fn explicit(value:&'_ Owner)->Option<&'_ Owner>{}pub fn callback(value:impl Fn(&'_ Owner,Option<&'_ str>)){}").unwrap();
    let ordinary = model.function("ordinary").unwrap();
    let explicit = model.function("explicit").unwrap();
    assert!(same_type(
        &ordinary.params[0].ty.ty,
        &explicit.params[0].ty.ty
    ));
    assert!(same_type(&ordinary.ret.ty, &explicit.ret.ty));
    let callback = callback_signature(&model.function("callback").unwrap().params[0].ty.ty)
        .unwrap()
        .unwrap();
    assert!(same_type(&callback.arguments[0], &ordinary.params[0].ty.ty));
    assert_eq!(type_key(&callback.arguments[1]), "Option < & str >");
    for source in [
        "pub fn read<'a>(value:&'a str)->&'a str{}",
        "pub fn callback(value:impl for<'a> Fn(&'a str)){}",
        "pub struct View<'a>{pub text:&'a str}",
    ] {
        assert!(parse(source).is_err(), "{source}");
    }
}

#[test]
fn byte_cow_source_forms_are_canonical_without_general_lifetime_support() {
    for spelling in ["Cow", "std::borrow::Cow", "::alloc::borrow::Cow"] {
        for lifetime in ["'_", "'static"] {
            let model = parse(&format!(
                "pub fn bytes()->{spelling}<{lifetime},[::core::primitive::u8]>{{}}"
            ))
            .unwrap();
            let result = &model.function("bytes").unwrap().ret.ty;
            assert!(is_cow_bytes(result));
            assert_eq!(
                type_key(result),
                format!(":: std :: borrow :: Cow < {lifetime} , [u8] >")
            );
        }
    }
    for result in [
        "unrelated::Cow<'_,[u8]>",
        "Cow<'_,Unknown>",
        "Box<Unknown>",
        "Box<u8, u8>",
        "unrelated::Box<i32>",
        "std::boxed::<i8>::Box<u8>",
        "Cow<'a,[u8]>",
        "Cow<'_,[u8],u8>",
    ] {
        assert!(
            parse(&format!("pub fn bytes()->{result}{{}}")).is_err(),
            "{result}"
        );
    }
    let inferred = parse("pub fn bytes(value:&[u8])->Cow<[u8]>{}").unwrap();
    assert_eq!(
        type_key(&inferred.function("bytes").unwrap().ret.ty),
        ":: std :: borrow :: Cow < '_ , [u8] >"
    );
}
#[test]
fn wrappers_qualify_payloads_and_preserve_layers() {
    let model = parse(
        "pub struct Row { pub text: Box<Cow<'static, str>> }
        pub fn rows(arg: alloc::boxed::Box<Option<Box<Row>>>) -> ::std::boxed::Box<Cow<[Row]>> {}",
    )
    .unwrap();
    let f = model.function("rows").unwrap();
    let row = box_inner(option_inner(box_inner(&f.params[0].ty.ty).unwrap()).unwrap()).unwrap();
    let (lifetime, slice) = cow_parts(box_inner(&f.ret.ty).unwrap()).unwrap();
    assert_eq!(lifetime.ident, "_");
    assert!(matches!(slice, Type::Slice(s) if same_type(&s.elem, row)));
    assert_eq!(
        type_key(&model.record(row).unwrap().fields[0].ty),
        ":: std :: boxed :: Box < :: std :: borrow :: Cow < 'static , str > >"
    );
}
#[test]
fn refuses_unsupported_syntax_without_dropping_it() {
    for source in [
        "pub async fn f(){}",
        "pub fn f<T>(x:T){}",
        "pub fn f(x:Option<Unknown>){}",
        "pub struct X{field:String}",
        "pub struct X(pub i64, String);",
        "pub struct X<T>(pub T);",
        "pub struct X(#[cfg(unix)] pub i64, pub String);",
        "pub struct X(pub Unknown);",
        "pub struct X;",
        "fn f(){}",
        "pub enum E<T>{A(T)}",
    ] {
        assert!(parse(source).is_err(), "{source}");
    }
}
#[test]
fn mapping_visits_only_boundary_slots_and_preserves_source_structure() {
    let flat =
        parse("pub struct Payload{pub data:Vec<u8>} pub fn f(x:Payload)->Payload{}").unwrap();
    let guards = flat.guards.clone();
    let mut inputs = Vec::new();
    let mut outputs = Vec::new();
    let mapped = flat
        .map_slots(
            |ty, _| {
                inputs.push(type_key(ty));
                Ok(Some(TestInput(7)))
            },
            |ty, _| {
                outputs.push(type_key(ty));
                Ok(Some(TestOutput(42)))
            },
        )
        .unwrap();
    assert_eq!(inputs, ["source_crate :: Payload"]);
    assert_eq!(outputs, ["source_crate :: Payload"]);
    let field = &mapped.records().next().unwrap().fields[0];
    assert_eq!(field.key(), "data");
    assert_eq!(type_key(&field.ty), "Vec < u8 >");
    let f = mapped.function("f").unwrap();
    assert_eq!(f.params[0].ty.slot, Some(TestInput(7)));
    assert_eq!(f.ret.slot, Some(TestOutput(42)));
    assert_eq!(f.location.crate_name.as_deref(), Some("source-crate"));
    assert_eq!(mapped.guards, guards);
}

#[test]
fn selected_sources_ignore_unbound_shapes_but_validate_reachable_ones() {
    let source = "pub type Handle = hidden::Private; #[non_exhaustive] pub enum Unsupported { A(i32) } pub fn make() -> Handle {} pub fn bad(x: Unsupported) {}";
    let items = || {
        syn::parse_file(source)
            .unwrap()
            .items
            .into_iter()
            .map(|i| (i, Default::default()))
    };
    let flat = Flat::<TestSchema>::parse_selected(items(), &["make".into()], &[]).unwrap();
    assert_eq!(flat.functions.len(), 1);
    assert!(flat.types.contains_key("Handle"));
    assert!(!flat.types.contains_key("Unsupported"));
    assert!(
        Flat::<TestSchema>::parse_selected(items(), &["bad".into()], &[])
            .unwrap_err()
            .contains("non-exhaustive")
    );
}

#[test]
fn raw_selectors_match_plain_names_and_reachable_types_must_be_unique() {
    let source = "pub struct r#Value { pub n: i64 }
                  pub fn read(value: Value) -> i64 {}
                  pub const LIMIT: i64 = 7;";
    let select = |text: &str| {
        let items = syn::parse_file(text).unwrap().items;
        Flat::<TestSchema>::parse_selected_with_constants(
            items.into_iter().map(|item| (item, Default::default())),
            &["r#read".into()],
            &[],
            &["r#LIMIT".into()],
        )
    };
    let mut flat = select(source).unwrap();
    assert_eq!(
        flat.constant("r#LIMIT").unwrap().path,
        syn::parse_quote!(crate::LIMIT)
    );
    let read = flat.function_mut("r#read").unwrap();
    assert_eq!(read.path, syn::parse_quote!(crate::read));
    assert_eq!(read.params[0].ty.ty, syn::parse_quote!(crate::r#Value));
    let duplicate = format!("{source} pub struct Value {{ pub n: i64 }}");
    assert_eq!(
        select(&duplicate).unwrap_err(),
        "duplicate flat name `Value`"
    );
}

#[test]
fn selected_record_fields_retain_transitive_source_types() {
    let items = syn::parse_file("pub type Key = hidden::Key; pub struct Record { pub key: Key } pub fn read(r: &Record) -> String {} pub fn unrelated(x: Option<u64>) {}").unwrap().items;
    let flat = Flat::<TestSchema>::parse_selected(
        items.into_iter().map(|i| (i, Default::default())),
        &["read".into()],
        &[],
    )
    .unwrap();
    assert!(flat.types.contains_key("Key"));
    assert!(flat.types.contains_key("Record"));
    assert!(!flat.functions.contains_key("unrelated"));
}

#[test]
fn primitives_keep_their_rust_syntax_without_accepting_lookalikes() {
    let f = parse("pub fn f(x: ::core::primitive::i64) -> std::primitive::char {} ").unwrap();
    assert_eq!(
        Primitive::from_type(&f.function("f").unwrap().params[0].ty.ty),
        Some(Primitive::I64)
    );
    assert_eq!(
        Primitive::from_type(&f.function("f").unwrap().ret.ty),
        Some(Primitive::Char)
    );
    assert!(parse("pub fn f(x: unrelated::i64) {} ").is_err());
}

#[test]
fn named_object_size_is_checked_by_rust_layout() {
    let dir = tempfile::tempdir().unwrap();
    for (source, valid) in [
        ("pub struct Empty {}", false),
        ("pub struct Empty { pub nothing: () }", false),
        ("pub type Empty = ();", false),
        ("pub type Empty = [u8; 0];", false),
        (
            "mod hidden { pub struct Token; } pub type Empty = hidden::Token;",
            false,
        ),
        ("pub struct Object { pub byte: u8, pub nothing: () }", true),
        ("pub type Object = std::rc::Rc<std::cell::Cell<u64>>;", true),
        ("pub fn no_result() {}", true),
    ] {
        let items = syn::parse_file(source).unwrap().items;
        let flat = Flat::<TestSchema>::parse(items.into_iter().filter_map(|i| {
            (!matches!(i, syn::Item::Mod(_))).then_some((
                i,
                SourceLocation {
                    crate_name: Some("source_crate".into()),
                    ..Default::default()
                },
            ))
        }))
        .unwrap()
        .map_slots(|_, slot| Ok(slot), |_, slot| Ok(slot))
        .unwrap();
        let guards = flat.guards.iter().map(ToTokens::to_token_stream);
        let file = dir.path().join("size_check.rs");
        std::fs::write(
            &file,
            format!(
                "pub mod source_crate {{ {source} }} {}",
                quote::quote!(#(#guards)*)
            ),
        )
        .unwrap();
        let output = std::process::Command::new("rustc")
            .args([
                "--edition=2021",
                "--crate-type=lib",
                "--emit=metadata",
                "--out-dir",
            ])
            .arg(dir.path())
            .arg(&file)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.success(), valid, "{source}: {stderr}");
        if !valid {
            assert!(
                stderr.contains("flat object `Empty` must have nonzero size"),
                "{stderr}"
            );
        }
    }
}

#[test]
fn options_preserve_payload_types_and_reject_malformed_arguments() {
    let flat=parse("pub struct Item {pub value:i64} pub fn f(x:Option<&Item>)->core::option::Option<std::option::Option<Item>> {}").unwrap();
    let f = flat.function("f").unwrap();
    assert!(type_key(option_inner(&f.params[0].ty.ty).unwrap()).contains("Item"));
    assert!(option_inner(option_inner(&f.ret.ty).unwrap()).is_some());
    for source in [
        "pub fn f(x:Option<i64,i64>){}",
        "pub fn f(x:Option<3>){}",
        "pub fn f(x:Something::Option<i64>){}",
    ] {
        assert!(parse(source).is_err());
    }
}

#[test]
fn fieldless_enum_source_metadata_survives_selection_and_slot_mapping() {
    let flat = parse("pub enum Code { A = -3, B, C = 8 } pub struct Record { pub code: Option<Code> } pub fn echo(x: Record) -> Record {}").unwrap();
    let source = &flat.enum_by_key("source_crate :: Code").unwrap();
    assert_eq!(
        source
            .variants
            .iter()
            .map(|v| v.name.to_string())
            .collect::<Vec<_>>(),
        ["A", "B", "C"]
    );
    assert!(source.variants[1].discriminant.is_none());
    let mapped = flat
        .map_slots(
            |_, _| Ok(Some(TestInput(0))),
            |_, _| Ok(Some(TestOutput(0))),
        )
        .unwrap();
    assert_eq!(mapped.enums().count(), 1);
    assert_eq!(
        mapped
            .enum_by_key("source_crate :: Code")
            .unwrap()
            .variants
            .len(),
        3
    );
    for bad in [
        "enum E { A }",
        "pub enum E<T> { A }",
        "pub enum E {}",
        "pub enum E { #[cfg(test)] A, B }",
        "#[non_exhaustive] pub enum E { A, B }",
        "#[cfg(test)] pub enum E { A, B }",
        "#[cfg_attr(test, non_exhaustive)] pub enum E { A, B }",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn result_types_are_qualified_recursively_and_standard_spellings_normalize() {
    let flat = parse("pub type Error = String; pub type Value = String; pub fn a()->Result<Option<Value>,Error>{} pub fn b()->::std::result::Result<Option<Value>,Error>{} pub fn c()->core::result::Result<Option<Value>,Error>{}").unwrap();
    let ty = &flat.function("a").unwrap().ret.ty;
    assert!(same_type(ty, &flat.function("b").unwrap().ret.ty));
    assert!(same_type(ty, &flat.function("c").unwrap().ret.ty));
    let (ok, err) = result_parts(ty).unwrap();
    assert_eq!(type_key(err), "source_crate :: Error");
    assert_eq!(type_key(option_inner(ok).unwrap()), "source_crate :: Value");
    for source in [
        "pub fn f()->Result<i32,Unknown>{}",
        "pub fn f()->Result<i32>{}",
        "pub fn f()->custom::Result<i32,String>{}",
        "pub fn f()->Result<i32,Box<dyn Error>>{}",
    ] {
        assert!(parse(source).is_err(), "{source}");
    }
    assert!(result_parts(&syn::parse_quote!(custom::Result<i32,String>)).is_none());
    assert!(result_parts(&syn::parse_quote!(Result<i32, 3>)).is_none());
}

#[test]
fn declared_opaque_type_named_result_keeps_its_existing_meaning() {
    let flat = parse("pub type Result=String;pub fn f(value:Result)->Result{}").unwrap();
    let f = flat.function("f").unwrap();
    assert_eq!(type_key(&f.ret.ty), "source_crate :: Result");
    assert!(same_type(&f.params[0].ty.ty, &f.ret.ty));
    assert!(result_parts(&f.ret.ty).is_none());
}

#[test]
fn filling_fixed_schema_slots_preserves_metadata_on_each_source_owner() {
    // The schema marker itself deliberately implements neither Clone nor Debug.
    struct OwnerSchema;
    impl Schema for OwnerSchema {
        type Parameter = Option<u8>;
        type Return = Option<u16>;
        type Module = String;
        type Function = String;
        type Type = String;
        type Field = String;
        type Variant = String;
        type Record = String;
        type Enum = String;
        type PayloadEnum = String;
    }
    let items =
        syn::parse_file("pub struct R { pub x:i32 } pub enum E { A } pub fn echo(x:R)->R{}")
            .unwrap()
            .items;
    let mut flat =
        Flat::<OwnerSchema>::parse(items.into_iter().map(|i| (i, Default::default()))).unwrap();
    flat.metadata = "module".into();
    flat.function_mut("echo").unwrap().metadata = "export".into();
    flat.type_metadata_mut(&syn::parse_quote!(R))
        .unwrap()
        .clone_from(&"record".into());
    flat.record_by_key_mut("crate :: R").unwrap().metadata = "record definition".into();
    flat.enum_by_key_mut("crate :: E").unwrap().metadata = "enum definition".into();
    flat.record_by_key_mut("crate :: R").unwrap().fields[0].metadata = "property".into();
    flat.enum_by_key_mut("crate :: E").unwrap().variants[0].metadata = "constant".into();
    let mut prepared = flat
        .map_slots(|_, _| Ok(Some(1u8)), |_, _| Ok(Some(2u16)))
        .unwrap();
    prepared.function_mut("echo").unwrap().params[0].ty.slot = Some(3);
    let copied = prepared.clone();
    assert_eq!(copied.metadata, "module");
    assert_eq!(
        copied.record_by_key("crate :: R").unwrap().metadata,
        "record definition"
    );
    assert_eq!(
        copied.enum_by_key("crate :: E").unwrap().metadata,
        "enum definition"
    );
    assert_eq!(copied.function("echo").unwrap().metadata, "export");
    assert_eq!(
        copied
            .type_info(&syn::parse_quote!(crate::R))
            .unwrap()
            .metadata,
        "record"
    );
    assert_eq!(
        copied.record_by_key("crate :: R").unwrap().fields[0].metadata,
        "property"
    );
    assert_eq!(
        copied.enum_by_key("crate :: E").unwrap().variants[0].metadata,
        "constant"
    );
    assert_eq!(copied.function("echo").unwrap().params[0].ty.slot, Some(3));
    assert_eq!(copied.function("echo").unwrap().ret.slot, Some(2));
    assert!(format!("{copied:?}").contains("property"));
}

#[test]
fn callback_parameters_qualify_arguments_without_admitting_other_impl_traits() {
    let flat = parse("pub type Item=String; pub fn f(cb: impl Fn(&Item, Option<Item>) -> () + Send + Sync + 'static) {}").unwrap();
    let callback = callback_signature(&flat.function("f").unwrap().params[0].ty.ty)
        .unwrap()
        .unwrap();
    assert_eq!(type_key(&callback.arguments[0]), "& source_crate :: Item");
    assert_eq!(
        type_key(&callback.arguments[1]),
        "Option < source_crate :: Item >"
    );
    assert!(flat.resolve_type(&syn::parse_quote!(impl Fn())).is_err());
    for source in [
        "pub fn f(cb: impl FnMut()) {}",
        "pub fn f(cb: impl FnOnce()) {}",
        "pub fn f(cb: impl for<'a> Fn(&'a str)) {}",
        "pub fn f(cb: impl std::ops::Fn() + other::Send) {}",
        "pub fn f(cb: impl Iterator<Item=i64>) {}",
        "pub fn f(cb: Option<impl Fn()>) {}",
        "pub fn f() -> impl Fn() {}",
        "pub struct Record { pub callback: impl Fn() }",
        "pub fn f(cb: impl Fn(Option<impl Fn()>)) {}",
    ] {
        assert!(parse(source).is_err(), "{source}");
    }
    assert!(parse("pub fn f(cb: impl std::ops::Fn() + core::marker::Send) {}").is_ok());
}

#[test]
fn callback_returns_are_qualified_validated_and_discovered() {
    let flat = parse("pub struct Row { pub id:i64 } pub type Error=String; pub fn get(cb:impl core::ops::Fn(Option<Row>) -> Result<Vec<Row>,Error> + Send) {}").unwrap();
    let signature = callback_signature(&flat.function("get").unwrap().params[0].ty.ty)
        .unwrap()
        .unwrap();
    assert_eq!(
        type_key(&signature.return_type),
        ":: core :: result :: Result < Vec < source_crate :: Row > , source_crate :: Error >"
    );
    for output in ["Unknown", "impl Fn()", "Option<Unknown>", "(i64,i64)"] {
        assert!(parse(&format!("pub fn f(cb:impl Fn() -> {output}) {{}} ")).is_err());
    }
    for ty in [
        syn::parse_quote!(impl Fn()),
        syn::parse_quote!(impl Fn() -> ()),
    ] {
        assert_eq!(
            type_key(&callback_signature(&ty).unwrap().unwrap().return_type),
            "()"
        );
    }
    let items = syn::parse_file("pub struct OnlyReturn { pub value:i64 } pub fn f(cb:impl Fn() -> OnlyReturn) {} pub fn unused(x:Unknown){}").unwrap().items;
    let flat = Flat::<()>::parse_selected(
        items.into_iter().map(|item| (item, Default::default())),
        &["f".into()],
        &[],
    )
    .unwrap();
    assert!(flat.record(&syn::parse_quote!(crate::OnlyReturn)).is_ok());
}

#[test]
fn qualified_source_selection_respects_the_capture_origin() {
    let items = || {
        syn::parse_file("pub struct Value{pub n:i64}pub struct Error{private:i64}")
            .unwrap()
            .items
            .into_iter()
            .map(|i| (i, Default::default()))
    };
    let selected = Flat::<()>::parse_selected(
        items(),
        &[],
        &[
            syn::parse_quote!(crate::Value),
            syn::parse_quote!(std::io::Error),
        ],
    )
    .unwrap();
    assert!(selected.type_info(&syn::parse_quote!(crate::Value)).is_ok());
    assert!(!selected.types.contains_key("Error"));
}

#[test]
fn selects_named_constants_and_their_types_alongside_guards() {
    let items = syn::parse_file(
        "pub enum Mode { Enabled } pub const SETTING: Mode = Mode::Enabled;
         pub const OTHER: u32 = 8; const _: () = assert!(true);",
    )
    .unwrap()
    .items;
    let flat = Flat::<TestSchema>::parse_selected_with_constants(
        items.into_iter().map(|item| (item, Default::default())),
        &[],
        &[],
        &["SETTING".into()],
    )
    .unwrap();
    assert_eq!(
        type_key(&flat.constant("SETTING").unwrap().ty),
        "crate :: Mode"
    );
    assert!(flat.constant("OTHER").is_err());
    assert_eq!(
        flat.guards
            .iter()
            .filter(|guard| guard.ident == "_")
            .count(),
        2
    );
    assert!(flat.functions.is_empty());
}

#[test]
fn parses_named_constants_without_turning_them_into_guards() {
    let flat =
        parse("pub const LIMIT: u64 = private_limit(); const _: () = assert!(true);").unwrap();
    let constant = flat.constant("LIMIT").unwrap();
    let path = &constant.path;
    assert_eq!(quote::quote!(#path).to_string(), "source_crate :: LIMIT");
    assert_eq!(flat.guards.len(), 1);
    assert_eq!(flat.guards[0].ident, "_");
}
