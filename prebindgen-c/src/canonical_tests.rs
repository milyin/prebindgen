use super::*;
use crate::fun;
use prebindgen_declarations::convert;
fn model(source: &str) -> CBindings {
    Flat::parse(
        syn::parse_file(source)
            .unwrap()
            .items
            .into_iter()
            .map(|i| (i, Default::default())),
    )
    .unwrap()
}
#[test]
fn converted_borrowed_views_cannot_escape_a_temporary_owner() {
    for representation in ["&str", "Option<&str>"] {
        let source=format!("pub struct Owner{{pub text:String}}pub struct Child{{pub n:i64}}pub fn view(v:&Owner)->{representation}{{}}pub fn make()->Owner{{}}pub fn borrow()->&'static Owner{{}}");
        let base = || {
            Cbindgen::new(model(&source))
                .opaque_ptr("child", syn::parse_quote!(Child))
                .convert(convert!(Owner).output(fun!(view)))
        };
        let error = base().function(fun!(make)).panic().prepare().err().unwrap();
        assert!(
            error.contains("temporary owner"),
            "{representation}: {error}"
        );
        base().function(fun!(borrow)).panic().prepare().unwrap();
    }
}

#[test]
fn reference_elements_require_explicit_supported_views() {
    let source="pub struct Owner{pub n:i64}pub struct Child{pub n:i64}pub fn view(v:&Owner)->Vec<&Child>{}pub fn make()->Owner{}";
    let error = Cbindgen::new(model(source))
        .opaque_ptr("child", syn::parse_quote!(Child))
        .convert(convert!(Owner).output(fun!(view)))
        .function(fun!(make))
        .panic()
        .prepare()
        .err()
        .unwrap();
    assert!(
        error.contains("requires an explicit owning copy"),
        "{error}"
    );
}

#[test]
fn bounded_scalar_preserves_trusted_c_code_and_abi() {
    let source = "pub struct Value{pub n:u64} pub fn make(n:u64)->Value{} pub fn read(v:Value)->u64{} pub fn echo(v:Option<Value>)->Option<Value>{}";
    let conversion = convert!(Value).input(fun!(make)).output(fun!(read));
    let generate = |declaration| {
        Cbindgen::new(model(source))
            .convert(declaration)
            .function(fun!(echo))
            .panic()
            .build()
            .unwrap()
    };
    let plain = generate(conversion.clone());
    let bounded = generate(conversion.valid_range(0u64..=u64::MAX - 1));
    assert_eq!(bounded.rust, plain.rust);
    assert_eq!(bounded.header, plain.header);
}

#[test]
fn binding_local_conversion_paths_preserve_the_c_boundary() {
    let source = "pub struct Value { pub n: u64 }
                  pub fn make(n: u64) -> Value {}
                  pub fn read(v: &Value) -> u64 {}
                  pub fn echo(v: Value) -> Value {}";
    let generate = |conversion| {
        Cbindgen::new(model(source))
            .convert(conversion)
            .function(fun!(echo))
            .panic()
            .build()
            .unwrap()
    };
    let captured = generate(convert!(Value).input(fun!(make)).output(fun!(read)));
    let local = generate(
        convert!(Value)
            .input(fun!(crate::helpers::make).sig(sig!((n: u64) -> Value)))
            .output(fun!(crate::helpers::read).sig(sig!((v: &Value) -> u64))),
    );
    assert_eq!(local.header, captured.header);
    assert!(local.rust.contains("crate::helpers::make("));
    assert!(local.rust.contains("crate::helpers::read(&"));
    assert!(local.rust.contains("crate::echo("));
}

#[test]
fn binding_local_getter_matches_captured_c_projection() {
    let source = "pub struct Value { pub n: u64 }
                  pub fn read(v: &Value) -> u64 {}
                  pub fn make() -> Value {}";
    let generate = |getter: DeclCFunction| {
        Cbindgen::new(model(source))
            .expand(expand_return!(Value).field(getter))
            .function(fun!(make))
            .panic()
            .build()
            .unwrap()
    };
    let captured = generate(fun!(read));
    let local = generate(fun!(crate::helpers::read).sig(sig!((v: &Value) -> u64)));
    assert_eq!(local.header, captured.header);
    assert!(captured.rust.contains("crate::read(&"));
    assert!(local.rust.contains("crate::helpers::read(&"));
    assert!(local
        .rust
        .contains("const _: fn(&crate::Value) -> u64 = crate::helpers::read;"));
}

#[test]
fn binding_local_getter_preserves_c_ownership_checks() {
    let source = "pub type Owner = String; pub fn make() -> Owner {}";
    let build = |getter: DeclCFunction| {
        Cbindgen::new(model(source))
            .opaque_ptr("owner", syn::parse_quote!(Owner))
            .function(fun!(make).expand_return(expand_return!(Owner).field(getter)))
            .panic()
            .build()
    };
    let getter = || fun!(crate::maybe).sig(sig!((v: &Owner) -> Option<&Owner>));
    let err = build(getter()).err().unwrap();
    assert!(
        err.contains("temporary owner") || err.contains("explicit owning copy"),
        "{err}"
    );
    let owned = build(getter().expand_return(expand_return!(Owner).field_self_cloned())).unwrap();
    assert!(owned.rust.contains("crate::maybe(&"));
    assert!(owned.rust.contains("Clone::clone("));
    let err = build(
        getter()
            .expand_return(expand_return!(Owner).field_self_cloned())
            .name("handle"),
    )
    .err()
    .unwrap();
    assert!(err.contains("named output views are unsupported"), "{err}");
}
