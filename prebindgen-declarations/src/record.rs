//! Shared record composition for declaration recipes and adapter-defined leaves.
use super::*;

/// Construct a named Rust record from field conversion plans in declaration order.
/// Group hooks describe the collection and each named field in adapter metadata,
/// preserving empty fields and fields represented by multiple physical wires.
///
/// Adapters can use this when a single language-level leaf represents a record.
/// The caller supplies every field exactly once, with the correct source type,
/// and chooses a fresh `var` identifier. Child plans must use the same context
/// and activation condition and must not have been finalized with `finish_input`.
/// Children convert in field order. Backing storage is hoisted into the record
/// scope. Field paths are prepended through the codec.
/// Finalize only the complete occurrence with [`Codec::finish_input`].
pub fn record_input<C: Codec>(
    codec: &C,
    ty: &Type,
    var: syn::Ident,
    fields: impl IntoIterator<Item = Result<(syn::Ident, CodecInputPlan<C>)>>,
) -> Result<CodecInputPlan<C>> {
    input_members(
        codec,
        ty,
        var,
        fields
            .into_iter()
            .map(|field| field.map(|(name, plan)| (syn::Member::Named(name), plan))),
    )
}

pub(super) fn input_members<C: Codec>(
    codec: &C,
    ty: &Type,
    var: syn::Ident,
    fields: impl IntoIterator<Item = Result<(syn::Member, CodecInputPlan<C>)>>,
) -> Result<CodecInputPlan<C>> {
    let mut plans = Vec::new();
    let mut members = Vec::new();
    let mut names = std::collections::BTreeSet::new();
    let mut storage = TokenStream::new();
    let mut fallible = false;
    for (index, field) in fields.into_iter().enumerate() {
        let (member, mut child) = field?;
        let name = prebindgen_flat::member_ident(&member);
        check_field(&mut names, &name)?;
        codec.prefix_input(&mut child.node, ComponentSegment::Field(name.to_string()));
        fallible |= child.fallible;
        storage.extend(std::mem::take(&mut child.storage));
        let target = format_ident!("{var}_field_{index}");
        members.push(member);
        child.node = WireNode::Annotation {
            meta: codec
                .input_field(&name)
                .map_err(|e| format!("field `{name}`: {e}"))?,
            child: Box::new(std::mem::take(&mut child.node)),
        };
        plans.push((target, child));
    }
    let targets = plans.iter().map(|(target, _)| target);
    let constructor = if matches!(members.first(), Some(syn::Member::Unnamed(_))) {
        quote!(#ty(#(#targets),*))
    } else {
        quote!(#ty { #(#members: #targets),* })
    };
    let mut out = InputPlan::new(
        WireNode::default(),
        quote!(let #var:#ty=#constructor;),
        quote!(#var),
    );
    for (target, child) in plans.iter().rev() {
        out.code = child.bind(target, out.code)?;
    }
    out.node = WireNode::Branch {
        controls: vec![],
        children: plans.into_iter().map(|(_, p)| p.node).collect(),
        meta: codec.input_group(GroupKind::Fields)?,
    };
    out.storage = storage;
    out.fallible = fallible;
    Ok(out)
}

/// Observe a named Rust record through shared field references, evaluating it once.
/// Field annotation hooks preserve field boundaries as in [`record_input`].
///
/// The caller validates the field count and types against the source record.
/// `fields` supplies source field names in declaration order. `convert` receives
/// each field's index and a shared-reference expression; it must convert that
/// borrowed field without consuming it. Choose a fresh `var` identifier and use
/// the same context for all children. Field paths are prepended through the codec.
/// Child delivery must remain unset; finalize only the complete occurrence with
/// [`Codec::finish_output`]. Commit phases are preserved until successful delivery.
pub fn record_output<C: Codec>(
    codec: &C,
    var: syn::Ident,
    value: TokenStream,
    fields: impl IntoIterator<Item = syn::Ident>,
    convert: impl FnMut(usize, TokenStream) -> Result<CodecOutputPlan<C>>,
) -> Result<CodecOutputPlan<C>> {
    output_members(
        codec,
        var,
        value,
        fields.into_iter().map(syn::Member::Named),
        false,
        convert,
    )
}

/// Decompose an owned record into field conversions in declaration order.
/// Group hooks preserve field boundaries as in [`record_input`].
///
/// Unlike [`record_output`], each child receives an owned field expression and
/// may move it. The caller must provide each field exactly once, ensure Rust
/// permits moving its fields (in particular, the record must not implement
/// `Drop`), and mark the containing conversion as consuming. Choose a fresh
/// `var`. Unmoved fields and prepared child allocations retain Rust ownership
/// on failure. Children must leave delivery unset; commit follows final delivery.
pub fn record_output_owned<C: Codec>(
    codec: &C,
    var: syn::Ident,
    value: TokenStream,
    fields: impl IntoIterator<Item = syn::Ident>,
    convert: impl FnMut(usize, TokenStream) -> Result<CodecOutputPlan<C>>,
) -> Result<CodecOutputPlan<C>> {
    output_members(
        codec,
        var,
        value,
        fields.into_iter().map(syn::Member::Named),
        true,
        convert,
    )
}

pub(super) fn output_members<C: Codec>(
    codec: &C,
    var: syn::Ident,
    value: TokenStream,
    fields: impl IntoIterator<Item = syn::Member>,
    owned: bool,
    mut convert: impl FnMut(usize, TokenStream) -> Result<CodecOutputPlan<C>>,
) -> Result<CodecOutputPlan<C>> {
    let mut fields = fields.into_iter().peekable();
    let target = if fields.peek().is_some() {
        quote!(#var)
    } else {
        quote!(_)
    };
    let binding = if owned {
        quote!(let #target = #value;)
    } else {
        quote!(let #target = &(#value);)
    };
    let mut out = OutputPlan {
        fallible: false,
        context: Default::default(),
        delivery: Default::default(),
        commit: TokenStream::new(),
        outcomes: prebindgen_conversions::Outcomes {
            success: WireNode::Branch {
                controls: vec![],
                children: vec![],
                meta: codec.output_group(GroupKind::Fields)?,
            },
            source_error: None,
            binding_failure: None,
        },
        statements: binding,
        values: Vec::new(),
    };
    let mut names = std::collections::BTreeSet::new();
    for (index, member) in fields.enumerate() {
        let name = prebindgen_flat::member_ident(&member);
        check_field(&mut names, &name)?;
        let projection = if owned {
            quote!(#var.#member)
        } else {
            quote!(&#var.#member)
        };
        let mut child = convert(index, projection).map_err(|e| format!("field `{name}`: {e}"))?;
        codec.prefix_output(
            &mut child.outcomes.success,
            ComponentSegment::Field(name.to_string()),
        );
        child.outcomes.success = WireNode::Annotation {
            meta: codec
                .output_field(&name)
                .map_err(|e| format!("field `{name}`: {e}"))?,
            child: Box::new(std::mem::take(&mut child.outcomes.success)),
        };
        append(&mut out, child)?;
    }

    Ok(out)
}

fn check_field(names: &mut std::collections::BTreeSet<String>, name: &syn::Ident) -> Result<()> {
    use syn::ext::IdentExt;
    if !names.insert(name.unraw().to_string()) {
        return Err(format!("duplicate field `{name}`"));
    }
    Ok(())
}
