use super::*;
#[derive(Clone, Default)]
/// Resolve source-dependent configuration using defaults owned by Flat type entries.
pub struct JniSourceResolver {}

fn input_body(input: JniInputConfig) -> JniInputConfig {
    match input {
        InputNode::Branch {
            operation: JniInputBranch::Selector | JniInputBranch::ExpansionSelector { .. },
            children: mut arms,
        } if arms.len() == 1 => arms.remove(0),
        InputNode::Unary {
            operation: JniInputUnary::Bulk,
            child,
        } => InputNode::Unary {
            operation: JniInputUnary::Bulk,
            child: Box::new(input_body(*child)),
        },
        InputNode::Unary {
            operation: JniInputUnary::Temporary,
            child,
        } => InputNode::Unary {
            operation: JniInputUnary::Temporary,
            child: Box::new(input_body(*child)),
        },
        other => other,
    }
}
fn output_body(output: JniOutputConfig) -> JniOutputConfig {
    match output {
        OutputNode::Branch {
            operation: JniOutputBranch::Combine,
            children: mut parts,
        } if parts.len() == 1 => parts.remove(0),
        OutputNode::Unary {
            operation: JniOutputUnary::Bulk,
            child,
        } => OutputNode::Unary {
            operation: JniOutputUnary::Bulk,
            child: Box::new(output_body(*child)),
        },
        other => other,
    }
}
impl JniSourceResolver {
    /// Register typed Input/Output defaults and explicit error-message functions.
    /// Typed trees use Input::for_type / Output::for_type. Production declaration
    /// builders also convert directly into these trees with `.into()`.
    pub fn new<M: prebindgen_flat::Schema<Type = JniType>>(
        flat: &mut Flat<M>,
        inputs: Vec<JniInputConfig>,
        outputs: Vec<JniOutputConfig>,
        errors: Vec<(syn::Type, String)>,
    ) -> Result<Self> {
        let inputs = inputs
            .into_iter()
            .map(|tree| match tree {
                InputNode::Unary {
                    operation: JniInputUnary::ConfigForType { ty },
                    child: input,
                } => Ok((*ty, input_body(*input))),

                _ => Err("input defaults require a source type".into()),
            })
            .collect::<Result<Vec<_>>>()?;
        let outputs = outputs
            .into_iter()
            .map(|tree| match tree {
                OutputNode::Unary {
                    operation: JniOutputUnary::ConfigForType { ty },
                    child: output,
                } => Ok((*ty, output_body(*output))),

                _ => Err("output defaults require a source type".into()),
            })
            .collect::<Result<Vec<_>>>()?;
        prebindgen_declarations::install_type_defaults(flat, inputs, outputs, errors, |t| {
            &mut t.defaults
        })?;
        Ok(Self {})
    }

    fn input_default<'a>(
        &self,
        flat: &'a Flat<JniSchema>,
        key: &str,
    ) -> Option<&'a JniInputConfig> {
        flat.types
            .values()
            .find(|t| type_key(&t.ty) == key)
            .and_then(|t| t.metadata.defaults.input.as_ref())
    }
    fn output_default<'a>(
        &self,
        flat: &'a Flat<JniSchema>,
        key: &str,
    ) -> Option<&'a JniOutputConfig> {
        flat.types
            .values()
            .find(|t| type_key(&t.ty) == key)
            .and_then(|t| t.metadata.defaults.output.as_ref())
    }
    /// Configure and prepare one explicit export using the same pipeline as the builder.
    #[cfg(test)]
    pub(crate) fn fill(
        &self,
        flat: &mut Flat<JniSchema>,
        codec: &JniCodec,
        decl: &DeclJniFunction,
        extra: &(),
    ) -> Result<()> {
        crate::bindings::install(flat, decl.clone(), None)?;
        crate::bindings::resolve_with(flat, self, codec, extra)?;
        codec.compile_declarations(flat, extra)?;
        crate::bindings::compile_with(flat, codec, extra)
    }
    // Only infer a frame for a whole, unconfigured list parameter. In particular,
    // a nested list must not change its enclosing row or callback transport.
    fn pack_record_list(&self, flat: &Flat<JniSchema>, ty: &Type, input: &JniInput) -> bool {
        let JniInput::Unary {
            operation: JniInputUnary::Sequence,
            child,
        } = input
        else {
            return false;
        };
        let JniInput::Branch {
            operation: JniInputBranch::Record,
            children,
        } = child.as_ref()
        else {
            return false;
        };
        let Some((element, _)) = sequence_parts(ty) else {
            return false;
        };
        if self.input_default(flat, &type_key(ty)).is_some()
            || self.input_default(flat, &type_key(element)).is_some()
        {
            return false;
        }
        // Keep handles, conversions and compound fields on their existing paths.
        let Ok(record) = flat.record(element) else {
            return false;
        };
        record.fields.iter().zip(children).all(|(field, op)| {
            let (ty, op) = match (option_inner(&field.ty), op) {
                (
                    Some(ty),
                    JniInput::Unary {
                        operation: JniInputUnary::Optional,
                        child,
                    },
                ) => (ty, child.as_ref()),
                _ => (&field.ty, op),
            };
            // SourceBox allocates after decoding and adds no wire fields.
            // Check the resolved child too, so a custom conversion stays ordinary.
            let (ty, op) = match (prebindgen_flat::box_inner(ty), op) {
                (
                    Some(inner),
                    JniInput::Unary {
                        operation: JniInputUnary::SourceBox,
                        child,
                    },
                ) => (inner, child.as_ref()),
                _ => (ty, op),
            };
            matches!(op, JniInput::Leaf(JniInputLeafOp::Value))
                && matches!(Value::of(ty), Some(Value::Scalar(_) | Value::Text))
        })
    }

    pub(crate) fn resolve_call(
        &self,
        flat: &Flat<JniSchema>,
        codec: &JniCodec,
        source: &str,
        call: prebindgen_declarations::ConfiguredCall<
            JniInputConfig,
            JniOutputConfig,
            JniInputConverter,
            JniOutputConverter,
        >,
        extra: &(),
    ) -> Result<
        prebindgen_declarations::ResolvedCall<
            JniInput,
            JniOutput,
            JniInputConverter,
            JniOutputConverter,
        >,
    > {
        use prebindgen_declarations::{ConfiguredSlot, ResolvedSlot};
        let function = flat.function(source)?;
        let implicit = call
            .inputs
            .iter()
            .map(|slot| matches!(slot, ConfiguredSlot::Default))
            .collect::<Vec<_>>();
        let mut resolved = prebindgen_declarations::resolve_call(
            function,
            call,
            |ty, tree| {
                self.resolve_input(
                    flat,
                    codec,
                    ty,
                    &tree.unwrap_or_else(JniInputConfig::auto),
                    extra,
                )
            },
            |ty, tree, result_value, error| {
                let tree = prebindgen_declarations::function_output_policy(
                    ty,
                    tree,
                    result_value,
                    error,
                    |ty| {
                        flat.type_info(ty)
                            .ok()
                            .and_then(|t| t.metadata.defaults.error.clone())
                    },
                    JniOutputConfig::auto(),
                    |error, child| OutputNode::Unary {
                        operation: JniOutputUnary::ConfigResult { error },
                        child: Box::new(child),
                    },
                );
                self.resolve_output(flat, codec, ty, &tree, extra)
            },
        )?;
        // A frame adds a length slot. Infer it only when each argument takes
        // at most two JVM slots and there is room for the ownership receipt,
        // two fold arguments and the return capture even in the worst case.
        if resolved.inputs.len() * 2 + 4 <= 255
            && resolved.inputs.iter().all(|slot| {
                matches!(
                    slot,
                    ResolvedSlot::Tree(
                        JniInput::Leaf(_)
                            | JniInput::Unary {
                                operation: JniInputUnary::Sequence | JniInputUnary::Bulk,
                                ..
                            }
                    )
                )
            })
        {
            for ((slot, param), implicit) in resolved
                .inputs
                .iter_mut()
                .zip(&function.params)
                .zip(implicit)
            {
                if let ResolvedSlot::Tree(input) = slot {
                    if implicit && self.pack_record_list(flat, &param.ty.ty, input) {
                        *input = std::mem::replace(input, JniInput::None).bulk();
                    }
                }
            }
        }
        Ok(resolved)
    }
    /// Prepare owned source-field decomposition, retaining each field's conversion default.
    pub fn owned_record_output(
        &self,
        flat: &Flat<JniSchema>,
        codec: &JniCodec,
        ty: &syn::Type,
        extra: &(),
    ) -> Result<JniOutput> {
        self.resolve_output(
            flat,
            codec,
            ty,
            &OutputNode::Branch {
                operation: JniOutputBranch::ConfigNamedFields(JniNamedFields {
                    fields: vec![],
                    mode: ProjectionMode::Owned,
                }),
                children: vec![],
            },
            extra,
        )
    }
    /// Resolve a type's default output tree, for example for a typed error channel.
    pub fn output_recipe(
        &self,
        flat: &Flat<JniSchema>,
        codec: &JniCodec,
        ty: &syn::Type,
        extra: &(),
    ) -> Result<JniOutput> {
        self.resolve_output(flat, codec, ty, &JniOutputConfig::auto(), extra)
    }
    /// Resolve every input operation against canonical source declarations before compilation.
    pub fn resolve_input(
        &self,
        flat: &Flat<JniSchema>,
        codec: &JniCodec,
        ty: &syn::Type,
        tree: &JniInputConfig,
        extra: &(),
    ) -> Result<JniInput> {
        codec.require_resolved_classes(flat)?;
        self.input(flat, codec, ty, tree, extra, &mut vec![])
            .map(operations::lift_input_bulk)
    }
    pub(crate) fn input(
        &self,
        flat: &Flat<JniSchema>,
        codec: &JniCodec,
        ty: &syn::Type,
        tree: &JniInputConfig,
        extra: &(),
        stack: &mut Vec<String>,
    ) -> Result<JniInput> {
        let resolve = |ty: &syn::Type, tree: &JniInputConfig, stack: &mut Vec<String>| {
            self.input(flat, codec, ty, tree, extra, stack)
        };
        let wrap = |operation, child| InputNode::Unary {
            operation,
            child: Box::new(child),
        };
        match tree {
            InputNode::Unary {
                operation: JniInputUnary::SourceBox,
                child,
            } => {
                let inner = prebindgen_declarations::box_payload(ty)?;
                Ok(wrap(
                    JniInputUnary::SourceBox,
                    resolve(inner, child, stack)?,
                ))
            }
            InputNode::Leaf(
                JniInputLeafOp::ConfigDefault(_)
                | JniInputLeafOp::ConfigValue(_)
                | JniInputLeafOp::Value,
            ) if prebindgen_flat::box_inner(ty).is_some() => {
                let inner = prebindgen_declarations::box_payload(ty)?;
                Ok(wrap(JniInputUnary::SourceBox, resolve(inner, tree, stack)?))
            }
            InputNode::None => {
                if type_key(ty) == "()" {
                    Ok(InputNode::None)
                } else {
                    Err("None input requires unit".into())
                }
            }
            InputNode::Branch {
                operation:
                    JniInputBranch::Variant
                    | JniInputBranch::ConfigVariantFields(JniVariantFields { .. }),
                ..
            } => Err("variant branch requires an enum parent".into()),
            InputNode::Branch {
                operation: JniInputBranch::ConfigEnumFields(value),
                children,
            } => {
                let entries =
                    prebindgen_declarations::enum_children(children, |tree| match tree {
                        InputNode::Branch {
                            operation:
                                JniInputBranch::ConfigVariantFields(JniVariantFields {
                                    variant,
                                    fields,
                                }),
                            children,
                        } => Ok((variant.as_str(), fields.as_slice(), children.as_slice())),
                        _ => Err("named enum fields require variant branches".into()),
                    })?;
                self.enum_input_recipe(flat, codec, ty, extra, &entries, *value, stack)
            }
            InputNode::Branch {
                operation: JniInputBranch::Enum { value },
                children: variants,
            } => {
                let variants = prebindgen_declarations::resolve_enum_variants(
                    flat,
                    ty,
                    variants,
                    |tree| tree.variant_fields(),
                    |ty, recipe| resolve(ty, recipe, stack),
                )?;
                Ok(JniInput::enum_variants(variants, *value))
            }
            JniInputConfig::Leaf(JniInputLeafOp::ConfigValue(_)) => {
                self.resolve_input_value(flat, codec, ty, extra, stack)
            }
            JniInputConfig::Leaf(JniInputLeafOp::ConfigConversion(decl)) => {
                decl.validate()?;
                let conversion = decl.resolve_direction(flat, ty, true)?;
                self.resolve_input_conversion(
                    flat,
                    codec,
                    ty,
                    conversion,
                    &JniInputConfig::value(),
                    extra,
                    stack,
                )
            }
            InputNode::Unary {
                operation: JniInputUnary::Convert { conversion },
                child: input,
            } => self.resolve_input_conversion(
                flat,
                codec,
                ty,
                (**conversion).clone(),
                input,
                extra,
                stack,
            ),
            InputNode::Unary {
                operation: JniInputUnary::Temporary,
                child,
            } => Ok(InputNode::Unary {
                operation: JniInputUnary::Temporary,
                child: Box::new(resolve(
                    &prebindgen_declarations::temporary_input_type(ty)?,
                    &input_body((**child).clone()),
                    stack,
                )?),
            }),
            InputNode::Unary {
                operation: JniInputUnary::Bulk,
                child,
            } => Ok(InputNode::Unary {
                operation: JniInputUnary::Bulk,
                child: Box::new(resolve(ty, &input_body((**child).clone()), stack)?),
            }),
            JniInputConfig::Leaf(JniInputLeafOp::ConfigDefault(_)) => {
                let key = prebindgen_declarations::callback::input_key(flat, ty)?;
                if let Some(tree) = prebindgen_declarations::resolve_type_default(
                    &key,
                    self.input_default(flat, &key),
                    stack,
                    prebindgen_declarations::Direction::Input,
                    |tree, stack| resolve(ty, tree, stack),
                )? {
                    return Ok(tree);
                }
                if let Some(tree) = prebindgen_declarations::resolve_container(
                    ty,
                    !primitive_array::is_array_value(ty),
                    |inner| resolve(inner, &JniInputConfig::auto(), stack),
                    |child| InputNode::Unary {
                        operation: JniInputUnary::Optional,
                        child: Box::new(child),
                    },
                    |child| InputNode::Unary {
                        operation: JniInputUnary::Sequence,
                        child: Box::new(child),
                    },
                )? {
                    return Ok(tree);
                }
                if type_key(ty) == "()" {
                    return Ok(InputNode::None);
                }
                resolve(ty, &InputNode::Leaf(JniInputLeafOp::Value), stack)
            }
            InputNode::Unary {
                operation: JniInputUnary::ConfigForType { ty: target },
                child: input,
            } => {
                let target = prebindgen_declarations::callback::input_type(flat, target)?;
                let matched =
                    prebindgen_declarations::callback::input_key(flat, ty)? == type_key(&target);
                if !matched && prebindgen_flat::box_inner(ty).is_some() {
                    let inner = prebindgen_declarations::box_payload(ty)?;
                    return Ok(wrap(JniInputUnary::SourceBox, resolve(inner, tree, stack)?));
                }
                prebindgen_declarations::resolve_typed_expansion(
                    ty,
                    matched,
                    &input_body((**input).clone()),
                    tree,
                    stack,
                    resolve,
                    |child| InputNode::Unary {
                        operation: JniInputUnary::Optional,
                        child: Box::new(child),
                    },
                    |child| InputNode::Unary {
                        operation: JniInputUnary::Sequence,
                        child: Box::new(child),
                    },
                    prebindgen_declarations::Direction::Input,
                )
            }
            InputNode::Leaf(JniInputLeafOp::Value) => {
                if let Some(conversion) =
                    prebindgen_declarations::input_value_conversion(flat, ty, |t| {
                        t.conversion.clone()
                    })?
                {
                    return self.resolve_input_conversion(
                        flat,
                        codec,
                        ty,
                        conversion,
                        &JniInputConfig::value(),
                        extra,
                        stack,
                    );
                }

                if prebindgen_flat::callback_signature(ty)?.is_some() {
                    return resolve(
                        ty,
                        &JniInputConfig::from(DeclJniCallback::new(ty.clone())),
                        stack,
                    );
                }
                if let Some(inner) = option_inner(ty) {
                    return Ok(InputNode::Unary {
                        operation: JniInputUnary::Optional,
                        child: Box::new(resolve(
                            inner,
                            &InputNode::Leaf(JniInputLeafOp::Value),
                            stack,
                        )?),
                    });
                }
                if let Some((element, _)) =
                    sequence_parts(ty).filter(|_| !primitive_array::is_array_value(ty))
                {
                    return Ok(InputNode::Unary {
                        operation: JniInputUnary::Sequence,
                        child: Box::new(resolve(element, &JniInputConfig::auto(), stack)?),
                    });
                }
                self.resolve_input_representation(flat, codec, ty, tree, stack)
            }
            InputNode::Arrow {
                operation: JniInputArrow::BoundCallback(callback),
                domain,
                codomain,
            } => {
                let (arguments, result) = prebindgen_declarations::resolve_callback_arrow(
                    flat,
                    ty,
                    callback,
                    domain.argument_nodes()?,
                    codomain,
                    |ty, tree| self.output(flat, codec, ty, tree, extra, &mut vec![], true),
                    |ty, tree| resolve(ty, tree, stack),
                )?;
                Ok(InputNode::Arrow {
                    operation: JniInputArrow::BoundCallback(callback.clone()),
                    domain: Box::new(JniOutput::arguments(arguments)),
                    codomain: Box::new(result),
                })
            }
            InputNode::Arrow {
                operation: JniInputArrow::ConfigCallback(declaration),
                domain,
                codomain,
            } => {
                let canonical = prebindgen_declarations::callback::input_key(flat, ty)?;
                let default = match self.input_default(flat, &canonical) {
                    Some(InputNode::Arrow {
                        operation: JniInputArrow::ConfigCallback(config),
                        domain,
                        codomain,
                    }) => Some(prebindgen_declarations::CallbackTree {
                        config,
                        arguments: domain.argument_nodes()?,
                        result: codomain.as_ref(),
                    }),
                    _ => None,
                };
                let (operation, arguments, ret) = prebindgen_declarations::resolve_callback_tree(
                    flat,
                    ty,
                    prebindgen_declarations::CallbackTree {
                        config: declaration,
                        arguments: domain.argument_nodes()?,
                        result: codomain.as_ref(),
                    },
                    default,
                    |ty| self.output_default(flat, &type_key(ty)).is_some(),
                    &JniInputConfig::auto(),
                    &JniOutputConfig::auto(),
                    |tree| matches!(tree, JniInputConfig::Leaf(JniInputLeafOp::ConfigDefault(_))),
                    stack,
                    resolve,
                    |ty, tree, ownership| {
                        Ok(self
                            .output(flat, codec, ty, tree, extra, &mut vec![], true)?
                            .callback_argument(ownership))
                    },
                )?;
                Ok(InputNode::Arrow {
                    operation: JniInputArrow::BoundCallback(Box::new(operation)),
                    domain: Box::new(JniOutput::arguments(arguments)),
                    codomain: Box::new(ret),
                })
            }

            JniInputConfig::Leaf(JniInputLeafOp::ConfigConstructor(function)) => {
                let f = flat.function(function)?;
                resolve(
                    ty,
                    &InputNode::Branch {
                        operation: JniInputBranch::Constructor {
                            function: function.clone(),
                        },
                        children: vec![JniInputConfig::auto(); f.params.len()],
                    },
                    stack,
                )
            }
            InputNode::Branch {
                operation:
                    JniInputBranch::ConfigConstructorArguments(JniConstructorArguments {
                        function,
                        parameters,
                    }),
                children,
            } => prebindgen_declarations::resolve_constructor_arguments(
                flat,
                ty,
                function,
                parameters,
                children,
                &JniInputConfig::auto(),
                |ty, child| resolve(ty, child, stack),
                |function| JniInputBranch::Constructor { function },
            ),
            InputNode::Branch {
                operation: JniInputBranch::ConfigNamedFields(fields),
                children,
            } => {
                let overrides = prebindgen_declarations::named_children(&fields.fields, children)?;
                let default = if fields.record {
                    JniInputConfig::value()
                } else {
                    JniInputConfig::auto()
                };
                let children = prebindgen_declarations::resolve_named_fields(
                    flat,
                    ty,
                    &overrides,
                    &default,
                    |ty, child| resolve(ty, child, stack),
                )?;
                Ok(InputNode::Branch {
                    operation: if fields.record {
                        JniInputBranch::Record
                    } else {
                        JniInputBranch::Fields
                    },
                    children,
                })
            }
            InputNode::Branch {
                operation: JniInputBranch::Constructor { function },
                children: args,
            } => prebindgen_declarations::resolve_constructor(
                flat,
                ty,
                function,
                args,
                |ty, child| resolve(ty, child, stack),
                |function| JniInputBranch::Constructor { function },
            ),
            InputNode::Unary {
                operation: JniInputUnary::Optional,
                child,
            } => {
                let inner = option_inner(ty).ok_or("optional recipe requires Option<T>")?;
                Ok(InputNode::Unary {
                    operation: JniInputUnary::Optional,
                    child: Box::new(
                        resolve(inner, child, stack)
                            .map_err(|e| format!("optional payload: {e}"))?,
                    ),
                })
            }
            InputNode::Unary {
                operation: JniInputUnary::Sequence,
                child,
            } => {
                let (element, _) = prebindgen_flat::collection_parts(ty)
                    .ok_or("sequence input requires a collection")?;
                Ok(InputNode::Unary {
                    operation: JniInputUnary::Sequence,
                    child: Box::new(
                        resolve(element, child, stack).map_err(|e| format!("element: {e}"))?,
                    ),
                })
            }
            InputNode::Branch {
                operation: JniInputBranch::Fields,
                children,
            }
            | InputNode::Branch {
                operation: JniInputBranch::Record,
                children,
            } => {
                if type_key(ty) == "()" && children.is_empty() {
                    return Ok(InputNode::None);
                }
                let children = prebindgen_declarations::resolve_record_fields(
                    flat,
                    ty,
                    children,
                    |ty, child| resolve(ty, child, stack),
                )?;
                Ok(
                    if matches!(
                        tree,
                        InputNode::Branch {
                            operation: JniInputBranch::Record,
                            children: _
                        }
                    ) {
                        InputNode::Branch {
                            operation: JniInputBranch::Record,
                            children,
                        }
                    } else {
                        InputNode::Branch {
                            operation: JniInputBranch::Fields,
                            children,
                        }
                    },
                )
            }
            InputNode::Branch {
                operation:
                    operation @ (JniInputBranch::Selector | JniInputBranch::ExpansionSelector { .. }),
                children: arms,
            } => {
                if arms.is_empty() {
                    return Err("an input selector needs at least one alternative".into());
                }
                Ok(InputNode::Branch {
                    operation: match operation {
                        JniInputBranch::ExpansionSelector { skip_split_check } => {
                            JniInputBranch::ExpansionSelector {
                                skip_split_check: *skip_split_check,
                            }
                        }
                        _ => JniInputBranch::Selector,
                    },
                    children: arms
                        .iter()
                        .enumerate()
                        .map(|(index, child)| {
                            resolve(ty, child, stack)
                                .map_err(|e| format!("alternative {index}: {e}"))
                        })
                        .collect::<Result<_>>()?,
                })
            }
        }
    }
    /// Resolve every output operation, source reference and ownership choice before compilation.
    pub fn resolve_output(
        &self,
        flat: &Flat<JniSchema>,
        codec: &JniCodec,
        ty: &syn::Type,
        tree: &JniOutputConfig,
        extra: &(),
    ) -> Result<JniOutput> {
        codec.require_resolved_classes(flat)?;
        self.output(flat, codec, ty, tree, extra, &mut vec![], false)
            .map(operations::lift_output_bulk)
    }
    #[allow(clippy::too_many_arguments)] // Getter defaults differ from the existing plain-reference ABI.
    pub(crate) fn output(
        &self,
        flat: &Flat<JniSchema>,
        codec: &JniCodec,
        ty: &syn::Type,
        tree: &JniOutputConfig,
        extra: &(),
        stack: &mut Vec<String>,
        getter_result: bool,
    ) -> Result<JniOutput> {
        let resolve = |ty: &syn::Type, tree: &JniOutputConfig, stack: &mut Vec<String>| {
            self.output(flat, codec, ty, tree, extra, stack, getter_result)
        };
        if let Some(referent) = prebindgen_declarations::output_referent(ty) {
            if prebindgen_flat::box_inner(referent).is_some()
                || prebindgen_flat::cow_parts(referent).is_some()
            {
                return resolve(referent, tree, stack);
            }
            if (getter_result || !matches!(tree, OutputNode::Leaf(JniOutputLeafOp::Value)))
                && !matches!(
                    tree,
                    JniOutputConfig::Leaf(JniOutputLeafOp::ConfigDefault(_))
                        | OutputNode::Unary {
                            operation: JniOutputUnary::ConfigForType { .. }
                                | JniOutputUnary::ConfigSequenceCallback { .. },
                            ..
                        }
                )
            {
                return resolve(referent, tree, stack);
            }
        }
        let wrap = |operation, child| OutputNode::Unary {
            operation,
            child: Box::new(child),
        };
        let resolve_cow = |ty, child, stack: &mut Vec<String>| {
            let view = cow_view(ty)?;
            let inner = prebindgen_declarations::output_referent(&view).unwrap_or(&view);
            Ok(wrap(JniOutputUnary::CowView, resolve(inner, child, stack)?))
        };
        match tree {
            OutputNode::Unary {
                operation: JniOutputUnary::SourceBox,
                child,
            } => {
                let inner = prebindgen_declarations::box_payload(ty)?;
                Ok(wrap(
                    JniOutputUnary::SourceBox,
                    resolve(inner, child, stack)?,
                ))
            }
            OutputNode::Unary {
                operation: JniOutputUnary::CowView,
                child,
            } => resolve_cow(ty, child, stack),
            OutputNode::Leaf(
                JniOutputLeafOp::ConfigDefault(_)
                | JniOutputLeafOp::ConfigValue(_)
                | JniOutputLeafOp::Value
                | JniOutputLeafOp::Projected(_),
            ) if prebindgen_flat::box_inner(ty).is_some() => {
                let inner = prebindgen_declarations::box_payload(ty)?;
                Ok(wrap(
                    JniOutputUnary::SourceBox,
                    resolve(inner, tree, stack)?,
                ))
            }
            OutputNode::Leaf(
                JniOutputLeafOp::ConfigDefault(_)
                | JniOutputLeafOp::ConfigValue(_)
                | JniOutputLeafOp::Value
                | JniOutputLeafOp::Projected(_),
            ) if prebindgen_flat::cow_parts(ty).is_some() && !prebindgen_flat::is_cow_bytes(ty) => {
                resolve_cow(ty, tree, stack)
            }
            OutputNode::Branch {
                operation:
                    JniOutputBranch::Result {
                        handler,
                        preserve_message_mapper,
                    },
                children,
            } => {
                let (ok, err) = result_parts(ty).ok_or("Result recipe requires Result<T, E>")?;
                let [success, error] = children.as_slice() else {
                    return Err("Result completion needs Ok and Err conversions".into());
                };
                Ok(OutputNode::Branch {
                    operation: JniOutputBranch::Result {
                        handler: handler.clone(),
                        preserve_message_mapper: *preserve_message_mapper,
                    },
                    children: vec![
                        resolve(ok, success, stack).map_err(|e| format!("Result Ok: {e}"))?,
                        resolve(err, error, stack).map_err(|e| format!("Result Err: {e}"))?,
                    ],
                })
            }

            OutputNode::Unary {
                operation: JniOutputUnary::ConfigSequenceCallback { structural },
                child: output,
            } => {
                let output = resolve(ty, output, stack)?;
                operations::sequence_callback(
                    &mut crate::declarations::JniResolve {
                        declarations: self,
                        flat,
                        codec,
                        extra,
                        stack,
                        getter: getter_result,
                    },
                    ty,
                    output,
                    *structural,
                )
            }

            OutputNode::Unary {
                operation: JniOutputUnary::CallbackArgument { ownership },
                child,
            } => Ok((resolve(ty, child, stack)?).callback_argument(*ownership)),
            OutputNode::None => {
                if type_key(ty) == "()" {
                    Ok(OutputNode::None)
                } else {
                    Err("None output requires unit".into())
                }
            }
            OutputNode::Arrow {
                operation: never, ..
            } => match *never {},
            OutputNode::Branch {
                operation:
                    JniOutputBranch::Variant
                    | JniOutputBranch::ConfigVariantFields(JniVariantFields { .. })
                    | JniOutputBranch::Arguments,
                ..
            } => Err("variant/argument branch requires its parent operation".into()),
            OutputNode::Branch {
                operation: JniOutputBranch::ConfigEnumFields(value),
                children,
            } => {
                let entries =
                    prebindgen_declarations::enum_children(children, |tree| match tree {
                        OutputNode::Branch {
                            operation:
                                JniOutputBranch::ConfigVariantFields(JniVariantFields {
                                    variant,
                                    fields,
                                }),
                            children,
                        } => Ok((variant.as_str(), fields.as_slice(), children.as_slice())),
                        _ => Err("named enum fields require variant branches".into()),
                    })?;
                self.enum_output_recipe(
                    flat,
                    codec,
                    prebindgen_declarations::output_referent(ty).unwrap_or(ty),
                    extra,
                    &entries,
                    *value,
                    stack,
                    getter_result,
                )
            }

            OutputNode::Branch {
                operation: JniOutputBranch::Enum { value, mode },
                children: variants,
            } => {
                let variants = prebindgen_declarations::resolve_enum_variants(
                    flat,
                    ty,
                    variants,
                    |tree| tree.variant_fields(),
                    |ty, recipe| resolve(ty, recipe, stack),
                )?;
                Ok(JniOutput::enum_variants(variants, *value, *mode))
            }
            JniOutputConfig::Leaf(JniOutputLeafOp::ConfigValue(projection)) => self
                .resolve_output_value(
                    flat,
                    codec,
                    ty,
                    extra,
                    stack,
                    getter_result,
                    projection.as_ref(),
                ),
            JniOutputConfig::Leaf(JniOutputLeafOp::ConfigConversion(decl)) => {
                decl.validate()?;
                let conversion = decl.resolve_direction(flat, ty, false)?;
                self.resolve_output_conversion(
                    flat,
                    codec,
                    ty,
                    conversion,
                    &JniOutputConfig::value(),
                    extra,
                    stack,
                )
            }
            OutputNode::Unary {
                operation: JniOutputUnary::Convert { conversion },
                child: output,
            } => self.resolve_output_conversion(
                flat,
                codec,
                ty,
                (**conversion).clone(),
                output,
                extra,
                stack,
            ),
            OutputNode::Unary {
                operation: JniOutputUnary::Bulk,
                child,
            } => Ok(OutputNode::Unary {
                operation: JniOutputUnary::Bulk,
                child: Box::new(resolve(ty, &output_body((**child).clone()), stack)?),
            }),
            OutputNode::Leaf(JniOutputLeafOp::Discard) => {
                Ok(OutputNode::Leaf(JniOutputLeafOp::Discard))
            }
            OutputNode::Unary {
                operation: JniOutputUnary::Named { name },
                child: output,
            } => Ok(OutputNode::Unary {
                operation: JniOutputUnary::Named { name: name.clone() },
                child: Box::new(resolve(ty, output, stack)?),
            }),
            JniOutputConfig::Leaf(JniOutputLeafOp::ConfigDefault(_)) => {
                let key = type_key(ty);
                if let Some(tree) = prebindgen_declarations::resolve_type_default(
                    &key,
                    self.output_default(flat, &key),
                    stack,
                    prebindgen_declarations::Direction::Output,
                    |tree, stack| resolve(ty, tree, stack),
                )? {
                    return Ok(tree);
                }
                if getter_result {
                    if let Some(referent) = prebindgen_declarations::output_referent(ty) {
                        return resolve(referent, tree, stack);
                    }
                }
                if let Some(tree) = prebindgen_declarations::resolve_container(
                    ty,
                    !primitive_array::is_array_value(ty),
                    |inner| resolve(inner, &JniOutputConfig::auto(), stack),
                    |child| OutputNode::Unary {
                        operation: JniOutputUnary::Optional,
                        child: Box::new(child),
                    },
                    |child| OutputNode::Unary {
                        operation: JniOutputUnary::Sequence {
                            delivery: SequenceDelivery::Auto,
                            mode: None,
                        },
                        child: Box::new(child),
                    },
                )? {
                    return Ok(tree);
                }
                if type_key(ty) == "()" {
                    return Ok(OutputNode::None);
                }
                resolve(ty, &OutputNode::Leaf(JniOutputLeafOp::Value), stack)
            }
            OutputNode::Unary {
                operation: JniOutputUnary::ConfigForType { ty: target },
                child: output,
            } => {
                let target = flat.resolve_type(target)?;
                // Getter results describe a borrowed observation of the logical value.
                // Match local typed overrides at that same logical type, before composition.
                let ty = if getter_result {
                    prebindgen_declarations::output_referent(ty).unwrap_or(ty)
                } else {
                    ty
                };
                let target = if getter_result {
                    prebindgen_declarations::output_referent(&target).unwrap_or(&target)
                } else {
                    &target
                };
                let matched = same_type(ty, target);
                if !matched && prebindgen_flat::box_inner(ty).is_some() {
                    let inner = prebindgen_declarations::box_payload(ty)?;
                    return Ok(wrap(
                        JniOutputUnary::SourceBox,
                        resolve(inner, tree, stack)?,
                    ));
                }
                if !matched && prebindgen_flat::cow_parts(ty).is_some() {
                    return resolve_cow(ty, tree, stack);
                }
                prebindgen_declarations::resolve_typed_expansion(
                    ty,
                    matched,
                    &output_body((**output).clone()),
                    tree,
                    stack,
                    resolve,
                    |child| {
                        if matches!(&child, OutputNode::Leaf(JniOutputLeafOp::Discard)) {
                            child
                        } else {
                            OutputNode::Unary {
                                operation: JniOutputUnary::Optional,
                                child: Box::new(child),
                            }
                        }
                    },
                    |child| {
                        if matches!(&child, OutputNode::Leaf(JniOutputLeafOp::Discard)) {
                            child
                        } else {
                            OutputNode::Unary {
                                operation: JniOutputUnary::Sequence {
                                    delivery: SequenceDelivery::Auto,
                                    mode: None,
                                },
                                child: Box::new(child),
                            }
                        }
                    },
                    prebindgen_declarations::Direction::Output,
                )
            }
            OutputNode::Leaf(JniOutputLeafOp::Value)
            | OutputNode::Leaf(JniOutputLeafOp::Projected(_)) => {
                if let Some(conversion) =
                    prebindgen_declarations::output_value_conversion(flat, ty, None, |t| {
                        t.conversion.clone()
                    })?
                {
                    if let OutputNode::Leaf(JniOutputLeafOp::Projected(policy)) = tree {
                        return self.resolve_output_value(
                            flat,
                            codec,
                            ty,
                            extra,
                            stack,
                            getter_result,
                            Some(policy),
                        );
                    }
                    return self.resolve_output_conversion(
                        flat,
                        codec,
                        ty,
                        conversion,
                        &JniOutputConfig::value(),
                        extra,
                        stack,
                    );
                }

                if let Some(inner) = option_inner(ty) {
                    return Ok(OutputNode::Unary {
                        operation: JniOutputUnary::Optional,
                        child: Box::new(resolve(inner, tree, stack)?),
                    });
                }
                if let Some((element, _)) =
                    sequence_parts(ty).filter(|_| !primitive_array::is_array_value(ty))
                {
                    let mode = if let OutputNode::Leaf(JniOutputLeafOp::Projected(p)) = tree {
                        if !p.fields.is_empty() {
                            return Err(
                                "collection field projections belong on the element type".into()
                            );
                        }
                        Some(p.mode)
                    } else {
                        None
                    };
                    return Ok(OutputNode::Unary {
                        operation: JniOutputUnary::Sequence {
                            delivery: SequenceDelivery::Value,
                            mode,
                        },
                        child: Box::new(resolve(element, &JniOutputConfig::auto(), stack)?),
                    });
                }
                self.resolve_output_representation(flat, codec, ty, tree, stack, getter_result)
            }
            OutputNode::Unary {
                operation: JniOutputUnary::Optional,
                child,
            } => {
                let inner = option_inner(ty).ok_or("optional recipe requires Option<T>")?;
                Ok(OutputNode::Unary {
                    operation: JniOutputUnary::Optional,
                    child: Box::new(
                        resolve(inner, child, stack)
                            .map_err(|e| format!("optional payload: {e}"))?,
                    ),
                })
            }
            OutputNode::Unary {
                operation: JniOutputUnary::Sequence { delivery, mode },
                child: element,
            } => {
                let (ty, _) = prebindgen_flat::collection_parts(ty)
                    .ok_or("sequence output requires a collection source")?;
                Ok(OutputNode::Unary {
                    operation: JniOutputUnary::Sequence {
                        delivery: *delivery,
                        mode: *mode,
                    },
                    child: Box::new(
                        resolve(ty, element, stack).map_err(|e| format!("element: {e}"))?,
                    ),
                })
            }
            OutputNode::Branch {
                operation: JniOutputBranch::ConfigNamedFields(JniNamedFields { fields, mode }),
                children: recipes,
            } => {
                let overrides = prebindgen_declarations::named_children(fields, recipes)?;
                let children = prebindgen_declarations::resolve_named_fields(
                    flat,
                    ty,
                    &overrides,
                    &JniOutputConfig::auto(),
                    |ty, tree| resolve(ty, tree, stack),
                )?;
                Ok(if *mode == ProjectionMode::Owned {
                    OutputNode::Branch {
                        operation: JniOutputBranch::OwnedFields,
                        children,
                    }
                } else {
                    OutputNode::Branch {
                        operation: JniOutputBranch::Fields,
                        children,
                    }
                })
            }
            OutputNode::Branch {
                operation: JniOutputBranch::Fields,
                children,
            }
            | OutputNode::Branch {
                operation: JniOutputBranch::OwnedFields,
                children,
            }
            | OutputNode::Branch {
                operation: JniOutputBranch::Record { .. },
                children,
                ..
            } => {
                if type_key(ty) == "()" && children.is_empty() {
                    return Ok(OutputNode::None);
                }
                let children = prebindgen_declarations::resolve_record_fields(
                    flat,
                    ty,
                    children,
                    |ty, child| resolve(ty, child, stack),
                )?;
                Ok(match tree {
                    OutputNode::Branch {
                        operation: JniOutputBranch::Fields,
                        children: _,
                    } => OutputNode::Branch {
                        operation: JniOutputBranch::Fields,
                        children,
                    },
                    OutputNode::Branch {
                        operation: JniOutputBranch::OwnedFields,
                        children: _,
                    } => OutputNode::Branch {
                        operation: JniOutputBranch::OwnedFields,
                        children,
                    },
                    OutputNode::Branch {
                        operation: JniOutputBranch::Record { mode, .. },
                        ..
                    } => OutputNode::Branch {
                        operation: JniOutputBranch::Record { mode: *mode },
                        children,
                    },
                    _ => unreachable!(),
                })
            }
            OutputNode::Unary {
                operation: JniOutputUnary::Getter { function },
                child: output,
            }
            | OutputNode::Unary {
                operation: JniOutputUnary::Into { function },
                child: output,
            } => {
                let output = Box::new(prebindgen_declarations::resolve_getter(
                    flat,
                    ty,
                    function.key(),
                    matches!(
                        tree,
                        OutputNode::Unary {
                            operation: JniOutputUnary::Into { .. },
                            ..
                        }
                    ),
                    output,
                    |ty, output| self.output(flat, codec, ty, output, extra, stack, true),
                )?);
                Ok(
                    if matches!(
                        tree,
                        OutputNode::Unary {
                            operation: JniOutputUnary::Into { .. },
                            ..
                        }
                    ) {
                        OutputNode::Unary {
                            operation: JniOutputUnary::Into {
                                function: function.key().to_owned(),
                            },
                            child: output,
                        }
                    } else {
                        OutputNode::Unary {
                            operation: JniOutputUnary::Getter {
                                function: function.key().to_owned(),
                            },
                            child: output,
                        }
                    },
                )
            }
            OutputNode::Branch {
                operation: JniOutputBranch::Combine,
                children: parts,
            } => {
                if parts.is_empty() {
                    return Err("an output combination needs at least one part".into());
                }
                Ok(OutputNode::Branch {
                    operation: JniOutputBranch::Combine,
                    children: parts
                        .iter()
                        .map(|child| resolve(ty, child, stack))
                        .collect::<Result<_>>()?,
                })
            }
            OutputNode::Unary {
                operation: JniOutputUnary::ConfigResult { error },
                child: ok,
            } => {
                let (success, failure) =
                    result_parts(ty).ok_or("Result recipe requires Result<T, E>")?;
                if let Some(name) = error {
                    prebindgen_declarations::validate_error_mapper(flat, failure, name)
                        .map_err(|e| format!("Result Err: {e}"))?;
                }
                let handler = crate::errors::handler_name(flat, failure, error.is_some())
                    .map_err(|e| format!("Result Err: {e}"))?;
                let failure_output = if let Some(name) = error {
                    let conversion = ValueConversion {
                        representation: syn::parse_quote!(String),
                        valid_range: None,
                        source: prebindgen_conversions::ValueSource::Function(name.clone()),
                    };
                    self.resolve_output_conversion(
                        flat,
                        codec,
                        failure,
                        conversion,
                        &JniOutputConfig::value(),
                        extra,
                        stack,
                    )
                } else {
                    self.output(
                        flat,
                        codec,
                        failure,
                        &JniOutputConfig::auto(),
                        extra,
                        stack,
                        false,
                    )
                }
                .map_err(|e| format!("Result Err: {e}"))?;
                Ok(OutputNode::Branch {
                    operation: JniOutputBranch::Result {
                        handler,
                        preserve_message_mapper: error.is_some(),
                    },
                    children: vec![
                        resolve(success, ok, stack).map_err(|e| format!("Result Ok: {e}"))?,
                        failure_output,
                    ],
                })
            }
        }
    }
}

impl JniSourceResolver {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn resolve_input_conversion(
        &self,
        flat: &Flat<JniSchema>,
        codec: &JniCodec,
        ty: &Type,
        conversion: ValueConversion,
        child: &JniInputConfig,
        extra: &(),
        stack: &mut Vec<String>,
    ) -> Result<JniInput> {
        let child = prebindgen_declarations::resolve_conversion(
            ty,
            &conversion,
            child,
            stack,
            prebindgen_declarations::Direction::Input,
            |ty, child, stack| self.input(flat, codec, ty, child, extra, stack),
        )?;
        Ok(InputNode::Unary {
            operation: JniInputUnary::Convert {
                conversion: Box::new(conversion),
            },
            child: Box::new(child),
        })
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn resolve_output_conversion(
        &self,
        flat: &Flat<JniSchema>,
        codec: &JniCodec,
        ty: &Type,
        conversion: ValueConversion,
        child: &JniOutputConfig,
        extra: &(),
        stack: &mut Vec<String>,
    ) -> Result<JniOutput> {
        let child = prebindgen_declarations::resolve_conversion(
            ty,
            &conversion,
            child,
            stack,
            prebindgen_declarations::Direction::Output,
            |ty, child, stack| self.output(flat, codec, ty, child, extra, stack, true),
        )?;
        Ok(OutputNode::Unary {
            operation: JniOutputUnary::Convert {
                conversion: Box::new(conversion),
            },
            child: Box::new(child),
        })
    }
    pub(crate) fn resolve_input_value(
        &self,
        flat: &Flat<JniSchema>,
        codec: &JniCodec,
        ty: &Type,
        extra: &(),
        stack: &mut Vec<String>,
    ) -> Result<JniInput> {
        if type_key(ty) == "()" {
            return Ok(InputNode::Branch {
                operation: JniInputBranch::Fields,
                children: vec![],
            });
        }
        if let Some(c) =
            prebindgen_declarations::input_value_conversion(flat, ty, |t| t.conversion.clone())?
        {
            return self.resolve_input_conversion(
                flat,
                codec,
                ty,
                c,
                &JniInputConfig::value(),
                extra,
                stack,
            );
        }
        if let Some(tree) = prebindgen_declarations::resolve_container(
            ty,
            !primitive_array::is_array_value(ty),
            |inner| self.resolve_input_value(flat, codec, inner, extra, stack),
            |child| InputNode::Unary {
                operation: JniInputUnary::Optional,
                child: Box::new(child),
            },
            |child| InputNode::Unary {
                operation: JniInputUnary::Sequence,
                child: Box::new(child),
            },
        )? {
            return Ok(tree);
        }
        self.input(
            flat,
            codec,
            ty,
            &InputNode::Leaf(JniInputLeafOp::Value),
            extra,
            stack,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn resolve_output_value(
        &self,
        flat: &Flat<JniSchema>,
        codec: &JniCodec,
        ty: &Type,
        extra: &(),
        stack: &mut Vec<String>,
        getter: bool,
        policy: Option<&prebindgen_declarations::Projection>,
    ) -> Result<JniOutput> {
        if type_key(ty) == "()" {
            return Ok(OutputNode::Branch {
                operation: JniOutputBranch::Fields,
                children: vec![],
            });
        }
        if let Some(c) = prebindgen_declarations::output_value_conversion(flat, ty, policy, |t| {
            t.conversion.clone()
        })? {
            return self.resolve_output_conversion(
                flat,
                codec,
                ty,
                c,
                &JniOutputConfig::value(),
                extra,
                stack,
            );
        }
        if let Some(tree) = prebindgen_declarations::resolve_container(
            ty,
            !primitive_array::is_array_value(ty),
            |inner| self.resolve_output_value(flat, codec, inner, extra, stack, getter, policy),
            |child| OutputNode::Unary {
                operation: JniOutputUnary::Optional,
                child: Box::new(child),
            },
            |child| OutputNode::Unary {
                operation: JniOutputUnary::Sequence {
                    delivery: prebindgen_declarations::SequenceDelivery::Value,
                    mode: policy.map(|p| p.mode),
                },
                child: Box::new(child),
            },
        )? {
            return Ok(tree);
        }
        self.output(
            flat,
            codec,
            ty,
            &policy.map_or(OutputNode::Leaf(JniOutputLeafOp::Value), |p| {
                OutputNode::Leaf(JniOutputLeafOp::Projected(p.clone()))
            }),
            extra,
            stack,
            getter,
        )
    }
}

impl JniSourceResolver {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn enum_input_recipe(
        &self,
        flat: &Flat<JniSchema>,
        codec: &JniCodec,
        ty: &Type,
        extra: &(),
        entries: &BTreeMap<String, BTreeMap<String, &JniInputConfig>>,
        value: bool,
        stack: &mut Vec<String>,
    ) -> Result<JniInput> {
        let default = if value {
            JniInputConfig::value()
        } else {
            JniInputConfig::auto()
        };
        let variants = prebindgen_declarations::resolve_enum_fields(
            flat,
            ty,
            entries,
            &default,
            |ty, recipe| self.input(flat, codec, ty, recipe, extra, stack),
        )?;
        Ok(JniInput::enum_variants(variants, value))
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn enum_output_recipe(
        &self,
        flat: &Flat<JniSchema>,
        codec: &JniCodec,
        ty: &Type,
        extra: &(),
        entries: &BTreeMap<String, BTreeMap<String, &JniOutputConfig>>,
        value: bool,
        stack: &mut Vec<String>,
        getter: bool,
    ) -> Result<JniOutput> {
        let default = if value {
            JniOutputConfig::value()
        } else {
            JniOutputConfig::auto()
        };
        let variants = prebindgen_declarations::resolve_enum_fields(
            flat,
            ty,
            entries,
            &default,
            |ty, recipe| self.output(flat, codec, ty, recipe, extra, stack, getter),
        )?;
        Ok(JniOutput::enum_variants(variants, value, None))
    }
}

/// Source-aware context for choosing an adapter representation.
/// Nested resolution uses the same defaults, local policies and recursion stack.
pub struct JniResolve<'a> {
    pub(crate) declarations: &'a JniSourceResolver,
    /// Source declarations and adapter metadata.
    pub flat: &'a Flat<JniSchema>,
    pub(crate) codec: &'a JniCodec,
    /// Occurrence settings supplied to nested conversions.
    pub extra: &'a (),
    pub(crate) stack: &'a mut Vec<String>,
    pub(crate) getter: bool,
}
impl JniResolve<'_> {
    /// Resolve a nested parameter or callback result.
    pub fn input(&mut self, ty: &Type, tree: &JniInputConfig) -> Result<ResolvedInput<JniCodec>> {
        self.declarations
            .input(self.flat, self.codec, ty, tree, self.extra, self.stack)
    }
    /// Resolve a nested result, getter or callback argument.
    pub fn output(
        &mut self,
        ty: &Type,
        tree: &JniOutputConfig,
    ) -> Result<ResolvedOutput<JniCodec>> {
        self.declarations.output(
            self.flat,
            self.codec,
            ty,
            tree,
            self.extra,
            self.stack,
            self.getter,
        )
    }
}

impl JniSourceResolver {
    fn resolve_input_representation(
        &self,
        flat: &Flat<JniSchema>,
        codec: &JniCodec,
        ty: &Type,
        tree: &JniInputConfig,
        stack: &mut Vec<String>,
    ) -> Result<JniInput> {
        let replacement = (|| {
            if !codec.declared {
                return Ok(None);
            }

            if !matches!(tree, InputNode::Leaf(JniInputLeafOp::Value)) {
                return Ok(None);
            }
            if flat.payload_enum_by_key(&type_key(ty)).is_some()
                && flat
                    .type_info(ty)
                    .ok()
                    .and_then(|t| t.metadata.class.as_ref())
                    .is_none()
            {
                return Err(format!(
                "ordinary payload enum `{}` requires sealed_class! or an explicit field expansion",
                type_key(ty)
            ));
            }
            if flat
                .type_info(ty)
                .ok()
                .and_then(|t| t.metadata.class.as_ref())
                .is_some_and(|c| matches!(c.representation, ClassRepresentation::Sealed { .. }))
            {
                return Ok(Some(JniInputConfig::enum_variants(
                    flat.payload_enum(ty)?
                        .variants
                        .iter()
                        .map(|v| vec![JniInputConfig::value(); v.fields.len()])
                        .collect(),
                    true,
                )));
            }
            let Some(record) = JniCodec::source_record(flat, ty)? else {
                return Ok(None);
            };
            if record.has_handles() {
                return Err(format!(
                    "data class `{}` contains handles and cannot be passed into Rust as a record",
                    record.fqn()
                ));
            }
            Ok(Some(InputNode::Branch {
                operation: JniInputBranch::Record,
                children: vec![JniInputConfig::value(); flat.record(ty)?.fields.len()],
            }))
        })();

        match replacement? {
            Some(tree) => self.input(flat, codec, ty, &tree, &(), stack),
            None => Ok(InputNode::Leaf(JniInputLeafOp::Value)),
        }
    }
}

impl JniSourceResolver {
    fn resolve_output_representation(
        &self,
        flat: &Flat<JniSchema>,
        codec: &JniCodec,
        ty: &Type,
        tree: &JniOutputConfig,
        stack: &mut Vec<String>,
        getter: bool,
    ) -> Result<JniOutput> {
        let replacement = (|| {
            if !codec.declared {
                return Ok(None);
            }

            let policy = match tree {
                OutputNode::Leaf(JniOutputLeafOp::Value) => None,
                OutputNode::Leaf(JniOutputLeafOp::Projected(p)) => Some(p.clone()),
                _ => return Ok(None),
            };
            if flat.payload_enum_by_key(&type_key(ty)).is_some()
                && flat
                    .type_info(ty)
                    .ok()
                    .and_then(|t| t.metadata.class.as_ref())
                    .is_none()
            {
                return Err(format!(
                "ordinary payload enum `{}` requires sealed_class! or an explicit field expansion",
                type_key(ty)
            ));
            }
            if flat
                .type_info(ty)
                .ok()
                .and_then(|t| t.metadata.class.as_ref())
                .is_some_and(|c| matches!(c.representation, ClassRepresentation::Sealed { .. }))
            {
                return Ok(Some(JniOutputConfig::enum_variants(
                    flat.payload_enum(ty)?
                        .variants
                        .iter()
                        .map(|v| vec![JniOutputConfig::value(); v.fields.len()])
                        .collect(),
                    true,
                    policy.as_ref().map(|p| p.mode),
                )));
            }
            let Some(record) = JniCodec::source_record(flat, ty)? else {
                return Ok(None);
            };
            let fields = &flat.record(ty)?.fields;
            for name in policy.iter().flat_map(|p| p.fields.keys()) {
                if !fields.iter().any(|f| f.key() == *name) {
                    return Err(format!(
                        "data class `{}`: unknown projection field `{name}`",
                        record.fqn()
                    ));
                }
            }
            let inherited = policy.as_ref().map(Projection::inherited);
            let children = fields.iter().map(|field| {
                let Some(policy) = &policy else {
                    return Ok(JniOutputConfig::value());
                };
                let name = field.key();
                let child = policy.fields.get(&name).unwrap_or(inherited.as_ref().unwrap());
                if policy.mode == ProjectionMode::Borrowed && child.mode == ProjectionMode::Owned {
                    return Err(format!(
                        "data class `{}` field `{name}`: owned projection cannot consume a shared-reference occurrence",
                        record.fqn()
                    ));
                }
                Ok(JniOutputConfig::Leaf(JniOutputLeafOp::ConfigValue(Some(child.clone()))))
            }).collect::<Result<Vec<_>>>()?;
            Ok(Some(OutputNode::Branch {
                operation: JniOutputBranch::Record {
                    mode: policy.map(|p| p.mode),
                },
                children,
            }))
        })();

        match replacement? {
            Some(tree) => self.output(flat, codec, ty, &tree, &(), stack, getter),
            None => Ok(match tree {
                OutputNode::Leaf(JniOutputLeafOp::Value) => {
                    OutputNode::Leaf(JniOutputLeafOp::Value)
                }
                OutputNode::Leaf(JniOutputLeafOp::Projected(p)) => {
                    OutputNode::Leaf(JniOutputLeafOp::Projected(p.clone()))
                }
                _ => unreachable!(),
            }),
        }
    }
}
