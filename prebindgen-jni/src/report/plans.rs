use super::*;
use prebindgen_declarations::{BindingState, ResolvedSlot};

/// The report retains a description of the resolved operations before compilation
/// replaces the recipes with converters. The wire trees describe the compiled ABI.
#[derive(Default)]
pub(super) struct Plans(BTreeMap<(String, String), Call>);

pub(super) struct Call {
    pub(super) inputs: Vec<String>,
    pub(super) output: String,
}

impl Plans {
    pub(super) fn capture(&mut self, flat: &JniBindings) {
        for source in flat.functions.values() {
            for binding in &source.metadata {
                let BindingState::Resolved(call) = &binding.state else {
                    continue;
                };
                let inputs = call
                    .inputs
                    .iter()
                    .map(|slot| match slot {
                        ResolvedSlot::Tree(tree) => input(tree),
                        ResolvedSlot::Prepared(_) => "supplied converter".into(),
                    })
                    .collect();
                let output = match &call.output {
                    ResolvedSlot::Tree(tree) => output(tree),
                    ResolvedSlot::Prepared(_) => "supplied converter".into(),
                };
                self.0.insert(
                    (names::path_identity(&source.path), binding.name.to_string()),
                    Call { inputs, output },
                );
            }
        }
    }

    pub(super) fn get(&self, path: &syn::Path, binding: &syn::Ident) -> Option<&Call> {
        self.0
            .get(&(names::path_identity(path), binding.to_string()))
    }
}

fn conversion(value: &prebindgen_conversions::ValueConversion) -> String {
    let operation = value_operation(&value.source);
    format!("{operation} via {}", type_key(&value.representation))
}

fn group(label: &str, children: impl Iterator<Item = String>) -> String {
    let children = children.collect::<Vec<_>>().join(", ");
    format!("{label}({children})")
}

fn input(tree: &JniInput) -> String {
    match tree {
        JniInput::None => "unit".into(),
        JniInput::Leaf(operation) => format!("{operation:?}"),
        JniInput::Unary { operation, child } => {
            let label = match operation {
                JniInputUnary::Convert { conversion: value } => conversion(value),
                _ => format!("{operation:?}"),
            };
            format!("{label}({})", input(child))
        }
        JniInput::Branch {
            operation,
            children,
        } => {
            let label = match operation {
                JniInputBranch::Constructor { function } => format!("constructor {function}"),
                JniInputBranch::Selector | JniInputBranch::ExpansionSelector { .. } => {
                    "alternatives (tag order)".into()
                }
                _ => format!("{operation:?}"),
            };
            group(&label, children.iter().map(input))
        }
        JniInput::Arrow {
            domain, codomain, ..
        } => format!(
            "callback (arguments: {}, result: {})",
            output(domain),
            input(codomain)
        ),
    }
}

fn output(tree: &JniOutput) -> String {
    match tree {
        JniOutput::None => "unit".into(),
        JniOutput::Leaf(operation) => format!("{operation:?}"),
        JniOutput::Unary { operation, child } => {
            let label = match operation {
                JniOutputUnary::Convert { conversion: value } => conversion(value),
                JniOutputUnary::Getter { function } => format!("getter {function}"),
                JniOutputUnary::Into { function } => format!("consuming projection {function}"),
                JniOutputUnary::Named { name } => format!("field {name}"),
                _ => format!("{operation:?}"),
            };
            format!("{label}({})", output(child))
        }
        JniOutput::Branch {
            operation,
            children,
        } => {
            if let (JniOutputBranch::Result { .. }, [ok, err]) = (operation, children.as_slice()) {
                return format!("Result (Ok: {}, Err: {})", output(ok), output(err));
            }
            group(&format!("{operation:?}"), children.iter().map(output))
        }
        JniOutput::Arrow { operation, .. } => match *operation {},
    }
}
