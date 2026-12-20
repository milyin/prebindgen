use super::*;
/// Collect source names; all recursive traversal follows structural edges.
pub fn source_items<'a>(
    inputs: &[JniInputConfig],
    outputs: &[JniOutputConfig],
    errors: &[(syn::Type, String)],
    functions: impl IntoIterator<Item = &'a DeclJniFunction>,
) -> prebindgen_declarations::SourceItems {
    fn input(tree: &JniInputConfig, items: &mut prebindgen_declarations::SourceItems) {
        let names = &mut items.names;
        match tree {
            JniInputConfig::Leaf(JniInputLeafOp::ConfigConversion(declaration)) => {
                prebindgen_declarations::conversion_source_items(declaration, names)
            }
            JniInputConfig::Leaf(JniInputLeafOp::ConfigConstructor(name)) => {
                names.push(name.clone())
            }
            _ => {}
        }
        match tree {
            JniInputConfig::Unary {
                operation: JniInputUnary::Convert { conversion },
                ..
            } => {
                if let prebindgen_conversions::ValueSource::Function(name) = &conversion.source {
                    names.push(name.clone())
                }
            }
            JniInputConfig::Branch {
                operation:
                    JniInputBranch::Constructor { function }
                    | JniInputBranch::ConfigConstructorArguments(JniConstructorArguments {
                        function, ..
                    }),
                ..
            } => names.push(function.clone()),
            _ => {}
        }
        prebindgen_declarations::input_children(tree, items, &mut input, &mut output);
    }
    fn output(tree: &JniOutputConfig, items: &mut prebindgen_declarations::SourceItems) {
        let names = &mut items.names;
        if let JniOutputConfig::Leaf(JniOutputLeafOp::ConfigConversion(declaration)) = tree {
            prebindgen_declarations::conversion_source_items(declaration, names)
        }
        match tree {
            JniOutputConfig::Unary {
                operation: JniOutputUnary::Convert { conversion },
                ..
            } => {
                if let prebindgen_conversions::ValueSource::Function(name) = &conversion.source {
                    names.push(name.clone())
                }
            }
            JniOutputConfig::Unary {
                operation: JniOutputUnary::Getter { function } | JniOutputUnary::Into { function },
                ..
            } => items.getter(function),
            JniOutputConfig::Unary {
                operation: JniOutputUnary::ConfigResult { error: Some(name) },
                ..
            } => names.push(name.clone()),
            _ => {}
        }
        prebindgen_declarations::output_children(tree, items, &mut input, &mut output);
    }
    prebindgen_declarations::collect_source_items(
        inputs,
        outputs,
        errors,
        functions,
        &mut input,
        &mut output,
    )
}
