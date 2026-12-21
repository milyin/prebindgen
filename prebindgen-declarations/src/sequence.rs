//! Decode and construct collection elements directly into their final storage.
use super::*;

use prebindgen_conversions::WireNode;
use prebindgen_flat::SequenceView;
use quote::ToTokens;

/// Adapter-supplied array input transport. Element conversion remains shared.
pub struct SequenceInput<W: prebindgen_conversions::WireKind, G> {
    /// Adapter policy for interpreting `wires`; must not own wire descriptors.
    pub metadata: G,
    /// Supporting boundary values, stored on the resulting sequence node.
    pub wires: Vec<Wire<W>>,
    /// Validate the outer input values and make the supplied length identifier
    /// available, either as a boundary parameter or a local binding.
    pub open: TokenStream,
    /// Per-row setup, including any locals used by `validation_values`.
    pub bind: TokenStream,
    /// Raw element expressions keyed by binding name, used during validation.
    pub validation_values: Vec<(syn::Ident, TokenStream)>,
    /// Per-row cleanup after construction. Generated code runs this before
    /// propagating an ordinary conversion error from the row.
    pub release: TokenStream,
}
/// Adapter-supplied array output transport. Owners are committed only after delivery.
pub struct SequenceOutput<W: prebindgen_conversions::WireKind, G> {
    /// Transfer each element inside `store`, after capturing its prepared wire
    /// values, into a rollback-capable carrier or to a foreign visitor. A carrier
    /// must reclaim transferred owners if outer output delivery fails.
    /// Every fallible row store must precede the marker. Element commit code is
    /// evaluated in an infallible, unit-returning closure.
    /// `store` must contain exactly one
    /// `template_parameter("commit_element")` marker when true. When false, all
    /// element owners remain in Rust until the outer slot commits.
    pub commit_each: bool,
    /// Whether preparing or delivering the array transport can return a binding
    /// error, in addition to failures from converting its elements.
    pub fallible: bool,
    /// Adapter delivery policy; must not own wire descriptors or child trees.
    pub metadata: G,
    /// Supporting boundary values, stored on the resulting sequence node.
    pub wires: Vec<Wire<W>>,
    /// Initialize delivery state, with the supplied element count available.
    pub begin: TokenStream,
    /// Per-row setup before element conversion.
    pub enter: TokenStream,
    /// Store or deliver one prepared element's wire values.
    pub store: TokenStream,
    /// Finish preparing the result after every element has been delivered.
    pub finish: TokenStream,
    /// Named expressions for every outer value. The adapter determines ABI order.
    pub values: Vec<(syn::Ident, TokenStream)>,
    /// Complete ownership transfer of the outer carrier, such as a row allocation.
    pub commit: TokenStream,
}

fn replace(code: &TokenStream, values: &[(syn::Ident, TokenStream)]) -> Result<TokenStream> {
    prebindgen_conversions::validate_value_bindings(values)?;
    let replacements = values
        .iter()
        .map(|(name, value)| {
            Ok((
                name.to_string(),
                syn::parse2::<syn::Expr>(quote!((#value))).map_err(|e| e.to_string())?,
            ))
        })
        .collect::<Result<std::collections::BTreeMap<_, _>>>()?;
    struct Replace<'a> {
        values: &'a std::collections::BTreeMap<String, syn::Expr>,
    }
    impl syn::visit_mut::VisitMut for Replace<'_> {
        fn visit_expr_mut(&mut self, expr: &mut syn::Expr) {
            if let syn::Expr::Path(p) = expr {
                if p.qself.is_none() && p.path.segments.len() == 1 {
                    if let Some(value) = self.values.get(&p.path.segments[0].ident.to_string()) {
                        *expr = value.clone();
                        return;
                    }
                }
            }
            syn::visit_mut::visit_expr_mut(self, expr);
            // An argument already has its own expression boundary. Keep grouping
            // elsewhere (notably when replacing the operand of `&wire`).
            if let syn::Expr::Match(value) = expr {
                if let syn::Expr::Paren(paren) = &*value.expr {
                    value.expr = paren.expr.clone();
                }
            }
            let args = match expr {
                syn::Expr::Call(call) => Some(&mut call.args),
                syn::Expr::MethodCall(call) => Some(&mut call.args),
                _ => None,
            };
            if let Some(args) = args {
                for arg in args {
                    if let syn::Expr::Paren(paren) = arg {
                        *arg = *paren.expr.clone();
                    }
                }
            }
        }
    }
    let mut expr: syn::Expr = syn::parse2(quote!({ #code })).map_err(|e| e.to_string())?;
    let mut visitor = Replace {
        values: &replacements,
    };
    syn::visit_mut::VisitMut::visit_expr_mut(&mut visitor, &mut expr);
    let syn::Expr::Block(block) = expr else {
        unreachable!()
    };
    Ok(block
        .block
        .stmts
        .iter()
        .map(ToTokens::to_token_stream)
        .collect())
}

struct PreparedRows<C: Codec> {
    node: CodecInputNode<C>,
    open: TokenStream,
    build: TokenStream,
    element_value: TokenStream,
    fallible: bool,
}

fn validate_element(mut ty: &Type, direction: Direction) -> Result<()> {
    // A box owns its allocation, but cannot extend a reference stored inside it.
    while let Some(inner) = prebindgen_flat::box_inner(ty) {
        ty = inner;
    }
    if matches!(ty, Type::Reference(_)) {
        return Err("collection reference elements are unsupported; use owned elements".into());
    }
    if direction == Direction::Input {
        // Decoded rows outlive their per-row storage, including the storage
        // backing a present optional payload. Output rows are encoded in place.
        if let Some(inner) = option_inner(ty) {
            return validate_element(inner, direction);
        }
        if prebindgen_flat::contains_scoped_cow(ty) {
            return Err("a scoped Cow collection input may borrow row-local storage; use an owned element or a Cow with a 'static lifetime".into());
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn prepare_rows<C: Codec>(
    flat: &Flat<C::Schema>,
    codec: &C,
    ty: &Type,
    extra: &C::Extra,
    wire: syn::Ident,
    length: syn::Ident,
    index: syn::Ident,
    active: &Condition,
    child: CodecInputPlan<C>,
    bulk: bool,
    temporary_slice: bool,
) -> Result<PreparedRows<C>> {
    let (element, view) =
        prebindgen_flat::collection_parts(ty).ok_or("sequence recipe requires a collection")?;
    if view == SequenceView::Mutable {
        return Err("mutable collections require explicit write-back support".into());
    }
    validate_element(element, Direction::Input)?;
    codec.validate_input(&child)?;
    if bulk {
        require_bulk(codec, Direction::Input)?;
    }
    let transport = codec.sequence_input(SequenceInputRequest {
        flat,
        extra,
        view,
        wire: wire.clone(),
        length: length.clone(),
        index: index.clone(),
        element: &child.node,
        active,
        representation: if bulk {
            Representation::Bulk
        } else {
            Representation::Ordinary
        },
    })?;
    if transport.validation_values.is_empty() && !bulk {
        return Err("collection elements must have at least one input binding".into());
    }
    prebindgen_conversions::validate_value_bindings(&transport.validation_values)?;
    for (name, _) in &transport.validation_values {
        if !prebindgen_conversions::wire_definitions(std::iter::once(&child.node))
            .any(|wire| wire.name == *name)
        {
            return Err(format!("unknown collection validation binding `{name}`"));
        }
    }
    let target = format_ident!("{wire}_row_value");
    let mut child = child;
    let child_storage = std::mem::take(&mut child.storage);
    // A temporary with no row cleanup can write directly into the scratch
    // slice. Preserve the Result boundary when release must precede propagation.
    let direct = temporary_slice
        && transport.release.is_empty()
        && !child.fallible
        && !codec.validates_inputs();
    let value = if direct {
        quote!(#target)
    } else {
        quote!(Ok(#target))
    };
    let conversion = child.bind(&target, value)?;
    let conversion = replace(&conversion, &transport.validation_values)?;
    let child_storage = replace(&child_storage, &transport.validation_values)?;
    let fallible = codec.validates_inputs() || child.fallible;
    let open = transport.open;
    let bind = transport.bind;
    let release = transport.release;
    let element_value = format_ident!("{wire}_element_built");
    let (build, element_value) = if direct {
        (quote!(#bind #child_storage), quote!(#conversion))
    } else {
        (
            quote! {
                #bind
                #[allow(clippy::redundant_closure_call)]
                let #element_value=(|| -> ::core::result::Result<#element,String> {
                    #child_storage #conversion
                })();
                #release
            },
            quote!(#element_value?),
        )
    };
    Ok(PreparedRows {
        node: WireNode::Container {
            wires: transport.wires,
            child: Box::new(child.node),
            meta: transport.metadata,
        },
        open,
        build,
        element_value,
        fallible,
    })
}

impl<C: Codec> Compiler<'_, C> {
    /// Explicitly reconstruct a shared slice using bounded temporary storage.
    /// Uses the owned sequence transport and the same row conversions as a Vec,
    /// but lends the completed rows only for the duration of the call.
    pub fn input_temporary_slice(
        &self,
        ty: &Type,
        element_recipe: &ResolvedInput<C>,
        extra: &C::Extra,
        active: &Condition,
        names: Option<(&syn::Ident, &syn::Ident)>,
    ) -> Result<CodecInputPlan<C>> {
        let owned = temporary_input_type(ty)?;
        let Some((element, SequenceView::Slice)) = prebindgen_flat::collection_parts(ty) else {
            return Err("temporary slice requires a shared slice".into());
        };
        let buffer = names
            .map(|(_, var)| var.clone())
            .unwrap_or_else(|| self.name());
        let wire = self.name();
        let length = self.name();
        let index = self.name();
        let child = self
            .input(element, element_recipe, extra, &Condition::default())
            .map_err(|e| format!("element: {e}"))?;
        let PreparedRows {
            node,
            open,
            build,
            element_value,
            fallible,
        } = prepare_rows(
            self.flat,
            self.codec,
            &owned,
            extra,
            wire,
            length.clone(),
            index.clone(),
            active,
            child,
            false,
            true,
        )?;
        let storage = self.name();
        let spill = format_ident!("{storage}_spill");
        let rows = format_ident!("{storage}_rows");
        let condition = active.rust();
        let mut plan = InputPlan::new(
            WireNode::Branch {
                controls: vec![],
                children: vec![node],
                meta: self.codec.input_group(GroupKind::Values)?,
            },
            quote! {
                if #condition {
                    #open
                    let mut #rows = #buffer.rows(&mut #spill, #length);
                    for #index in 0..#length {
                        #build
                        #rows.push(#element_value);
                    }
                    #storage = Some(#rows);
                }
            },
            quote!(#storage.as_ref().expect("active temporary").as_slice()),
        );
        plan.storage = quote! {
            let mut #buffer = ::prebindgen_runtime::InputBuffer::default();
            let mut #spill = Vec::new();
            #[allow(unused_assignments)]
            let mut #storage = None;
        };
        plan.fallible = fallible;
        Ok(plan)
    }
}

#[allow(clippy::too_many_arguments)]
/// Assemble one sequence input from a prepared row conversion.
pub fn input<C: Codec>(
    flat: &Flat<C::Schema>,
    codec: &C,
    ty: &Type,
    extra: &C::Extra,
    wire: syn::Ident,
    var: syn::Ident,
    length: syn::Ident,
    index: syn::Ident,
    active: &Condition,
    child: CodecInputPlan<C>,
    bulk: bool,
) -> Result<CodecInputPlan<C>> {
    let (element, view) =
        prebindgen_flat::collection_parts(ty).ok_or("sequence recipe requires a collection")?;
    let PreparedRows {
        node,
        open,
        build,
        element_value,
        fallible,
    } = prepare_rows(
        flat,
        codec,
        ty,
        extra,
        wire,
        length.clone(),
        index.clone(),
        active,
        child,
        bulk,
        false,
    )?;
    // A materialized slice only needs its rows until the call returns.
    // Keep conditional storage on the usual path (it may never be initialized).
    if bulk && view == SequenceView::Slice && active.0.is_empty() {
        let buffer = format_ident!("{var}_buffer");
        let spill = format_ident!("{var}_spill");
        let rows = format_ident!("{var}_rows");
        let mut plan = InputPlan::new(
            node,
            quote! {
                #open
                let mut #rows = #buffer.rows(&mut #spill, #length);
                for #index in 0..#length {
                    #build
                    #rows.push(#element_value);
                }
                #var = #rows;
            },
            quote!(#var.as_slice()),
        );
        plan.storage = quote! {
            let mut #buffer = ::prebindgen_runtime::InputBuffer::default();
            let mut #spill = Vec::new();
            #[allow(clippy::needless_late_init)]
            let #var;
        };
        plan.fallible = fallible;
        return Ok(plan);
    }
    let condition = active.rust();
    let array = match ty {
        syn::Type::Reference(r) => r.elem.as_ref(),
        _ => ty,
    };
    let length_check = if let syn::Type::Array(array) = array {
        let expected = &array.len;
        if codec.validates_inputs() {
            quote!(if #length != #expected { return Err("wrong fixed array length".into()); })
        } else {
            TokenStream::new()
        }
    } else {
        TokenStream::new()
    };
    let to_array = if view == SequenceView::Array {
        if codec.validates_inputs() {
            quote!(let #var: #ty = #var.try_into().map_err(|_|"wrong fixed array length".to_string())?;)
        } else {
            quote!(let #var:#ty=unsafe {#var.try_into().unwrap_unchecked()};)
        }
    } else {
        TokenStream::new()
    };
    let value = match view {
        SequenceView::Owned | SequenceView::Array => quote!(#var),
        SequenceView::ArrayReference => {
            if codec.validates_inputs() {
                quote!(<#ty>::try_from(#var.as_slice()).map_err(|_|"wrong fixed array length".to_string())?)
            } else {
                quote!(unsafe {&*(#var.as_ptr() as *const _)})
            }
        }
        SequenceView::Vector => quote!(&#var),
        SequenceView::Slice => quote!(#var.as_slice()),
        SequenceView::Mutable => unreachable!(),
    };
    let borrowed = matches!(
        view,
        SequenceView::ArrayReference | SequenceView::Vector | SequenceView::Slice
    );
    let declaration = quote!(let mut #var:Vec<#element>=Vec::new(););
    let declare = if borrowed {
        quote!()
    } else {
        declaration.clone()
    };
    let direct = quote! {
            #declare
            if #condition { #open #length_check
                #var.reserve_exact(#length);
                for #index in 0..#length {
                    #build
                    let element = #element_value;
                    // reserve_exact(length) covers the whole loop; update len after
                    // each initialized element so ordinary Rust cleanup is sufficient.
                    // Pointer addition is also valid (and a no-op) for ZSTs.
                    #[allow(clippy::zst_offset)]
                    unsafe {
                        let initialized = #var.len();
                        #var.as_mut_ptr().add(initialized).write(element);
                        #var.set_len(initialized + 1);
                    }
                }
            }
    };
    let mut plan = InputPlan::new(node, quote!(#direct #to_array), value);
    plan.fallible = fallible;
    if borrowed {
        plan.storage = declaration;
    }
    Ok(plan)
}

#[allow(clippy::too_many_arguments)]
/// Assemble one sequence output with the selected transport and delivery.
pub fn output<C: Codec>(
    flat: &Flat<C::Schema>,
    codec: &C,
    ty: &Type,
    extra: &C::Extra,
    wire: syn::Ident,
    element: syn::Ident,
    length: syn::Ident,
    index: syn::Ident,
    value: TokenStream,
    borrowed: bool,
    mode: ProjectionMode,
    child: CodecOutputPlan<C>,
    delivery: crate::SequenceDelivery,
    bulk: bool,
) -> Result<CodecOutputPlan<C>> {
    let (element_type, view) =
        prebindgen_flat::collection_parts(ty).ok_or("sequence recipe requires a collection")?;
    validate_element(element_type, Direction::Output)?;
    if view == SequenceView::Mutable {
        return Err("mutable collection outputs are unsupported".into());
    }
    if mode == ProjectionMode::Owned && (borrowed || !view.is_owned()) {
        return Err("owned collection projection cannot consume a borrowed collection".into());
    }
    validate_nested_output(&child)?;
    codec.validate_output(&child)?;
    if child.values.is_empty() && !bulk {
        return Err("collection elements must have at least one wire".into());
    }
    if !child.delivery.statements.is_empty() {
        return Err("collection element delivery belongs to the outer slot".into());
    }
    if bulk {
        require_bulk(codec, Direction::Output)?;
    }
    let request = SequenceOutputRequest {
        flat,
        extra,
        wire: wire.clone(),
        length: length.clone(),
        index: index.clone(),
        element: &child.outcomes.success,
        values: &child.values,
        delivery,
        representation: if bulk {
            Representation::Bulk
        } else {
            Representation::Ordinary
        },
    };
    let collected =
        if mode == ProjectionMode::Owned && view == SequenceView::Owned && !child.fallible {
            codec.collected_sequence_output(&request)?
        } else {
            None
        };
    let collect = collected.is_some();
    let transport = match collected {
        Some(plan) if plan.commit_each && !plan.fallible => plan,
        Some(_) => return Err("collected rows require infallible per-element transfer".into()),
        None => codec.sequence_output(request)?,
    };
    let owner = format_ident!("{wire}_source");
    let commits = format_ident!("{wire}_commits");
    let vector = matches!(view, SequenceView::Owned | SequenceView::Vector);
    // Use standard operations explicitly: extension traits in the including
    // module must not replace length/iteration and violate native row extents.
    let (binding, iterator, extent) = if mode == ProjectionMode::Owned {
        let extent = if vector {
            quote!(::std::vec::Vec::len(&#owner))
        } else {
            quote!(<[#element_type]>::len(&#owner))
        };
        (
            value,
            quote!(::core::iter::IntoIterator::into_iter(#owner)),
            extent,
        )
    } else {
        let slice = quote!(::core::convert::AsRef::<[#element_type]>::as_ref(#owner));
        (
            quote!(&(#value)),
            quote!(<[#element_type]>::iter(#slice)),
            quote!(<[#element_type]>::len(#slice)),
        )
    };
    // Fix the binding's type, rather than relying on a custom Vec name or
    // Deref target to give len and iteration the standard collection semantics.
    let binding = if matches!(view, SequenceView::Owned | SequenceView::Vector) {
        let vector = quote!(::std::vec::Vec<#element_type>);
        let vector = if mode == ProjectionMode::Owned {
            vector
        } else {
            quote!(&#vector)
        };
        quote!(let #owner: #vector = #binding;)
    } else {
        quote!(let #owner = #binding;)
    };
    let prepare = child.statements;
    let child_commit = child.commit;
    let SequenceOutput {
        commit_each,
        fallible,
        metadata,
        wires,
        begin,
        enter,
        store,
        finish,
        values,
        commit,
    } = transport;
    let store = if commit_each {
        let count = std::cell::Cell::new(0);
        let store = prebindgen_conversions::render_template(
            &store,
            &|name| {
                if name == "commit_element" {
                    count.set(count.get() + 1);
                    Ok(quote!(
                        #[allow(clippy::redundant_closure_call, clippy::let_unit_value, clippy::unused_unit)]
                        let _: () = (|| -> () { #child_commit })();
                    ))
                } else {
                    Ok(prebindgen_conversions::template_parameter(name))
                }
            },
            &|count| Ok(prebindgen_conversions::record_input_transfer(count.clone())),
        )?;
        if count.get() != 1 {
            return Err("per-element delivery requires exactly one commit_element marker".into());
        }
        store
    } else {
        quote!(#store #commits.push(move || {#child_commit});)
    };
    let declarations = if commit_each {
        quote!()
    } else {
        quote!(let mut #commits=Vec::with_capacity(#length);)
    };
    let commit_elements = if commit_each {
        quote!()
    } else {
        quote!(for commit in #commits {commit();})
    };
    let rows = if collect {
        quote! {
            let #wire = ::core::iter::Iterator::collect::<::std::vec::Vec<_>>(
                ::core::iter::Iterator::map(
                    ::core::iter::Iterator::enumerate(#iterator),
                    |(#index, #element)| { #enter #prepare #store }
                )
            );
        }
    } else {
        quote!(for (#index,#element) in ::core::iter::Iterator::enumerate(#iterator){ #enter #prepare #store })
    };
    let out: CodecOutputPlan<C> = OutputPlan {
        fallible: child.fallible || fallible,
        context: Default::default(),
        delivery: Default::default(),
        outcomes: prebindgen_conversions::Outcomes {
            success: WireNode::Container {
                wires,
                child: Box::new(child.outcomes.success),
                meta: metadata,
            },
            source_error: None,
            binding_failure: None,
        },
        statements: quote! {
            #binding let #length=#extent; #declarations
            #begin
            #rows
            #finish
        },
        values,
        commit: quote!(#commit #commit_elements),
    };
    codec.validate_output(&out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn row_read_replacement_preserves_raw_pointer_reborrows() {
        let code = replace(
            &quote!(let value = unsafe { &(*pointer) }; consume(raw, value);),
            &[(syn::parse_quote!(raw), quote!(cached))],
        )
        .unwrap();
        assert!(code.to_string().contains(&quote!(&(*pointer)).to_string()));
        assert!(code.to_string().contains("consume (cached , value)"));
    }
}
