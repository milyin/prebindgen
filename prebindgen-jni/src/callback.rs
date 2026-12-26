//! Preparation and emission of retained source callbacks.
use super::*;
use crate::operations::{JniInput, JniInputBranch};
use prebindgen_conversions::FunctionConversions as _;
use prebindgen_conversions::{InputConversion, Wire, WireNode};
use prebindgen_conversions::{InputFragment, OutputFragment, TemplateContext};
use prebindgen_flat::callback_signature;
use std::rc::Rc;

/// Prepared callback signature and the independent output boundary of its arguments.
///
/// A callback crosses into Rust as one JVM object. Its Rust-to-Kotlin argument
/// converters are retained here for later invocations, which can outlive the
/// function accepting that callback.
#[derive(Clone, Debug)]
pub struct JniCallback {
    pub(crate) package: String,
    name: String,
    arguments: Vec<Argument>,
    return_value: Option<CallbackReturn>,
}
#[derive(Clone, Debug)]
struct CallbackReturn {
    package: String,
    source_type: syn::Type,
    input: JniInputConverter,
}
#[derive(Clone, Debug)]
struct Argument {
    source_type: syn::Type,
    value: TokenStream,
    output: JniOutputConverter,
    scoped: bool,
    custom_converter: bool,
}
/// Retain source callback occurrences before filtering to exported functions/helpers.
pub(crate) fn source_parameters(
    items: &[(syn::Item, prebindgen::SourceLocation)],
) -> Vec<syn::Type> {
    items
        .iter()
        .filter_map(|(item, _)| match item {
            // Generic parameters introduce a different type scope; they are not
            // concrete callback occurrences in the supported flat source model.
            syn::Item::Fn(function) if function.sig.generics.params.is_empty() => Some(function),
            _ => None,
        })
        .flat_map(|function| &function.sig.inputs)
        .filter_map(|parameter| match parameter {
            syn::FnArg::Typed(parameter)
                if matches!(parameter.ty.as_ref(), syn::Type::ImplTrait(_)) =>
            {
                Some((*parameter.ty).clone())
            }
            _ => None,
        })
        .collect()
}

/// A declaration configures a source occurrence, rather than inventing a signature.
pub(crate) fn validate_source_occurrence(
    flat: &JniBindings,
    ty: &syn::Type,
    name: Option<&str>,
    sources: &[syn::Type],
) -> Result<()> {
    let expected =
        callback_signature(ty)?.ok_or("callback declaration requires impl Fn(...) -> R")?;
    let matches = sources.iter().any(|source| {
        let Ok(Some(actual)) = callback_signature(source) else {
            return false;
        };
        actual.arguments.len() == expected.arguments.len()
            && actual
                .arguments
                .iter()
                .zip(&expected.arguments)
                .all(|(actual, expected)| {
                    flat.resolve_type(actual)
                        .is_ok_and(|actual| prebindgen_flat::same_type(&actual, expected))
                })
            && flat
                .resolve_type(&actual.return_type)
                .is_ok_and(|actual| prebindgen_flat::same_type(&actual, &expected.return_type))
    });
    if !matches {
        let name = name.unwrap_or("<unnamed>");
        return Err(format!(
            "callback declaration `{name}` for `{}` does not match any source function parameter; check the callback argument and return types",
            type_key(ty)
        ));
    }
    Ok(())
}

/// Compile one callback occurrence, including a source constructor's argument.
pub(crate) fn input(
    request: prebindgen_declarations::InputArrow<'_, JniCodec>,
) -> Result<JniInputPlan<JniWire>> {
    let prebindgen_declarations::InputArrow {
        flat,
        operation: configuration,
        domain,
        codomain,
        wire,
        target: var,
        active,
        ..
    } = request;
    let configuration = configuration.bound_callback();
    let ty = &configuration.ty;
    let argument_recipes = domain.argument_nodes()?;
    let signature = callback_signature(ty)?.ok_or("expected source callback")?;
    let returns_unit = matches!(&signature.return_type, syn::Type::Tuple(t) if t.elems.is_empty());
    if returns_unit
        && !matches!(codomain, JniInput::None)
        && !matches!(codomain, JniInput::Branch { operation: JniInputBranch::Fields, children } if children.is_empty())
    {
        return Err("unit callback returns require an empty unit input representation".into());
    }
    let mut name = if signature.arguments.is_empty() {
        "VoidCallback".into()
    } else {
        format!(
            "{}Callback",
            signature
                .arguments
                .iter()
                .map(subject_name)
                .collect::<Vec<_>>()
                .join("")
        )
    };
    if !returns_unit {
        name = format!(
            "{}To{}Callback",
            name.strip_suffix("Callback").unwrap(),
            subject_name(&signature.return_type)
        );
    }
    if let Some(selected) = &configuration.foreign {
        name = selected.clone();
    }
    validate_class_name(&name)?;
    let package = configuration.namespace.clone().unwrap_or_else(|| {
        signature
            .arguments
            .first()
            .and_then(|ty| {
                flat.type_info(subject_type(ty))
                    .ok()?
                    .metadata
                    .class
                    .as_ref()
                    .map(|c| c.pkg.clone())
            })
            .unwrap_or_else(|| flat.metadata.package.clone())
    });
    validate_package(&package)?;
    if argument_recipes.len() != signature.arguments.len() {
        return Err("prepared callback has the wrong argument count".into());
    }
    if foreign_name_exists(flat, &format!("{package}.{name}")) {
        return Err("duplicate foreign callback interface name".into());
    }
    let return_value = if returns_unit {
        None
    } else {
        if has_reference(&signature.return_type)
            || prebindgen_flat::contains_scoped_cow(&signature.return_type)
        {
            return Err(
                "callback return values must be owned; borrowed returns are unsupported".into(),
            );
        }
        let codec = JniCodec::declared();
        let input = prebindgen_declarations::compile_callback_return(
            flat,
            &codec,
            &signature.return_type,
            codomain,
            &(),
        )?;
        // A borrowed constructor input is used by Rust after the Kotlin callback
        // has returned its raw fields. That wire protocol retains no JVM owner
        // until construction finishes, so a temporary Cleaner-managed wrapper
        // could disappear while Rust still borrows it. Moving the handle disarms
        // cleanup and does not have this problem.
        for wire in prebindgen_conversions::wire_definitions(std::iter::once(input.input_node())) {
            if let JniWire::RHandle { handle, .. } = &wire.kind {
                if handle.access != prebindgen_conversions::Access::Move
                    && flat
                        .type_info(&handle.ty)?
                        .metadata
                        .class
                        .as_ref()
                        .is_some_and(|class| class.gc_managed())
                {
                    return Err("callback return constructors cannot borrow gc-managed handles: the raw return protocol does not retain the Kotlin owner during Rust construction; move the handle or leave its class explicitly managed".into());
                }
            }
        }
        Some(CallbackReturn {
            package: flat.metadata.package.clone(),
            source_type: signature.return_type,
            input,
        })
    };
    let mut arguments = vec![];
    for (i, source_type) in signature.arguments.into_iter().enumerate() {
        let binding = format_ident!("callback_source_{i}");
        if matches!(&source_type, syn::Type::Reference(r) if r.mutability.is_some()) {
            return Err("mutable callback arguments are unsupported".into());
        }
        let ty = source_type.clone();
        let value = quote!(#binding);
        let (ownership, recipe) = argument_recipes[i].callback_argument_parts()?;
        let scoped = ownership == prebindgen_declarations::CallbackArgumentOwnership::Scoped;
        let output = prebindgen_declarations::compile_callback_argument(
            flat,
            &JniCodec {
                callback_argument: true,
                ..JniCodec::declared()
            },
            &ty,
            recipe,
            i,
            false,
            &(),
        )?;
        sequence::validate_buffered(&output.output_outcomes().success)?;
        arguments.push(Argument {
            source_type,
            value,
            output,
            scoped,
            custom_converter: false,
        });
    }
    let callback = Rc::new(JniCallback {
        package,
        name,
        arguments,
        return_value,
    });
    callback.input(wire, var, active, &flat.types)
}
impl JniCallback {
    /// Give a locally customized callback a distinct public interface name.
    /// Reuse an existing name only when every occurrence has the same signature
    /// and ownership contract; generation diagnoses conflicting definitions.
    pub fn set_interface_name(&mut self, name: impl Into<String>) -> Result<()> {
        let name = name.into();
        validate_class_name(&name)?;
        self.name = name;
        Ok(())
    }
    /// Replace one Rust-to-Kotlin argument conversion. The source argument and
    /// its declared scoped/owning lifetime remain unchanged.
    pub fn set_argument_converter(
        &mut self,
        index: usize,
        output: impl KotlinOutputConversion + 'static,
    ) -> Result<()> {
        let argument = self
            .arguments
            .get_mut(index)
            .ok_or("callback argument index out of range")?;
        sequence::validate_buffered(&output.output_outcomes().success)?;
        argument.output = JniOutputConverter::new(output);
        argument.custom_converter = true;
        Ok(())
    }
    /// Replace Kotlin-to-Rust conversion of the callback's owned return value.
    pub fn set_return_converter(
        &mut self,
        input: impl KotlinInputConversion + 'static,
    ) -> Result<()> {
        let value = self
            .return_value
            .as_mut()
            .ok_or("unit callback has no return converter")?;
        value.input = JniInputConverter::new(input);
        Ok(())
    }
    /// Compile this configured retained callback as one ordinary function input.
    /// Call after changing argument/return converters so the Rust closure and
    /// Kotlin interface are prepared from the same authoritative description.
    /// Uses Flat's canonical types to derive bulk layouts and ownership cleanup.
    pub fn into_input<I, O>(
        self,
        flat: &JniBindings<I, O>,
        wire: syn::Ident,
        target: syn::Ident,
    ) -> Result<JniInputConverter> {
        Rc::new(self)
            .input(
                wire,
                target,
                &prebindgen_declarations::Condition::default(),
                &flat.types,
            )
            .map(Into::into)
    }

    pub(crate) fn bulk_nodes(&self) -> Vec<metadata::BoundaryNode<'_>> {
        let mut nodes = self
            .arguments
            .iter()
            .map(|a| metadata::BoundaryNode::Output(&a.output.output_outcomes().success))
            .collect::<Vec<_>>();
        if let Some(value) = &self.return_value {
            nodes.push(metadata::BoundaryNode::Input(value.input.input_node()));
        }
        nodes
    }

    /// Pair native callback decoders that delegate aliases to Kotlin with
    /// adapters that actually perform that preflight, even when registration
    /// itself has no handle inputs.
    pub(crate) fn requires_preflight(&self) -> bool {
        self.return_value.as_ref().is_some_and(|value| {
            prebindgen_conversions::wire_definitions(std::iter::once(value.input.input_node()))
                .any(|wire| matches!(wire.kind, JniWire::RHandle { .. }))
        })
    }

    pub(crate) fn fqn(&self) -> String {
        format!("{}.{}", self.package, self.name)
    }

    fn input(
        self: &Rc<Self>,
        wire: syn::Ident,
        var: syn::Ident,
        active: &prebindgen_declarations::Condition,
        types: &crate::metadata::JniTypes,
    ) -> Result<JniInputPlan<JniWire>> {
        prebindgen_conversions::validate_wire_names(self.arguments.iter().flat_map(|arg| {
            prebindgen_conversions::wire_definitions(std::iter::once(
                &arg.output.output_outcomes().success,
            ))
        }))?;
        let env = prebindgen_conversions::template_parameter("environment");
        let retained = format_ident!("{wire}_retained");
        let environment = format_ident!("callback_environment");
        let context = JniContext {
            input_transfers: prebindgen_conversions::InputTransfers::Forbidden,
            return_delivery: crate::JniReturnDelivery::Packet,
            prepared_delivery: None,
            environment: environment.clone(),
            domain_output: format_ident!("unused_domain"),
            return_sink: None,
            is_domain_error: false,
            output_committed: quote!(),
        };
        if let Some(value) = &self.return_value {
            crate::handles::require_preflight(&value.input)
                .map_err(|error| format!("callback `{}` return value: {error}", self.name))?;
        }
        let mut descriptor = String::from("(");
        let mut encode = TokenStream::new();
        let mut commits = TokenStream::new();
        let mut values = vec![];
        let mut source_bindings = TokenStream::new();
        let mut prepares = vec![];
        let mut params = vec![];
        let mut slots = 0;
        let mut needs_frame = false;
        let mut text_count = 0;
        for (index, argument) in self.arguments.iter().enumerate() {
            // An external converter can create temporary locals even when
            // every argument passed to the actual JNI method is primitive.
            needs_frame |= argument.custom_converter;
            // Nested strings also use the encoder, inside the container's frame.
            let node = &argument.output.output_outcomes().success;
            text_count += prebindgen_conversions::wire_definitions([node])
                .filter(|w| matches!(w.kind, JniWire::KString { .. }))
                .count();
            let source = format_ident!("callback_value_{index}");
            let param = format_ident!("callback_source_{index}");
            let ty = &argument.source_type;
            params.push(quote!(#param: #ty));
            let value = &argument.value;
            source_bindings.extend(quote!(let #source = #value;));
            let fields = group::callback_parameters(node);
            let bindings = argument.output.callback_arguments(&context, &source)?;
            let assignments = prebindgen_conversions::match_output_fields(fields, &bindings)?;
            for (position, (field, value)) in assignments.into_iter().enumerate() {
                descriptor.push_str(field.kind.jvm_descriptor());
                slots += field.kind.parameter_slots();
                // Use the actual JNI encoding. A borrowed record can be all
                // primitive while a single i128 needs a local byte array.
                needs_frame |=
                    field.kind.is_reference() && !matches!(field.kind, JniWire::KString { .. });
                let local = format_ident!("callback_java_{index}_{position}");
                let code = field.kind.output_argument(value, &local);
                encode.extend(render(&context, &code.statements, &source)?);
                values.push(render(&context, &code.value, &source)?);
            }
            commits.extend(argument.output.code_fragment_slot(
                OutputFragment::Commit {
                    context: &context,
                    source: &source,
                },
                &syn::parse_quote!(()),
            )?);
            prepares.push((argument, source));
        }
        descriptor.push(')');
        descriptor.push_str(
            &self
                .return_value
                .as_ref()
                .map(|r| r.descriptor())
                .unwrap_or_else(|| "V".into()),
        );
        if slots > 254 {
            return Err("source callback exceeds JVM parameter limit".into());
        }
        let return_references =
            self.return_value
                .as_ref()
                .map_or(0, |result| match result.fields().as_slice() {
                    [] => 0,
                    [field] => usize::from(field.kind.is_reference()),
                    fields => fields.len() + 1,
                });
        let capacity = i32::try_from(values.len() + return_references + 16)
            .map_err(|_| "too many callback fields")?;
        let call = if let Some(result) = &self.return_value {
            result.rust_invoke(&context, &retained, &environment, types)?
        } else {
            quote!(unsafe { #retained.invoke(#environment, &arguments) })
        };
        let mut invoke = quote!({
            #encode
            let arguments = [#(#values),*];
            #commits
            #call
        });
        for (argument, source) in prepares.into_iter().rev() {
            invoke = argument.output.code_fragment_slot(
                OutputFragment::Prepare {
                    context: &context,
                    source: &source,
                    next: invoke,
                },
                &syn::parse_quote!(::prebindgen_runtime::Result<()>),
            )?;
        }
        let callback_name = self.fqn();
        let (registration, activate) = if active.0.is_empty() {
            (
                quote!(let #retained = ::prebindgen_jni_runtime::Callback::new_named(&mut #env, &#wire, #descriptor, #callback_name)?;),
                quote!(),
            )
        } else {
            let condition = active.rust();
            (
                quote!(let #retained = if #condition {Some(::prebindgen_jni_runtime::Callback::new_named(&mut #env, &#wire, #descriptor, #callback_name)?)} else {None};),
                // Optional/selector construction executes only on its validated active path.
                quote!(let #retained = #retained.expect("validated active callback");),
            )
        };
        // Only a single built-in string needs at most one local. Select the
        // encoder here so a converter override cannot bypass the full frame.
        let guard_text = !needs_frame && self.return_value.is_none() && text_count == 1;
        let encoder = if guard_text {
            quote!(let callback_text = ::prebindgen_jni_runtime::CallbackText::new;)
        } else if text_count > 0 {
            quote!(let callback_text = ::prebindgen_jni_runtime::text_object;)
        } else {
            quote!()
        };
        let upcall = quote!(|#environment| { let mut #environment = #environment; #encoder #source_bindings #invoke });
        let invocation = if self.return_value.is_some() {
            quote!(#retained.with_env_result(#capacity, #upcall).unwrap_or_else(|error| panic!("callback failed: {}", error)))
        } else if guard_text {
            quote!(#retained.with_text_arg(#upcall);)
        } else if needs_frame || text_count > 0 {
            quote!(#retained.with_env(#capacity, #upcall);)
        } else {
            quote!(#retained.with_primitive_args(#upcall);)
        };
        let mut plan = JniInputPlan::new(
            WireNode::Leaf(vec![Wire {
                name: wire.clone(),
                kind: JniWire::KCallback {
                    callback: self.clone(),
                },
            }]),
            quote!(#registration #activate #[allow(unused_mut,clippy::collapsible_if)] let #var=move |#(#params),*| {#invocation};),
            quote!(#var),
        );
        plan.fallible = true;
        Ok(plan)
    }

    pub(crate) fn adapter(
        &self,
        parameter: &str,
        context: &KotlinContext<'_>,
        nullable: bool,
    ) -> Result<String> {
        let mut raw = vec![];
        let mut outputs = vec![];
        let mut offset = 0;
        for (index, argument) in self.arguments.iter().enumerate() {
            let prefix = format!("callbackOutput{index}_");
            let ctx = KotlinContext {
                result: "parts",
                output_prefix: &prefix,
                cleanup_failure: Some("callbackCleanupFailure"),
                ..*context
            };
            let mut output = argument.output.kotlin(&ctx)?;
            let fields = group::callback_parameters(&argument.output.output_outcomes().success)
                .collect::<Vec<_>>();
            for (i, field) in fields.iter().enumerate() {
                let name = format!("raw{}", offset + i);
                raw.push(format!("{name}: {}", field.kind.kotlin_type()));
            }
            for text in output.delivered.iter_mut().chain([
                &mut output.output_locals,
                &mut output.materialize,
                &mut output.cleanup,
            ]) {
                for i in (0..fields.len()).rev() {
                    *text = text.replace(&format!("parts[{i}]"), &format!("raw{}", offset + i));
                }
            }
            offset += fields.len();
            outputs.push((argument.scoped, output));
        }
        let mut locals = String::from("        var callbackCleanupFailure: Throwable? = null\n");
        let mut materialize = String::new();
        let mut cleanup = String::new();
        let mut scoped_cleanup = String::new();
        let mut delivered = vec![];
        for (argument, (scoped, output)) in outputs.iter().enumerate() {
            locals.push_str(&output.output_locals);
            materialize.push_str(&output.materialize);
            cleanup.push_str(&output.cleanup);
            if *scoped {
                scoped_cleanup.push_str(&output.cleanup);
            }
            for (value, (ty, expression)) in output
                .result_types
                .iter()
                .zip(&output.delivered)
                .enumerate()
            {
                let name = format!("callbackArgument{argument}_{value}");
                locals.push_str(&argument_local(&name, ty));
                materialize.push_str(&format!("            {name} = {expression}\n"));
                delivered.push(name);
            }
        }
        let reconstruction = format!("try {{\n{materialize}        }} catch (failure: Throwable) {{\n{cleanup}            callbackCleanupFailure?.let {{ if (failure !== it) failure.addSuppressed(it) }}\n            throw failure\n        }}");
        let mut call = format!("{parameter}.run({})", delivered.join(", "));
        let (return_type, finish_return) = if let Some(result) = &self.return_value {
            locals.push_str(&argument_local(
                "callbackReturned",
                &result.kotlin_type(context)?,
            ));
            call = format!("callbackReturned = {call}");
            if !scoped_cleanup.is_empty() && !result.input.kotlin(context)?.consumed.is_empty() {
                locals.push_str("var callbackReturnReady = false\n");
                call.push_str("; callbackReturnReady = true");
            }
            (
                format!(": {}", result.raw_kotlin_type()),
                result.kotlin_encode("callbackReturned", context)?,
            )
        } else {
            (String::new(), String::new())
        };
        let body = if scoped_cleanup.is_empty() {
            format!("{reconstruction}\n        {call}")
        } else {
            format!("var callbackFailure: Throwable? = null\n        var callbackReady = false\n        try {{\n            {reconstruction}\n            callbackReady = true\n            {call}\n        }} catch (failure: Throwable) {{\n            callbackFailure = failure\n            throw failure\n        }} finally {{\n            if (callbackReady) {{\n{scoped_cleanup}                callbackCleanupFailure?.let {{ cleanup -> if (callbackFailure == null) throw cleanup else if (callbackFailure !== cleanup) callbackFailure.addSuppressed(cleanup) }}\n            }}\n        }}")
        };
        let body = if let Some(result) = &self.return_value {
            if !scoped_cleanup.is_empty() {
                if let Some(cleanup) = result.kotlin_cleanup("callbackReturned", context)? {
                    format!("try {{ {body} }} catch (failure: Throwable) {{ if (callbackReturnReady) {{ {cleanup} }}; throw failure }}")
                } else {
                    body
                }
            } else {
                body
            }
        } else {
            body
        };
        let body = format!("{body}\n{finish_return}");
        let guard = if nullable {
            format!("if ({parameter} == null) null else ")
        } else {
            String::new()
        };
        Ok(format!("{guard}object {{\n    @Suppress(\"UNUSED_PARAMETER\", \"UNUSED_VARIABLE\", \"UNCHECKED_CAST\", \"UNNECESSARY_NOT_NULL_ASSERTION\", \"USELESS_CAST\", \"VARIABLE_WITH_REDUNDANT_INITIALIZER\")\n    fun run({}){return_type} {{\n{locals}        {body}\n    }}\n}}", raw.join(", ")))
    }
}
fn has_reference(ty: &syn::Type) -> bool {
    matches!(ty, syn::Type::Reference(_))
        || prebindgen_flat::option_inner(ty)
            .or_else(|| prebindgen_flat::box_inner(ty))
            .is_some_and(has_reference)
        || prebindgen_flat::sequence_parts(ty).is_some_and(|(t, _)| has_reference(t))
}
impl CallbackReturn {
    fn fields(&self) -> Vec<&Wire<JniWire>> {
        group::argument_parameters(self.input.input_node()).collect()
    }
    fn descriptor(&self) -> String {
        match self.fields().as_slice() {
            [field] => field.kind.jvm_descriptor().into(),
            _ => "[Ljava/lang/Object;".into(),
        }
    }
    fn raw_kotlin_type(&self) -> String {
        match self.fields().as_slice() {
            [field] => field.kind.kotlin_type().into(),
            _ => "Array<Any?>".into(),
        }
    }
    fn kotlin_type(&self, context: &KotlinContext<'_>) -> Result<String> {
        let input = self.input.kotlin(context)?;
        if input.parameters.len() != 1 {
            return Err("callback return conversion must expose exactly one Kotlin value".into());
        }
        Ok(input.parameters[0]
            .split_once(": ")
            .ok_or("invalid callback return parameter")?
            .1
            .into())
    }
    fn kotlin_encode(&self, call: &str, context: &KotlinContext<'_>) -> Result<String> {
        self.kotlin_type(context)?;
        let mut input = self.input.kotlin(context)?;
        let locks =
            crate::handles::HandleLocks::new(std::iter::once((&self.input, &mut input)), context)
                .map_err(|error| format!("callback return value: {error}"))?;
        let name = input.parameters[0].split_once(": ").unwrap().0;
        let binding = format!("val {name} = {call}\n");
        let mut setup = String::new();
        for binding in &input.setup {
            setup.push_str(&format!("val {} = {}\n", binding.name, binding.expression));
        }
        let raw = match input.arguments.as_slice() {
            [value] => value.clone(),
            values => format!("kotlin.arrayOf<kotlin.Any?>({})", values.join(", ")),
        };
        let mut body = format!(
            "val callbackReturnWire = {raw}\nval __pb_consume: ({}.NativeHandle) -> Unit = {{ it.markConsumed() }}\n{}\ncallbackReturnWire",
            context.package,
            input.consumed.join("; ")
        );
        body = locks.wrap(&body);
        body = format!("{setup} {body}");
        if let Some(cleanup) = self.kotlin_cleanup(name, context)? {
            body = format!(
                "try {{ {body} }} catch (failure: Throwable) {{ {cleanup}; throw failure }}"
            );
        }
        Ok(format!("return kotlin.run {{ {binding} {body} }}"))
    }
    fn kotlin_cleanup(&self, value: &str, context: &KotlinContext<'_>) -> Result<Option<String>> {
        if self.input.kotlin(context)?.consumed.is_empty() {
            return Ok(None);
        }
        let prefix = &self.package;
        let collect =
            returned_handle_cleanup(self.input.input_node(), value, prefix, &mut 0, context)?;
        Ok(Some(format!("val returnedOwners = kotlin.collections.ArrayList<{prefix}.NativeHandle>(); val returnedHandles = kotlin.collections.ArrayList<{prefix}.NativeHandle>(); {collect}\nval released = kotlin.collections.HashSet<Long>(); for (owner in returnedOwners) {{ if (owner.isClosed) continue; try {{ if (released.add(owner.address)) owner.close() else owner.markConsumed() }} catch (cleanup: Throwable) {{ if (failure !== cleanup) failure.addSuppressed(cleanup) }} }}; for (handle in returnedHandles) {{ if (handle.address in released) handle.markConsumed() }}")))
    }
    // Fixed addresses and cached native buffers permit a Drop guard. JVM row
    // cleanup instead waits for decoding to finish before borrowing JNIEnv again.
    fn ownership_guard(
        &self,
        types: &crate::metadata::JniTypes,
    ) -> Result<(TokenStream, TokenStream)> {
        let fields = self.fields();
        if let [field] = fields.as_slice() {
            if let JniWire::RHandle { handle, .. } = &field.kind {
                if handle.access == Access::Move {
                    let name = &field.name;
                    let ty = &handle.ty;
                    return Ok((
                        quote!(let _callback_return_owner=unsafe {::prebindgen_runtime::TransferredBox::new(#name as *mut ::prebindgen_jni_runtime::Allocation<#ty>, __prebindgen_input_consumed)}?;),
                        quote!(),
                    ));
                }
            }
        }
        let node = self.input.input_node();
        let scan = receive_native_return_owners(node, types)?;
        if scan.is_empty() {
            return Ok((quote!(), quote!()));
        }
        Ok((
            quote!(let mut callback_return_cleanup=::prebindgen_runtime::CallbackReturnCleanup::new(|| {
                let mut callback_return_owners=::prebindgen_runtime::CallbackReturnAllocations::tracking(__prebindgen_input_consumed);
                #scan
                Ok(())
            });),
            quote!(callback_return_cleanup.commit();),
        ))
    }

    fn rust_invoke(
        &self,
        context: &JniContext,
        retained: &syn::Ident,
        env: &syn::Ident,
        types: &crate::metadata::JniTypes,
    ) -> Result<TokenStream> {
        let input = &self.input;
        crate::handles::require_preflight(input)?;
        let mut local_context = context.clone();
        local_context.input_transfers = if crate::takes_input_owners(input.input_node()) {
            prebindgen_conversions::InputTransfers::Report(format_ident!("__pb_input_consumed"))
        } else {
            prebindgen_conversions::InputTransfers::Forbidden
        };
        let context = &local_context;
        let fields = self.fields();
        let result = format_ident!("callback_result");
        let root_row = format_ident!("callback_result_rows");
        let cleanup_rows =
            crate::callback_rows::cleanup(self.input.input_node(), context, &root_row, types)?;
        let cache = if cleanup_rows.is_some() {
            // Decode each occurrence in its own scope. On failure the private
            // result arrays retain all ordinary and packed carriers for cleanup.
            quote!()
        } else {
            crate::bulk::callback_cache(input.input_node(), context)?
        };
        let (owners, commit_owners) = if cleanup_rows.is_some() {
            (quote!(), quote!())
        } else {
            self.ownership_guard(types)?
        };
        let ownership_reads = quote!(#owners #cache);
        let (return_type, decode, late_decode) = match fields.as_slice() {
            [field] => {
                let name = &field.name;
                let read = field.kind.read_callback_return(&result);
                (
                    field.kind.callback_return_type(),
                    quote!(let #name = #read;),
                    quote!(),
                )
            }
            _ => {
                let mut reads = Vec::new();
                let mut late_reads = Vec::new();
                for (i, field) in fields.iter().enumerate() {
                    let name = &field.name;
                    let read = field
                        .kind
                        .read_array_element(&quote!(callback_result_rows), i);
                    let code = quote!(let #name=#read?;);
                    if mentions_value(&ownership_reads, name) {
                        reads.push(code);
                    } else {
                        late_reads.push(code);
                    }
                }
                (
                    quote!(::prebindgen_jni_runtime::jni::signature::ReturnType::Object),
                    quote!(
                        let callback_result_rows = ::prebindgen_jni_runtime::jni::objects::JObjectArray::from(#result.l().map_err(|e|e.to_string())?);
                        #(#reads)*
                    ),
                    quote!(#(#late_reads)*),
                )
            }
        };
        // Resolve only carrier-owned fragments here. The complete value converter
        // has already rendered its own code before receiving its continuation.
        let decode = context.render(&decode)?;
        let cache = context.render(&cache)?;
        let owners = context.render(&owners)?;
        let commit_owners = context.render(&commit_owners)?;
        let mut late_decode = context.render(&late_decode)?;
        let cleanup_rows = cleanup_rows.map(|code| context.render(&code)).transpose()?;
        let target = format_ident!("callback_return_value");
        let ty = &self.source_type;
        let expected = syn::parse_quote!(::prebindgen_runtime::Result<#ty>);
        let mut body = input.callback_return_fragment(
            InputFragment {
                context,
                target: &target,
                next: quote!(Ok::<_,String>(#target)),
            },
            &expected,
            cleanup_rows.is_none(),
        )?;
        if !commit_owners.is_empty() {
            body = quote!({
                let callback_return_decoded = (#body)?;
                #commit_owners
                Ok::<_,String>(callback_return_decoded)
            });
        }
        if let Some(cleanup) = cleanup_rows {
            let reads = std::mem::take(&mut late_decode);
            // End every decoding borrow and drop partial Rust rows before using
            // JNI again for rollback. reclaim_output preserves a pending JVM
            // exception while the failure-only scan releases unread owners.
            body = quote!({
                let callback_return_decoded = ::prebindgen_runtime::boundary(|| { #reads #body });
                if callback_return_decoded.is_err() {
                    ::prebindgen_jni_runtime::reclaim_output(&mut #env, |#env| {
                        let mut #env = #env;
                        let mut callback_return_owners = ::prebindgen_runtime::CallbackReturnAllocations::tracking(__prebindgen_input_consumed);
                        #cleanup
                        Ok(())
                    });
                }
                callback_return_decoded
            });
        }
        let counter = crate::takes_input_owners(input.input_node()).then(|| {
            quote!(
                let __pb_input_consumed=::core::cell::Cell::new(0usize);
                let __prebindgen_input_consumed=&__pb_input_consumed;
            )
        });
        Ok(quote!({
            #counter
            let #result = unsafe { #retained.invoke_return(#env, #return_type, &arguments) }?;
            #decode
            #cache
            #owners
            #late_decode
            #body
        }))
    }
}
// Only read ownership-bearing fields and their controls during the guard scan.
// Fallible reads of ordinary fields belong after the guard has been installed.
// Traverse the configured Kotlin shape on the error path. The wire tree keeps
// source field names and ownership, so borrowed fields are never reclaimed.
fn returned_handle_cleanup(
    node: &JniInputWireNode,
    value: &str,
    prefix: &str,
    next: &mut usize,
    context: &KotlinContext<'_>,
) -> Result<String> {
    if !crate::kotlin::has_handles(node, false) {
        return Ok(String::new());
    }
    let local = format!("returnedValue{}", *next);
    *next += 1;
    Ok(match node {
        WireNode::Leaf(wires) => {
            let owned = wires.iter().any(
                |w| matches!(&w.kind,JniWire::RHandle{handle,..} if handle.access==Access::Move),
            );
            format!("({value} as? {prefix}.NativeHandle)?.let {{ {local} -> returnedHandles.add({local}); {} }}\n",if owned{format!("returnedOwners.add({local})")}else{String::new()})
        }
        WireNode::Container {
            meta: crate::JniInputWireContainer::KList,
            child,
            ..
        } => {
            let body = returned_handle_cleanup(child, &local, prefix, next, context)?;
            format!("({value} as? Iterable<*>)?.forEach {{ {local} -> {body} }}\n")
        }
        WireNode::Annotation { child, .. }
        | WireNode::Chain { child, .. }
        | WireNode::Container { child, .. } => {
            returned_handle_cleanup(child, value, prefix, next, context)?
        }
        WireNode::Branch {
            meta: JniInputWireBranch::KSealed { r_type, .. },
            children,
            ..
        } => {
            let source = crate::metadata::source_enum(context.source_types, r_type)?;
            let class = crate::sealed::class(context.source_types, r_type)?;
            if source.variants.len() != children.len() {
                return Err("enum occurrence differs from its source variants".into());
            }
            let mut arms = String::new();
            for (child, variant) in children.iter().zip(&source.variants) {
                let variant_class = crate::sealed::variant_name(class, &variant.name);
                let mut body = String::new();
                for pair in crate::sealed::variant_fields(child, variant)? {
                    let (field, node) = pair?;
                    let property = kotlin_identifier(&field.property());
                    body.push_str(&returned_handle_cleanup(
                        node,
                        &format!("{local}.{property}"),
                        prefix,
                        next,
                        context,
                    )?);
                }
                arms.push_str(&format!(
                    "is {}.{variant_class} -> {{ {body} }}\n",
                    class.fqn()
                ));
            }
            format!("when(val {local}={value}) {{ {arms} else -> {{}} }}\n")
        }
        WireNode::Branch {
            meta: crate::JniInputWireBranch::KDataClass { r_type, .. },
            children,
            ..
        } => {
            let mut body = String::new();
            let (record, class) = crate::metadata::source_data_class(context.source_types, r_type)?;
            for pair in crate::data::record_fields(children, record)? {
                let (field, child) = pair?;
                let expr = format!("{local}.{}", kotlin_identifier(&field.property()));
                body.push_str(&returned_handle_cleanup(
                    child, &expr, prefix, next, context,
                )?);
            }
            format!(
                "({value} as? {})?.let {{ {local} -> {body} }}\n",
                class.fqn()
            )
        }
        WireNode::Branch { children, .. } => {
            let mut body = String::new();
            for child in children {
                body.push_str(&returned_handle_cleanup(
                    child, value, prefix, next, context,
                )?);
            }
            body
        }
    })
}

fn mentions_value(code: &TokenStream, name: &syn::Ident) -> bool {
    code.clone().into_iter().any(|token| match token {
        proc_macro2::TokenTree::Ident(value) => value == *name,
        proc_macro2::TokenTree::Group(group) => mentions_value(&group.stream(), name),
        _ => false,
    })
}
// Fixed native locals and cached bulk roots can be reclaimed without JNI.
// Ordinary collection occurrences are handled by callback_rows instead.
fn receive_native_return_owners(
    node: &JniInputWireNode,
    types: &crate::metadata::JniTypes,
) -> Result<TokenStream> {
    Ok(match node {
        WireNode::Container { meta: JniInputWireContainer::BulkFrame, wires: controls, child } => crate::bulk::cleanup_cached(controls, child, types)?,
        WireNode::Leaf(fields) => fields.iter().filter_map(|field| {
            if let JniWire::RHandle { handle, .. } = &field.kind {
                if handle.access == Access::Move {
                    let name=&field.name; let ty=&handle.ty;
                    return Some(quote!(unsafe { callback_return_owners.receive(#name as *mut ::prebindgen_jni_runtime::Allocation<#ty>); }));
                }
            }
            None
        }).collect(),
        WireNode::Chain { meta: JniInputWireChain::ROption { presence: optional }, child, .. } => {
            let scan=receive_native_return_owners(child, types)?;
            if scan.is_empty() { return Ok(scan); }
            let present=optional.is_present(child)?;
            quote!(if #present { #scan })
        }
        WireNode::Container { meta: JniInputWireContainer::KList, .. } => {
            if kotlin::has_handles(node, true) { return Err("callback ownership cleanup requires buffered ordinary rows or an enclosing bulk frame".into()); }
            quote!()
        }
        WireNode::Annotation { meta: JniInputWireAnnotation::RField { .. } | JniInputWireAnnotation::RParam { .. }, child, .. } => receive_native_return_owners(child, types)?,
        WireNode::Branch { meta: JniInputWireBranch::RChoices | JniInputWireBranch::RExpansionChoices { .. } | JniInputWireBranch::KSealed { .. } | JniInputWireBranch::KEnumParams { .. }, controls, children } => {
            let selector=&controls[0].name;
            let scans=children.iter().enumerate().map(|(i,child)| {
                let scan=receive_native_return_owners(child, types)?; if scan.is_empty(){return Ok(TokenStream::new());} let i=i as i32;
                Ok(quote!(if #selector==#i { #scan }))
            }).collect::<Result<Vec<_>>>()?;
            quote!(#(#scans)*)
        }
        WireNode::Branch { children, .. } => children.iter().map(|child| receive_native_return_owners(child, types)).collect::<Result<Vec<_>>>()?.into_iter().collect(),
    })
}

fn render(context: &JniContext, code: &TokenStream, source: &syn::Ident) -> Result<TokenStream> {
    let code = prebindgen_conversions::render_template(
        code,
        &|name| {
            Ok(if name == "source_result" {
                quote!(#source)
            } else {
                prebindgen_conversions::template_parameter(name)
            })
        },
        &|count| Ok(prebindgen_conversions::record_input_transfer(count.clone())),
    )?;
    context.render(&code)
}
pub(crate) fn files<I: KotlinInputConversion, O: KotlinOutputConversion>(
    flat: &Flat<JniSchema<I, O>>,
    files: &mut BTreeMap<String, String>,
) -> Result<()> {
    let mut ownership_by_name = BTreeMap::new();
    let mut wires = Vec::new();
    for input in declarations(flat)? {
        wires.extend(prebindgen_conversions::wire_definitions(std::iter::once(
            input.input_node(),
        )));
    }
    let functions = crate::bindings::views(flat)?;
    for function in &functions {
        wires.extend(function.input_wire_definitions()?);
    }
    for wire in wires {
        let JniWire::KCallback { callback } = &wire.kind else {
            continue;
        };
        let context = KotlinContext {
            harness: &flat.metadata.harness,
            package: &flat.metadata.package,
            source_types: &flat.types,
            bulk: false,
            result: "parts",
            failure: "failure",
            cleanup_failure: None,
            output_prefix: "output",
        };
        let mut params = vec![];
        let mut names = BTreeSet::new();
        for (i, arg) in callback.arguments.iter().enumerate() {
            let output = arg.output.kotlin(&context)?;
            output.callback_parameter_declarations()?;
            for (j, ty) in output.result_types.iter().enumerate() {
                let mut name = output
                    .result_names
                    .get(j)
                    .and_then(|n| n.clone())
                    .unwrap_or_else(|| format!("arg{i}_{j}"));
                while !names.insert(name.clone()) {
                    name.push('_');
                }
                params.push(format!("{}: {ty}", kotlin_identifier(&name)));
            }
        }
        let return_type = callback
            .return_value
            .as_ref()
            .map(|r| r.kotlin_type(&context).map(|ty| format!(": {ty}")))
            .transpose()?
            .unwrap_or_default();
        let contract = if let Some(result) = &callback.return_value {
            let ownership = if result.input.kotlin(&context)?.consumed.is_empty() {
                ""
            } else {
                " Returned handles transfer ownership to Rust."
            };
            format!(" Failure to invoke or convert the returned value raises a Rust panic on the invoking thread; an uncaught worker panic terminates that worker.{ownership}")
        } else {
            String::new()
        };
        let ownership = callback
            .arguments
            .iter()
            .map(|arg| {
                let handles = prebindgen_conversions::wire_definitions(std::iter::once(
                    &arg.output.output_outcomes().success,
                ))
                .any(|wire| matches!(wire.kind, JniWire::RHandle { .. }));
                handles && !arg.scoped
            })
            .collect::<Vec<_>>();
        if let Some(previous) = ownership_by_name.insert(callback.fqn(), ownership.clone()) {
            if previous != ownership {
                return Err(format!("callback interface ownership collision for `{}`; use callback!(...).name(...) for a distinct interface", callback.fqn()));
            }
        }
        let text = format!("package {}\n\n/** Invoked by Rust, possibly from a native worker thread.{contract} */\npublic fun interface {} {{\n    public fun run({}){return_type}\n}}\n", callback.package, callback.name, params.join(", "));
        let path = format!(
            "{}/{}.kt",
            callback.package.replace('.', "/"),
            callback.name
        );
        if let Some(existing) = files.get(&path) {
            if existing != &text {
                return Err("callback interface signature collision; use callback!(...).name(...) for a distinct interface".into());
            }
        } else {
            files.insert(path, text);
        }
    }
    Ok(())
}

fn subject_type(ty: &syn::Type) -> &syn::Type {
    match ty {
        syn::Type::Reference(r) => subject_type(&r.elem),
        _ => prebindgen_flat::option_inner(ty)
            .or_else(|| prebindgen_flat::box_inner(ty))
            .map(subject_type)
            .unwrap_or(ty),
    }
}
fn subject_name(ty: &syn::Type) -> String {
    match ty {
        syn::Type::Reference(r) => subject_name(&r.elem),
        syn::Type::Slice(s) => format!("{}List", subject_name(&s.elem)),
        _ => {
            if let Some(inner) = prebindgen_flat::box_inner(ty) {
                return format!("Boxed{}", subject_name(inner));
            }
            if let Some(inner) = prebindgen_flat::option_inner(ty) {
                return format!("Optional{}", subject_name(inner));
            }
            if let Some(inner) = prebindgen_flat::vec_inner(ty) {
                return format!("{}Vec", subject_name(inner));
            }
            match ty {
                syn::Type::Path(p) => p.path.segments.last().unwrap().ident.to_string(),
                _ => "Unit".into(),
            }
        }
    }
}

fn argument_local(name: &str, ty: &str) -> String {
    let default = if ty.ends_with('?') {
        Some("null")
    } else {
        let kotlin_type = ty.strip_prefix("kotlin.").unwrap_or(ty);
        crate::wire::jvm::primitive_local_default(kotlin_type).or(match kotlin_type {
            "UByte" => Some("0.toUByte()"),
            "UShort" => Some("0.toUShort()"),
            "UInt" => Some("0U"),
            "ULong" => Some("0UL"),
            "Char" => Some("'\\u0000'"),
            _ => None,
        })
    };
    match default {
        Some(default) => format!("        var {name}: {ty} = {default}\n"),
        None => format!("        lateinit var {name}: {ty}\n"),
    }
}

/// Borrow prepared standalone interfaces from their canonical source type owners.
pub(crate) fn declarations<I, O>(flat: &Flat<JniSchema<I, O>>) -> Result<Vec<&JniInputConverter>> {
    flat.types
        .values()
        .filter_map(|ty| ty.metadata.callback.as_ref())
        .map(|state| match state {
            prebindgen_conversions::BindingState::Prepared(plan) => Ok(plan),
            _ => Err("standalone callback declaration is not prepared".into()),
        })
        .collect()
}
pub(crate) fn resolve_declarations(
    flat: &mut JniBindings,
    resolver: &JniSourceResolver,
    codec: &JniCodec,
) -> Result<()> {
    let pending = flat
        .types
        .iter()
        .filter(|(_, t)| {
            matches!(
                t.metadata.callback,
                Some(prebindgen_conversions::BindingState::Configured(()))
            )
        })
        .map(|(key, t)| (key.clone(), t.ty.clone()))
        .collect::<Vec<_>>();
    for (key, ty) in pending {
        let recipe = resolver.resolve_input(flat, codec, &ty, &JniInputConfig::auto(), &())?;
        if !matches!(recipe, crate::JniInput::Arrow { .. }) {
            return Err("callback declaration requires a callback conversion".into());
        }
        flat.types.get_mut(&key).unwrap().metadata.callback =
            Some(prebindgen_conversions::BindingState::Resolved(recipe));
    }
    Ok(())
}
pub(crate) fn compile_declarations(flat: &mut JniBindings, codec: &JniCodec) -> Result<()> {
    let keys = flat.types.keys().cloned().collect::<Vec<_>>();
    for key in keys {
        let state = flat.types.get_mut(&key).unwrap().metadata.callback.take();
        let state = match state {
            Some(prebindgen_conversions::BindingState::Resolved(recipe)) => {
                let ty = &flat.types[&key].ty;
                Some(prebindgen_conversions::BindingState::Prepared(
                    prebindgen_declarations::compile_input_value(flat, codec, ty, &recipe, &())?,
                ))
            }
            Some(prebindgen_conversions::BindingState::Configured(())) => {
                return Err("standalone callback declaration is unresolved".into())
            }
            other => other,
        };
        flat.types.get_mut(&key).unwrap().metadata.callback = state;
    }
    Ok(())
}

#[cfg(test)]
mod preflight_tests {
    use super::*;

    #[test]
    fn callback_results_reject_incomplete_native_resource_metadata() {
        let source =
            syn::parse_file("pub struct Handle{pub n:i64}pub fn consume(value:Handle){}").unwrap();
        let model = JniGen::builder()
            .items(
                source
                    .items
                    .into_iter()
                    .map(|item| (item, Default::default())),
            )
            .set_package_prefix("test")
            .package(package!().class(ptr_class!(Handle)).fun(fun!(consume)))
            .prepare()
            .unwrap();
        let plan = JniCodec::raw()
            .input_leaf(prebindgen_declarations::InputLeaf::new(
                &model,
                &syn::parse_quote!(Handle),
                &(),
                syn::parse_quote!(bad_wire),
                syn::parse_quote!(bad_value),
                &prebindgen_declarations::Condition::default(),
            ))
            .unwrap();
        let input = JniInputConverter::from(plan);
        let callback = Rc::new(JniCallback {
            package: "test".into(),
            name: "ReturnHandle".into(),
            arguments: vec![],
            return_value: Some(CallbackReturn {
                package: "test".into(),
                source_type: syn::parse_quote!(Handle),
                input,
            }),
        });
        let plan = callback
            .input(
                format_ident!("wire"),
                format_ident!("value"),
                &Default::default(),
                &model.types,
            )
            .unwrap();
        assert!(plan.code.to_string().contains("__pb_input_consumed"));
        assert!(!plan
            .code
            .to_string()
            .contains("__prebindgen_input_transfer"));
    }
}
