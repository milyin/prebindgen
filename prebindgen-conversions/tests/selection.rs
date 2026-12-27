//! Exercise the public selection API with unrelated, non-cloneable metadata.
use prebindgen_conversions::*;
use prebindgen_flat::{Function, Param, Result, TypeUse};
use std::iter::FusedIterator;
use syn::parse_quote;

struct Incoming;
struct Outgoing;
impl WireKind for Incoming {
    fn rust_type(&self) -> syn::Type {
        parse_quote!(i32)
    }
}
impl WireKind for Outgoing {
    fn rust_type(&self) -> syn::Type {
        parse_quote!(u64)
    }
}

type Input<'a> = InputPlan<Incoming, (), Incoming, Incoming, &'a str, Incoming>;
type Output = OutputPlan<Outgoing, (), Outgoing, Outgoing, Outgoing, Outgoing>;
type Export<'a> = FunctionBinding<(), BindingState<(), (), PreparedCall<Input<'a>, Output>>>;

fn source<I: Default, O: Default, M: Default>() -> Function<I, O, M> {
    Function {
        name: parse_quote!(send),
        path: parse_quote!(crate::send),
        params: [parse_quote!(items), parse_quote!(tail)]
            .into_iter()
            .map(|name| Param {
                name,
                ty: TypeUse {
                    ty: parse_quote!(i32),
                    slot: I::default(),
                },
            })
            .collect(),
        ret: TypeUse {
            ty: parse_quote!(u64),
            slot: O::default(),
        },
        metadata: M::default(),
        location: Default::default(),
    }
}

fn wire<W: WireKind>(name: &str, kind: W) -> Wire<W> {
    Wire {
        name: syn::parse_str(name).unwrap(),
        kind,
    }
}

fn call(label: &str) -> PreparedCall<Input<'_>, Output> {
    let items = WireNode::Annotation {
        meta: label,
        child: Box::new(WireNode::Chain {
            meta: Incoming,
            controls: vec![wire("present", Incoming)],
            child: Box::new(WireNode::Container {
                meta: Incoming,
                wires: vec![wire("rows", Incoming)],
                child: Box::new(WireNode::Branch {
                    meta: Incoming,
                    controls: vec![wire("tag", Incoming)],
                    children: vec![
                        WireNode::Leaf(vec![wire("left", Incoming)]),
                        WireNode::Container {
                            meta: Incoming,
                            wires: vec![wire("right", Incoming)],
                            child: Box::new(WireNode::Leaf(vec![wire("nested", Incoming)])),
                        },
                    ],
                }),
            }),
        }),
    };
    let tail = WireNode::Leaf(vec![wire("last", Incoming)]);
    PreparedCall {
        inputs: [items, tail]
            .into_iter()
            .map(|n| InputPlan::new(n, quote::quote!(), quote::quote!(0)))
            .collect(),
        output: OutputPlan {
            outcomes: Outcomes {
                success: WireNode::Container {
                    meta: Outgoing,
                    wires: vec![wire("packet", Outgoing)],
                    child: Box::new(WireNode::Leaf(vec![wire("field", Outgoing)])),
                },
                source_error: Some(WireNode::Leaf(vec![wire("error", Outgoing)])),
                binding_failure: Some(WireNode::Leaf(vec![wire("failure", Outgoing)])),
            },
            fallible: false,
            context: Default::default(),
            delivery: Default::default(),
            commit: Default::default(),
            statements: Default::default(),
            values: vec![],
        },
    }
}

fn names<'a, W: WireKind + 'a>(wires: impl FusedIterator<Item = &'a Wire<W>>) -> Vec<String> {
    wires.map(|w| w.name.to_string()).collect()
}

fn check_inputs<'a>(f: &impl FunctionConversions<Input<'a>, Output>) -> Result<()> {
    assert_eq!(
        names(boundary_wires(f.input_nodes()?)),
        ["present", "rows", "last"]
    );
    let all = names(wire_definitions(f.input_nodes()?));
    assert_eq!(
        all,
        ["present", "rows", "tag", "left", "right", "nested", "last"]
    );
    let entries = wire_definitions_with_paths(f.input_nodes()?).collect::<Vec<_>>();
    assert_eq!(entries.len(), all.len());
    for (entry, name) in entries.iter().zip(all) {
        assert_eq!(entry.wire.name, name);
        assert!(std::ptr::eq(
            entry.wire,
            wire_at_path(f.input_nodes()?, &entry.path).unwrap()
        ));
    }
    Ok(())
}

#[test]
fn raw_inputs_fail_before_iteration_and_do_not_require_a_result() -> Result<()> {
    let mut f: Function<Option<Input>, Option<Output>> = source();
    let mut prepared = call("raw").inputs.into_iter();
    f.params[0].ty.slot = prepared.next();
    assert_eq!(
        f.input_nodes().err().unwrap(),
        "`send`: parameter `tail` has no conversion"
    );
    f.params[1].ty.slot = prepared.next();
    check_inputs(&f)?;
    assert_eq!(
        f.output_conversion().err().unwrap(),
        "`send`: result has no conversion"
    );
    Ok(())
}

#[test]
fn implicit_and_explicit_selection_preserve_export_diagnostics() -> Result<()> {
    let label = String::from("borrowed");
    let mut f: Function<(), (), Vec<Export>> = source();
    assert_eq!(
        f.input_nodes().err().unwrap(),
        "source `send` has 0 bindings; select an export explicitly"
    );
    f.metadata.push(FunctionBinding {
        name: parse_quote!(first),
        metadata: (),
        state: BindingState::Configured(()),
    });
    assert_eq!(
        f.input_nodes().err().unwrap(),
        "binding `first` is not prepared"
    );
    f.metadata[0].state = BindingState::Prepared(call(&label));
    check_inputs(&f)?;
    f.metadata[0].call_mut()?.inputs.pop();
    assert_eq!(
        f.input_nodes().err().unwrap(),
        "prepared input count does not match source parameters"
    );
    assert!(f.output_conversion().is_ok());
    assert_eq!(
        f.metadata[0].prepared(&f).err().unwrap(),
        "binding `first`: input count does not match source `send`"
    );
    f.metadata.push(FunctionBinding {
        name: parse_quote!(second),
        metadata: (),
        state: BindingState::Prepared(call(&label)),
    });
    let ambiguous = "source `send` has 2 bindings; select an export explicitly";
    assert_eq!(f.input_nodes().err().unwrap(), ambiguous);
    assert_eq!(f.output_conversion().err().unwrap(), ambiguous);
    let view = f.metadata[1].prepared(&f)?;
    check_inputs(&view)?;
    assert!(std::ptr::eq(
        view.input_nodes()?.next().unwrap(),
        f.metadata[1].call()?.inputs[0].input_node()
    ));
    Ok(())
}

#[test]
fn zero_inputs_and_empty_channels_are_distinct_from_absent_channels() -> Result<()> {
    let mut f: Function<(), (), Vec<Export>> = source();
    f.params.clear();
    let mut prepared = call("empty");
    prepared.inputs.clear();
    prepared.output.outcomes = Outcomes {
        success: WireNode::default(),
        source_error: None,
        binding_failure: Some(WireNode::default()),
    };
    f.metadata.push(FunctionBinding {
        name: parse_quote!(empty),
        metadata: (),
        state: BindingState::Prepared(prepared),
    });
    let view = f.metadata[0].prepared(&f)?;
    assert_eq!(f.input_nodes()?.count(), 0);
    assert!(names(wire_definitions(view.input_nodes()?)).is_empty());
    assert!(names(boundary_wires(view.input_nodes()?)).is_empty());
    let channels = view.output_conversion()?.output_outcomes();
    assert!(names(channels.success.boundary_wires()).is_empty());
    assert!(channels.source_error.is_none());
    assert_eq!(
        channels
            .binding_failure
            .as_ref()
            .map(|n| names(n.boundary_wires())),
        Some(vec![])
    );
    Ok(())
}

#[test]
fn edits_are_confined_to_selected_inputs_and_output_channels() {
    let mut prepared = call("editable");
    let roots = prepared.inputs.iter_mut().map(|p| &mut p.node);
    let before = boundary_wires_mut(roots)
        .map(|w| {
            let name = w.name.to_string();
            w.name = quote::format_ident!("edited_{}", w.name);
            name
        })
        .collect::<Vec<_>>();
    assert_eq!(before, ["present", "rows", "last"]);
    let roots = prepared.inputs.iter_mut().map(|p| &mut p.node);
    assert_eq!(
        names(wire_definitions_mut(roots).map(|w| &*w)),
        [
            "edited_present",
            "edited_rows",
            "tag",
            "left",
            "right",
            "nested",
            "edited_last"
        ]
    );

    let channels = &mut prepared.output.outcomes;
    assert_eq!(names(channels.success.boundary_wires()), ["packet"]);
    assert_eq!(
        names(channels.success.wire_definitions()),
        ["packet", "field"]
    );
    for wire in channels.success.boundary_wires_mut() {
        wire.name = parse_quote!(sent);
    }
    assert_eq!(
        names(channels.success.wire_definitions_mut().map(|w| &*w)),
        ["sent", "field"]
    );
    let channels = prepared.output.output_outcomes();
    assert_eq!(
        names(channels.source_error.as_ref().unwrap().boundary_wires()),
        ["error"]
    );
    assert_eq!(
        names(channels.binding_failure.as_ref().unwrap().boundary_wires()),
        ["failure"]
    );
}
