//! A public-API conversion compiler with a deliberately small Rust boundary.
use prebindgen_conversions::{
    boundary_wires, staged::emit_call, value, wire_definitions, FunctionConversions, InputPlan,
    OutputPlan, Wire, WireNode,
};
use prebindgen_declarations::{
    compile_call, Codec, CodecInputPlan, CodecOutputPlan, Compiler, Condition, GroupKind,
    InputLeaf, InputNode, InputOps, InputOptional, OptionalEncoding, OutputLeaf, OutputNode,
    OutputOps, OutputOptional, Presence, Representation, ResolvedCall, ResolvedInput,
    ResolvedOutput, ResolvedSlot, SequenceInput, SequenceInputRequest, ValueAccess, WireValues,
};
use prebindgen_flat::{same_type, Flat, Result};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use std::{convert::Infallible, path::Path, process::Command};
use syn::{Ident, Type};

#[derive(Clone, Debug)]
struct Incoming;
#[derive(Clone, Debug)]
struct Outgoing;
#[derive(Clone, Debug)]
enum InputUnary {
    Optional,
    Sequence,
}
#[derive(Clone, Debug)]
enum OutputUnary {
    Optional,
}
impl InputOps for Incoming {
    type Leaf = ();
    type Unary = InputUnary;
    type Branch = Infallible;
    type Arrow = Infallible;
}
impl OutputOps for Outgoing {
    type Leaf = ();
    type Unary = OutputUnary;
    type Branch = Infallible;
    type Arrow = Infallible;
}
type Input = InputNode<Incoming, Outgoing>;
type Output = OutputNode<Incoming, Outgoing>;

enum Adapter {
    Scalars,
    Flagged,
}

impl Adapter {
    fn optional_encoding(
        &self,
        name: Ident,
        absent_values: WireValues,
    ) -> Result<OptionalEncoding<Type, ()>> {
        match self {
            Self::Scalars => Err("optional conversion is unsupported by this codec".into()),
            // No i64 value is spare. Give presence its own 0/1 wire.
            Self::Flagged => Ok(OptionalEncoding {
                presence: Presence::Flag(Wire {
                    name,
                    kind: syn::parse_quote!(i32),
                }),
                metadata: (),
                absent_values,
            }),
        }
    }
}

impl Codec for Adapter {
    type InOps = Incoming;
    type OutOps = Outgoing;
    type CompileState = ();
    // Source attachments are unit, independently of our prepared plan types.
    type Schema = ();
    type Input = InputPlan<Type>;
    type Output = OutputPlan<Type>;
    type Context = ();
    type Extra = ();

    fn compile_input_tree(
        &self,
        cx: &Compiler<'_, Self>,
        ty: &Type,
        tree: &ResolvedInput<Self>,
        extra: &(),
        active: &Condition,
        names: Option<(&Ident, &Ident)>,
    ) -> Result<CodecInputPlan<Self>> {
        match tree {
            Input::None => cx.input_unit(ty),
            Input::Leaf(()) => self.input_leaf(InputLeaf::new(
                cx.flat,
                ty,
                extra,
                names.map_or_else(|| cx.name(), |(wire, _)| wire.clone()),
                names.map_or_else(|| cx.name(), |(_, target)| target.clone()),
                active,
            )),
            Input::Unary {
                operation: InputUnary::Optional,
                child,
            } => {
                // The compiler recurses into the child and guards its conversion.
                cx.input_optional(ty, extra, active, names, cx.name(), child)
            }
            Input::Unary {
                operation: InputUnary::Sequence,
                child,
            } => cx.input_sequence(ty, child, extra, active, names, cx.name(), false),
            Input::Branch { operation, .. } | Input::Arrow { operation, .. } => match *operation {},
        }
    }

    fn compile_output_tree(
        &self,
        cx: &Compiler<'_, Self>,
        ty: &Type,
        tree: &ResolvedOutput<Self>,
        extra: &(),
        source: TokenStream,
        borrowed: bool,
        wire: Option<&Ident>,
    ) -> Result<CodecOutputPlan<Self>> {
        match tree {
            Output::None => cx.output_unit(ty, cx.empty_output()?),
            Output::Leaf(()) => self.output_leaf(OutputLeaf::new(
                cx.flat,
                ty,
                extra,
                wire.cloned().unwrap_or_else(|| cx.name()),
                source,
                if borrowed {
                    ValueAccess::Shared
                } else {
                    ValueAccess::Owned
                },
            )),
            Output::Unary {
                operation: OutputUnary::Optional,
                child,
            } => cx.output_optional(ty, extra, source, borrowed, wire, child),
            Output::Branch { operation, .. } | Output::Arrow { operation, .. } => {
                match *operation {}
            }
        }
    }

    fn input_leaf(&self, r: InputLeaf<'_, Self>) -> Result<CodecInputPlan<Self>> {
        require_scalar(r.ty, r.representation)?;
        let wire = &r.wire;
        value::input(r.ty, r.wire.clone(), r.target, quote!(#wire), r.ty.clone())
    }
    fn output_leaf(&self, r: OutputLeaf<'_, Self>) -> Result<CodecOutputPlan<Self>> {
        require_scalar(r.ty, r.representation)?;
        value::output(
            r.ty,
            r.wire,
            r.value,
            r.access.is_shared(),
            |v| v,
            r.ty.clone(),
        )
    }
    fn input_optional(&self, r: InputOptional<'_, Self>) -> Result<OptionalEncoding<Type, ()>> {
        self.optional_encoding(r.presence, vec![])
    }
    fn sequence_input(&self, r: SequenceInputRequest<'_, Self>) -> Result<SequenceInput<Type, ()>> {
        // Borrow a slice of tuples. Each tuple contains one row's exposed fields.
        let SequenceInputRequest {
            wire,
            length,
            index,
            element,
            ..
        } = r;
        let mut types = vec![];
        let mut validation_values = vec![];
        for (i, field) in element.boundary_wires().enumerate() {
            let column = syn::Index::from(i);
            types.push(field.rust_type());
            validation_values.push((field.name.clone(), quote!(#wire[#index].#column)));
        }
        Ok(SequenceInput {
            metadata: (),
            wires: vec![Wire {
                name: wire.clone(),
                kind: syn::parse_quote!(&[(#(#types,)*)]),
            }],
            open: quote!(let #length = #wire.len();),
            bind: quote!(),
            validation_values,
            release: quote!(),
        })
    }
    fn output_optional(&self, r: OutputOptional<'_, Self>) -> Result<OptionalEncoding<Type, ()>> {
        // On absence the compiler emits flag 0. Supply the inactive payload by name.
        let absent = r
            .payload
            .boundary_wires()
            .map(|wire| (wire.name.clone(), quote!(0)))
            .collect();
        self.optional_encoding(r.presence, absent)
    }
    fn output_consumes(&self, _: &Flat, _: &Type, _: &()) -> bool {
        false // i64 is copied; no allocation is transferred.
    }
    fn input_group(&self, _: GroupKind) -> Result<()> {
        Ok(()) // Unit needs an empty field group.
    }
    fn output_group(&self, _: GroupKind) -> Result<()> {
        Ok(()) // Root composition and unit need empty groups.
    }
    fn input_field(&self, _: &Ident) -> Result<()> {
        Err("source record fields are unsupported by this adapter".into())
    }
    fn output_field(&self, _: &Ident) -> Result<()> {
        Err("source record fields are unsupported by this adapter".into())
    }
    fn finish_output(&self, plan: &mut CodecOutputPlan<Self>, _: &()) -> Result<()> {
        let values: Vec<_> = plan.values.iter().map(|(_, value)| value).collect();
        plan.delivery.result = delivery(&values);
        Ok(())
    }
}

// Use the same layout for the result expression and wrapper return type.
// Zero wires give (), one stays scalar, and a flag and payload form a pair.
fn delivery(items: &[impl quote::ToTokens]) -> TokenStream {
    match items {
        [one] => quote!(#one),
        _ => quote!((#(#items),*)),
    }
}

fn require_scalar(ty: &Type, representation: Representation) -> Result<()> {
    if representation != Representation::Ordinary || !same_type(ty, &syn::parse_quote!(i64)) {
        return Err("only ordinary i64 scalar leaves are supported by this adapter".into());
    }
    Ok(())
}

#[derive(Debug)]
struct Bridge {
    wrapper: TokenStream,
    names: Vec<Ident>,
    inputs: Vec<InputPlan<Type>>,
}

fn bridge(
    adapter: &Adapter,
    flat: &Flat,
    name: &str,
    inputs: Vec<Input>,
    output: Output,
) -> Result<Bridge> {
    let resolved = ResolvedCall {
        inputs: inputs.into_iter().map(ResolvedSlot::Tree).collect(),
        output: ResolvedSlot::Tree(output),
    };
    let prepared = compile_call(flat, adapter, name, resolved, &())?;
    let source = flat.function(name)?;
    let export = format_ident!("bridge_{name}");
    // The prepared call borrows the authoritative signature, with no slot edits.
    let view = prepared.view(source, &export, &())?;
    let (names, param_types): (Vec<_>, Vec<_>) = boundary_wires(view.input_nodes()?)
        .map(|wire| (wire.name.clone(), wire.rust_type()))
        .unzip();
    let types: Vec<_> = view
        .ret
        .slot
        .outcomes
        .success
        .boundary_wires()
        .map(Wire::rust_type)
        .collect();
    let result = syn::parse2(delivery(&types)).map_err(|e| e.to_string())?;
    let body = emit_call(
        &view,
        &(),
        &format_ident!("_source_result"),
        &result,
        &names,
    )?;
    let wrapper = quote! {
        fn #export(#(#names: #param_types),*) -> Result<#result, String> { #body }
    };
    Ok(Bridge {
        wrapper,
        names,
        inputs: prepared.inputs,
    })
}

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let output = std::env::args_os()
        .nth(1)
        .ok_or("usage: adapter-minimal <output-directory>")?;
    let output = Path::new(&output);
    std::fs::create_dir_all(output)?;
    let source = syn::parse_file(
        "pub fn add(a:i64,b:i64)->i64 { a+b }
         pub fn observe(value:i64) { assert_eq!(value,42); }
         pub fn unit(value:()) { assert_eq!(value,()); }
         pub fn maybe(value:Option<i64>)->i64 { value.unwrap_or(0) }
         pub fn checked(case:i64, value:Option<i64>)->Option<i64> {
             let expected = [None, Some(0), Some(i64::MIN), Some(i64::MAX)][case as usize];
             assert_eq!(value, expected);
             expected
         }
         pub fn rows(case:i64, values:Vec<Option<i64>>, tail:i64) {
             assert_eq!(tail, 42);
             match case {
                 0 => assert!(values.is_empty()),
                 1 => assert_eq!(values, [Some(-7), None, Some(0), Some(23)]),
                 _ => panic!(),
             }
         }",
    )?;
    let flat = Flat::parse(
        source
            .items
            .iter()
            .cloned()
            .map(|item| (item, Default::default())),
    )?;
    let add = bridge(
        &Adapter::Scalars,
        &flat,
        "add",
        vec![Input::Leaf(()), Input::Leaf(())],
        Output::Leaf(()),
    )?
    .wrapper;
    let observe = bridge(
        &Adapter::Scalars,
        &flat,
        "observe",
        vec![Input::Leaf(())],
        Output::None,
    )?
    .wrapper;
    let unit = bridge(
        &Adapter::Scalars,
        &flat,
        "unit",
        vec![Input::None],
        Output::None,
    )?
    .wrapper;
    let optional = Input::Unary {
        operation: InputUnary::Optional,
        child: Box::new(Input::Leaf(())),
    };
    let rejection = bridge(
        &Adapter::Scalars,
        &flat,
        "maybe",
        vec![optional.clone()],
        Output::Leaf(()),
    )
    .expect_err("scalar mode must reject optional input");
    assert_eq!(
        rejection,
        "function `maybe` parameter `value`: optional conversion is unsupported by this codec"
    );
    println!("expected rejection for maybe's optional input: {rejection}");

    let checked = bridge(
        &Adapter::Flagged,
        &flat,
        "checked",
        vec![Input::Leaf(()), optional.clone()],
        Output::Unary {
            operation: OutputUnary::Optional,
            child: Box::new(Output::Leaf(())),
        },
    )?
    .wrapper;

    let Bridge {
        wrapper: rows,
        names,
        inputs,
    } = bridge(
        &Adapter::Flagged,
        &flat,
        "rows",
        vec![
            Input::Leaf(()),
            Input::Unary {
                operation: InputUnary::Sequence,
                child: Box::new(optional),
            },
            Input::Leaf(()),
        ],
        Output::None,
    )?;

    // Only the slice crosses the boundary between the two scalar arguments.
    assert_eq!(names, ["p0_w0", "p1_w1", "p2_w0"]);
    let WireNode::Container { child, .. } = &inputs[1].node else {
        panic!("expected a collection as the second input");
    };
    let row: Vec<_> = child.boundary_wires().map(|w| &w.name).collect();
    assert_eq!(row, ["p1_w5", "p1_w6"]);
    let definitions: Vec<_> = wire_definitions(inputs.iter().map(|input| &input.node))
        .map(|w| &w.name)
        .collect();
    assert_eq!(definitions, ["p0_w0", "p1_w1", "p1_w5", "p1_w6", "p2_w0"]);

    let generated = output.join("generated.rs");
    std::fs::write(
        &generated,
        prebindgen_conversions::rust_source(quote! {
            #source
            #add
            #observe
            #unit
            #checked
            #rows
            fn main() {
                assert_eq!(bridge_add(20, 22).unwrap(), 42);
                bridge_observe(42).unwrap();
                bridge_unit().unwrap();
                println!("generated scalar/unit assertions passed");

                // checked verifies the decoded value against the independent case number.
                // Compare the actual wires directly, including the inactive payload.
                assert_eq!(bridge_checked(0, 0, 99).unwrap(), (0, 0));
                assert_eq!(bridge_checked(1, 1, 0).unwrap(), (1, 0));
                assert_eq!(bridge_checked(2, 1, i64::MIN).unwrap(), (1, i64::MIN));
                assert_eq!(bridge_checked(3, 1, i64::MAX).unwrap(), (1, i64::MAX));
                assert_eq!(bridge_checked(0, 2, 0).unwrap_err(), "invalid option presence");
                println!("generated optional input/output and invalid flag assertions passed");

                bridge_rows(0, &[], 42).unwrap();
                bridge_rows(1, &[(1, -7), (0, 99), (1, 0), (1, 23)], 42).unwrap();
                assert_eq!(
                    bridge_rows(1, &[(1, -7), (2, 99)], 42).unwrap_err(),
                    "invalid option presence"
                );
                println!("generated empty and populated collection assertions passed");
            }
        })?,
    )?;
    let binary = output.join(format!("generated{}", std::env::consts::EXE_SUFFIX));
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    if !Command::new(rustc)
        .arg("--edition=2021")
        .arg(&generated)
        .arg("-o")
        .arg(&binary)
        .status()?
        .success()
    {
        return Err("generated Rust compilation failed".into());
    }
    if !Command::new(binary).status()?.success() {
        return Err("generated Rust assertions failed".into());
    }
    Ok(())
}
