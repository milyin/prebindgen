//! Execution tests for complete input conversion and scoped output delivery.
use super::*;
use crate::staged::emit_call;
use prebindgen_flat::Result;

use crate::{Conversion, Wire, WireKind};
type Flat<W = syn::Type, C = ()> = prebindgen_flat::Flat<crate::PlanSchema<W, C>>;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

struct Input(usize);
impl Input {
    fn plan(&self) -> InputPlan<syn::Type> {
        let index = self.0;
        let name = format_ident!("arg{index}");
        let validate = format!("validate{index}");
        let acquire = format!("acquire{index}");
        let construct = format!("construct{index}");
        {
            let validation = quote!(log(#validate); if #index == 1 && fail_validation { return Err("validation".into()); });
            let acquire = quote!(log(#acquire););
            let statements = quote!(log(#construct); let #name = 1;);
            let mut plan = InputPlan::new(
                Default::default(),
                quote!(#validation #acquire #statements),
                quote!(#name),
            );
            plan.fallible = false;
            plan
        }
    }
}
struct Output;
impl Output {
    fn plan(&self) -> OutputPlan<syn::Type> {
        OutputPlan {
            fallible: false,
            context: Default::default(),
            delivery: Delivery {
                policy: crate::DeliveryPolicy::Fixed,
                statements: quote!(log("deliver"); if fail_delivery { return Err("delivery".into()); }),
                result: source_result_expr(),
            },
            outcomes: crate::Outcomes {
                success: crate::WireNode::Leaf(vec![Wire {
                    name: syn::parse_quote!(out),
                    kind: syn::parse_quote!(i32),
                }]),
                source_error: None,
                binding_failure: None,
            },
            statements: quote!(log("prepare");),
            values: vec![(syn::parse_quote!(out), source_result_expr())],
            commit: quote!(log("commit");),
        }
    }
}

#[test]
fn fixed_byte_array_decoders_preserve_slice_and_predecoded_contracts() {
    let mut functions = TokenStream::new();
    for (name, ty) in [
        ("owned", syn::parse_quote!([u8; 3])),
        ("borrowed", syn::parse_quote!(&[u8; 3])),
    ] {
        let name = format_ident!("{name}");
        let plan: InputPlan<syn::Type> = crate::value::input(
            &ty,
            syn::parse_quote!(raw),
            syn::parse_quote!(value),
            quote!(raw),
            syn::parse_quote!(&[u8]),
        )
        .unwrap();
        assert!(plan.fallible);
        let body = plan
            .bind(
                &syn::parse_quote!(decoded),
                quote!({
                    check(decoded);
                    Ok(())
                }),
            )
            .unwrap();
        functions.extend(quote! {
            fn #name(raw: &[u8], check: impl FnOnce(#ty)) -> Result<(), String> {
                #body
            }
        });
    }
    for (name, ty, carrier, decode) in [
        (
            "owned_array",
            syn::parse_quote!([u8; 3]),
            syn::parse_quote!([u8; 3]),
            quote!(raw),
        ),
        (
            "borrowed_array",
            syn::parse_quote!(&[u8; 3]),
            syn::parse_quote!([u8; 3]),
            quote!(raw),
        ),
        (
            "borrowed_into",
            syn::parse_quote!(&[u8; 3]),
            syn::parse_quote!(AdapterBytes),
            quote!(raw),
        ),
        (
            "predecoded_from_slice",
            syn::parse_quote!(&[u8; 3]),
            syn::parse_quote!(&[u8]),
            quote!([raw[0], raw[1], raw[2]]),
        ),
    ] {
        let name = format_ident!("{name}");
        let carrier: syn::Type = carrier;
        let mut plan: InputPlan<syn::Type> = crate::value::input(
            &ty,
            syn::parse_quote!(raw),
            syn::parse_quote!(value),
            decode,
            carrier.clone(),
        )
        .unwrap();
        plan.fallible = false;
        let body = plan
            .bind(&syn::parse_quote!(decoded), quote!(check(decoded)))
            .unwrap();
        functions.extend(quote! {
            fn #name(raw: #carrier, check: impl FnOnce(#ty)) {
                #body
            }
        });
    }
    let code = quote! {
        struct AdapterBytes([u8; 3]);
        impl From<AdapterBytes> for [u8; 3] {
            fn from(value: AdapterBytes) -> Self { value.0 }
        }
        #functions

        fn main() {
            let expected_bytes = [0, 128, 255];
            owned_array(expected_bytes, |decoded| assert_eq!(decoded, expected_bytes));
            borrowed_array(expected_bytes, |decoded| assert_eq!(decoded, &expected_bytes));
            borrowed_into(AdapterBytes(expected_bytes), |decoded| assert_eq!(decoded, &expected_bytes));
            predecoded_from_slice(&expected_bytes, |decoded| assert_eq!(decoded, &expected_bytes));

            let mut source = expected_bytes;
            let mut copied = None;
            owned(&source, |decoded| copied = Some(decoded)).unwrap();
            source.fill(42);
            assert_eq!(source, [42; 3]);
            assert_eq!(copied, Some(expected_bytes));

            let backing = [0, 128, 255, 7];
            let exact = &backing[..3];
            borrowed(exact, |decoded| {
                assert_eq!(decoded, &expected_bytes);
                assert_eq!(decoded.as_ptr(), exact.as_ptr());
            }).unwrap();
            for wrong_width in [&backing[..2], &backing[..]] {
                let expected = Err("wrong fixed array length".to_owned());
                assert_eq!(owned(wrong_width, |_| panic!("unexpected continuation")), expected);
                assert_eq!(borrowed(wrong_width, |_| panic!("unexpected continuation")), expected);
            }
        }
    };
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("fixed_bytes.rs");
    let executable = dir.path().join("fixed_bytes");
    std::fs::write(&source, code.to_string()).unwrap();
    let compiled = std::process::Command::new("rustc")
        .arg("--edition=2021")
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let run = std::process::Command::new(executable).output().unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn generated_call_enforces_order_across_validation_and_delivery_failures() {
    let items = syn::parse_file("pub fn add(a:i32,b:i32)->i32 { log(\"source\"); a+b }").unwrap();
    let mut flat = Flat::<syn::Type>::parse(
        items
            .items
            .clone()
            .into_iter()
            .map(|i| (i, Default::default())),
    )
    .unwrap();
    let f = flat.function_mut("add").unwrap();
    f.params[0].ty.slot = Some(Input(0).plan());
    f.params[1].ty.slot = Some(Input(1).plan());
    f.ret.slot = Some(Output.plan());
    let call = flat.function("add").unwrap();
    let body = emit_call(
        call,
        &(),
        &source_binding(),
        &syn::parse_quote!(_),
        &test_parameter_names(call),
    )
    .unwrap();
    let code = quote! {
        use std::sync::Mutex;
        static LOG: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
        fn log(event: &'static str) { LOG.lock().unwrap().push(event); }
        #items
        fn run(fail_validation:bool, fail_acknowledge:bool, fail_delivery:bool) -> Result<i32,String> {
            log("acknowledge");
            if fail_acknowledge {return Err("acknowledgement".into());}
            (|| { #body })()
        }
        fn main() {
            assert_eq!(run(true, false, false), Err("validation".into()));
            assert_eq!(*LOG.lock().unwrap(), ["acknowledge", "validate0", "acquire0", "construct0", "validate1"]);
            LOG.lock().unwrap().clear();
            assert_eq!(run(false, true, false), Err("acknowledgement".into()));
            assert_eq!(*LOG.lock().unwrap(), ["acknowledge"]);
            LOG.lock().unwrap().clear();
            assert_eq!(run(false, false, true), Err("delivery".into()));
            assert_eq!(*LOG.lock().unwrap(), ["acknowledge", "validate0", "acquire0", "construct0", "validate1", "acquire1", "construct1", "source", "prepare", "deliver"]);
            LOG.lock().unwrap().clear();
            assert_eq!(run(false, false, false), Ok(2));
            assert_eq!(*LOG.lock().unwrap(), ["acknowledge", "validate0", "acquire0", "construct0", "validate1", "acquire1", "construct1", "source", "prepare", "deliver", "commit"]);
        }
    };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("protocol.rs");
    let executable = dir.path().join("protocol");
    std::fs::write(&path, code.to_string()).unwrap();
    let compiled = std::process::Command::new("rustc")
        .arg("--edition=2021")
        .arg(&path)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let run = std::process::Command::new(executable).output().unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn boxed_input_releases_empty_allocation_before_continuation() {
    struct Context;
    impl TemplateContext for Context {
        fn render(&self, code: &TokenStream) -> Result<TokenStream> {
            render_template(
                code,
                &|name| Err(format!("unexpected binding {name}")),
                &|count| InputTransfers::Report(syn::parse_quote!(taken)).render(count),
            )
        }
    }
    let mut wrappers = TokenStream::new();
    for (name, storage) in [
        ("direct", boxed::Storage::Direct),
        (
            "wrapped",
            boxed::Storage::Wrapped(syn::parse_quote!(Wrapper)),
        ),
    ] {
        let name = format_ident!("{name}");
        let plan = boxed::input::<syn::Type, Context, (), (), (), ()>(
            &storage,
            &syn::parse_quote!(Item),
            syn::parse_quote!(incoming),
            syn::parse_quote!(decoded),
            |wire| {
                let ty = wire.ty;
                syn::parse_quote!(*mut #ty)
            },
        )
        .unwrap();
        let body = plan
            .code_fragment_slot(
                InputFragment {
                    context: &Context,
                    target: &syn::parse_quote!(argument),
                    next: quote! {
                        assert_eq!(taken.get(), 1);
                        assert!(FREED.load(Ordering::SeqCst));
                        assert_eq!(DROPPED.load(Ordering::SeqCst), 0);
                        assert_eq!(argument.0, 42);
                        drop(argument);
                        assert_eq!(DROPPED.load(Ordering::SeqCst), 1);
                        Ok(())
                    },
                },
                &syn::parse_quote!(()),
            )
            .unwrap();
        wrappers.extend(quote! {
            fn #name(incoming: usize) -> Result<(), String> {
                let taken = std::cell::Cell::new(0usize);
                #body
            }
        });
    }
    let code = quote! {
        extern crate self as prebindgen_runtime;
        use std::alloc::{GlobalAlloc, Layout, System};
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
        static WATCHED: AtomicUsize = AtomicUsize::new(0);
        static FREED: AtomicBool = AtomicBool::new(false);
        static DROPPED: AtomicUsize = AtomicUsize::new(0);
        struct Allocator;
        unsafe impl GlobalAlloc for Allocator {
            unsafe fn alloc(&self, layout: Layout) -> *mut u8 { System.alloc(layout) }
            unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
                if pointer as usize == WATCHED.load(Ordering::SeqCst) {
                    FREED.store(true, Ordering::SeqCst);
                }
                System.dealloc(pointer, layout);
            }
        }
        #[global_allocator]
        static ALLOCATOR: Allocator = Allocator;
        struct Item(u64);
        impl Drop for Item {
            fn drop(&mut self) { DROPPED.fetch_add(1, Ordering::SeqCst); }
        }
        struct Wrapper<T> { value: T }
        fn validate_pointer<T>(pointer: *mut T) -> Result<(), String> {
            assert!(!pointer.is_null()); Ok(())
        }
        #wrappers
        fn main() {
            let pointer = Box::into_raw(Box::new(Item(42)));
            WATCHED.store(pointer as usize, Ordering::SeqCst);
            direct(pointer as usize).unwrap();
            FREED.store(false, Ordering::SeqCst);
            DROPPED.store(0, Ordering::SeqCst);
            let pointer = Box::into_raw(Box::new(Wrapper { value: Item(42) }));
            WATCHED.store(pointer as usize, Ordering::SeqCst);
            wrapped(pointer as usize).unwrap();
        }
    };
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("boxed_scope.rs");
    let executable = dir.path().join("boxed_scope");
    std::fs::write(&source, code.to_string()).unwrap();
    let compiled = std::process::Command::new("rustc")
        .arg("--edition=2021")
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let run = std::process::Command::new(executable).output().unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

fn record_model() -> Flat {
    let items =
        syn::parse_file("pub struct Point { pub x:f64, pub y:f64 } pub fn point()->Point {}")
            .unwrap();
    let mut flat = Flat::parse(items.items.into_iter().map(|i| (i, Default::default()))).unwrap();
    let result = source_result_expr();
    flat.function_mut("point").unwrap().ret.slot = Some(OutputPlan {
        fallible: false,
        context: Default::default(),
        delivery: Default::default(),
        // Slot code owns field projection; callers only see ordered carriers and values.
        outcomes: crate::Outcomes {
            success: crate::WireNode::Leaf(
                ["y", "x"]
                    .into_iter()
                    .map(|name| Wire {
                        name: format_ident!("wire_{name}"),
                        kind: syn::parse_quote!(f64),
                    })
                    .collect::<Vec<_>>(),
            ),
            source_error: None,
            binding_failure: None,
        },
        statements: TokenStream::new(),
        values: vec![
            (syn::parse_quote!(wire_y), quote!(#result.y)),
            (syn::parse_quote!(wire_x), quote!(#result.x)),
        ],
        commit: TokenStream::new(),
    });
    flat
}

#[test]
fn output_expressions_need_no_field_mapping() {
    let flat = record_model();
    let call = flat.function("point").unwrap();
    let values: Vec<_> = test_return_packet(call, &(), &source_binding())
        .unwrap()
        .map(|out| out.value.to_string())
        .collect();
    assert_eq!(values, ["__result . y", "__result . x"]);
    // The same prepared slot and context work with a caller-selected binding.
    let source = syn::parse_quote!(another_result);
    let values: Vec<_> = test_return_packet(call, &(), &source)
        .unwrap()
        .map(|out| out.value.to_string())
        .collect();
    assert_eq!(values, ["another_result . y", "another_result . x"]);
}

#[test]
fn generation_rejects_inconsistent_output_arity() {
    let mut flat = record_model();
    flat.function_mut("point")
        .unwrap()
        .ret
        .slot
        .as_mut()
        .unwrap()
        .values
        .pop();
    assert!(
        test_return_packet(flat.function("point").unwrap(), &(), &source_binding())
            .unwrap_err()
            .contains("missing output binding")
    );
}

#[test]
fn partial_projection_is_self_contained() {
    let mut flat = record_model();
    let output = flat
        .function_mut("point")
        .unwrap()
        .ret
        .slot
        .as_mut()
        .unwrap();
    let retained = crate::wire_definitions(std::iter::once(&output.outcomes.success))
        .next()
        .unwrap()
        .clone();
    output.outcomes.success = crate::WireNode::Leaf(vec![retained]);
    output.values.pop();
    assert_eq!(
        test_return_packet(flat.function("point").unwrap(), &(), &source_binding())
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn several_physical_wires_may_supply_one_component() {
    let mut flat = record_model();
    let output = flat
        .function_mut("point")
        .unwrap()
        .ret
        .slot
        .as_mut()
        .unwrap();
    let mut extra = crate::wire_definitions(std::iter::once(&output.outcomes.success))
        .next()
        .unwrap()
        .clone();
    extra.name = syn::parse_quote!(additional_wire);
    let crate::WireNode::Leaf(wires) = &mut output.outcomes.success else {
        panic!()
    };
    wires.push(extra);
    output
        .values
        .push((syn::parse_quote!(additional_wire), quote!(0)));
    assert_eq!(
        test_return_packet(flat.function("point").unwrap(), &(), &source_binding())
            .unwrap()
            .len(),
        3
    );
}

#[test]
fn transfer_reporting_is_selected_by_the_boundary() {
    let count = quote!(2usize);
    let code = record_input_transfer(count);
    let resolve = |name: &str| Err(format!("unknown {name}"));
    let report = InputTransfers::Report(syn::parse_quote!(accepted));
    let rendered = render_template(&code, &resolve, &|n| report.render(n))
        .unwrap()
        .to_string();
    assert!(rendered.contains("accepted . set"));
    assert!(!rendered.contains("__prebindgen"));
    let empty = render_template(&code, &resolve, &|n| InputTransfers::Abort.render(n))
        .unwrap()
        .to_string();
    assert_eq!(empty, "{ }");
    assert!(().render(&code).unwrap_err().contains("ownership receipt"));
}

#[test]
fn continuation_composition_requires_one_use_and_preserves_inserted_templates() {
    let marker = template_parameter("continuation");
    let inserted = quote!({#marker});
    let result = crate::staged::continue_with(&quote!({#marker}), inserted).unwrap();
    assert!(result.to_string().contains("continuation"));
    assert!(crate::staged::continue_with(&quote!({}), quote!(())).is_err());
    assert!(crate::staged::continue_with(&quote!({#marker;#marker}), quote!(())).is_err());
}

#[test]
fn function_accessors_borrow_non_clone_wire_metadata() {
    struct NonClone;
    impl WireKind for NonClone {
        fn rust_type(&self) -> syn::Type {
            syn::parse_quote!(i32)
        }
    }
    let items = syn::parse_file("pub fn echo(x:i32)->i32 { x }").unwrap();
    let mut flat = Flat::<NonClone>::parse(
        items
            .items
            .into_iter()
            .map(|item| (item, Default::default())),
    )
    .unwrap();
    let wire = || Wire {
        name: syn::parse_quote!(x),
        kind: NonClone,
    };
    let f = flat.function_mut("echo").unwrap();
    f.params[0].ty.slot = Some({
        let validation = quote!();
        let acquire = quote!();
        let statements = quote!();
        let mut plan = InputPlan::new(
            crate::WireNode::Leaf(vec![wire()]),
            quote!(#validation #acquire #statements),
            quote!(x),
        );
        plan.fallible = false;
        plan
    });
    f.ret.slot = Some(OutputPlan {
        fallible: false,
        context: Default::default(),
        outcomes: crate::Outcomes {
            success: crate::WireNode::Leaf(vec![wire()]),
            source_error: None,
            binding_failure: None,
        },
        statements: quote!(),
        values: vec![(wire().name, source_result_expr())],
        commit: quote!(),
        delivery: Delivery {
            policy: crate::DeliveryPolicy::Fixed,
            statements: quote!(),
            result: source_result_expr(),
        },
    });
    let call = flat.function("echo").unwrap();
    let f = flat.function("echo").unwrap();
    assert!(std::ptr::eq(
        call.input_wire_definitions().unwrap().next().unwrap(),
        crate::wire_definitions(std::iter::once(&f.params[0].ty.slot.as_ref().unwrap().node))
            .next()
            .expect("logical wire index out of range")
    ));
    assert!(std::ptr::eq(
        test_parameters(call).unwrap().next().unwrap(),
        crate::wire_definitions(std::iter::once(&f.params[0].ty.slot.as_ref().unwrap().node))
            .next()
            .expect("logical wire index out of range")
    ));
    assert!(std::ptr::eq(
        test_return_packet(call, &(), &source_binding())
            .unwrap()
            .next()
            .unwrap()
            .wire,
        crate::wire_definitions(std::iter::once(
            &f.ret.slot.as_ref().unwrap().outcomes.success
        ))
        .next()
        .expect("logical wire index out of range")
    ));
    let body = emit_call(
        call,
        &(),
        &source_binding(),
        &syn::parse_quote!(_),
        &test_parameter_names(call),
    )
    .unwrap()
    .to_string();
    assert!(body.contains(&quote!(let __prebindgen_argument_0 = x;).to_string()));
    assert!(
        body.contains(&quote!(let __result = crate::echo(__prebindgen_argument_0);).to_string())
    );
    assert!(body.contains(&quote!(Ok(__result)).to_string()));
}

#[test]
fn emit_call_rejects_missing_input_and_result_slots() {
    let items = syn::parse_file("pub fn echo(x:i32)->i32 { x }").unwrap();
    let mut flat =
        Flat::<syn::Type>::parse(items.items.into_iter().map(|i| (i, Default::default()))).unwrap();
    let function = flat.function_mut("echo").unwrap();
    assert!(emit_call(
        function,
        &(),
        &source_binding(),
        &syn::parse_quote!(_),
        &test_parameter_names(function)
    )
    .unwrap_err()
    .contains("parameter `x` has no conversion"));
    function.params[0].ty.slot = Some(Input(0).plan());
    assert!(emit_call(
        function,
        &(),
        &source_binding(),
        &syn::parse_quote!(_),
        &test_parameter_names(function)
    )
    .unwrap_err()
    .contains("result has no conversion"));
}

fn source_binding() -> syn::Ident {
    syn::parse_quote!(__result)
}

// Defined by the consumer, with no Clone/Debug/Default requirement.
struct TestContext {
    runtime: syn::Ident,
    sink: syn::Ident,
    accepted: syn::Ident,
    carrier: syn::Path,
}
impl TemplateContext for TestContext {
    fn render(&self, code: &TokenStream) -> Result<TokenStream> {
        use quote::ToTokens;
        render_template(
            code,
            &|name| match name {
                "runtime" => Ok(self.runtime.to_token_stream()),
                "sink" => Ok(self.sink.to_token_stream()),
                "accepted" => Ok(self.accepted.to_token_stream()),
                "carrier" => Ok(self.carrier.to_token_stream()),
                _ => Err(format!("unknown emission parameter `{name}`")),
            },
            &|count| InputTransfers::Forbidden.render(count),
        )
    }
}

#[test]
fn the_same_slots_execute_with_two_explicit_wrapper_environments() {
    let items = syn::parse_file("pub fn echo(x:i32)->i32 { x + 1 }").unwrap();
    let mut flat = Flat::<syn::Type, TestContext>::parse(
        items
            .items
            .into_iter()
            .map(|item| (item, Default::default())),
    )
    .unwrap();
    let env = template_parameter("runtime");
    let ack = template_parameter("accepted");
    let out = template_parameter("sink");
    let ty = template_parameter("carrier");
    let value = source_result_expr();
    let function = flat.function_mut("echo").unwrap();
    let wire = || Wire {
        name: syn::parse_quote!(incoming),
        kind: syn::parse_quote!(i32),
    };
    function.params[0].ty.slot = Some({
        let validation = quote!(if #env < 0 { return Err("environment".into()); } *#ack=true;);
        let acquire = quote!();
        let statements = quote!(let converted = incoming + #env;);
        let mut plan = InputPlan::new(
            crate::WireNode::Leaf(vec![wire()]),
            quote!(#validation #acquire #statements),
            quote!(converted),
        );
        plan.fallible = false;
        plan
    });
    function.ret.slot = Some(OutputPlan {
        fallible: false,
        context: Default::default(),
        outcomes: crate::Outcomes {
            success: crate::WireNode::Leaf(vec![wire()]),
            source_error: None,
            binding_failure: None,
        },
        statements: quote!(),
        values: vec![(wire().name, value.clone())],
        commit: quote!(),
        delivery: Delivery {
            policy: crate::DeliveryPolicy::Fixed,
            statements: quote!(unsafe { #out.write(#ty { value: #value }); }),
            result: value,
        },
    });
    let mut wrappers = TokenStream::new();
    for (suffix, type_name) in [("a", "First"), ("b", "Second")] {
        let name = format_ident!("run_{suffix}");
        let environment = format_ident!("runtime_{suffix}");
        let output_pointer = format_ident!("sink_{suffix}");
        let acknowledgement = format_ident!("accepted_{suffix}");
        let output_type = format_ident!("{type_name}");
        let context = TestContext {
            runtime: environment.clone(),
            sink: output_pointer.clone(),
            carrier: syn::parse_quote!(crate::#output_type),
            accepted: acknowledgement.clone(),
        };
        let source = format_ident!("computed_{suffix}");
        let body = emit_call(
            function,
            &context,
            &source,
            &syn::parse_quote!(_),
            &test_parameter_names(function),
        )
        .unwrap();
        assert!(!body.to_string().contains("__prebindgen_emit"));
        wrappers.extend(quote! {
            struct #output_type { value: i32 }
            fn #name(incoming:i32, #environment:i32, #output_pointer:*mut #output_type, #acknowledgement:&mut bool) -> Result<i32,String> { #body }
        });
    }
    let code = quote! {
        fn echo(x:i32)->i32 { x + 1 }
        #wrappers
        fn main() {
            let mut first = First { value: 0 }; let mut second = Second { value: 0 };
            let mut accepted = false;
            assert_eq!(run_a(40, 1, &mut first, &mut accepted), Ok(42));
            assert!(accepted); assert_eq!(first.value, 42);
            accepted = false;
            assert_eq!(run_b(8, 2, &mut second, &mut accepted), Ok(11));
            assert!(accepted); assert_eq!(second.value, 11);
            accepted = false;
            assert_eq!(run_a(40, -1, &mut first, &mut accepted), Err("environment".into()));
            assert!(!accepted); assert_eq!(first.value, 42);
        }
    };
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("contexts.rs");
    let executable = dir.path().join("contexts");
    std::fs::write(&source, code.to_string()).unwrap();
    let compiled = std::process::Command::new("rustc")
        .arg("--edition=2021")
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let run = std::process::Command::new(executable).output().unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn emission_markers_do_not_rewrite_identifiers_or_literals_and_require_bindings() {
    let minimal = ();
    assert!(minimal
        .render(&template_parameter("runtime"))
        .unwrap_err()
        .contains("unknown emission parameter `runtime`"));
    let context = TestContext {
        runtime: syn::parse_quote!(runtime),
        sink: syn::parse_quote!(sink),
        accepted: syn::parse_quote!(accepted),
        carrier: syn::parse_quote!(Carrier),
    };
    let environment = template_parameter("runtime");
    let rendered = context
        .render(&quote!({let env = "__prebindgen_emit!(environment)"; (#environment, env)}))
        .unwrap();
    assert_eq!(
        rendered.to_string(),
        quote!({
            let env = "__prebindgen_emit!(environment)";
            (runtime, env)
        })
        .to_string()
    );
}

#[test]
fn caller_targets_avoid_surrounding_bindings_and_keep_borrowed_storage_alive() {
    let item = syn::parse_quote!(
        pub fn length(value: &str) -> usize {
            value.len()
        }
    );
    let mut flat = Flat::<syn::Type>::parse([(item, Default::default())]).unwrap();
    let function = flat.function_mut("length").unwrap();
    function.params[0].ty.slot = Some({
        let validation = quote!(let __prebindgen_argument_0_ = __prebindgen_argument_0 + 1;);
        let acquire = quote!();
        let statements = quote!(let storage = String::from("abc"););
        let mut plan = InputPlan::new(
            crate::WireNode::Leaf(vec![Wire {
                name: syn::parse_quote!(__prebindgen_argument_0),
                kind: syn::parse_quote!(usize),
            }]),
            quote!(#validation #acquire #statements),
            quote!(storage.as_str()),
        );
        plan.fallible = false;
        plan
    });
    let source = source_result_expr();
    function.ret.slot = Some(OutputPlan {
        fallible: false,
        context: Default::default(),
        outcomes: crate::Outcomes {
            success: Default::default(),
            source_error: None,
            binding_failure: None,
        },
        values: vec![],
        statements: quote!(),
        commit: quote!(),
        delivery: Delivery {
            policy: crate::DeliveryPolicy::Fixed,
            statements: quote!(),
            result: quote!(#source + __prebindgen_argument_0_),
        },
    });
    let context = ();
    let source = syn::parse_quote!(__prebindgen_argument_0__);
    let body = emit_call(
        function,
        &context,
        &source,
        &syn::parse_quote!(_),
        &test_parameter_names(function),
    )
    .unwrap();
    let target: syn::Ident = syn::parse_quote!(chosen_by_caller);
    let standalone = function.params[0]
        .ty
        .slot
        .as_ref()
        .unwrap()
        .code_fragment_slot(
            InputFragment {
                context: &context,
                target: &target,
                next: quote!(assert_eq!(#target, "abc")),
            },
            &syn::parse_quote!(()),
        )
        .unwrap();
    let code = quote! {
        fn length(value: &str) -> usize { value.len() }
        fn wrapper(__prebindgen_argument_0: usize) -> Result<usize, String> { #body }
        fn main() {
            assert_eq!(wrapper(10), Ok(14));
            let __prebindgen_argument_0=10usize;
            #standalone

        }
    };
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("targets.rs");
    let executable = dir.path().join("targets");
    std::fs::write(&file, code.to_string()).unwrap();
    let compiled = std::process::Command::new("rustc")
        .arg("--edition=2021")
        .arg(&file)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    assert!(std::process::Command::new(executable)
        .status()
        .unwrap()
        .success());
}

#[derive(Debug)]
struct TestPacketValue<'a, W: crate::WireKind> {
    wire: &'a Wire<W>,
    value: TokenStream,
}
fn test_return_packet<
    'a,
    W: crate::WireKind,
    I: crate::Conversion,
    C: crate::TemplateContext + 'static,
>(
    f: &'a prebindgen_flat::Function<Option<I>, Option<OutputPlan<W, C>>>,
    context: &C,
    source: &syn::Ident,
) -> prebindgen_flat::Result<std::vec::IntoIter<TestPacketValue<'a, W>>> {
    let plan = f.output_conversion()?;
    crate::match_output_fields(
        crate::wire_definitions(std::iter::once(&plan.outcomes.success)),
        &plan.values,
    )?
    .into_iter()
    .map(|(wire, value)| {
        Ok(TestPacketValue {
            wire,
            value: crate::emission::render_output(context, value, source)?,
        })
    })
    .collect::<prebindgen_flat::Result<Vec<_>>>()
    .map(Vec::into_iter)
}
fn test_parameters<I: crate::InputConversion, O: crate::Conversion>(
    f: &prebindgen_flat::Function<Option<I>, Option<O>>,
) -> prebindgen_flat::Result<std::vec::IntoIter<&Wire<I::Wire>>> {
    Ok(f.input_conversions()?
        .into_iter()
        .flat_map(|p| crate::wire_definitions(std::iter::once(p.input_node())))
        .collect::<Vec<_>>()
        .into_iter())
}
fn test_parameter_names<I: crate::InputConversion, O: crate::Conversion>(
    f: &prebindgen_flat::Function<Option<I>, Option<O>>,
) -> Vec<syn::Ident> {
    test_parameters(f)
        .map(|wires| wires.map(|w| w.name.clone()).collect())
        .unwrap_or_default()
}

#[test]
fn result_fields_match_named_expressions_independently_of_binding_order() {
    let flat = record_model();
    let mut plan = flat
        .function("point")
        .unwrap()
        .output_conversion()
        .unwrap()
        .clone();
    plan.values.reverse();
    let matched = crate::match_output_fields(
        crate::wire_definitions(std::iter::once(&plan.outcomes.success)),
        &plan.values,
    )
    .unwrap();
    assert_eq!(matched[0].0.name, "wire_y");
    assert_eq!(matched[0].1.to_string(), plan.values[1].1.to_string());
    assert_eq!(matched[1].0.name, "wire_x");
    let mut broken = plan.values.clone();
    broken.pop();
    assert!(crate::match_output_fields(
        crate::wire_definitions(std::iter::once(&plan.outcomes.success)),
        &broken
    )
    .unwrap_err()
    .contains("missing"));
    broken = plan.values.clone();
    broken.push((syn::parse_quote!(unknown), quote!(0)));
    assert!(crate::match_output_fields(
        crate::wire_definitions(std::iter::once(&plan.outcomes.success)),
        &broken
    )
    .unwrap_err()
    .contains("unexpected"));
    broken = plan.values.clone();
    broken.push(broken[0].clone());
    assert!(crate::match_output_fields(
        crate::wire_definitions(std::iter::once(&plan.outcomes.success)),
        &broken
    )
    .unwrap_err()
    .contains("duplicate"));
}

#[test]
fn complete_inputs_have_no_phase_compatibility_gate() {
    let mut flat = Flat::<syn::Type>::parse(
        syn::parse_file("pub fn add(a:i32,b:i32)->i32{a+b}")
            .unwrap()
            .items
            .into_iter()
            .map(|i| (i, Default::default())),
    )
    .unwrap();
    let f = flat.function_mut("add").unwrap();
    for (i, param) in f.params.iter_mut().enumerate() {
        param.ty.slot = Some(Input(i).plan());
    }
    f.ret.slot = Some(Output.plan());
    let code = emit_call(
        f,
        &(),
        &source_binding(),
        &syn::parse_quote!(i32),
        &test_parameter_names(f),
    )
    .unwrap()
    .to_string();
    assert!(code.find("construct0").unwrap() < code.find("validate1").unwrap());
}
