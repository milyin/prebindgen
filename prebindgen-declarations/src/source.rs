//! Source-aware resolution helpers. Each operation accepts only its own dependencies.
#[cfg(test)]
use crate::FunctionRecipe;
use crate::{DeclFunction, InputNode, InputOps, OutputOps};
use prebindgen_flat::{result_parts, same_type, type_key, Flat, Result, Schema};
use std::collections::BTreeMap;
use syn::Type;

/// Conversion defaults attached to one canonical source type by its adapter.
#[derive(Clone, Debug)]
pub struct DeclTypeDefaults<I, O> {
    /// Default construction of this type from foreign values.
    pub input: Option<I>,
    /// Default projection of this type to foreign values.
    pub output: Option<O>,
    /// Source helper producing this type's error message.
    pub error: Option<String>,
}
impl<I, O> Default for DeclTypeDefaults<I, O> {
    fn default() -> Self {
        Self {
            input: None,
            output: None,
            error: None,
        }
    }
}
/// Apply type defaults directly to their canonical Flat owners.
pub fn install_type_defaults<S: Schema, I, O>(
    flat: &mut Flat<S>,
    inputs: impl IntoIterator<Item = (Type, I)>,
    outputs: impl IntoIterator<Item = (Type, O)>,
    errors: impl IntoIterator<Item = (Type, String)>,
    attach: impl Fn(&mut S::Type) -> &mut DeclTypeDefaults<I, O>,
) -> Result<()> {
    let mut seen = std::collections::BTreeSet::new();
    let inputs = inputs
        .into_iter()
        .map(|(ty, input)| {
            let ty = crate::callback::input_type(flat, &ty)?;
            let ty = if matches!(ty, Type::ImplTrait(_)) {
                flat.resolve_parameter_type(&ty)?
            } else {
                ty
            };
            if !seen.insert((0, type_key(&ty)))
                || flat
                    .type_info_mut(&ty)
                    .ok()
                    .is_some_and(|t| attach(&mut t.metadata).input.is_some())
            {
                return Err("duplicate input expansion".into());
            }
            Ok((ty, input))
        })
        .collect::<Result<Vec<_>>>()?;
    let outputs = outputs
        .into_iter()
        .map(|(ty, output)| {
            let ty = flat.resolve_type(&ty)?;
            if !seen.insert((1, type_key(&ty)))
                || flat
                    .type_info_mut(&ty)
                    .ok()
                    .is_some_and(|t| attach(&mut t.metadata).output.is_some())
            {
                return Err("duplicate output expansion".into());
            }
            Ok((ty, output))
        })
        .collect::<Result<Vec<_>>>()?;
    let errors = errors
        .into_iter()
        .map(|(ty, error)| {
            let ty = flat.resolve_type(&ty)?;
            if !seen.insert((2, type_key(&ty)))
                || flat
                    .type_info_mut(&ty)
                    .ok()
                    .is_some_and(|t| attach(&mut t.metadata).error.is_some())
            {
                return Err("duplicate error mapper for source type".into());
            }
            Ok((ty, error))
        })
        .collect::<Result<Vec<_>>>()?;
    for (ty, input) in inputs {
        attach(flat.type_metadata_mut(&ty)?).input = Some(input);
    }
    for (ty, output) in outputs {
        attach(flat.type_metadata_mut(&ty)?).output = Some(output);
    }
    for (ty, error) in errors {
        attach(flat.type_metadata_mut(&ty)?).error = Some(error);
    }
    Ok(())
}

/// Resolve function occurrences, preserving explicitly prepared slots unless overridden.
/// The caller supplies input defaults and its policy for the complete function result.
#[cfg(test)]
pub(crate) fn resolve_function<
    P,
    R,
    M: Schema<Parameter = Option<P>, Return = Option<R>>,
    I,
    O,
    RI,
    RO,
    E,
>(
    flat: &Flat<M>,
    decl: &DeclFunction<I, O, E>,
    mut input: impl FnMut(&Type, Option<&I>) -> Result<RI>,
    output: impl FnOnce(&Type) -> Result<RO>,
) -> Result<FunctionRecipe<RI, RO>> {
    let source = flat.function(&decl.name)?;
    if decl.callback_return.is_some()
        && source.ret.slot.is_some()
        && decl.ret.is_none()
        && decl.error.is_none()
    {
        return Err("callback_return cannot reconstruct a prebound output slot; supply an explicit output override".into());
    }
    for name in decl.params.keys() {
        if !source.params.iter().any(|p| p.name == name.as_str()) {
            return Err(format!("unknown parameter `{name}`"));
        }
    }
    let inputs = source
        .params
        .iter()
        .map(|p| {
            let explicit = decl.params.get(&p.name.to_string());
            if explicit.is_some() || p.ty.slot.is_none() {
                input(&p.ty.ty, explicit).map(Some)
            } else {
                Ok(None)
            }
        })
        .collect::<Result<Vec<_>>>()?;
    if decl.result_value && (decl.error.is_some() || result_parts(&source.ret.ty).is_none()) {
        return Err(
            "result_as_value requires Result<T, E> and cannot combine with on_error".into(),
        );
    }
    if decl.error.is_some() && result_parts(&source.ret.ty).is_none() {
        return Err("on_error requires a top-level Result<T, E> return".into());
    }
    let output = if decl.ret.is_some() || decl.error.is_some() || source.ret.slot.is_none() {
        Some(output(&source.ret.ty)?)
    } else {
        None
    };
    Ok(FunctionRecipe { inputs, output })
}

/// Check a source constructor and resolve its arguments into the caller's input vocabulary.
pub fn resolve_constructor<I: InputOps, O: OutputOps, Recipe>(
    flat: &Flat<impl Schema>,
    expected: &Type,
    function: &str,
    arguments: &[Recipe],
    mut resolve: impl FnMut(&Type, &Recipe) -> Result<InputNode<I, O>>,
    operation: impl FnOnce(String) -> I::Branch,
) -> Result<InputNode<I, O>> {
    let f = flat.function(function)?;
    constructor_fallibility::<I>(function, &f.ret.ty, expected)?;
    if arguments.len() != f.params.len() {
        return Err(format!("constructor `{function}`: wrong argument count"));
    }
    Ok(InputNode::Branch {
        operation: operation(function.to_owned()),
        children: f
            .params
            .iter()
            .zip(arguments)
            .map(|(p, child)| resolve(&p.ty.ty, child))
            .collect::<Result<_>>()?,
    })
}

pub(crate) fn constructor_fallibility<I: InputOps>(
    function: &str,
    actual: &Type,
    expected: &Type,
) -> Result<bool> {
    if same_type(actual, expected) {
        return Ok(false);
    }
    if I::FALLIBLE_CONSTRUCTORS {
        if let Some((ok, _)) = result_parts(actual) {
            if same_type(ok, expected) {
                return Ok(true);
            }
            return Err(format!(
                "constructor `{function}` returns `{}` with Ok payload `{}`, expected `{}`",
                type_key(actual),
                type_key(ok),
                type_key(expected)
            ));
        }
    }
    Err(format!(
        "constructor `{function}` returns `{}`, expected `{}`",
        type_key(actual),
        type_key(expected)
    ))
}

/// Resolve occurrence-local constructor arguments by source parameter name.
#[allow(clippy::too_many_arguments)] // Explicit source identity, structural children and lowering hooks.
pub fn resolve_constructor_arguments<I: InputOps, O: OutputOps, Recipe>(
    flat: &Flat<impl Schema>,
    expected: &Type,
    function: &str,
    names: &[String],
    children: &[Recipe],
    default: &Recipe,
    resolve: impl FnMut(&Type, &Recipe) -> Result<InputNode<I, O>>,
    operation: impl FnOnce(String) -> I::Branch,
) -> Result<InputNode<I, O>> {
    let overrides = named_children(names, children)?;
    let source = flat.function(function)?;
    for name in overrides.keys() {
        if !source.params.iter().any(|p| p.name == name.as_str()) {
            return Err(format!(
                "constructor `{function}`: unknown parameter `{name}`"
            ));
        }
    }
    let arguments: Vec<_> = source
        .params
        .iter()
        .map(|p| *overrides.get(&p.name.to_string()).unwrap_or(&default))
        .collect();
    let mut resolve = resolve;
    resolve_constructor(
        flat,
        expected,
        function,
        &arguments,
        |ty, recipe| resolve(ty, recipe),
        operation,
    )
}

/// Resolve one recipe per source record field, checking the declared field count.
pub fn resolve_record_fields<M: Schema, T, R>(
    flat: &Flat<M>,
    ty: &Type,
    recipes: &[T],
    mut resolve: impl FnMut(&Type, &T) -> Result<R>,
) -> Result<Vec<R>> {
    let record = flat.record(ty)?;
    if record.fields.len() != recipes.len() {
        return Err(format!(
            "`{}`: expected {} field recipes, got {}",
            type_key(ty),
            record.fields.len(),
            recipes.len()
        ));
    }
    record
        .fields
        .iter()
        .zip(recipes)
        .map(|(f, r)| resolve(&f.ty, r).map_err(|e| format!("field `{}`: {e}", f.key())))
        .collect()
}

/// Associate explicit structural children with source field names.
/// Checks correspondence and duplicates before any source-dependent conversion runs.
pub fn named_children<'a, T>(
    names: &[String],
    children: &'a [T],
) -> Result<BTreeMap<String, &'a T>> {
    if names.len() != children.len() {
        return Err("field name and child counts do not match".into());
    }
    let mut fields = BTreeMap::new();
    for (name, child) in names.iter().zip(children) {
        if fields.insert(name.clone(), child).is_some() {
            return Err(format!("duplicate field override `{name}`"));
        }
    }
    Ok(fields)
}
/// Associate partial variant branches with their source variant and field names.
pub fn enum_children<T>(
    children: &[T],
    fields: impl Fn(&T) -> Result<(&str, &[String], &[T])>,
) -> Result<BTreeMap<String, BTreeMap<String, &T>>> {
    let mut variants = BTreeMap::new();
    for child in children {
        let (variant, names, children) = fields(child)?;
        if variants
            .insert(variant.to_owned(), named_children(names, children)?)
            .is_some()
        {
            return Err(format!("duplicate enum variant override `{variant}`"));
        }
    }
    Ok(variants)
}

/// Resolve named enum field overrides in source order and diagnose unknown names.
pub fn resolve_enum_fields<M: Schema, T, R, B: std::borrow::Borrow<T>>(
    flat: &Flat<M>,
    ty: &Type,
    entries: &BTreeMap<String, BTreeMap<String, B>>,
    default: &T,
    mut resolve: impl FnMut(&Type, &T) -> Result<R>,
) -> Result<Vec<Vec<R>>> {
    let source = flat.payload_enum(ty)?;
    crate::validate_enum_overrides(source, entries)?;
    source
        .variants
        .iter()
        .map(|arm| {
            let fields = entries.get(arm.name.to_string().trim_start_matches("r#"));
            arm.fields
                .iter()
                .map(|field| {
                    let recipe = fields
                        .and_then(|f| f.get(&field.key()))
                        .map(std::borrow::Borrow::borrow)
                        .unwrap_or(default);
                    resolve(&field.ty, recipe)
                        .map_err(|e| format!("{}::{}.{}: {e}", type_key(ty), arm.name, field.key()))
                })
                .collect()
        })
        .collect()
}

/// Resolve a registered type default with a direction-specific recursion guard.
pub fn resolve_type_default<T, R>(
    key: &str,
    default: Option<&T>,
    stack: &mut Vec<String>,
    direction: crate::Direction,
    resolve: impl FnOnce(&T, &mut Vec<String>) -> Result<R>,
) -> Result<Option<R>> {
    let Some(tree) = default else {
        return Ok(None);
    };
    if stack.iter().any(|k| k == key) {
        let name = match direction {
            crate::Direction::Input => "input",
            crate::Direction::Output => "output",
        };
        return Err(format!("recursive {name} expansion `{key}`"));
    }
    stack.push(key.into());
    let result = resolve(tree, stack);
    stack.pop();
    result.map(Some)
}

/// Apply a typed expansion at its matching source or descend through Option/collection payloads.
// Keep each construction callback explicit instead of requiring an aggregate operations trait.
#[allow(clippy::too_many_arguments)]
pub fn resolve_typed_expansion<T, R>(
    ty: &Type,
    matched: bool,
    body: &T,
    enclosing: &T,
    stack: &mut Vec<String>,
    mut resolve: impl FnMut(&Type, &T, &mut Vec<String>) -> Result<R>,
    optional: impl FnOnce(R) -> R,
    sequence: impl FnOnce(R) -> R,
    direction: crate::Direction,
) -> Result<R> {
    if matched {
        return resolve(ty, body, stack);
    }
    if direction == crate::Direction::Output {
        if let Some(referent) = crate::output_referent(ty) {
            return resolve(referent, enclosing, stack);
        }
    }
    if let Some(inner) = crate::option_inner(ty) {
        return resolve(inner, enclosing, stack)
            .map(optional)
            .map_err(|e| format!("optional payload: {e}"));
    }
    if let Some((inner, _)) = crate::sequence_parts(ty) {
        return resolve(inner, enclosing, stack)
            .map(sequence)
            .map_err(|e| format!("element: {e}"));
    }
    let name = match direction {
        crate::Direction::Input => "input",
        crate::Direction::Output => "output",
    };
    Err(format!("{name} expansion type does not match occurrence"))
}

/// Resolve a getter or consuming accessor after checking its exact receiver contract.
pub fn resolve_getter<M: Schema, T, R>(
    flat: &Flat<M>,
    ty: &Type,
    function: &str,
    consuming: bool,
    child: &T,
    resolve: impl FnOnce(&Type, &T) -> Result<R>,
) -> Result<R> {
    let f = flat.function(function)?;
    let expected = if consuming {
        ty.clone()
    } else if matches!(f.params.first().map(|p|&p.ty.ty),Some(Type::Reference(r)) if r.mutability.is_some())
    {
        syn::parse_quote!(&mut #ty)
    } else {
        syn::parse_quote!(&#ty)
    };
    if f.params.len() != 1 || !same_type(&f.params[0].ty.ty, &expected) {
        return Err(format!(
            "getter `{function}` must take exactly `{}`",
            type_key(&expected)
        ));
    }
    resolve(&f.ret.ty, child).map_err(|e| format!("getter `{function}` result: {e}"))
}

/// Resolve record fields by source name or decimal tuple index, inheriting defaults for unspecified members.
pub fn resolve_named_fields<M: Schema, T, R, B: std::borrow::Borrow<T>>(
    flat: &Flat<M>,
    ty: &Type,
    overrides: &BTreeMap<String, B>,
    default: &T,
    mut resolve: impl FnMut(&Type, &T) -> Result<R>,
) -> Result<Vec<R>> {
    let fields = &flat.record(ty)?.fields;
    for name in overrides.keys() {
        if !fields.iter().any(|f| f.key() == *name) {
            return Err(format!("unknown record field `{name}`"));
        }
    }
    fields
        .iter()
        .map(|f| {
            resolve(
                &f.ty,
                overrides
                    .get(&f.key())
                    .map(std::borrow::Borrow::borrow)
                    .unwrap_or(default),
            )
            .map_err(|e| format!("field `{}`: {e}", f.key()))
        })
        .collect()
}

/// Resolve explicit enum branches in source order, checking variant and member counts.
pub fn resolve_enum_variants<M: Schema, T, R>(
    flat: &Flat<M>,
    ty: &Type,
    variants: &[T],
    fields: impl Fn(&T) -> Result<&[T]>,
    mut resolve: impl FnMut(&Type, &T) -> Result<R>,
) -> Result<Vec<Vec<R>>> {
    let source = flat.payload_enum(ty)?;
    if variants.len() != source.variants.len() {
        return Err("wrong enum variant count".into());
    }
    source
        .variants
        .iter()
        .zip(variants)
        .map(|(arm, tree)| {
            let children = fields(tree)?;
            if children.len() != arm.fields.len() {
                return Err("wrong enum field count".into());
            }
            arm.fields
                .iter()
                .zip(children)
                .map(|(field, child)| {
                    resolve(&field.ty, child)
                        .map_err(|e| format!("{}::{}.{}: {e}", type_key(ty), arm.name, field.key()))
                })
                .collect()
        })
        .collect()
}

/// Resolve one canonical value conversion while detecting recursive representation chains.
pub fn resolve_conversion<T, R>(
    ty: &Type,
    conversion: &prebindgen_conversions::ValueConversion,
    child: &T,
    stack: &mut Vec<String>,
    direction: crate::Direction,
    resolve: impl FnOnce(&Type, &T, &mut Vec<String>) -> Result<R>,
) -> Result<R> {
    let direction = match direction {
        crate::Direction::Input => "input",
        crate::Direction::Output => "output",
    };
    let key = format!("value-{direction}:{}", type_key(ty));
    if stack.contains(&key) {
        return Err(format!("recursive canonical conversion `{}`", type_key(ty)));
    }
    stack.push(key);
    let result = resolve(&conversion.representation, child, stack);
    stack.pop();
    result
}

/// Resolve an Option or sequence payload, leaving non-container types to the caller.
/// Adapters can keep native collection carriers as leaves by disabling sequence expansion.
/// Child resolution and node construction are independent of the adapter vocabulary.
pub fn resolve_container<T>(
    ty: &Type,
    expand_sequence: bool,
    resolve: impl FnOnce(&Type) -> Result<T>,
    optional: impl FnOnce(T) -> T,
    sequence: impl FnOnce(T) -> T,
) -> Result<Option<T>> {
    if let Some(inner) = prebindgen_flat::option_inner(ty) {
        return resolve(inner)
            .map(optional)
            .map(Some)
            .map_err(|e| format!("optional payload: {e}"));
    }
    if let Some((element, _)) = prebindgen_flat::sequence_parts(ty).filter(|_| expand_sequence) {
        return resolve(element)
            .map(sequence)
            .map(Some)
            .map_err(|e| format!("element: {e}"));
    }
    Ok(None)
}

/// Find a canonical input representation, rejecting a type configured only for output.
pub fn input_value_conversion<M: Schema>(
    flat: &Flat<M>,
    ty: &Type,
    read: impl Fn(&M::Type) -> prebindgen_conversions::ValueConversions,
) -> Result<Option<prebindgen_conversions::ValueConversion>> {
    let Some(info) = flat.type_info(ty).ok() else {
        return Ok(None);
    };
    if read(&info.metadata).input.is_none() && read(&info.metadata).output.is_some() {
        return Err(format!(
            "`{}` has no canonical input conversion",
            type_key(ty)
        ));
    }
    Ok(read(&info.metadata).input.clone())
}

/// Override a named field through accessor and typed-expansion wrappers.
/// The adapter identifies the field map and transparent wrapper child; no tree copy is needed.
pub fn override_output_field<T>(
    mut tree: T,
    name: String,
    output: T,
    fields: impl Fn(&mut T) -> Option<(&mut Vec<String>, &mut Vec<T>)>,
    child: impl Fn(&mut T) -> Option<&mut T>,
) -> T {
    let mut current = &mut tree;
    loop {
        if let Some((names, children)) = fields(current) {
            assert_eq!(
                names.len(),
                children.len(),
                "field name and child counts do not match"
            );
            assert!(!names.contains(&name), "duplicate field override");
            names.push(name);
            children.push(output);
            return tree;
        }
        current = child(current).expect("field override requires named field decomposition");
    }
}

/// Find a canonical output representation and validate an explicit projection of it.
pub fn output_value_conversion<M: Schema>(
    flat: &Flat<M>,
    ty: &Type,
    policy: Option<&crate::Projection>,
    read: impl Fn(&M::Type) -> prebindgen_conversions::ValueConversions,
) -> Result<Option<prebindgen_conversions::ValueConversion>> {
    let conversion_type = crate::output_referent(ty).unwrap_or(ty);
    if flat
        .type_info(conversion_type)
        .ok()
        .is_some_and(|i| read(&i.metadata).output.is_none() && read(&i.metadata).input.is_some())
    {
        return Err(format!(
            "`{}` has no canonical output conversion",
            type_key(ty)
        ));
    }
    let conversion = flat
        .type_info(ty)
        .ok()
        .and_then(|i| read(&i.metadata).output.clone())
        .or_else(|| {
            crate::output_referent(ty)
                .and_then(|t| flat.type_info(t).ok())
                .and_then(|i| read(&i.metadata).output.clone())
        });
    if let Some(c) = &conversion {
        if policy.is_some_and(|p| !p.fields.is_empty()) {
            return Err(
                "field projections on a canonical value require an explicit output tree".into(),
            );
        }
        if policy.is_some_and(|p| p.mode == crate::ProjectionMode::Borrowed)
            && !crate::conversion_borrows(flat, c)?
        {
            return Err(
                "a borrowed projection requires a shared-reference conversion helper".into(),
            );
        }
    }
    Ok(conversion)
}

/// A pending callback's explicit structural domain and codomain.
/// Argument indices and source/adapter settings are metadata; recipes are borrowed
/// from ordinary tree children and are never embedded in metadata payloads.
pub struct CallbackTree<'a, I, O, E = std::convert::Infallible> {
    /// Metadata attached to the arrow operation.
    pub config: &'a crate::CallbackConfig<E>,
    /// Explicit argument recipes from its domain, in the metadata's index order.
    pub arguments: &'a [O],
    /// Codomain recipe; used only when an explicit result override was declared.
    pub result: &'a I,
}
struct CallbackChoices<'a, I, O, E> {
    ty: &'a Type,
    foreign: Option<&'a str>,
    namespace: Option<&'a str>,
    extension: Option<&'a E>,
    params: BTreeMap<usize, &'a O>,
    ret: Option<&'a I>,
}
impl<'a, I, O, E> CallbackChoices<'a, I, O, E> {
    fn declaration(declaration: &'a crate::DeclCallback<I, O, E>) -> Self {
        Self {
            ty: &declaration.ty,
            foreign: declaration.foreign.as_deref(),
            namespace: declaration.namespace.as_deref(),
            extension: declaration.extension.as_ref(),
            params: declaration
                .params
                .iter()
                .map(|(index, recipe)| (*index, recipe))
                .collect(),
            ret: declaration.ret.as_ref(),
        }
    }
    fn tree(tree: CallbackTree<'a, I, O, E>, is_auto: &impl Fn(&I) -> bool) -> Result<Self> {
        if !tree.config.operation.explicit_return && !is_auto(tree.result) {
            return Err("callback without an explicit return must have an Auto codomain".into());
        }
        if tree.config.arguments.len() != tree.arguments.len() {
            return Err("callback argument index and child counts do not match".into());
        }
        let mut params = BTreeMap::new();
        for (index, recipe) in tree.config.arguments.iter().zip(tree.arguments) {
            if params.insert(*index, recipe).is_some() {
                return Err("duplicate callback parameter override".into());
            }
        }
        let operation = &tree.config.operation;
        Ok(Self {
            ty: &operation.ty,
            foreign: operation.foreign.as_deref(),
            namespace: operation.namespace.as_deref(),
            extension: operation.extension.as_ref(),
            params,
            ret: operation.explicit_return.then_some(tree.result),
        })
    }
}
/// Resolve callback declaration objects using the same rules as structural arrows.
#[allow(clippy::too_many_arguments)]
pub fn resolve_callback<M: Schema, I, O, RI, RO, E: Clone>(
    flat: &Flat<M>,
    ty: &Type,
    declaration: &crate::DeclCallback<I, O, E>,
    default: Option<&crate::DeclCallback<I, O, E>>,
    output_default: impl Fn(&Type) -> bool,
    auto_input: &I,
    auto_output: &O,
    stack: &mut Vec<String>,
    input: impl FnMut(&Type, &I, &mut Vec<String>) -> Result<RI>,
    output: impl FnMut(&Type, &O, crate::CallbackArgumentOwnership) -> Result<RO>,
) -> Result<(crate::CallbackOperation<E>, Vec<RO>, RI)> {
    resolve_callback_choices(
        flat,
        ty,
        CallbackChoices::declaration(declaration),
        default.map(CallbackChoices::declaration),
        output_default,
        auto_input,
        auto_output,
        stack,
        input,
        output,
    )
}
/// Resolve callback overrides borrowed from structural domain/codomain edges.
#[allow(clippy::too_many_arguments)]
pub fn resolve_callback_tree<M: Schema, I, O, RI, RO, E: Clone>(
    flat: &Flat<M>,
    ty: &Type,
    declaration: CallbackTree<'_, I, O, E>,
    default: Option<CallbackTree<'_, I, O, E>>,
    output_default: impl Fn(&Type) -> bool,
    auto_input: &I,
    auto_output: &O,
    is_auto_input: impl Fn(&I) -> bool,
    stack: &mut Vec<String>,
    input: impl FnMut(&Type, &I, &mut Vec<String>) -> Result<RI>,
    output: impl FnMut(&Type, &O, crate::CallbackArgumentOwnership) -> Result<RO>,
) -> Result<(crate::CallbackOperation<E>, Vec<RO>, RI)> {
    resolve_callback_choices(
        flat,
        ty,
        CallbackChoices::tree(declaration, &is_auto_input)?,
        default
            .map(|tree| CallbackChoices::tree(tree, &is_auto_input))
            .transpose()?,
        output_default,
        auto_input,
        auto_output,
        stack,
        input,
        output,
    )
}
#[allow(clippy::too_many_arguments)]
fn resolve_callback_choices<M: Schema, I, O, RI, RO, E: Clone>(
    flat: &Flat<M>,
    ty: &Type,
    declaration: CallbackChoices<'_, I, O, E>,
    default: Option<CallbackChoices<'_, I, O, E>>,
    output_default: impl Fn(&Type) -> bool,
    auto_input: &I,
    auto_output: &O,
    stack: &mut Vec<String>,
    mut input: impl FnMut(&Type, &I, &mut Vec<String>) -> Result<RI>,
    mut output: impl FnMut(&Type, &O, crate::CallbackArgumentOwnership) -> Result<RO>,
) -> Result<(crate::CallbackOperation<E>, Vec<RO>, RI)> {
    let canonical = crate::callback::input_type(flat, ty)?;
    if !same_type(
        &canonical,
        &crate::callback::input_type(flat, declaration.ty)?,
    ) {
        return Err("callback declaration type does not match occurrence".into());
    }
    let key = format!("callback:{}", type_key(&canonical));
    if stack.contains(&key) {
        return Err("recursive callback conversion".into());
    }
    stack.push(key);
    let result = (|| {
        let signature = prebindgen_flat::callback_signature(&canonical)?
            .ok_or("callback declaration requires impl Fn(...) -> R")?;
        let mut selected = default.unwrap_or(CallbackChoices {
            ty: declaration.ty,
            foreign: None,
            namespace: None,
            extension: None,
            params: BTreeMap::new(),
            ret: None,
        });
        selected.foreign = declaration.foreign.or(selected.foreign);
        selected.namespace = declaration.namespace.or(selected.namespace);
        selected.extension = declaration.extension.or(selected.extension);
        selected.params.extend(declaration.params);
        selected.ret = declaration.ret.or(selected.ret);
        if selected
            .params
            .keys()
            .any(|&index| index >= signature.arguments.len())
        {
            return Err("callback parameter override index is out of range".into());
        }
        fn subject(ty: &Type) -> &Type {
            match ty {
                Type::Reference(reference) => subject(&reference.elem),
                _ => crate::option_inner(ty)
                    .or_else(|| prebindgen_flat::box_inner(ty))
                    .map(subject)
                    .unwrap_or(ty),
            }
        }
        let arguments = signature
            .arguments
            .iter()
            .enumerate()
            .map(|(index, source)| {
                let exposed = crate::output_referent(source).unwrap_or(source);
                let scoped = !selected.params.contains_key(&index)
                    && !output_default(exposed)
                    && !output_default(subject(exposed));
                let ownership = if scoped {
                    crate::CallbackArgumentOwnership::Scoped
                } else {
                    crate::CallbackArgumentOwnership::Transferred
                };
                output(
                    source,
                    selected.params.get(&index).copied().unwrap_or(auto_output),
                    ownership,
                )
                .map_err(|e| format!("callback argument {index}: {e}"))
            })
            .collect::<Result<Vec<_>>>()?;
        let ret = input(
            &signature.return_type,
            selected.ret.unwrap_or(auto_input),
            stack,
        )
        .map_err(|e| format!("callback result: {e}"))?;
        Ok((
            crate::CallbackOperation {
                ty: canonical,
                foreign: selected.foreign.map(str::to_owned),
                namespace: selected.namespace.map(str::to_owned),
                extension: selected.extension.cloned(),
                explicit_return: selected.ret.is_some(),
            },
            arguments,
            ret,
        ))
    })();
    stack.pop();
    result
}

/// Resolve a prepared callback arrow against its Rust signature.
/// Checks identity and arity, then resolves arguments outward and the result inward.
/// Adapter-specific callback settings stay on `operation`; child resolution is supplied.
#[allow(clippy::too_many_arguments)]
pub fn resolve_callback_arrow<M: Schema, I, O, RI, RO, E>(
    flat: &Flat<M>,
    ty: &Type,
    operation: &crate::CallbackOperation<E>,
    arguments: &[O],
    result: &I,
    mut output: impl FnMut(&Type, &O) -> Result<RO>,
    input: impl FnOnce(&Type, &I) -> Result<RI>,
) -> Result<(Vec<RO>, RI)> {
    operation.validate_for(flat, ty)?;
    let signature =
        prebindgen_flat::callback_signature(ty)?.ok_or("arrow requires a callable source")?;
    if arguments.len() != signature.arguments.len() {
        return Err("wrong arrow domain arity".into());
    }
    let arguments = arguments
        .iter()
        .zip(&signature.arguments)
        .enumerate()
        .map(|(index, (tree, ty))| {
            output(ty, tree).map_err(|e| format!("callback argument {index}: {e}"))
        })
        .collect::<Result<Vec<_>>>()?;
    let result =
        input(&signature.return_type, result).map_err(|e| format!("callback result: {e}"))?;
    Ok((arguments, result))
}

/// Walk the input-direction children of one node, including an arrow's opposite domain.
pub fn input_children<I: InputOps, O: OutputOps, S>(
    tree: &InputNode<I, O>,
    state: &mut S,
    input: &mut impl FnMut(&InputNode<I, O>, &mut S),
    output: &mut impl FnMut(&crate::OutputNode<I, O>, &mut S),
) {
    match tree {
        InputNode::None | InputNode::Leaf(_) => {}
        InputNode::Unary { child, .. } => input(child, state),
        InputNode::Branch { children, .. } => {
            for child in children {
                input(child, state)
            }
        }
        InputNode::Arrow {
            domain, codomain, ..
        } => {
            output(domain, state);
            input(codomain, state)
        }
    }
}
/// Walk the output-direction children of one node, including an arrow's opposite domain.
pub fn output_children<I: InputOps, O: OutputOps, S>(
    tree: &crate::OutputNode<I, O>,
    state: &mut S,
    input: &mut impl FnMut(&InputNode<I, O>, &mut S),
    output: &mut impl FnMut(&crate::OutputNode<I, O>, &mut S),
) {
    match tree {
        crate::OutputNode::None | crate::OutputNode::Leaf(_) => {}
        crate::OutputNode::Unary { child, .. } => output(child, state),
        crate::OutputNode::Branch { children, .. } => {
            for child in children {
                output(child, state)
            }
        }
        crate::OutputNode::Arrow {
            domain, codomain, ..
        } => {
            input(domain, state);
            output(codomain, state)
        }
    }
}
/// Collect helper-function and representation-type references from a value conversion declaration.
pub fn conversion_source_items<E>(decl: &crate::DeclConvert<E>, names: &mut Vec<String>) {
    struct References<'a>(&'a mut Vec<String>);
    impl syn::visit_mut::VisitMut for References<'_> {
        fn visit_type_path_mut(&mut self, path: &mut syn::TypePath) {
            if path.qself.is_none() {
                if let Some(segment) = path.path.segments.last() {
                    self.0.push(segment.ident.to_string());
                }
            }
            syn::visit_mut::visit_type_path_mut(self, path);
        }
    }
    names.extend(decl.functions());
    for mut ty in decl.representation_types() {
        syn::visit_mut::VisitMut::visit_type_mut(&mut References(names), &mut ty);
    }
}
/// Captured names and binding-local getters found in configuration trees.
#[derive(Default)]
pub struct SourceItems {
    /// Source items to select from the captures.
    pub names: Vec<String>,
    getters: Vec<DeclFunction<(), ()>>,
}

impl SourceItems {
    /// Record the getter without selecting a captured namesake for a local path.
    pub fn getter(&mut self, getter: &crate::DeclGetter) {
        if let Some(local) = &getter.local {
            self.getters.push((**local).clone());
        } else {
            self.names.push(getter.key().to_owned());
        }
    }

    /// Include types referenced only by getter signatures in source selection.
    pub fn getter_types(&self) -> impl Iterator<Item = Type> + '_ {
        self.getters.iter().flat_map(DeclFunction::signature_types)
    }

    /// Install local getters alongside captured functions before resolving views.
    pub fn prepare_getters<S: Schema>(&mut self, flat: &mut Flat<S>) -> Result<()> {
        for mut getter in self.getters.drain(..) {
            getter.prepare_callable(flat)?;
        }
        Ok(())
    }
}

/// Collect selected source references using the caller's tree walkers.
pub fn collect_source_items<'a, I: 'a, O: 'a, E: 'a>(
    inputs: &[I],
    outputs: &[O],
    errors: &[(Type, String)],
    functions: impl IntoIterator<Item = &'a DeclFunction<I, O, E>>,
    mut input: impl FnMut(&I, &mut SourceItems),
    mut output: impl FnMut(&O, &mut SourceItems),
) -> SourceItems {
    let mut items = SourceItems::default();
    for tree in inputs {
        input(tree, &mut items)
    }
    for tree in outputs {
        output(tree, &mut items)
    }
    items
        .names
        .extend(errors.iter().map(|(_, name)| name.clone()));
    for f in functions {
        if f.signature.is_none() {
            items.names.push(f.name.clone());
        }
        for tree in f.params.values() {
            input(tree, &mut items)
        }
        if let Some(tree) = &f.ret {
            output(tree, &mut items)
        }
        if let Some(name) = &f.error {
            items.names.push(name.clone())
        }
    }
    items
}

/// Choose a function's result recipe, including its explicit or type-wide source-error mapper.
pub fn function_output<I, O: Clone, E>(
    ty: &Type,
    decl: &DeclFunction<I, O, E>,
    error_default: impl FnOnce(&Type) -> Option<String>,
    auto: O,
    result: impl FnOnce(Option<String>, O) -> O,
) -> O {
    function_output_policy(
        ty,
        decl.ret.clone(),
        decl.result_value,
        decl.error.clone(),
        error_default,
        auto,
        result,
    )
}
/// Apply one binding's Result policy to its owned output configuration.
pub fn function_output_policy<O>(
    ty: &Type,
    output: Option<O>,
    result_value: bool,
    error: Option<String>,
    error_default: impl FnOnce(&Type) -> Option<String>,
    auto: O,
    result: impl FnOnce(Option<String>, O) -> O,
) -> O {
    let child = output.unwrap_or(auto);
    if let Some((_, ty)) = crate::result_parts(ty).filter(|_| !result_value) {
        result(error.or_else(|| error_default(ty)), child)
    } else {
        child
    }
}

/// Check a source error mapper's owned/shared error parameter and String result.
pub fn validate_error_mapper<M: Schema>(flat: &Flat<M>, error: &Type, name: &str) -> Result<()> {
    let f = flat.function(name)?;
    let valid = f.params.len() == 1
        && (same_type(&f.params[0].ty.ty, error)
            || matches!(&f.params[0].ty.ty,Type::Reference(r) if r.mutability.is_none()&&same_type(&r.elem,error)));
    if !valid || type_key(&f.ret.ty) != "String" {
        return Err("Result error mapper must take exactly E or &E and return String".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::convert::Infallible;

    #[derive(Clone, Debug)]
    struct ConstructorInputs;
    impl InputOps for ConstructorInputs {
        type Leaf = i64;
        type Unary = Infallible;
        type Branch = String;
        type Arrow = Infallible;
    }
    #[derive(Clone, Debug)]
    struct NoOutputs;
    impl OutputOps for NoOutputs {
        type Leaf = Infallible;
        type Unary = Infallible;
        type Branch = Infallible;
        type Arrow = Infallible;
    }
    type ConstructorInput = InputNode<ConstructorInputs, NoOutputs>;

    fn model(source: &str) -> Flat {
        Flat::parse(
            syn::parse_file(source)
                .unwrap()
                .items
                .into_iter()
                .map(|i| (i, Default::default())),
        )
        .unwrap()
    }

    struct DefaultsSchema;
    impl Schema for DefaultsSchema {
        type Parameter = ();
        type Return = ();
        type Module = ();
        type Function = ();
        type Type = DeclTypeDefaults<i32, i32>;
        type Field = ();
        type Variant = ();
        type Record = ();
        type Enum = ();
        type PayloadEnum = ();
    }
    fn defaults_model(source: &str) -> Flat<DefaultsSchema> {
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
    fn rejected_default_batch_preserves_existing_type_data() {
        let mut flat = defaults_model("pub type Item=String;");
        install_type_defaults(&mut flat, [(syn::parse_quote!(Item), 1)], [], [], |t| t).unwrap();
        let err = install_type_defaults(
            &mut flat,
            [(syn::parse_quote!(i64), 2), (syn::parse_quote!(Item), 3)],
            [(syn::parse_quote!(Item), 4)],
            [],
            |t| t,
        )
        .unwrap_err();
        assert!(err.contains("duplicate input"));
        let data = &flat
            .type_info(&syn::parse_quote!(crate::Item))
            .unwrap()
            .metadata;
        assert_eq!(data.input, Some(1));
        assert_eq!(data.output, None);
        assert!(flat.type_info(&syn::parse_quote!(i64)).is_err());
    }
    #[test]
    fn invalid_callback_default_does_not_install_earlier_entries() {
        let mut flat = defaults_model("pub fn f(){}");
        let result = install_type_defaults(
            &mut flat,
            [
                (syn::parse_quote!(i64), 1),
                (syn::parse_quote!(impl Fn(&'static str)), 2),
            ],
            [],
            [],
            |t| t,
        );
        assert!(result.is_err());
        assert!(flat.types.is_empty());
    }
    #[test]
    fn callback_defaults_share_one_canonical_type_owner() {
        let mut flat = defaults_model("pub fn register(cb:impl Fn(i64)->bool){}");
        install_type_defaults(
            &mut flat,
            [(
                syn::parse_quote!(impl Fn(i64) -> bool + Send + Sync + 'static),
                7,
            )],
            [],
            [],
            |t| t,
        )
        .unwrap();
        let owners = flat
            .types
            .values()
            .filter(|t| matches!(t.ty, Type::ImplTrait(_)))
            .collect::<Vec<_>>();
        assert_eq!(owners.len(), 1);
        assert_eq!(owners[0].metadata.input, Some(7));
        assert!(install_type_defaults(
            &mut flat,
            [(syn::parse_quote!(impl Fn(i64) -> bool), 8)],
            [],
            [],
            |t| t
        )
        .unwrap_err()
        .contains("duplicate input"));
        assert_eq!(
            flat.types
                .values()
                .find(|t| matches!(t.ty, Type::ImplTrait(_)))
                .unwrap()
                .metadata
                .input,
            Some(7)
        );
    }

    #[test]
    fn container_fallback_respects_native_collection_leaves_and_child_errors() {
        let resolve = |ty: &Type| Ok(type_key(ty));
        assert_eq!(
            resolve_container(
                &syn::parse_quote!(Option<i64>),
                false,
                resolve,
                |child| format!("optional({child})"),
                |child| format!("sequence({child})")
            )
            .unwrap(),
            Some("optional(i64)".into())
        );
        assert_eq!(
            resolve_container(
                &syn::parse_quote!(Vec<i64>),
                true,
                resolve,
                |child| format!("optional({child})"),
                |child| format!("sequence({child})")
            )
            .unwrap(),
            Some("sequence(i64)".into())
        );
        let native: Option<String> = resolve_container(
            &syn::parse_quote!(Vec<i64>),
            false,
            |_| panic!("native collection must remain a leaf"),
            |_| unreachable!(),
            |_| unreachable!(),
        )
        .unwrap();
        assert!(native.is_none());
        let error = resolve_container(
            &syn::parse_quote!(Option<i64>),
            true,
            |_| Err::<String, _>("child conversion failed".into()),
            |child| child,
            |child| child,
        )
        .unwrap_err();
        assert_eq!(error, "optional payload: child conversion failed");
    }

    #[test]
    fn named_field_edits_need_no_cloning_or_placeholder_operation() {
        enum View {
            Fields {
                names: Vec<String>,
                children: Vec<Self>,
            },
            Wrapper(Box<Self>),
            Value,
        }
        let tree = View::Wrapper(Box::new(View::Wrapper(Box::new(View::Fields {
            names: vec![],
            children: vec![],
        }))));
        let result = override_output_field(
            tree,
            "field".into(),
            View::Value,
            |tree| match tree {
                View::Fields { names, children } => Some((names, children)),
                _ => None,
            },
            |tree| {
                if let View::Wrapper(child) = tree {
                    Some(child)
                } else {
                    None
                }
            },
        );
        let View::Wrapper(outer) = result else {
            panic!("lost outer wrapper")
        };
        let View::Wrapper(inner) = *outer else {
            panic!("lost inner wrapper")
        };
        let View::Fields { names, children } = *inner else {
            panic!("lost fields")
        };
        assert_eq!(names, ["field"]);
        assert!(matches!(&children[..], [View::Value]));
    }

    #[test]
    fn constructors_need_no_codec_or_other_operation_capabilities() {
        let flat = model("pub struct Packet {} pub fn make(value:i64)->Packet{}");
        let arguments = [ConstructorInput::Leaf(42)];
        let resolved = resolve_constructor(
            &flat,
            &flat.resolve_type(&syn::parse_quote!(Packet)).unwrap(),
            "make",
            &arguments,
            |ty, tree| {
                assert!(same_type(ty, &syn::parse_quote!(i64)));
                Ok(tree.clone())
            },
            |name| name,
        )
        .unwrap();
        assert!(
            matches!(resolved, ConstructorInput::Branch {operation, children} if operation == "make" && matches!(children.as_slice(),[ConstructorInput::Leaf(42)]))
        );
        assert!(resolve_constructor(
            &flat,
            &syn::parse_quote!(i64),
            "make",
            &arguments,
            |_, tree| Ok(tree.clone()),
            |name| name
        )
        .unwrap_err()
        .contains("expected `i64`"));
        assert!(
            resolve_constructor::<ConstructorInputs, NoOutputs, ConstructorInput>(
                &flat,
                &flat.resolve_type(&syn::parse_quote!(Packet)).unwrap(),
                "make",
                &[],
                |_, tree| Ok(tree.clone()),
                |name| name
            )
            .unwrap_err()
            .contains("wrong argument count")
        );
    }

    #[test]
    fn callback_resolution_merges_local_choices_and_preserves_argument_ownership() {
        let flat = model("pub fn register(handler:impl Fn(i64,i64)->i64){}");
        let ty: Type = syn::parse_quote!(impl Fn(i64, i64) -> i64);
        let mut default = crate::DeclCallback::<i32, i32>::new(ty.clone());
        default.params.insert(0, 10);
        default.ret = Some(30);
        let mut local = crate::DeclCallback::<i32, i32>::new(ty.clone());
        local.params.insert(1, 20);
        local.ret = Some(40);
        let mut stack = vec![];
        let (operation, arguments, result) = resolve_callback(
            &flat,
            &ty,
            &local,
            Some(&default),
            |_| false,
            &0,
            &0,
            &mut stack,
            |_, value, _| Ok(*value),
            |_, value, ownership| Ok((*value, ownership)),
        )
        .unwrap();
        assert_eq!(
            arguments,
            vec![
                (10, crate::CallbackArgumentOwnership::Transferred),
                (20, crate::CallbackArgumentOwnership::Transferred)
            ]
        );
        assert_eq!(result, 40);
        assert!(operation.explicit_return);
        assert!(stack.is_empty());
        let (_, arguments, _) = resolve_callback(
            &flat,
            &ty,
            &crate::DeclCallback::<i32, i32>::new(ty.clone()),
            None,
            |_| false,
            &0,
            &0,
            &mut stack,
            |_, value, _| Ok(*value),
            |_, value, ownership| Ok((*value, ownership)),
        )
        .unwrap();
        assert!(arguments
            .iter()
            .all(|(_, ownership)| *ownership == crate::CallbackArgumentOwnership::Scoped));
    }

    #[test]
    fn callback_resolution_cleans_its_recursion_scope_after_error() {
        let flat = model("pub fn register(handler:impl Fn(i64)->i64){}");
        let ty: Type = syn::parse_quote!(impl Fn(i64) -> i64);
        let mut stack = vec![];
        let failure = resolve_callback(
            &flat,
            &ty,
            &crate::DeclCallback::<i32, i32>::new(ty.clone()),
            None,
            |_| false,
            &0,
            &0,
            &mut stack,
            |_, _, _| Ok(0),
            |_, _, _| Err::<(), _>("rejected argument".into()),
        );
        assert!(failure.unwrap_err().contains("rejected argument"));
        assert!(stack.is_empty());
    }

    #[test]
    fn tuple_overrides_use_source_indices_in_declaration_order() {
        let flat = model("pub struct Pair(pub i64, pub bool);");
        let ty = flat.resolve_type(&syn::parse_quote!(Pair)).unwrap();
        let resolve = |key: &str| {
            resolve_named_fields(
                &flat,
                &ty,
                &BTreeMap::from([(key.to_owned(), 7)]),
                &0,
                |ty, value| Ok((type_key(ty), *value)),
            )
        };
        assert_eq!(
            resolve("1").unwrap(),
            [("i64".into(), 0), ("bool".into(), 7)]
        );
        for key in ["2", "v0"] {
            assert_eq!(
                resolve(key).unwrap_err(),
                format!("unknown record field `{key}`")
            );
        }
    }

    #[test]
    fn named_fields_accept_source_names_without_raw_identifier_prefixes() {
        let flat = model("pub struct Row {pub r#type:i64,pub value:i64}");
        let fields = resolve_named_fields(
            &flat,
            &flat.resolve_type(&syn::parse_quote!(Row)).unwrap(),
            &BTreeMap::from([("type".into(), 7)]),
            &0,
            |_, value| Ok(*value),
        )
        .unwrap();
        assert_eq!(fields, vec![7, 0]);
    }
}
