//! Generate Rust wrappers and C declarations from exports attached to source functions.
#![warn(missing_docs)]
use prebindgen_conversions::value::Value;
pub use prebindgen_conversions::Access;
#[cfg(test)]
use prebindgen_conversions::OutputConversion;
use prebindgen_conversions::{Conversion, InputConversion, WireKind};
pub use prebindgen_declarations::{
    convert, from, into, sig, try_from, try_into, DeclConvert, DeclConvertSource,
};
use prebindgen_flat::{Flat, Primitive, Result};

mod callback;
pub use callback::CCallback;
mod wire;
pub use wire::CWire;
/// Pointee type and Rust ownership/access mode of a C boundary pointer.
#[derive(Clone, Debug)]
pub struct CPointer {
    /// Rust pointee type used in the ABI and the opaque C type declaration.
    pub ty: syn::Type,
    /// Move transfers ownership; shared/exclusive access carries a non-owning borrow.
    pub access: Access,
}
impl From<prebindgen_conversions::boxed::BoxedWire> for CPointer {
    fn from(value: prebindgen_conversions::boxed::BoxedWire) -> Self {
        Self {
            ty: value.ty,
            access: value.access,
        }
    }
}
mod record;
pub use record::CRecord;
mod tagged;
pub use tagged::{CEnumGroup, CTagged};
mod owned;
pub use owned::COwned;
mod layouts;
pub use layouts::{OpaqueLayout, OpaqueLayouts};
mod bindings;
mod naming;
pub use naming::CNameKind;
mod metadata;
pub use metadata::{
    CBinding, CEnum, CFunction, CFunctionData, CModule, CRepresentation, CSchema, CType,
};
mod borrowed;
mod enums;
mod errors;
mod group;
mod selected;
mod sequence;
use group::validate_layout;
pub use group::{
    CInputWireAnnotation, CInputWireBranch, CInputWireChain, CInputWireContainer, COptional,
    COutputWireAnnotation, COutputWireBranch, COutputWireChain, COutputWireContainer,
};
use prebindgen_conversions::Wire as GenericWire;
use prebindgen_declarations::{
    Alternatives, Codec, Direction, GroupKind, InputLeaf, InputOptional, InputRole,
    OptionalEncoding, OutputLeaf, OutputOptional, Presence, Representation, SequenceInputRequest,
    SequenceOutputRequest, SourceError, SourceErrorPlan, ValueAccess,
};
pub use sequence::CSequence;
mod emission;
pub use emission::CContext;
/// Prepared input tree exposed by input converters.
///
/// Input and output trees cannot be swapped:
/// ```compile_fail
/// use prebindgen_c::{CInputWireNode, COutputWireNode};
/// fn accept_input(_: CInputWireNode) {}
/// let output: COutputWireNode = prebindgen_conversions::WireNode::Leaf(vec![]);
/// accept_input(output);
/// ```
pub type CInputWireNode = prebindgen_conversions::WireNode<
    CWire,
    CInputWireChain,
    CInputWireBranch,
    CInputWireAnnotation,
    CInputWireContainer,
>;
type CInputPlan<WireType> = prebindgen_conversions::InputPlan<
    WireType,
    CContext,
    CInputWireChain,
    CInputWireBranch,
    CInputWireAnnotation,
    CInputWireContainer,
>;
/// Prepared output tree exposed by output converters.
pub type COutputWireNode = prebindgen_conversions::WireNode<
    CWire,
    COutputWireChain,
    COutputWireBranch,
    COutputWireAnnotation,
    COutputWireContainer,
>;
type COutputPlan<WireType> = prebindgen_conversions::OutputPlan<
    WireType,
    CContext,
    COutputWireChain,
    COutputWireBranch,
    COutputWireAnnotation,
    COutputWireContainer,
>;
type CWireNode<Chain, Branch, Annotation, Container> =
    prebindgen_conversions::WireNode<CWire, Chain, Branch, Annotation, Container>;
/// Prepared C parameter conversion.
pub type CInputConverter = CInputPlan<CWire>;
/// Prepared C result conversion.
pub type COutputConverter = COutputPlan<CWire>;
/// Flat source model with C conversion data for wrapper emission.
pub type CBindings = Flat<CSchema>;
type Wire = GenericWire<CWire>;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

/// Conversions and slot glue used by [`Cbindgen`].
/// Prepared code uses explicit emission parameters for the output pointer and
/// result type. The writer supplies these bindings and the error boundary.
/// Use with [`crate::bind_input`] and [`crate::bind_output`]
/// to fill [`CBindings`] manually.
///
/// ```
/// use prebindgen_c::{CInputConfig, COutputConfig, CBindings, Cbindgen, CCodec};
/// use prebindgen_c::{bind_input,bind_output};
/// let source = syn::parse_file("pub fn echo(x: i64) -> i64 { x }")?;
/// let mut flat = CBindings::parse(
///     source.items.into_iter().map(|item| (item, Default::default())),
/// )?;
/// bind_input(&mut flat, &CCodec::raw(), "echo", "x", &CInputConfig::Leaf(prebindgen_c::CInputLeafOp::Value), &())?;
/// bind_output(&mut flat, &CCodec::raw(), "echo", &COutputConfig::Leaf(prebindgen_c::COutputLeafOp::Value), &())?;
/// let generated = Cbindgen::new(flat).build()?;
/// assert!(generated.header.contains("pb_echo("));
/// syn::parse_file(&generated.rust)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct CCodec {
    declared: bool,
}
impl CCodec {
    /// Preserve the low-level raw conversion policy used by manual bindings.
    pub const fn raw() -> Self {
        Self { declared: false }
    }
    /// Apply enum/error/callback declarations stored in Flat during preparation.
    pub const fn declared() -> Self {
        Self { declared: true }
    }
}
fn explicit_copy_error(ty: &syn::Type) -> String {
    format!("borrowed opaque C output `{}` requires an explicit owning copy; select field_self_cloned(), or expose a source reference for a non-owning view", prebindgen_flat::type_key(ty))
}
impl Codec for CCodec {
    type Input = CInputConverter;
    type Output = COutputConverter;

    type InOps = operations::CInputOps;
    type OutOps = operations::COutputOps;
    type CompileState = compilation::CCompileState;

    fn compile_input_tree(
        &self,
        cx: &prebindgen_declarations::Compiler<'_, Self>,
        ty: &syn::Type,
        tree: &operations::CInput,
        extra: &Self::Extra,
        active: &prebindgen_declarations::Condition,
        names: Option<(&syn::Ident, &syn::Ident)>,
    ) -> Result<prebindgen_declarations::CodecInputPlan<Self>> {
        compilation::CCompiler { cx }.input_named(ty, tree, extra, active, names)
    }
    fn compile_output_tree(
        &self,
        cx: &prebindgen_declarations::Compiler<'_, Self>,
        ty: &syn::Type,
        tree: &operations::COutput,
        extra: &Self::Extra,
        value: TokenStream,
        borrowed: bool,
        wire: Option<&syn::Ident>,
    ) -> Result<prebindgen_declarations::CodecOutputPlan<Self>> {
        compilation::CCompiler { cx }.output_named(ty, tree, extra, value, borrowed, wire)
    }
    fn compile_output_root(
        &self,
        cx: &prebindgen_declarations::Compiler<'_, Self>,
        ty: &syn::Type,
        tree: &operations::COutput,
        extra: &Self::Extra,
        value: TokenStream,
        borrowed: bool,
        reference_return: bool,
    ) -> Result<Self::Output> {
        let plan = compilation::CCompiler { cx }.output_root(
            ty,
            tree,
            extra,
            value,
            borrowed,
            reference_return,
        )?;
        cx.finish_output_plan(plan, extra)
    }
    fn compile_output_return(
        &self,
        cx: &prebindgen_declarations::Compiler<'_, Self>,
        ty: &syn::Type,
        tree: &operations::COutput,
        extra: &Self::Extra,
        value: TokenStream,
        borrowed: bool,
    ) -> Result<prebindgen_declarations::CodecOutputPlan<Self>> {
        compilation::CCompiler { cx }.output_return(ty, tree, extra, value, borrowed)
    }

    fn compile_declarations(&self, flat: &mut CBindings, _: &()) -> Result<()> {
        record::compile(flat, self)?;
        errors::compile(flat, self)
    }

    type Schema = CSchema;

    fn binding_failure_layout(&self, _: &()) -> Result<Option<COutputWireNode>> {
        Ok(Some(prebindgen_conversions::WireNode::Leaf(vec![
            prebindgen_conversions::Wire {
                name: syn::parse_quote!(message),
                kind: CWire::Buffer,
            },
        ])))
    }

    fn validates_inputs(&self) -> bool {
        false
    }
    type Extra = ();
    type Context = CContext;
    fn finish_input(&self, plan: &mut CInputPlan<CWire>, _: &()) -> Result<()> {
        validate_layout(&plan.node)
    }
    fn finish_output(&self, plan: &mut COutputPlan<CWire>, _: &()) -> Result<()> {
        validate_layout(&plan.outcomes.success)?;
        plan.commit
            .extend(prebindgen_conversions::template_parameter(
                "output_committed",
            ));
        let mut values: Vec<_> = prebindgen_conversions::match_output_fields(
            plan.outcomes.success.boundary_wires(),
            &plan.values,
        )?
        .into_iter()
        .enumerate()
        .map(|(i, (_, value))| {
            let field = format_ident!("v{i}");
            quote!(#field: #value)
        })
        .collect();
        if values.is_empty() {
            values.push(quote!(unused: 0));
        }
        let result_type = prebindgen_conversions::template_parameter("output_type");
        let out = prebindgen_conversions::template_parameter("output_pointer");
        plan.delivery = prebindgen_conversions::Delivery {
            policy: ::prebindgen_conversions::DeliveryPolicy::Fixed,
            statements: quote!(let result = #result_type { #(#values),* }; std::ptr::write(#out, result);),
            result: quote!(()),
        };
        Ok(())
    }
    fn sequence_input(
        &self,
        request: SequenceInputRequest<'_, Self>,
    ) -> Result<prebindgen_declarations::SequenceInput<CWire, CInputWireContainer>> {
        if !request.view.is_owned() && takes_input_owners(request.element) {
            return Err("borrowed collection inputs cannot consume elements; declare an element constructor using borrowed inputs, or use Vec<T>".into());
        }
        let SequenceInputRequest {
            flat: _,
            extra: _,
            wire,
            length,
            index,
            element,
            representation,
            ..
        } = request;
        if representation == Representation::Bulk {
            return Err("bulk collections are unsupported by this codec".into());
        }

        sequence::input(wire, length, index, element)
    }
    fn collected_sequence_output(
        &self,
        request: &SequenceOutputRequest<'_, Self>,
    ) -> Result<Option<prebindgen_declarations::SequenceOutput<CWire, COutputWireContainer>>> {
        if request.representation != Representation::Ordinary
            || request.delivery == prebindgen_declarations::SequenceDelivery::Callback
            || !matches!(
                request.element,
                prebindgen_conversions::WireNode::Branch {
                    meta: COutputWireBranch::Fields | COutputWireBranch::Values,
                    ..
                }
            )
        {
            return Ok(None);
        }
        sequence::output(
            request.wire.clone(),
            request.length.clone(),
            request.element,
            request.values,
            true,
        )
        .map(Some)
    }
    fn sequence_output(
        &self,
        request: SequenceOutputRequest<'_, Self>,
    ) -> Result<prebindgen_declarations::SequenceOutput<CWire, COutputWireContainer>> {
        let SequenceOutputRequest {
            flat: _,
            extra: _,
            wire,
            length,
            index: _,
            element,
            values,
            delivery,
            representation,
        } = request;
        if representation == Representation::Bulk {
            return Err("bulk collections are unsupported by this codec".into());
        }

        match delivery {
            prebindgen_declarations::SequenceDelivery::Auto
            | prebindgen_declarations::SequenceDelivery::Value => {
                sequence::output(wire, length, element, values, false)
            }
            prebindgen_declarations::SequenceDelivery::Callback => {
                sequence::callback_output(wire, values, element, length)
            }
        }
    }
    fn mapped_error(
        &self,
        _flat: &prebindgen_flat::Flat<Self::Schema>,
        _: &syn::Type,
        message: TokenStream,
        _: &(),
    ) -> Result<TokenStream> {
        let pointer = prebindgen_conversions::template_parameter("error_pointer");
        let reported = prebindgen_conversions::template_parameter("error_reported");
        Ok(
            quote!({if !#pointer.is_null(){unsafe {__pb_report_message(#message,#pointer)};}#reported=true;String::new()}),
        )
    }

    fn input_enum_variants(
        &self,
        request: prebindgen_declarations::InputEnumVariants<'_, Self>,
    ) -> Result<prebindgen_declarations::EnumEncoding<CInputWireBranch>> {
        tagged::encoding(request, Direction::Input, CInputWireBranch::Enum)
    }
    fn output_enum_variants(
        &self,
        request: prebindgen_declarations::OutputEnumVariants<'_, Self>,
    ) -> Result<prebindgen_declarations::EnumEncoding<COutputWireBranch>> {
        tagged::encoding(request, Direction::Output, COutputWireBranch::Enum)
    }
    fn input_enum(
        &self,
        flat: &CBindings,
        ty: &syn::Type,
        _: &(),
        wire: syn::Ident,
        plan: CInputPlan<CWire>,
        active: &prebindgen_declarations::Condition,
        role: InputRole,
    ) -> Result<CInputPlan<CWire>> {
        tagged::input(flat, ty, wire, plan, active, role)
    }
    fn output_enum(
        &self,
        flat: &CBindings,
        ty: &syn::Type,
        _: &(),
        wire: syn::Ident,
        plan: COutputPlan<CWire>,
    ) -> Result<COutputPlan<CWire>> {
        tagged::output(flat, ty, wire, plan)
    }

    fn input_selector(&self, _: &()) -> Result<CWire> {
        Ok(CWire::scalar(Primitive::I32))
    }
    fn output_selector(&self, _: &()) -> Result<CWire> {
        Ok(CWire::scalar(Primitive::I32))
    }
    fn output_consumes(
        &self,
        _flat: &prebindgen_flat::Flat<Self::Schema>,
        ty: &syn::Type,
        _: &(),
    ) -> bool {
        if self.declared {
            if let Some(inner) = prebindgen_declarations::option_inner(ty) {
                return self.output_consumes(_flat, inner, &());
            }
            if self.enum_mapping(_flat, ty).is_some() {
                return false;
            }
        }

        if let Some(inner) = prebindgen_declarations::option_inner(ty) {
            return self.output_consumes(_flat, inner, &());
        }
        // Text and bytes own their storage just like opaque objects. Treating
        // them as observations silently cloned them when another view was added.
        !matches!(ty, syn::Type::Reference(_))
            && (owned::native_output(_flat, ty) || !matches!(Value::of(ty), Some(Value::Scalar(_))))
    }

    fn input_leaf(&self, request: InputLeaf<'_, Self>) -> Result<CInputPlan<CWire>> {
        self.input_value(request)
    }

    fn input_borrowed_sequence(
        &self,
        flat: &CBindings,
        ty: &syn::Type,
        _: &(),
        wire: syn::Ident,
        var: syn::Ident,
        element: &operations::CInput,
        active: &prebindgen_declarations::Condition,
    ) -> Result<Option<CInputPlan<CWire>>> {
        borrowed::input_sequence(flat, ty, wire, var, element, active).map(Some)
    }

    fn output_leaf(&self, request: OutputLeaf<'_, Self>) -> Result<COutputPlan<CWire>> {
        let OutputLeaf {
            flat: _flat,
            ty,
            extra: _,
            wire: w,
            value: v,
            access,
            representation,
        } = request;
        let borrowed = access.is_shared();
        if representation == Representation::Bulk {
            return Err("bulk outputs are unsupported by this codec".into());
        }
        // A shared projection of a stored &mut T only yields &&mut T.
        if borrowed && matches!(ty, syn::Type::Reference(r) if r.mutability.is_some()) {
            return Err("cannot expose a mutable reference through a shared borrow".into());
        }
        if self.declared && prebindgen_declarations::option_inner(ty).is_some() {
            return Err("resolve Optional operations before leaf compilation".into());
        }
        if let Some((name, mapping)) = self.enum_mapping(_flat, ty) {
            if matches!(ty,syn::Type::Reference(r) if r.mutability.is_some()) {
                return Err("mutable-reference outputs are unsupported".into());
            }
            return Ok(prebindgen_declarations::enum_output(
                mapping,
                w,
                v,
                Self::enum_wire(name, mapping),
            ));
        }

        if let Some(record) = record::declaration(_flat, ty) {
            return record::output(record, ty, w, v, borrowed);
        }
        if let Some(owner) = owned::declaration(_flat, ty) {
            if let syn::Type::Reference(r) = ty {
                let access = if r.mutability.is_some() {
                    Access::Exclusive
                } else {
                    Access::Shared
                };
                let value = if borrowed { quote!(*#v) } else { v };
                return Ok(owned::borrowed(owner, w, value, access));
            }
            if borrowed {
                return Err(explicit_copy_error(ty));
            }
            return Ok(owned::output(owner, w, v));
        }
        if owned::pointer_declared(_flat, ty) {
            if let syn::Type::Reference(r) = ty {
                return Ok(self
                    .output_return_reference(_flat, r, &(), w, v)?
                    .expect("declared opaque reference"));
            }
            if borrowed {
                return Err(explicit_copy_error(ty));
            }
            return Ok(owned_pointer_output(ty, w, v).0);
        }
        if prebindgen_flat::cow_parts(ty).is_some() {
            let kind = if prebindgen_flat::is_cow_bytes(ty) {
                "Cow byte"
            } else {
                "Cow"
            };
            return Err(format!("C {kind} outputs require an explicit native owner or source conversion; there is no implicit owning copy or escaping temporary view"));
        }
        if let syn::Type::Reference(r) = ty {
            let payload = prebindgen_flat::type_key(&r.elem);
            if payload == "[u8]" || (payload == "str" && r.mutability.is_none()) {
                return Ok(byte_view(w, v, r.mutability.is_some()));
            }
        }
        if matches!(ty, syn::Type::Reference(r) if prebindgen_flat::box_inner(&r.elem).is_some() || prebindgen_flat::cow_parts(&r.elem).is_some())
        {
            return Err("references to source wrappers require an explicit representation".into());
        }
        if prebindgen_flat::sequence_parts(ty).is_some() {
            return Err("collections require a Sequence recipe, not an opaque leaf; use an alias for opaque storage".into());
        }
        if let syn::Type::Reference(reference) = ty {
            if reference.mutability.is_some() {
                return Err("mutable-reference outputs are unsupported".into());
            }
            let value = if borrowed { quote!(*#v) } else { v };
            return CCodec::raw().output_leaf(OutputLeaf::new(
                _flat,
                &reference.elem,
                &(),
                w,
                value,
                ValueAccess::Shared,
            ));
        }
        if prebindgen_declarations::option_inner(ty).is_some() {
            return Err("resolve Optional operations before leaf compilation".into());
        }
        match Value::of(ty) {
            Some(Value::Scalar(p)) => {
                let mut plan = prebindgen_conversions::value::output(
                    ty,
                    w,
                    v,
                    borrowed,
                    |v| encode_scalar(p, v),
                    CWire::scalar(p),
                )?;
                plan.fallible = false;
                Ok(plan)
            }
            Some(_) => {
                if borrowed {
                    return Err(explicit_copy_error(ty));
                }
                // The buffer stays owned by Rust until every output is delivered.
                let mut out = prebindgen_conversions::value::output(
                    ty,
                    w.clone(),
                    v,
                    borrowed,
                    |v| quote!(::core::convert::Into::<Vec<u8>>::into(#v).into_boxed_slice()),
                    CWire::Buffer,
                )?;
                out.fallible = false;
                let buffer_type = prebindgen_conversions::template_parameter("buffer_type");
                let guard = format_ident!("{w}_owner");
                out.statements
                    .extend(quote!(let #w = Box::into_raw(#w); let #guard = __PbOutputOwner(#w);));
                out.values = vec![(
                    w.clone(),
                    quote!(#buffer_type {data: #w as *const u8, len: #w.len()}),
                )];
                out.commit = quote!(::core::mem::forget(#guard););
                Ok(out)
            }
            None => {
                if borrowed {
                    return Err(explicit_copy_error(ty));
                }
                Ok(owned_pointer_output(ty, w, v).0)
            }
        }
    }

    fn output_projected(
        &self,
        request: OutputLeaf<'_, Self>,
        projection: &prebindgen_declarations::Projection,
    ) -> Result<COutputPlan<CWire>> {
        let OutputLeaf {
            flat,
            ty,
            extra: _,
            wire,
            mut value,
            representation,
            ..
        } = request;
        if representation == Representation::Bulk {
            return Err("bulk outputs are unsupported by this codec".into());
        }
        if let Some((name, mapping)) = self.enum_mapping(flat, ty) {
            if !projection.fields.is_empty() {
                return Err("enum values do not have projection fields".into());
            }
            if matches!(ty,syn::Type::Reference(r) if r.mutability.is_some()) {
                return Err("mutable-reference outputs are unsupported".into());
            }
            return Ok(prebindgen_declarations::enum_output(
                mapping,
                wire,
                value,
                Self::enum_wire(name, mapping),
            ));
        }

        use prebindgen_declarations::ProjectionMode;
        if !projection.fields.is_empty() {
            return Err("opaque/scalar output projection has field overrides".into());
        }
        let borrowed = projection.mode == ProjectionMode::Borrowed;
        let mut payload = ty;
        while let syn::Type::Reference(reference) = payload {
            if !borrowed {
                return Err("owned projection cannot consume a reference payload".into());
            }
            if reference.mutability.is_some() {
                return Err("mutable-reference outputs are unsupported".into());
            }
            if matches!(reference.elem.as_ref(), syn::Type::Slice(_))
                || matches!(reference.elem.as_ref(),syn::Type::Path(p) if p.path.is_ident("str"))
            {
                break;
            }
            payload = &reference.elem;
            value = quote!(*(#value));
        }
        if borrowed {
            let owned_buffer: Option<(syn::Type, TokenStream)> = match payload {
                syn::Type::Reference(r) if prebindgen_flat::type_key(&r.elem) == "str" => Some((
                    syn::parse_quote!(String),
                    quote!(::std::borrow::ToOwned::to_owned(::core::convert::AsRef::<str>::as_ref(#value))),
                )),
                syn::Type::Reference(r) if prebindgen_flat::type_key(&r.elem) == "[u8]" => Some((
                    syn::parse_quote!(Vec<u8>),
                    quote!(::std::borrow::ToOwned::to_owned(::core::convert::AsRef::<[u8]>::as_ref(#value))),
                )),
                _ => None,
            };
            if let Some((ty, value)) = owned_buffer {
                return CCodec::raw().output_leaf(OutputLeaf::new(
                    flat,
                    &ty,
                    &(),
                    wire,
                    value,
                    ValueAccess::Owned,
                ));
            }
        }
        if borrowed
            && (owned::declaration(flat, payload).is_some()
                || owned::pointer_declared(flat, payload)
                || !matches!(Value::of(payload), Some(Value::Scalar(_))))
        {
            return CCodec::raw().output_leaf(OutputLeaf::new(
                flat,
                payload,
                &(),
                wire,
                quote!(::core::clone::Clone::clone(#value)),
                ValueAccess::Owned,
            ));
        }
        CCodec::raw().output_leaf(OutputLeaf::new(
            flat,
            payload,
            &(),
            wire,
            value,
            if borrowed {
                ValueAccess::Shared
            } else {
                ValueAccess::Owned
            },
        ))
    }

    fn output_return_reference(
        &self,
        flat: &CBindings,
        reference: &syn::TypeReference,
        _: &(),
        wire: syn::Ident,
        value: TokenStream,
    ) -> Result<Option<COutputPlan<CWire>>> {
        let ty = &*reference.elem;
        if prebindgen_flat::cow_parts(ty).is_some() || prebindgen_flat::box_inner(ty).is_some() {
            return Ok(None);
        }
        if let Some(record) = record::declaration(flat, ty) {
            return record::output(
                record,
                &syn::Type::Reference(reference.clone()),
                wire,
                value,
                false,
            )
            .map(Some);
        }
        if let Some(owner) = owned::declaration(flat, ty) {
            return Ok(Some(owned::borrowed(
                owner,
                wire,
                value,
                if reference.mutability.is_some() {
                    Access::Exclusive
                } else {
                    Access::Shared
                },
            )));
        }
        let payload = prebindgen_flat::type_key(ty);
        if payload == "[u8]" || (payload == "str" && reference.mutability.is_none()) {
            return Ok(Some(byte_view(wire, value, reference.mutability.is_some())));
        }
        // Scalars, enums and buffers retain their value conversions. Only an
        // opaque source type has an address-preserving C representation.
        if !owned::pointer_declared(flat, ty)
            && (!matches!(ty, syn::Type::Path(_))
                || prebindgen_flat::type_key(ty) == "str"
                || Value::of(ty).is_some()
                || prebindgen_flat::sequence_parts(ty).is_some()
                || prebindgen_flat::option_inner(ty).is_some()
                || flat
                    .type_info(ty)
                    .ok()
                    .is_some_and(|t| t.metadata.enumeration().is_some()))
        {
            return Ok(None);
        }
        let access = if reference.mutability.is_some() {
            Access::Exclusive
        } else {
            Access::Shared
        };
        let kind = CWire::pointer(CPointer {
            ty: ty.clone(),
            access,
        });
        let pointer_type = kind.rust_type();
        Ok(Some(COutputPlan {
            fallible: false,
            context: Default::default(),
            delivery: Default::default(),
            commit: TokenStream::new(),
            outcomes: prebindgen_conversions::Outcomes {
                success: prebindgen_conversions::WireNode::Leaf(vec![Wire {
                    name: wire.clone(),
                    kind,
                }]),
                source_error: None,
                binding_failure: None,
            },
            statements: quote!(let #wire: #pointer_type = #value as #pointer_type;),
            values: vec![(wire.clone(), quote!(#wire))],
        }))
    }

    fn output_borrowed_sequence(
        &self,
        flat: &CBindings,
        ty: &syn::Type,
        _: &(),
        wire: syn::Ident,
        value: TokenStream,
        element: &operations::COutput,
        delivery: prebindgen_declarations::SequenceDelivery,
        temporary: bool,
    ) -> Result<Option<COutputPlan<CWire>>> {
        borrowed::sequence(flat, ty, wire, value, element, delivery, temporary)
    }

    fn output_owner(
        &self,
        flat: &CBindings,
        ty: &syn::Type,
        _: &(),
        wire: syn::Ident,
        value: TokenStream,
    ) -> Result<Option<(COutputPlan<CWire>, TokenStream)>> {
        if let Some(owner) = owned::declaration(flat, ty).filter(|_| owned::std_owner(ty)) {
            let ident = owner.ident();
            let mut plan = owned::output(owner, wire.clone(), value.clone());
            plan.statements = quote!(let mut #wire=#ident::guard(#value););
            let pointer = quote!(::core::ptr::addr_of_mut!(#wire.0).cast::<#ty>());
            return Ok(Some((plan, pointer)));
        }
        if flat
            .type_info(ty)
            .ok()
            .and_then(|t| t.metadata.pointer())
            .is_none()
        {
            return Ok(None);
        }
        Ok(Some(owned_pointer_output(ty, wire, value)))
    }

    fn validate_owner_getter(
        &self,
        flat: &CBindings,
        ty: &syn::Type,
        getter: &str,
        plan: &COutputPlan<CWire>,
    ) -> Result<()> {
        if let Some(owner) = owned::declaration(flat, ty) {
            let has_loan = borrowed::has_loans(&plan.outcomes.success);
            let generated_view = owned::std_owner(&owner.ty)
                && (matches!(
                    prebindgen_flat::type_key(&owner.ty).as_str(),
                    "String" | "Vec < u8 >"
                ) || prebindgen_flat::sequence_parts(&owner.ty).is_some_and(|(element, _)| {
                    borrowed::primitive(element, &flat.types).is_some()
                        || record::direct(element, &flat.types).is_some()
                }));
            let heap_view = (generated_view && owner.helper("view") == getter)
                || (prebindgen_flat::type_key(&owner.ty) == "Vec < u8 >"
                    && owner.helper("view_mut") == getter);
            if has_loan && !heap_view {
                return Err("inline owner getter loans require a generated heap view accessor; a reference into the movable descriptor cannot escape".into());
            }
        }
        Ok(())
    }
    fn validate_getter_output(
        &self,
        _flat: &CBindings,
        _receiver: &syn::Type,
        borrowed: bool,
        ty: &syn::Type,
        plan: &COutputPlan<CWire>,
        _: &(),
    ) -> Result<()> {
        let mut reference_type = ty;
        while let Some(inner) = prebindgen_flat::option_inner(reference_type)
            .or_else(|| prebindgen_flat::box_inner(reference_type))
        {
            reference_type = inner;
        }
        if matches!(reference_type,syn::Type::Reference(r) if r.lifetime.as_ref().is_some_and(|l| l.ident=="static"))
        {
            return Ok(());
        }
        let loans = borrowed::has_loans(&plan.outcomes.success);
        if loans && !borrowed {
            return Err("a borrowed getter output requires its opaque owner to be returned with field_self_into(); a temporary owner cannot lend output storage; use a generated heap view accessor with its inline owner, or borrow an owner already stored by C".into());
        }
        Ok(())
    }

    fn validate_input(&self, plan: &prebindgen_declarations::CodecInputPlan<Self>) -> Result<()> {
        sequence::validate_buffered(&plan.node)?;
        crate::group::validate_layout(&plan.node)
    }
    fn validate_output(&self, plan: &prebindgen_declarations::CodecOutputPlan<Self>) -> Result<()> {
        sequence::callback_delivery(&plan.outcomes.success)?;
        for error in plan
            .outcomes
            .source_error
            .iter()
            .chain(plan.outcomes.binding_failure.iter())
        {
            sequence::validate_buffered(error)?;
        }
        for node in std::iter::once(&plan.outcomes.success)
            .chain(plan.outcomes.source_error.iter())
            .chain(plan.outcomes.binding_failure.iter())
        {
            crate::group::validate_layout(node)?;
        }
        prebindgen_conversions::match_output_fields(
            plan.outcomes.success.boundary_wires(),
            &plan.values,
        )?;
        Ok(())
    }

    fn input_group(&self, kind: GroupKind) -> Result<CInputWireBranch> {
        Ok(match kind {
            GroupKind::Values => CInputWireBranch::Values,
            GroupKind::Fields => CInputWireBranch::Fields,
        })
    }
    fn output_group(&self, kind: GroupKind) -> Result<COutputWireBranch> {
        Ok(match kind {
            GroupKind::Values => COutputWireBranch::Values,
            GroupKind::Fields => COutputWireBranch::Fields,
        })
    }
    fn input_field(&self, name: &syn::Ident) -> Result<CInputWireAnnotation> {
        Ok(CInputWireAnnotation::Field(name.clone()))
    }
    fn output_field(&self, name: &syn::Ident) -> Result<COutputWireAnnotation> {
        Ok(COutputWireAnnotation::Field(name.clone()))
    }
    fn input_optional(
        &self,
        request: InputOptional<'_, Self>,
    ) -> Result<OptionalEncoding<CWire, CInputWireChain>> {
        group::prepare_optional(request, Direction::Input, CInputWireChain::Optional)
    }
    fn output_optional(
        &self,
        request: OutputOptional<'_, Self>,
    ) -> Result<OptionalEncoding<CWire, COutputWireChain>> {
        group::prepare_optional(request, Direction::Output, COutputWireChain::Optional)
    }
    fn alternatives(&self, request: Alternatives<'_, Self>) -> Result<CInputWireBranch> {
        group::validate_selector(request.selector)?;
        for arm in request.arms {
            group::retire_niches(arm, None)?;
        }
        Ok(CInputWireBranch::Alternatives)
    }
    fn source_error(&self, request: SourceError<'_, Self>) -> Result<SourceErrorPlan<Self>> {
        if self.declared {
            if let Some(binding) = request
                .flat
                .type_info(request.ty)
                .ok()
                .and_then(|t| t.metadata.error.as_ref())
            {
                if request.message.is_some() {
                    return Err("structured C errors cannot also select a message mapper".into());
                }
                let helper = errors::helper(&binding.name);
                let pointer = prebindgen_conversions::template_parameter("error_pointer");
                let reported = prebindgen_conversions::template_parameter("error_reported");
                let value = request.value;
                return Ok(SourceErrorPlan {
                    payload: binding.plan()?.outcomes.success.clone(),
                    propagate: quote!({unsafe {#helper(#value,#pointer,&mut #reported)}?;#reported=true;String::new()}),
                });
            }
        }
        prebindgen_declarations::prepare_mapped_source_error(self, request)
    }
    fn input_arrow(
        &self,
        request: prebindgen_declarations::InputArrow<'_, Self>,
    ) -> Result<CInputPlan<CWire>> {
        if !self.declared {
            return Err("configured callbacks are unsupported by this codec".into());
        }
        let configuration = request.operation.bound_callback();
        if configuration.foreign.is_some()
            || configuration.namespace.is_some()
            || configuration.explicit_return
        {
            return Err("configured callbacks are unsupported by the C adapter".into());
        }
        callback::input(request)
    }
}

impl CCodec {
    fn input_value(&self, request: InputLeaf<'_, Self>) -> Result<CInputPlan<CWire>> {
        let InputLeaf {
            flat: _flat,
            ty,
            extra: _,
            wire: w,
            target: v,
            active,
            representation,
            role,
            ..
        } = request;
        if representation == Representation::Bulk {
            return Err("bulk inputs are unsupported by this codec".into());
        }
        if let Some(inner) = uninit_target(ty) {
            if role != InputRole::Parameter
                || matches!(ty, syn::Type::Reference(r) if r.lifetime.as_ref().is_some_and(|l| l.ident == "static"))
            {
                return Err(
                    "C MaybeUninit storage requires a call-scoped mutable parameter".into(),
                );
            }
            let owner = _flat
                .type_info(inner)
                .ok()
                .and_then(|info| info.metadata.owned())
                .filter(|owner| owner.explicit);
            let kind = if let Some(record) = record::direct(inner, &_flat.types).cloned() {
                CWire::Record {
                    record,
                    access: Access::Exclusive,
                    by_value: false,
                }
            } else if let Some(owner) = owner {
                CWire::Owned {
                    owner: owner.clone(),
                    access: Access::Exclusive,
                    by_value: false,
                }
            } else if let Some(primitive) = borrowed::primitive(inner, &_flat.types) {
                CWire::UninitScalar { primitive }
            } else {
                return Err(format!(
                    "C MaybeUninit storage for `{}` requires a directly compatible scalar, direct record or an explicit opaque_owned_struct",
                    prebindgen_flat::type_key(inner)
                ));
            };
            // MaybeUninit<T> has T's size and alignment and permits uninitialized bytes.
            // Cast the caller pointer before forming a reference, even for an inline owner.
            let code = quote!(let #v: #ty = unsafe { &mut *#w.cast() };);
            return Ok(CInputPlan::new(
                prebindgen_conversions::WireNode::Leaf(vec![Wire { name: w, kind }]),
                code,
                quote!(#v),
            ));
        }
        if self.declared {
            if prebindgen_flat::callback_signature(ty)?.is_some() {
                return Err("resolve Callback operations before leaf compilation".into());
            }
            if prebindgen_declarations::option_inner(ty).is_some() {
                return Err("resolve Optional operations before leaf compilation".into());
            }
            if let Some((name, mapping)) = self.enum_mapping(_flat, ty) {
                let decode = {
                    let ty = &mapping.ty;
                    let arms = mapping
                        .variants
                        .iter()
                        .map(|(name, tag)| quote!(#tag=>#ty::#name));
                    quote!(match #w {#(#arms,)* _=>unsafe {::core::hint::unreachable_unchecked()}})
                };
                let borrowed = matches!(ty, syn::Type::Reference(_));
                let (storage, code, value) = if borrowed {
                    (
                        quote!(#[allow(unused_mut,unused_assignments)] let mut #v=None;),
                        quote!(#v=Some(#decode);),
                        quote!(#v.as_ref().expect("active enum")),
                    )
                } else {
                    (quote!(), quote!(let #v=#decode;), quote!(#v))
                };
                let mut plan = CInputPlan::new(
                    prebindgen_conversions::WireNode::Leaf(vec![Wire {
                        name: w,
                        kind: Self::enum_wire(name, mapping),
                    }]),
                    code,
                    value,
                );
                plan.storage = storage;
                plan.fallible = false;
                return Ok(plan);
            }
            if role == InputRole::CallbackResult && !matches!(ty, syn::Type::Reference(_)) {
                if let Some(owner) = owned::declaration(_flat, ty).filter(|o| o.explicit) {
                    return owned::input(owner, ty, w, v, active, true);
                }
            }
        }

        if matches!(ty,syn::Type::Reference(reference) if reference.lifetime.as_ref().is_some_and(|l|l.ident=="static"))
        {
            return Err("C input leaves cannot promise a 'static reference lifetime".into());
        }
        if prebindgen_declarations::option_inner(ty).is_some() {
            return Err("resolve Optional operations before leaf compilation".into());
        }
        if let Some(record) = record::declaration(_flat, ty) {
            return record::input(record, ty, w, v, role);
        }
        if let Some(owner) =
            owned::declaration(_flat, ty).filter(|o| o.explicit || role == InputRole::EnumField)
        {
            return owned::input(owner, ty, w, v, active, false);
        }
        if owned::pointer_declared(_flat, ty) {
            let slot = format_ident!("{w}_enum_slot");
            let mut plan = prebindgen_conversions::boxed::input(
                &prebindgen_conversions::boxed::Storage::Direct,
                ty,
                w,
                v,
                |b| CWire::pointer(b.into()),
            )?;
            if role == InputRole::EnumField && !matches!(ty, syn::Type::Reference(_)) {
                plan.code = prebindgen_conversions::render_template(
                    &plan.code,
                    &|name| Ok(prebindgen_conversions::template_parameter(name)),
                    &|count| {
                        let transfer = prebindgen_conversions::record_input_transfer(count.clone());
                        Ok(
                            quote!(unsafe{::core::ptr::write(#slot,::core::ptr::null_mut());} #transfer),
                        )
                    },
                )?;
            }
            return Ok(plan);
        }
        if prebindgen_flat::cow_parts(ty).is_some() {
            let kind = if prebindgen_flat::is_cow_bytes(ty) {
                "Cow byte"
            } else {
                "Cow"
            };
            return Err(format!("C {kind} inputs require an explicit native owner or source constructor; implicit owned Cow construction is unsupported"));
        }
        if matches!(ty, syn::Type::Reference(r) if prebindgen_flat::box_inner(&r.elem).is_some() || prebindgen_flat::cow_parts(&r.elem).is_some())
        {
            return Err("references to source wrappers require an explicit representation".into());
        }
        if matches!(ty, syn::Type::Reference(r) if r.mutability.is_some()
            && matches!(r.elem.as_ref(), syn::Type::Slice(slice)
                if Primitive::from_type(&slice.elem) == Some(Primitive::U8)))
        {
            return borrowed::input_sequence(
                _flat,
                ty,
                w,
                v,
                &operations::CInput::Leaf(CInputLeafOp::Value),
                active,
            );
        }
        if prebindgen_flat::sequence_parts(ty).is_some() {
            return Err("collections require a Sequence recipe, not an opaque leaf; use an alias for opaque storage".into());
        }
        if matches!(ty,syn::Type::Reference(r) if r.mutability.is_none()
            && matches!(Value::of(&r.elem),Some(Value::Text | Value::Bytes)))
        {
            return Err(format!("shared C input `{}` cannot construct an owning buffer implicitly; use &str / &[u8], a native opaque owner input, or explicitly select expand_param!({}).reconstruct()", prebindgen_flat::type_key(ty),prebindgen_flat::type_key(ty)));
        }
        let (decode, kind) = match Value::of(ty) {
            Some(Value::Scalar(p)) => (decode_scalar(p, &w), CWire::scalar(p)),
            // Text and bytes borrow the caller's buffer; owned targets copy it.
            Some(value @ (Value::Text | Value::Bytes)) => {
                (sequence::decode_buffer(value, &w), CWire::Buffer)
            }
            None => {
                return prebindgen_conversions::boxed::input(
                    &prebindgen_conversions::boxed::Storage::Direct,
                    ty,
                    w,
                    v,
                    |b| CWire::pointer(b.into()),
                )
            }
        };
        let mut plan = prebindgen_conversions::value::input(ty, w, v, decode, kind)?;
        plan.fallible = false;
        Ok(plan)
    }
}

// Every C opaque allocation has the direct Box<T> layout. Keep ownership in a
// raw-pointer guard so packet delivery and commit never retag a live Box after
// its address (or an interior address) has been placed in a result packet.
fn owned_pointer_output(
    ty: &syn::Type,
    wire: syn::Ident,
    value: TokenStream,
) -> (COutputPlan<CWire>, TokenStream) {
    let guard = format_ident!("{wire}_owner");
    (
        COutputPlan {
            fallible: false,
            context: Default::default(),
            delivery: Default::default(),
            outcomes: prebindgen_conversions::Outcomes {
                success: prebindgen_conversions::WireNode::Leaf(vec![Wire {
                    name: wire.clone(),
                    kind: CWire::pointer(CPointer {
                        ty: ty.clone(),
                        access: Access::Move,
                    }),
                }]),
                source_error: None,
                binding_failure: None,
            },
            statements: quote!(let #wire: *mut #ty = Box::into_raw(Box::new(#value)); let #guard = __PbOutputOwner(#wire);),
            values: vec![(wire.clone(), quote!(#wire))],
            commit: quote!(::core::mem::forget(#guard);),
        },
        quote!(#wire),
    )
}
fn decode_scalar(p: Primitive, w: &syn::Ident) -> TokenStream {
    let ty = p.rust_type();
    match p {
        Primitive::Bool => quote!(#w != 0),
        Primitive::Char => quote!(unsafe {char::from_u32_unchecked(#w)}),
        Primitive::I128 | Primitive::U128 => {
            quote!(((u128::from(#w.hi) << 64) | u128::from(#w.lo)) as #ty)
        }
        _ => quote!(#w),
    }
}
fn encode_scalar(p: Primitive, v: TokenStream) -> TokenStream {
    let wide_integer_type = prebindgen_conversions::template_parameter("wide_integer_type");
    match p {
        Primitive::Bool => quote!(u8::from(#v)),
        Primitive::Char => quote!((#v) as u32),
        Primitive::I128 | Primitive::U128 => {
            quote!({ let bits = (#v) as u128; #wide_integer_type { hi: (bits >> 64) as u64, lo: bits as u64 } })
        }
        _ => v,
    }
}
/// Configure C bindings, using typed opaque pointers for foreign values.
///
/// Start with captured source via [`Self::builder`] and [`Self::source`], or a
/// flat model via [`Self::new`]. With captured source, declare each
/// exported function. In either case, declare each opaque pointee type.
/// Conversion declarations use [`crate::CSourceResolver`]. When reading
/// captured source, add the source crate as both a build dependency and a normal
/// dependency: generation reads its captures, and generated code calls its functions.
///
/// ```
/// use prebindgen_c::{CInput, COutput, CBindings, Cbindgen};
/// use prebindgen_c::fun;
/// let source = syn::parse_file("pub fn add(a: i64, b: i64) -> i64 { a + b }")?;
/// let flat = CBindings::parse(
///     source.items.into_iter().map(|item| (item, Default::default())),
/// )?;
/// let generated = Cbindgen::new(flat)
///     .prefix("demo")
///     .function(fun!(add))
///     .build()?;
/// assert!(generated.header.contains("demo_add("));
/// syn::parse_file(&generated.rust)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// Non-Result calls return their first boundary value directly and write any
/// additional values through output pointers. Unit returns void. Fallible
/// conversions require explicit [`Self::panic`] and abort on failure; source
/// panics also abort. Destructors return void. Result calls report failures
/// through their explicit error output.
/// C inputs are trusted. Each owned input transfers during conversion.
/// Later failures do not restore consumed inputs. References borrow for the
/// call and require the caller to obey Rust aliasing and lifetime rules.
/// Result calls use an optional explicit error output, with owned messages or a
/// declared error record. A success wire with an available niche is returned
/// directly; otherwise the return is bool and success values use output pointers.
/// Unit success needs no output pointer. Consuming Result calls additionally
/// require a `size_t` ownership output counting consumed owned values in
/// argument, row and field order, including on failure.
/// Owned returned pointers, buffers and errors require their matching destructors.
/// Direct reference returns of opaque types use non-owning pointers: `const` for
/// shared references and mutable for exclusive references. Options use null for absence.
/// Never destroy or consume these pointers; keep their
/// source storage alive and at a stable address, respecting Rust's aliasing rules.
/// Mutable loans require exclusive access while in use. Compatible numeric slices
/// and fixed arrays borrow caller storage directly. Supply the exact array length.
/// A callback can borrow an opaque value mutably only during that invocation.
/// Getter expansions retain
/// their existing ownership policy; mutable getter results remain unsupported.
pub struct Cbindgen {
    flat: Option<CBindings>,
    sources: prebindgen::Sources,
    conversions: Vec<prebindgen_declarations::DeclConvert>,
    inputs: Vec<crate::CInputConfig>,
    outputs: Vec<crate::COutputConfig>,
    error_mappers: Vec<(syn::Type, String)>,
    functions: Vec<crate::DeclCFunction>,
    constants: Vec<String>,
    prefix: String,
    naming: naming::Naming,
    pointers: Vec<(String, syn::Type)>,
    owned: Vec<(String, syn::Type, OpaqueLayout, Option<String>)>,
    layout_file: Option<std::path::PathBuf>,
    layout_data: Option<OpaqueLayouts>,
    layout_sources: Vec<prebindgen::Source>,
    target: Option<String>,
    enums: Vec<(String, syn::Type)>,
    tagged: Vec<(String, syn::Type)>,
    records: Vec<(String, syn::Type, bool)>,
    errors: Vec<(String, syn::Type)>,
    panics: std::collections::BTreeSet<String>,
}
impl Cbindgen {
    /// Create an unconfigured builder with the symbol prefix `pb`.
    pub fn builder() -> Self {
        Self {
            flat: None,
            sources: Default::default(),
            conversions: Vec::new(),
            inputs: Vec::new(),
            outputs: Vec::new(),
            error_mappers: Vec::new(),
            functions: Vec::new(),
            constants: Vec::new(),
            prefix: "pb".into(),
            naming: Default::default(),
            pointers: Vec::new(),
            owned: Vec::new(),
            layout_file: None,
            layout_data: None,
            layout_sources: Vec::new(),
            target: None,
            enums: Vec::new(),
            tagged: Vec::new(),
            records: Vec::new(),
            errors: Vec::new(),
            panics: Default::default(),
        }
    }
    /// Append a capture directory (the crate's `PREBINDGEN_OUT_DIR`).
    ///
    /// Repeated calls accumulate instead of replacing the previous path.
    /// Each dependency needs a unique Rust name. Selected declarations must
    /// be unambiguous across captures (see [`Flat::parse_selected`]).
    /// Capture directories cannot be combined with a flat model.
    pub fn source(mut self, path: impl AsRef<std::path::Path>) -> Self {
        self.sources.push(path, None);
        self
    }

    /// Like [`Self::source`], using the dependency name from the binding
    /// crate's Cargo.toml for this directory's Rust paths and feature guard.
    pub fn source_named(
        mut self,
        path: impl AsRef<std::path::Path>,
        crate_name: impl Into<String>,
    ) -> Self {
        self.sources.push(path, Some(crate_name.into()));
        self
    }

    /// Select a type's canonical single-value input/output representations.
    pub fn convert(mut self, declaration: prebindgen_declarations::DeclConvert) -> Self {
        self.conversions.push(declaration);
        self
    }
    /// Register a boundary expansion using the declaration syntax.
    /// The builder is consumed directly into its Input/Output tree.
    pub fn expand(self, decl: impl Into<crate::DeclCExpand>) -> Self {
        use crate::DeclCExpand;
        match decl.into() {
            DeclCExpand::Param(decl) => self.input(decl),
            DeclCExpand::Return(decl) => self.output(decl),
            DeclCExpand::Error(decl) => self.error_mapper(decl.ty, decl.mapper),
        }
    }
    /// Register a type-wide input or output expansion, built with `expand_param!`
    /// or `expand_return!`.
    ///
    /// Per-function overrides replace this default; duplicate defaults are rejected
    /// by [`Self::build`]. Registration order does not affect type lookup.
    pub fn input(mut self, tree: impl Into<crate::CInputConfig>) -> Self {
        self.inputs.push(tree.into());
        self
    }
    /// Register a type-wide direct output conversion tree.
    pub fn output(mut self, tree: impl Into<crate::COutputConfig>) -> Self {
        self.outputs.push(tree.into());
        self
    }
    /// Select caller-owned C-string errors (`char **error`) for Result returns
    /// using `ty`, with a default source error-message mapper.
    /// The helper takes exactly E or &E and returns String. A function's
    /// `on_error(...)` overrides this default. Duplicate resolved types are rejected.
    pub fn error_mapper(mut self, ty: syn::Type, mapper: impl Into<crate::DeclCFunction>) -> Self {
        self.error_mappers.push((ty, mapper.into().source_name()));
        self
    }

    /// Deliver this declared record error by value through an optional C
    /// error output pointer. Its fields use ordinary output declarations. The
    /// source type must implement `From<String>` for binding failures.
    pub fn error(mut self, name: &str, ty: syn::Type) -> Self {
        self.errors.push((name.into(), ty));
        self
    }
    /// Deliver an opaque source error as a caller-owned C string through
    /// `char **error`. The mapper takes E or &E and returns String.
    pub fn opaque_error(self, ty: syn::Type, mapper: impl Into<crate::DeclCFunction>) -> Self {
        self.error_mapper(ty, mapper)
    }

    /// Export a function and build its occurrence converters from declarations.
    ///
    /// `decl` names the function, normally with `fun!`, and carries its overrides.
    ///
    /// Use `fun!(source).name("alias")` to export `{prefix}_alias`. An explicit
    /// name bypasses the function policy. Multiple names may bind the same source.
    pub fn function(mut self, decl: crate::DeclCFunction) -> Self {
        self.functions.push(decl);
        self
    }

    /// Export a named Rust constant through a nullary C getter.
    ///
    /// The getter uses the normal C output conversion and the lowercase source
    /// name with the configured symbol prefix by default. Rust evaluates the initializer
    /// in the source crate, including references to private helpers.
    pub fn constant(mut self, source: impl Into<String>) -> Self {
        self.constants.push(source.into());
        self
    }

    /// Allow binding conversion errors to abort the last declared non-Result
    /// function. Required for fallible conversions without a Result error channel.
    /// Result functions continue to report errors through their explicit output.
    /// Source panics always abort non-Result calls at the C boundary.
    ///
    /// # Panics
    /// Panics if no function has been declared.
    pub fn panic(mut self) -> Self {
        let declaration = self
            .functions
            .last()
            .expect("panic() must follow function(...)");
        let name = declaration
            .foreign
            .clone()
            .unwrap_or_else(|| declaration.name.clone());
        self.panics.insert(name);
        self
    }

    /// Start from a flat model with input and output conversion slots and prefix `pb`.
    ///
    /// `flat` is the parsed source, with any converters already attached.
    ///
    /// Attach converters with [`crate::bind_input`] and
    /// [`crate::bind_output`] with [`CCodec`], or fill defaults with
    /// [`Self::function`].
    /// Every fully bound function in the supplied model is exported.
    pub fn new(flat: CBindings) -> Self {
        Self {
            flat: Some(flat),
            sources: Default::default(),
            conversions: Vec::new(),
            inputs: Vec::new(),
            outputs: Vec::new(),
            error_mappers: Vec::new(),
            functions: Vec::new(),
            constants: Vec::new(),
            prefix: "pb".into(),
            naming: Default::default(),
            pointers: Vec::new(),
            owned: Vec::new(),
            layout_file: None,
            layout_data: None,
            layout_sources: Vec::new(),
            target: None,
            enums: Vec::new(),
            tagged: Vec::new(),
            records: Vec::new(),
            errors: Vec::new(),
            panics: Default::default(),
        }
    }
    /// Set the default prefix for exported functions, C types and destructors.
    ///
    /// Defaults to `pb`. The prefix is validated as an identifier during build.
    pub fn prefix(mut self, prefix: &str) -> Self {
        self.prefix = prefix.into();
        self
    }
    /// Set a project-wide policy for public C names.
    ///
    /// The policy receives the name's role, its unprefixed base (the Rust
    /// signature for callback carriers), and its full default public spelling. Return
    /// a complete C identifier, including any desired prefix. Use the default
    /// spelling for roles the project leaves as-is. The policy must return the
    /// same result for the same inputs.
    ///
    /// Explicit function aliases keep their prefixed spelling. Names passed to
    /// type declarations are bases for the type and lifecycle policies. Enum
    /// constants derive from the final type name. Occurrence-specific callback
    /// aliases and function collection companions derive from the final export
    /// name. Shared carriers use the module prefix by default. Names supplied
    /// by the generated header's standard includes are reserved. Callback-return
    /// variants enter the function policy with their `_each` suffix attached.
    pub fn naming_policy(
        mut self,
        policy: impl Fn(CNameKind, &str, &str) -> String + 'static,
    ) -> Self {
        self.naming = naming::Naming::new(policy);
        self
    }

    /// Select the binding target outside Cargo, or override Cargo's `TARGET`.
    /// Native measurements are used only for the generator's own platform.
    pub fn target(mut self, target: impl Into<String>) -> Self {
        self.target = Some(target.into());
        self
    }
    /// Read external target layouts during preparation. An incomplete artifact
    /// is an error even on native builds; no host fallback is used.
    pub fn opaque_layouts_file(mut self, path: impl AsRef<std::path::Path>) -> Self {
        self.layout_file = Some(path.as_ref().to_owned());
        self
    }
    /// Supply a parsed layout artifact instead of a file.
    pub fn opaque_layouts(mut self, data: OpaqueLayouts) -> Self {
        self.layout_data = Some(data);
        self
    }
    /// Register a captured source for layout-artifact feature verification when
    /// starting from a parsed Flat model. `.source(...)` registers automatically.
    pub fn layout_source(mut self, source: prebindgen::Source) -> Self {
        self.layout_sources.push(source);
        self
    }
    /// Declare an opaque C pointee and its typed destructor for a source type.
    ///
    /// Selects `Box<T>` storage for owned values in both directions, including
    /// built-in and vector types that otherwise have value/collection defaults.
    /// Named opaque types need an explicit pointer or inline-owner declaration.
    /// There is no `Send` requirement. This alone does not export constructors.
    ///
    /// # Arguments
    ///
    /// * `name` — the C naming base. By default the header declares the type
    ///   `{prefix}_{name}` and the destructor `{prefix}_drop_{name}`.
    /// * `ty` — the source type behind the pointer, as written in the source crate.
    pub fn opaque_ptr(mut self, name: &str, ty: syn::Type) -> Self {
        self.pointers.push((name.into(), ty));
        self
    }
    /// Declare an inline owning C value with generated target storage and drop.
    /// `T::default()` must be a valid, resource-free empty value: the C caller
    /// may discard it after a drop or consuming call. Use
    /// [`Self::opaque_owned_struct_with_empty`] when another empty factory is needed.
    /// Types without a resource-free empty state should use [`Self::opaque_ptr`].
    pub fn opaque_owned_struct(mut self, name: &str, ty: syn::Type, layout: OpaqueLayout) -> Self {
        self.owned.push((name.into(), ty, layout, None));
        self
    }
    /// Declare an inline owner whose empty value is produced by a nullary source
    /// function returning exactly this Rust type. The empty value must own no
    /// resources, because callers may discard it after destruction or consumption.
    /// This avoids a `Default` bound.
    pub fn opaque_owned_struct_with_empty(
        mut self,
        name: &str,
        ty: syn::Type,
        layout: OpaqueLayout,
        empty: crate::DeclCFunction,
    ) -> Self {
        self.owned
            .push((name.into(), ty, layout, Some(empty.source_name())));
        self
    }
    /// Reference the generated length getter in an output expansion.
    pub fn owned_len(name: &str) -> crate::DeclCFunction {
        crate::DeclCFunction::new(owned::helper(name, "len"))
    }
    /// Reference the generated shared view getter for a `String`, `Vec<u8>`, or
    /// numeric `Vec` owner. Views preserve the original allocation without copying.
    pub fn owned_view(name: &str) -> crate::DeclCFunction {
        crate::DeclCFunction::new(owned::helper(name, "view"))
    }
    /// Reference the generated exclusive byte-view getter for a `Vec<u8>` owner.
    /// Use as the single getter alongside its owning identity in an output
    /// expansion. The C caller keeps the owner alive and preserves exclusive
    /// access until the view's last use. No copy or write-back is performed.
    pub fn owned_view_mut(name: &str) -> crate::DeclCFunction {
        crate::DeclCFunction::new(owned::helper(name, "view_mut"))
    }
    /// Expose a by-value record with each field converted to its canonical C value.
    /// Owning records move through mutable input slots. References require a direct mirror.
    pub fn data_struct(mut self, name: &str, ty: syn::Type) -> Self {
        self.records.push((name.into(), ty, false));
        self
    }
    /// Mirror a public, plain `#[repr(C)]` record. C callers must preserve Rust
    /// field validity, including boolean, enum and unique Box ownership rules.
    /// Shared and mutable loans address the original storage.
    pub fn repr_c_struct(mut self, name: &str, ty: syn::Type) -> Self {
        self.records.push((name.into(), ty, true));
        self
    }
    /// Declare an ordinary C tag/union carrier for a source payload enum or
    /// concrete Result. Tags follow source order, independently of Rust discriminants.
    /// Active owning payloads are moved through mutable caller slots; generated
    /// take/drop functions transfer or reclaim only the selected payload.
    pub fn tagged_union(mut self, name: &str, ty: syn::Type) -> Self {
        self.tagged.push((name.into(), ty));
        self
    }
    /// Declare a fieldless enum's integer representation.
    pub fn enum_type(mut self, name: &str, ty: syn::Type) -> Self {
        self.enums.push((name.into(), ty));
        self
    }
    /// Select source items and attach declarations to a self-contained Flat model.
    ///
    /// Does not write files. Returns an error for conflicting sources, invalid or
    /// duplicate declarations, unsupported conversions, or missing opaque pointees.
    /// Call [`resolve`] and [`compile`] to prepare its converters, or use
    /// [`Self::prepare`] to perform all stages. Rust layout/trait requirements are
    /// checked when the generated Rust compiles.
    pub fn configure(self) -> Result<CBindings> {
        prebindgen_declarations::ident(&self.prefix)?;
        let target = self.target.unwrap_or_else(|| {
            std::env::var("TARGET").unwrap_or_else(|_| env!("PREBINDGEN_C_GENERATOR_TARGET").into())
        });
        if target.trim().is_empty() {
            return Err("binding target must not be empty".into());
        }
        let target_info = prebindgen::TargetTriple::parse(&target)
            .map_err(|e| format!("invalid binding target `{target}`: {e}"))?;
        let pointer_width = target_info
            .pointer_width()
            .ok_or("binding target has no pointer width")?;
        let artifact = match (self.layout_file, self.layout_data) {
            (Some(_), Some(_)) => {
                return Err("supply one opaque layout artifact, as a file or parsed data".into())
            }
            (Some(path), None) => Some(OpaqueLayouts::read_json(path)?),
            (None, data) => data,
        };
        let mut layout_sources = self.layout_sources;
        let mut references = crate::declarations::source_items(
            &self.inputs,
            &self.outputs,
            &self.error_mappers,
            &self.functions,
        );
        let mut flat = match (self.flat, self.sources.is_empty()) {
            (Some(flat), true) => flat,
            (None, false) => {
                let sources = self.sources.load(Some(&target))?;
                references
                    .names
                    .extend(self.conversions.iter().flat_map(|c| c.functions()));
                references.names.extend(
                    self.owned
                        .iter()
                        .filter_map(|(_, _, _, empty)| empty.clone()),
                );
                let flat = Flat::parse_selected_with_constants(
                    sources.iter().flat_map(prebindgen::Source::items_all),
                    &references.names,
                    &self
                        .pointers
                        .iter()
                        .chain(&self.enums)
                        .chain(&self.tagged)
                        .chain(&self.errors)
                        .map(|(_, ty)| ty.clone())
                        .chain(self.conversions.iter().flat_map(|c| {
                            std::iter::once(c.ty.clone()).chain(c.representation_types())
                        }))
                        .chain(self.records.iter().map(|(_, ty, _)| ty.clone()))
                        .chain(references.getter_types())
                        .chain(self.error_mappers.iter().map(|(ty, _)| ty.clone()))
                        .chain(self.owned.iter().map(|(_, ty, _, _)| ty.clone()))
                        .collect::<Vec<_>>(),
                    &self.constants,
                )?;
                layout_sources.extend(sources);
                flat
            }
            _ => return Err("choose one input: capture directories or a flat model".into()),
        };
        references.prepare_getters(&mut flat)?;
        flat.metadata.prefix = self.prefix;
        flat.metadata.naming = self.naming;
        flat.metadata.target = Some((target.clone(), pointer_width, target_info.to_cfg_tokens()));
        let mut enum_names = std::collections::BTreeSet::new();
        for (name, ty) in self.enums {
            prebindgen_declarations::ident(&name)?;
            if !enum_names.insert(name.clone()) {
                return Err("duplicate C enum name".into());
            }
            let ty = flat.resolve_type(&ty)?;
            let source = flat
                .enum_by_key(&prebindgen_flat::type_key(&ty))
                .ok_or("enum_type requires a fieldless enum declaration")?;
            let mapping = std::rc::Rc::new(prebindgen_declarations::EnumMapping::new(source)?);
            for (variant, _) in &mapping.variants {
                prebindgen_declarations::ident(&format!(
                    "v_{}",
                    variant.to_string().trim_start_matches("r#")
                ))?;
            }
            flat.guards.extend(mapping.guards());
            let info = flat.type_info_mut(&ty)?;
            if info.metadata.representation.is_some() {
                return Err("duplicate C enum source type or conflicting representation".into());
            }
            info.metadata.representation = Some(CRepresentation::Enum(std::rc::Rc::new(CEnum {
                name,
                mapping,
            })));
        }
        for (name, ty) in self.tagged {
            prebindgen_declarations::ident(&name)?;
            if !enum_names.insert(name.clone()) {
                return Err("duplicate C enum name".into());
            }
            let ty = flat.resolve_type(&ty)?;
            flat.payload_enum(&ty)?;
            let info = flat.type_metadata_mut(&ty)?;
            if info.representation.is_some() {
                return Err("duplicate or conflicting C tagged enum declaration".into());
            }
            info.representation = Some(CRepresentation::Tagged(name));
        }
        let mut error_names = std::collections::BTreeSet::new();
        for (order, (name, ty)) in self.errors.into_iter().enumerate() {
            prebindgen_declarations::ident(&name)?;
            if !error_names.insert(name.clone()) {
                return Err("duplicate C error declaration".into());
            }
            let ty = flat.resolve_type(&ty)?;
            let info = flat.type_metadata_mut(&ty)?;
            if info
                .error
                .replace(std::rc::Rc::new(errors::ErrorBinding::declared(name, ty)))
                .is_some()
            {
                return Err("duplicate C error declaration".into());
            }
            info.error_order = order;
        }
        for (ty, _) in &self.error_mappers {
            if flat
                .type_info(&flat.resolve_type(ty)?)
                .ok()
                .is_some_and(|t| t.metadata.error.is_some())
            {
                return Err("structured C errors cannot also select a message mapper".into());
            }
        }
        for (order, (name, ty)) in self.pointers.into_iter().enumerate() {
            prebindgen_declarations::ident(&name)?;
            let ty = flat.resolve_type(&ty)?;
            owned::validate_type(&ty)?;
            let info = flat.type_metadata_mut(&ty)?;
            if info.representation.is_some() {
                return Err(
                    "duplicate or conflicting C opaque source type; select only one representation"
                        .into(),
                );
            }
            info.representation = Some(CRepresentation::Pointer { name, order });
        }
        for (name, ty, layout, empty) in self.owned {
            prebindgen_declarations::ident(&name)?;
            let ty = flat.resolve_type(&ty)?;
            owned::validate_type(&ty)?;
            let empty = if let Some(function) = empty {
                let f = flat.function(&function)?;
                if !f.params.is_empty() || !prebindgen_flat::same_type(&f.ret.ty, &ty) {
                    return Err(
                        "an opaque owner empty factory must be nullary and return its owner type"
                            .into(),
                    );
                }
                let path = &f.path;
                quote!(#path())
            } else {
                quote!(<#ty as ::core::default::Default>::default())
            };
            let info = flat.type_metadata_mut(&ty)?;
            if info.representation.is_some() {
                return Err("duplicate or conflicting C owning representation".into());
            }
            info.representation = Some(CRepresentation::Owned {
                owner: std::rc::Rc::new(COwned {
                    name,
                    ty,
                    layout,
                    empty,
                    explicit: true,
                }),
                target_layout: None,
            });
        }
        for (name, ty, direct) in self.records {
            record::declare(&mut flat, name, ty, direct)?;
        }
        let mut declarations = self
            .functions
            .into_iter()
            .map(|decl| {
                let literal = decl.foreign.is_some();
                (decl, literal)
            })
            .collect::<Vec<_>>();
        for source in self.constants {
            let constant = flat.constant(&source)?;
            let ty = constant.ty.clone();
            let path = &constant.path;
            let expression = syn::parse_quote!(#path);
            let export = source.trim_start_matches("r#").to_ascii_lowercase();
            let getter = prebindgen_declarations::ident(&format!("__pb_constant_{export}"))?;
            let implementation = prebindgen_declarations::install_value_getter(
                &mut flat,
                getter.clone(),
                &ty,
                &expression,
            )
            .map_err(|error| format!("constant `{source}`: {error}"))?;
            flat.metadata.constant_getters.push(implementation);
            declarations.push((DeclCFunction::new(getter).name(export), false));
        }
        prebindgen_declarations::prepare_value_conversions(
            &mut flat,
            &self.conversions,
            |t| &t.conversion,
            |t| &mut t.conversion,
        )?;
        let mut automatic = std::collections::BTreeMap::new();
        for f in flat.functions.values() {
            owned::collect(&f.ret.ty, &mut automatic);
            for p in &f.params {
                owned::collect(&p.ty.ty, &mut automatic);
            }
        }
        for record in flat.records() {
            for field in &record.fields {
                owned::collect(&field.ty, &mut automatic);
            }
        }
        for record in flat.payload_enums() {
            for variant in &record.variants {
                for field in &variant.fields {
                    owned::collect(&field.ty, &mut automatic);
                }
            }
        }
        for named in flat.types.values() {
            for conversion in [
                &named.metadata.conversion.input,
                &named.metadata.conversion.output,
            ]
            .into_iter()
            .flatten()
            {
                owned::collect(&conversion.representation, &mut automatic);
            }
        }
        for ty in automatic.into_values() {
            let info = flat.type_metadata_mut(&ty)?;
            if info.representation.is_none() {
                info.representation = Some(CRepresentation::Owned {
                    owner: std::rc::Rc::new(COwned {
                        name: owned::auto_name(&ty),
                        ty: ty.clone(),
                        layout: layouts::builtin(&ty),
                        empty: quote!(<#ty as ::core::default::Default>::default()),
                        explicit: false,
                    }),
                    target_layout: None,
                });
            }
        }
        owned::accessors(&mut flat)?;
        crate::CSourceResolver::new(&mut flat, self.inputs, self.outputs, self.error_mappers)?;
        for (decl, literal_name) in declarations {
            let export = decl.foreign.as_deref().unwrap_or(&decl.name);
            let metadata = CFunction {
                abort_on_failure: self.panics.contains(export),
                literal_name,
                ..Default::default()
            };
            bindings::install(&mut flat, decl, Some(metadata))?;
        }
        layouts::verify_sources(&mut flat, &target, artifact.as_ref(), &layout_sources)?;
        if artifact.is_some() {
            flat.metadata.layout_artifact = artifact;
        }
        Ok(flat)
    }
    /// Apply declarations, then resolve and compile every export using only Flat.
    pub fn prepare(self) -> Result<CBindings> {
        prepare(self.configure()?)
    }
    /// Prepare a complete Flat model, then emit its C and Rust bindings.
    pub fn build(self) -> Result<CGeneration> {
        generate(&self.prepare()?)
    }
}
/// Generated Rust bindings and their corresponding C header.
pub struct CGeneration {
    /// Formatted Rust source to include in a binding crate with `prebindgen-runtime`
    /// and `konst` (used by captured source feature guards).
    pub rust: String,
    /// C declarations matching the generated Rust ABI, with C++ linkage guards.
    pub header: String,
}
impl CGeneration {
    /// Write Rust source to exactly `path`, replacing any existing file.
    ///
    /// Relative paths use the current directory, not `OUT_DIR`. Parent directories
    /// must already exist. Returns filesystem errors as messages.
    pub fn write_rust(&self, path: impl AsRef<std::path::Path>) -> Result<()> {
        std::fs::write(path, &self.rust).map_err(|e| e.to_string())
    }
    /// Write the C header to exactly `path`, replacing any existing file.
    ///
    /// Uses the same path and error rules as [`Self::write_rust`].
    pub fn write_header(&self, path: impl AsRef<std::path::Path>) -> Result<()> {
        std::fs::write(path, &self.header).map_err(|e| e.to_string())
    }
}
fn byte_view(wire: syn::Ident, value: TokenStream, mutable: bool) -> COutputPlan<CWire> {
    let (kind, buffer, pointer) = if mutable {
        (
            CWire::MutableView,
            quote!(__PbBufferMut),
            quote!(#wire.as_mut_ptr()),
        )
    } else {
        (
            CWire::View,
            prebindgen_conversions::template_parameter("buffer_type"),
            quote!(#wire.as_ptr()),
        )
    };
    COutputPlan {
        fallible: false,
        context: Default::default(),
        delivery: Default::default(),
        outcomes: prebindgen_conversions::Outcomes {
            success: prebindgen_conversions::WireNode::Leaf(vec![Wire {
                name: wire.clone(),
                kind,
            }]),
            source_error: None,
            binding_failure: None,
        },
        statements: quote!(let #wire = #value; let #wire = #buffer {data:#pointer.cast::<u8>(),len:#wire.len()};),
        values: vec![(wire.clone(), quote!(#wire))],
        commit: quote!(),
    }
}
fn c_scalar(p: Primitive, prefix: &str) -> String {
    match p {
        Primitive::Bool | Primitive::U8 => "uint8_t".into(),
        Primitive::Char | Primitive::U32 => "uint32_t".into(),
        Primitive::I8 => "int8_t".into(),
        Primitive::I16 => "int16_t".into(),
        Primitive::I32 => "int32_t".into(),
        Primitive::I64 => "int64_t".into(),
        Primitive::U16 => "uint16_t".into(),
        Primitive::U64 => "uint64_t".into(),
        Primitive::Isize => "intptr_t".into(),
        Primitive::Usize => "uintptr_t".into(),
        Primitive::F32 => "float".into(),
        Primitive::F64 => "double".into(),
        Primitive::I128 | Primitive::U128 => format!("{prefix}_int128"),
    }
}
fn c_ty<F, V, R, E, P>(
    wire: &Wire,
    module: &CModule,
    pointers: &std::collections::BTreeMap<String, prebindgen_flat::TypeInfo<CType, F, V, R, E, P>>,
    context: &CContext,
) -> String {
    let prefix = &module.prefix;
    match &wire.kind {
        CWire::Record {
            record,
            access,
            by_value,
        } => {
            let name = module.type_name(&record.name);
            if *by_value {
                name
            } else if *access == Access::Shared {
                format!("const {name} *")
            } else {
                format!("{name} *")
            }
        }
        CWire::RecordSlice { record } => record.slice_name(module),
        CWire::Tagged { value, by_value } => format!(
            "{}{}",
            module.type_name(&value.name),
            if *by_value { "" } else { " *" }
        ),
        CWire::Callback { callback } => callback.public_name(module),
        CWire::Enum { name, .. } => module.type_name(name),
        CWire::Scalar { primitive: p, .. } => c_scalar(*p, prefix),
        CWire::UninitScalar { primitive } => format!("{} *", c_scalar(*primitive, prefix)),
        CWire::Pointer { pointer: p, .. } => {
            let name = pointers
                .values()
                .find(|t| prebindgen_flat::same_type(&t.ty, &p.ty))
                .and_then(|t| t.metadata.pointer())
                .expect("validated pointer declaration");
            let qualifier = if p.access == Access::Shared {
                "const "
            } else {
                ""
            };
            format!("{qualifier}{} *", module.type_name(name))
        }
        CWire::View => format!("{prefix}_buffer_view"),
        CWire::SliceView { element } | CWire::SliceViewMut { element, .. } => borrowed::c_name(
            *element,
            prefix,
            matches!(&wire.kind, CWire::SliceViewMut { .. }),
        ),
        CWire::MutableView => format!("{prefix}_buffer_view_mut"),
        CWire::Owned {
            owner,
            access,
            by_value,
        } => {
            if *by_value {
                module.type_name(&owner.name)
            } else {
                format!(
                    "{}{} *",
                    if *access == Access::Shared {
                        "const "
                    } else {
                        ""
                    },
                    module.type_name(&owner.name)
                )
            }
        }
        CWire::Buffer => format!("{prefix}_buffer"),
        CWire::Rows => format!(
            "{}_rows",
            sequence::c_row_base(&context.row_types[&wire.name.to_string()], prefix)
        ),
    }
}
fn uninit_target(ty: &syn::Type) -> Option<&syn::Type> {
    match ty {
        syn::Type::Reference(r) if r.mutability.is_some() => {
            prebindgen_flat::maybe_uninit_inner(&r.elem)
        }
        _ => None,
    }
}

fn validate_wire_declaration<F, V, R, E, P>(
    wire: &Wire,
    pointers: &std::collections::BTreeMap<String, prebindgen_flat::TypeInfo<CType, F, V, R, E, P>>,
    enums: &[(&String, &prebindgen_declarations::EnumMapping)],
) -> Result<()> {
    if let CWire::Record { record, .. } | CWire::RecordSlice { record } = &wire.kind {
        if !pointers.values().any(|t| {
            t.metadata
                .record()
                .is_some_and(|r| std::rc::Rc::ptr_eq(r, record))
        }) {
            return Err("missing or stale C record declaration".into());
        }
    }
    if let CWire::Enum { name, mapping, .. } = &wire.kind {
        if !enums.iter().any(|(declared, m)| {
            *declared == name
                && prebindgen_flat::same_type(&m.ty, &mapping.ty)
                && m.variants
                    .iter()
                    .map(|(n, v)| (n.to_string(), v))
                    .eq(mapping.variants.iter().map(|(n, v)| (n.to_string(), v)))
        }) {
            return Err("declare a matching C enum type for this wire".into());
        }
    }
    if let CWire::Owned { owner, .. } = &wire.kind {
        if !pointers.values().any(|t| {
            t.metadata.owned().is_some_and(|o| {
                o.name == owner.name
                    && o.layout == owner.layout
                    && prebindgen_flat::same_type(&o.ty, &owner.ty)
            })
        }) {
            return Err("declare a matching opaque_owned_struct for this wire".into());
        }
    }
    if let CWire::Pointer { pointer, .. } = &wire.kind {
        if !pointers.values().any(|t| {
            t.metadata.pointer().is_some() && prebindgen_flat::same_type(&t.ty, &pointer.ty)
        }) {
            return Err(format!(
                "declare a C opaque pointer for `{}`",
                prebindgen_flat::type_key(&pointer.ty)
            ));
        }
    }
    Ok(())
}

/// Resolve configured C exports and source-error policies from their Flat owners.
pub fn resolve(mut flat: CBindings) -> Result<CBindings> {
    let resolver = CSourceResolver::default();
    let codec = CCodec::declared();
    record::resolve(&mut flat, &codec, &resolver)?;
    errors::resolve(&mut flat, &codec, &resolver)
        .map_err(|e| format!("C error preparation: {e}"))?;
    bindings::resolve_with(&mut flat, &resolver, &codec, &())?;
    Ok(flat)
}
/// Compile resolved C exports and target layouts from the same source model.
/// Configured bindings must first pass through [`resolve`].
pub fn compile(mut flat: CBindings) -> Result<CBindings> {
    let codec = CCodec::declared();
    codec.compile_declarations(&mut flat, &())?;
    bindings::compile_with(&mut flat, &codec, &())?;
    for source in flat.functions.values_mut() {
        for binding in &mut source.metadata.bindings {
            let call = binding.call()?;
            let fallible = call.inputs.iter().any(|p| p.fallible) || call.output.fallible;
            if call.output.outcomes.source_error.is_none()
                && !binding.metadata.abort_on_failure
                && fallible
            {
                let declaration = source.path.segments.last().unwrap().ident.to_string();
                return Err(format!("C function `{}` has a fallible binding conversion without Result; declare .panic() after .function(fun!({declaration})) to allow aborting",binding.name));
            }
            binding.metadata.requires_abort = fallible;
        }
    }
    let target = flat
        .metadata
        .target
        .as_ref()
        .ok_or("configured C model has no target")?
        .0
        .clone();
    let artifact = flat.metadata.layout_artifact.take();
    layouts::prepare(&mut flat, &target, artifact.as_ref())?;
    flat.metadata.layout_artifact = artifact;
    Ok(flat)
}

/// Resolve and compile all configured C exports using only their Flat owners.
pub fn prepare(flat: CBindings) -> Result<CBindings> {
    compile(resolve(flat)?)
}

/// Emit C/Rust bindings using only the prepared Flat model.
/// No builder, codec cache or separate declaration table is needed.
pub fn generate<I, O, S>(flat: &Flat<S>) -> Result<CGeneration>
where
    S: prebindgen_flat::Schema<
        Module = CModule,
        Function = CFunctionData<I, O>,
        Type = CType,
        Field = (),
        Variant = (),
        Parameter = (),
        Return = (),
    >,
    I: for<'a> prebindgen_conversions::InputConversion<
        Wire = CWire,
        Chain = CInputWireChain,
        Branch = CInputWireBranch,
        Annotation = CInputWireAnnotation,
        Container = CInputWireContainer,
        SlotFragment<'a> = prebindgen_conversions::InputFragment<'a, CContext>,
    >,
    O: for<'a> prebindgen_conversions::OutputConversion<
        Wire = CWire,
        Chain = COutputWireChain,
        Branch = COutputWireBranch,
        Annotation = COutputWireAnnotation,
        Container = COutputWireContainer,
        SlotFragment<'a> = prebindgen_conversions::OutputFragment<'a, CContext>,
    >,
{
    let functions = bindings::views(flat)?;
    let module = &flat.metadata;
    let prefix = &module.prefix;
    prebindgen_declarations::ident(prefix)?;
    let pointers = &flat.types;
    let enums = flat
        .types
        .values()
        .filter_map(|t| t.metadata.enumeration().map(std::rc::Rc::as_ref))
        .map(|e| (&e.name, e.mapping.as_ref()))
        .collect::<Vec<_>>();
    let mut error_entries = flat
        .types
        .values()
        .filter_map(|t| {
            t.metadata
                .error
                .as_deref()
                .map(|e| (t.metadata.error_order, e))
        })
        .collect::<Vec<_>>();
    error_entries.sort_by_key(|(order, _)| *order);
    let errors = error_entries
        .into_iter()
        .map(|(_, e)| e)
        .collect::<Vec<_>>();
    let mut pointer_entries = flat
        .types
        .values()
        .filter_map(|t| match &t.metadata.representation {
            Some(CRepresentation::Pointer { name, order }) => Some((*order, name, &t.ty)),
            _ => None,
        })
        .collect::<Vec<_>>();
    pointer_entries.sort_by_key(|(order, _, _)| *order);
    let mut calls = Vec::new();
    let naming::Export {
        name: free,
        attribute: free_attr,
        rust: free_rust,
    } = module.export(CNameKind::Release, "free_buffer")?;
    let naming::Export {
        name: free_error,
        attribute: free_error_attr,
        rust: free_error_rust,
    } = module.export(CNameKind::Release, "free_error")?;
    let mut symbols = std::collections::BTreeSet::from([
        format!("{prefix}_buffer_view"),
        format!("{prefix}_buffer_view_mut"),
        format!("{prefix}_buffer"),
        format!("{prefix}_int128"),
        format!("{prefix}_H"),
        format!("{prefix}_TARGET"),
    ]);
    for release in [&free, &free_error] {
        naming::reserve(&mut symbols, release, "duplicate C release symbol")?;
    }
    for (name, mapping) in &enums {
        prebindgen_declarations::ident(name)?;
        let name = module.type_name(name);
        naming::reserve(&mut symbols, &name, "duplicate C enum symbol")?;
        for (variant, _) in &mapping.variants {
            let variant = variant.to_string();
            if !symbols.insert(format!("{name}_{}", variant.trim_start_matches("r#"))) {
                return Err("duplicate C enum constant".into());
            }
        }
    }
    for name in pointers.values().filter_map(|t| t.metadata.pointer()) {
        prebindgen_declarations::ident(name)?;
        naming::reserve(
            &mut symbols,
            &module.type_name(name),
            "duplicate C pointer symbol",
        )?;
        naming::reserve(
            &mut symbols,
            &module.public_name(CNameKind::Destructor, name),
            "duplicate C destructor",
        )?;
    }
    for f in functions.iter() {
        let metadata = f.metadata;
        let base = f.name.to_string();
        let base = base.trim_start_matches("r#");
        let export = module.function_export(base, metadata.literal_name)?;
        naming::reserve(&mut symbols, &export.name, "duplicate C export")?;
        if metadata.requires_abort
            && !metadata.abort_on_failure
            && f.output_conversion()?
                .output_outcomes()
                .source_error
                .is_none()
        {
            return Err(format!(
                "C function `{}` requires an explicit abort policy",
                f.name
            ));
        }
        for node in f.input_nodes()? {
            sequence::validate_buffered(node)?;
            validate_layout(node)?;
        }
        {
            let slot = f.ret.slot;
            let outcomes = slot.output_outcomes();
            for node in std::iter::once(&outcomes.success)
                .chain(outcomes.source_error.iter())
                .chain(outcomes.binding_failure.iter())
            {
                validate_layout(node)?;
            }
        }
        let result_type = format_ident!("{}_result", export.rust);
        if !symbols.insert(result_type.to_string()) {
            return Err("duplicate C result type symbol".into());
        }
        let is_result = f
            .output_conversion()?
            .output_outcomes()
            .source_error
            .is_some();
        let outcomes = f.output_conversion()?.output_outcomes();
        validate_return_loans(f, &outcomes.success)?;
        for error in outcomes
            .source_error
            .iter()
            .chain(outcomes.binding_failure.iter())
        {
            sequence::validate_buffered(error)?;
        }
        let has_source_error = outcomes.source_error.is_some();
        let has_binding_failure = outcomes.binding_failure.is_some();
        if is_result != has_source_error {
            return Err("C source-error schema must match the declared Result return".into());
        }
        // Recoverable Result wrappers require a diagnostic channel. Other C
        // wrappers retain main's abort policy and may omit it in manual schemas.
        if is_result && !has_binding_failure {
            return Err("recoverable C delivery requires a binding-failure schema".into());
        }
        let receipt_counter = if is_result {
            format_ident!("ownership_accepted")
        } else {
            format_ident!("_ownership_accepted")
        };
        let mut schemas = Vec::new();
        for node in f.input_nodes()? {
            sequence::boundary_schemas(node.into(), &mut schemas);
        }
        sequence::boundary_schemas((&outcomes.success).into(), &mut schemas);
        let context = CContext {
            input_transfers: if !is_result {
                prebindgen_conversions::InputTransfers::Abort
            } else if f.input_nodes()?.any(takes_input_owners) {
                prebindgen_conversions::InputTransfers::Report(receipt_counter.clone())
            } else {
                prebindgen_conversions::InputTransfers::Forbidden
            },
            row_types: {
                let stem = if export.rust == export.name {
                    format!("__PbRow_{base}")
                } else {
                    format!("__PbExportRow_{}", export.name)
                };
                schemas
                    .iter()
                    .map(|(wire, _, _)| {
                        (wire.name.to_string(), format_ident!("{stem}_{}", wire.name))
                    })
                    .collect()
            },
            acknowledgement: receipt_counter,
            output_pointer: format_ident!("output"),
            output_type: syn::parse_quote!(#result_type),
            error_pointer: format_ident!("error"),
            error_reported: format_ident!("error_reported"),
            output_committed: if f
                .output_conversion()?
                .output_outcomes()
                .source_error
                .is_some()
            {
                quote!(success_committed = true;)
            } else {
                TokenStream::new()
            },
            buffer_type: syn::parse_quote!(__PbBuffer),
            wide_integer_type: syn::parse_quote!(__Pb128),
            read_buffer: syn::parse_quote!(__pb_read),
        };
        let source = format_ident!("source_value");
        let body = prebindgen_conversions::staged::emit_call(
            f,
            &context,
            &source,
            &syn::parse_quote!(()),
            &prebindgen_conversions::boundary_wires(f.input_nodes()?)
                .map(|w| w.name.clone())
                .collect::<Vec<_>>(),
        )?;
        let outer = prebindgen_conversions::boundary_wires(f.input_nodes()?)
            .chain(outcomes.success.boundary_wires());
        let rows = schemas
            .into_iter()
            .flat_map(|(_, element, _)| element.fields());
        for wire in outer.chain(rows) {
            validate_wire_declaration(wire, pointers, &enums)?;
        }
        calls.push((f, export, body, context));
    }
    let helpers = flat
        .functions
        .values()
        .filter_map(|f| {
            f.metadata.helper.as_ref().map(|h| {
                let attributes = &h.attributes;
                let name = &f.name;
                let body = &h.body;
                let ret = &f.ret.ty;
                let params = f.params.iter().map(|p| {
                    let name = &p.name;
                    let ty = &p.ty.ty;
                    quote!(#name:#ty)
                });
                quote!(#(#attributes)* fn #name(#(#params),*)->#ret #body)
            })
        })
        .collect::<Vec<_>>();
    let mut tokens = quote! {
       #(#helpers)*
       // Raw ownership preserves the allocation address and provenance while
       // views are derived. Forgetting this guard commits the existing allocation.
       #[allow(dead_code)] struct __PbOutputOwner<T: ?Sized>(*mut T);
       impl<T: ?Sized> Drop for __PbOutputOwner<T> {
           fn drop(&mut self) { unsafe { drop(Box::from_raw(self.0)); } }
       }
       #[repr(C)] #[derive(Clone,Copy)] pub struct __Pb128 {pub hi:u64,pub lo:u64}
       #[repr(C)] #[derive(Clone,Copy)] pub struct __PbRows {pub data:*const ::core::ffi::c_void,pub len:usize}
       #[repr(C)] #[derive(Clone,Copy)] pub struct __PbBuffer {pub data:*const u8,pub len:usize}
       #[repr(C)] #[derive(Clone,Copy)] pub struct __PbBufferMut {pub data:*mut u8,pub len:usize}
       unsafe fn __pb_report_message(message:String,error:*mut *mut std::ffi::c_char){
           if !error.is_null(){std::ptr::write(error,std::ffi::CString::new(message.replace('\0',"?")).unwrap().into_raw());}
       }
       #[doc="# Safety\nThe pointer must be null or an unfreed error string returned by this library."]
       #free_error_attr pub unsafe extern "C" fn #free_error_rust(error:*mut std::ffi::c_char){if !error.is_null(){drop(std::ffi::CString::from_raw(error));}}
       // Input pointers are borrowed only during the call; output buffers are owned.
       unsafe fn __pb_read<'a>(b:__PbBuffer)->&'a [u8]{
        if b.len==0{&[]}else{std::slice::from_raw_parts(b.data,b.len)}
       }
       #[doc = "# Safety
    The buffer must have been returned by this library and not already freed."]
    #free_attr pub unsafe extern "C" fn #free_rust(b:__PbBuffer){if !b.data.is_null(){drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(b.data as *mut u8,b.len)));}}
      };
    let mut header=format!("#ifndef {prefix}_H\n#define {prefix}_H\n#include <stdint.h>\n#include <stddef.h>\n#include <stdbool.h>\n#ifdef __cplusplus\nextern \"C\" {{\n#endif\ntypedef struct {{ uint64_t hi; uint64_t lo; }} {prefix}_int128;\n typedef struct {{ const uint8_t *data; size_t len; }} {prefix}_buffer;\nvoid {free}({prefix}_buffer b);\nvoid {free_error}(char *error);\n");
    header.push_str("/* Trusted C ABI: arguments and callback results are not validated. Required pointers must be nonnull, correctly aligned, live and of the declared type; buffers and row ranges must be valid for their lengths. Strings must be UTF-8; characters, enum tags, option tags, selectors and fixed-array lengths must have valid declared representations. Owned values transfer exactly once. Shared/exclusive loans must satisfy Rust aliasing and lifetime rules, including interior pointers. Output pointers must be writable and disjoint from live inputs and each other. Row storage must remain live and unchanged throughout conversion and cleanup. Violating these preconditions is undefined behavior. Explicitly nullable values retain their documented meaning. */\n");

    let mut slice_views = std::collections::BTreeMap::new();
    for function in functions.iter() {
        for input in function.params.iter().map(|p| p.ty.slot) {
            borrowed::collect(input.input_node(), &mut slice_views);
        }
        {
            let output = function.ret.slot;
            borrowed::collect(&output.output_outcomes().success, &mut slice_views);
        }
    }
    for error in &errors {
        borrowed::collect(&error.plan()?.outcomes.success, &mut slice_views);
    }
    for owner in pointers
        .values()
        .filter_map(|t| t.metadata.owned())
        .filter(|owner| owned::std_owner(&owner.ty))
    {
        if let Some((ty, _)) = prebindgen_flat::sequence_parts(&owner.ty) {
            if let Some(element) = borrowed::primitive(ty, pointers) {
                slice_views.insert(
                    borrowed::ident(element, false).to_string(),
                    (element, false),
                );
            }
        }
    }
    for &(element, mutable) in slice_views.values() {
        borrowed::emit(
            element,
            mutable,
            prefix,
            &mut symbols,
            &mut tokens,
            &mut header,
        )?;
    }
    if let Some((target, width, cfg)) = &flat.metadata.target {
        tokens.extend(quote!(
            const _: () = {
                assert!(cfg!(#cfg) && usize::BITS == #width,
                "C binding target differs from the Rust compilation target");
            };
        ));
        let target_literal = serde_json::to_string(target).map_err(|e| e.to_string())?;
        header.push_str(&format!("/* Binding target identity; use the matching Rust library. */\n#define {prefix}_TARGET {target_literal}\n#ifdef __cplusplus\nstatic_assert(sizeof(void*) * 8 == {width}, \"prebindgen: header pointer width differs; regenerate for this target\");\n#else\n_Static_assert(sizeof(void*) * 8 == {width}, \"prebindgen: header pointer width differs; regenerate for this target\");\n#endif\n"));
    }
    for (name, mapping) in &enums {
        prebindgen_declarations::ident(name)?;
        let name = module.type_name(name);
        header.push_str(&format!("typedef int32_t {name};\n"));
        for (variant, value) in &mapping.variants {
            let variant = variant.to_string();
            let value = if *value == i32::MIN {
                "INT32_MIN".into()
            } else {
                value.to_string()
            };
            header.push_str(&format!(
                "#define {name}_{} (({name})({value}))\n",
                variant.trim_start_matches("r#")
            ));
        }
    }
    header.push_str("/* Field paths below start at a source parameter or return and list their ABI values.\n * Optional groups below name their discriminator. Rules apply only in active\n * selector arms and present enclosing groups. Absent payload wires are ignored. */\n");
    for (_, name, ty) in &pointer_entries {
        let naming::Export {
            name: drop,
            attribute: drop_attr,
            rust: drop_rust,
        } = module.export(CNameKind::Destructor, name)?;
        let name = module.type_name(name);
        tokens.extend(quote!{
            #[doc = "# Safety
The pointer must be null or a live allocation of the declared type returned by this library. It must not be used again after this call."]
            #drop_attr pub unsafe extern "C" fn #drop_rust(ptr:*mut #ty){
                if let Err(error) = ::prebindgen_runtime::boundary(||{if !ptr.is_null(){drop(Box::from_raw(ptr));}Ok(())}) { panic!("C destructor failed: {}", error); }
            }
        });
        header.push_str(&format!(
            "typedef struct {name} {name};\nvoid {drop}({name} *ptr);\n"
        ));
    }
    header.push_str(&format!(
        "typedef struct {{ const uint8_t *data; size_t len; }} {prefix}_buffer_view;\n/* Exclusive borrowed bytes; never free or consume. Keep the owner alive, and do not access it or overlapping storage until the view's last use. */\ntypedef struct {{ uint8_t *data; size_t len; }} {prefix}_buffer_view_mut;\n"
    ));
    let mut record_vectors = vec![];
    for info in flat.types.values() {
        if let Some(CRepresentation::Owned {
            owner,
            target_layout,
        }) = &info.metadata.representation
        {
            prebindgen_declarations::ident(&owner.name)?;
            let layout = target_layout.ok_or_else(|| {
                format!(
                    "opaque owner `{}` has no prepared target layout",
                    owner.name
                )
            })?;
            layout.validate()?;
            let name = module.type_name(&owner.name);
            let drop = module.export(CNameKind::Destructor, &owner.name)?;
            naming::reserve(&mut symbols, &name, "duplicate C inline owner name")?;
            naming::reserve(
                &mut symbols,
                &drop.name,
                "duplicate C inline owner destructor",
            )?;
            owned::emit(owner, layout, &name, &drop, &mut tokens, &mut header);
            // Typed vector accessors refer to the visible element typedef.
            if prebindgen_flat::sequence_parts(&owner.ty)
                .is_some_and(|(element, _)| record::direct(element, pointers).is_some())
            {
                record_vectors.push(owner);
                continue;
            }
            owned::emit_accessors(
                owner,
                module,
                &flat.types,
                &mut symbols,
                &mut tokens,
                &mut header,
            )?;
        }
    }
    let mut tagged_seen = std::collections::BTreeMap::new();
    record::emit(
        flat,
        &mut tagged_seen,
        &mut symbols,
        &mut tokens,
        &mut header,
    )?;
    for owner in record_vectors {
        owned::emit_accessors(
            owner,
            module,
            pointers,
            &mut symbols,
            &mut tokens,
            &mut header,
        )?;
    }
    for f in functions.iter() {
        for node in f.input_nodes()? {
            tagged::emit(
                flat,
                node,
                &mut tagged_seen,
                &mut symbols,
                &mut tokens,
                &mut header,
            )?;
        }
        tagged::emit(
            flat,
            &f.output_conversion()?.output_outcomes().success,
            &mut tagged_seen,
            &mut symbols,
            &mut tokens,
            &mut header,
        )?;
    }
    let mut callbacks = std::collections::BTreeMap::new();
    for f in functions.iter() {
        for wire in prebindgen_conversions::wire_definitions(f.input_nodes()?) {
            if let CWire::Callback { callback } = &wire.kind {
                if let Some(previous) = callbacks.insert(callback.name.clone(), callback.clone()) {
                    if previous.signature != callback.signature {
                        return Err("C callback name collision".into());
                    }
                }
            }
        }
    }
    callback::emit(
        &callbacks,
        module,
        pointers,
        &enums,
        &mut symbols,
        &mut tokens,
        &mut header,
    )?;
    for (f, export, _, _) in &calls {
        let name = &export.name;
        for param in &f.params {
            {
                let slot = param.ty.slot;
                let mut callbacks = slot
                    .input_node()
                    .wire_definitions()
                    .filter_map(|w| {
                        if let CWire::Callback { callback } = &w.kind {
                            Some((w, callback))
                        } else {
                            None
                        }
                    })
                    .peekable();
                let Some(first) = callbacks.next() else {
                    continue;
                };
                let single_callback = callbacks.peek().is_none();
                for (wire, callback) in std::iter::once(first).chain(callbacks) {
                    let alias = if single_callback {
                        format!("{name}_{}", param.name.to_string().trim_start_matches("r#"))
                    } else {
                        format!(
                            "{name}_{}_{}",
                            param.name.to_string().trim_start_matches("r#"),
                            wire.name
                        )
                    };
                    if !symbols.insert(alias.clone()) {
                        return Err("C callback alias symbol collision".into());
                    }
                    let carrier = callback.public_name(module);
                    header.push_str(&format!("typedef {carrier} {alias};\n"));
                    let callback_context = callback.context();
                    let mut returned = callback.return_fields();
                    if let Some(first) = returned.next() {
                        let single = returned.next().is_none();
                        let ty = if single {
                            c_ty(first, module, pointers, &callback_context)
                        } else {
                            format!("{carrier}_result")
                        };
                        let result_alias = format!("{alias}_return");
                        if !symbols.insert(result_alias.clone()) {
                            return Err("C callback return alias collision".into());
                        }
                        header.push_str(&format!("typedef {ty} {result_alias};\n"));
                        if single && matches!(first.kind, CWire::Rows) {
                            let row = format!(
                                "{}_row",
                                ty.strip_suffix("_rows")
                                    .ok_or("invalid C callback row alias")?
                            );
                            let row_alias = format!("{result_alias}_row");
                            naming::reserve(
                                &mut symbols,
                                &row_alias,
                                "C callback row alias collision",
                            )?;
                            header.push_str(&format!("typedef {row} {row_alias};\n"));
                        }
                    }
                    for (index, arg) in callback.argument_fields().enumerate() {
                        if matches!(arg.kind, CWire::Rows) {
                            let ty = c_ty(arg, module, pointers, &callback_context);
                            let arg_alias = format!("{alias}_arg{index}");
                            if !symbols.insert(arg_alias.clone()) {
                                return Err("C callback argument alias collision".into());
                            }
                            naming::reserve(
                                &mut symbols,
                                &format!("{arg_alias}_free"),
                                "C callback argument release alias collision",
                            )?;
                            header.push_str(&format!("typedef {ty} {arg_alias};\nstatic inline void {arg_alias}_free({arg_alias} value) {{ {ty}_free(value); }}\n"));
                        }
                    }
                }
            }
        }
    }
    for error in &errors {
        validate_layout(&error.plan()?.outcomes.success)?;
        let mut schemas = Vec::new();
        sequence::boundary_schemas((&error.plan()?.outcomes.success).into(), &mut schemas);
        for wire in error
            .plan()?
            .outcomes
            .success
            .boundary_wires()
            .chain(schemas.iter().flat_map(|(_, element, _)| element.fields()))
        {
            validate_wire_declaration(wire, pointers, &enums)?;
        }
    }
    errors::emit(
        &errors,
        module,
        pointers,
        &mut symbols,
        &mut tokens,
        &mut header,
    )?;
    header.push_str("/* Non-Result calls return their first value directly; additional values use output pointers.\n * Binding failures require explicit .panic() and abort. Destructors return void. */\n");
    for (f, export, body, context) in calls {
        let naming::Export {
            name,
            attribute: export_attr,
            rust: rust_name,
        } = &export;
        let mut schemas = Vec::new();
        for node in f.input_nodes()? {
            sequence::boundary_schemas(node.into(), &mut schemas);
        }
        let mut output_schemas = Vec::new();
        sequence::boundary_schemas(
            (&f.output_conversion()?.output_outcomes().success).into(),
            &mut output_schemas,
        );
        let output_carriers = output_schemas
            .iter()
            .map(|(wire, _, _)| wire.name.to_string())
            .collect::<std::collections::BTreeSet<_>>();
        schemas.extend(output_schemas);
        sequence::emit_schemas(
            schemas,
            &output_carriers,
            &context,
            module,
            pointers,
            &mut symbols,
            &mut tokens,
            &mut header,
        )?;
        let out = &context.output_pointer;
        let result = format_ident!("{rust_name}_result");
        // Group descriptions index these same fields before signature emission.
        let inputs = prebindgen_conversions::boundary_wires(f.input_nodes()?).collect::<Vec<_>>();
        let outputs = f
            .output_conversion()?
            .output_outcomes()
            .success
            .boundary_wires()
            .collect::<Vec<_>>();
        if outputs.iter().any(|w| {
            matches!(&w.kind, CWire::Pointer { pointer, .. } if pointer.access != Access::Move)
                || matches!(
                    w.kind,
                    CWire::View
                        | CWire::SliceView { .. }
                        | CWire::SliceViewMut { .. }
                        | CWire::MutableView
                        | CWire::RecordSlice { .. }
                        | CWire::Record {
                            access: Access::Shared | Access::Exclusive,
                            ..
                        }
                        | CWire::Owned {
                            access: Access::Shared | Access::Exclusive,
                            ..
                        }
                )
        }) {
            header.push_str("/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */\n");
        }
        if inputs.iter().any(|w| matches!(w.kind, CWire::MutableView)) {
            header.push_str("/* Mutable byte inputs require exclusive access to len initialized, writable bytes in one allocation. The byte range must fit in Rust isize. A null input data pointer is valid only for len zero. */\n");
        }
        let mut next_option_label = 0;
        for param in &f.params {
            {
                let slot = param.ty.slot;
                if let (Some(_), prebindgen_conversions::WireNode::Leaf(wires)) =
                    (uninit_target(param.ty.ty), slot.input_node())
                {
                    if let [wire] = wires.as_slice() {
                        header.push_str(&format!(
                            "/* {} ({}): exclusive writable storage. Follow the source function's initialization and consumption contract. */\n",
                            wire.name, param.name
                        ));
                    }
                }
                header.push_str(&describe_groups(
                    slot.input_node(),
                    &inputs,
                    false,
                    &mut next_option_label,
                    &param.name.to_string(),
                ));
            }
        }
        if f.output_conversion()?
            .output_outcomes()
            .source_error
            .is_none()
        {
            {
                let slot = f.ret.slot;
                let mut comments = describe_groups(
                    &slot.output_outcomes().success,
                    &outputs,
                    true,
                    &mut next_option_label,
                    "return",
                );
                for i in (0..outputs.len()).rev() {
                    comments = comments.replace(
                        &format!("output->v{i}"),
                        &if i == 0 {
                            "return value".to_owned()
                        } else {
                            format!("*out{i}")
                        },
                    );
                }
                header.push_str(&comments);
            }
        }
        let mut params = Vec::new();
        let mut cparams = emission::CParameters::default();
        for w in inputs {
            let n = &w.name;
            let ty = w.kind.rust_type();
            params.push(quote!(#n:#ty));
            cparams.push(
                format!("{} ", c_ty(w, module, pointers, &context)),
                n.to_string(),
            );
        }
        let body = if sequence::callback_delivery(
            &f.output_conversion()?.output_outcomes().success,
        )? {
            let (_, element, _) =
                sequence::return_sequence(&f.output_conversion()?.output_outcomes().success)
                    .ok_or("missing callback element schema")?;
            let types = element
                .boundary_wires()
                .map(|wire| wire.rust_type())
                .collect::<Vec<_>>();
            params.push(quote!(__pb_callback:Option<unsafe extern "C" fn(*mut ::core::ffi::c_void,#(#types),*)>));
            params.push(quote!(__pb_callback_context:*mut ::core::ffi::c_void));
            let mut fields = emission::CParameters::default();
            fields.push("void *", "context");
            for (i, wire) in element.boundary_wires().enumerate() {
                fields.push(
                    format!("{} ", c_ty(wire, module, pointers, &context)),
                    format!("v{i}"),
                );
            }
            cparams.push_callback("callback", fields);
            cparams.push("void *", "context");
            header.push_str("/* Each callback invocation transfers ownership of its element fields. Earlier deliveries remain caller-owned on later failure. Moved inputs already belong to Rust during callbacks; the ownership output is written on return. Borrowed inputs must stay live throughout callbacks; callbacks must not unwind or longjmp. */\n");
            body
        } else {
            body
        };
        if let Some((_, error_ty)) = prebindgen_declarations::result_parts(f.ret.ty)
            .filter(|_| f.ret.slot.output_outcomes().source_error.is_some())
        {
            let fields = outputs
                .iter()
                .enumerate()
                .map(|(i, wire)| (format_ident!("v{i}"), wire.rust_type()))
                .collect::<Vec<_>>();
            let fields = if fields.is_empty() {
                vec![(syn::parse_quote!(unused), syn::parse_quote!(u8))]
            } else {
                fields
            };
            let definition = prebindgen_reprc::Record::new(result.clone(), fields)?.definition();
            tokens.extend(quote!(#definition));
            let comments = describe_groups(
                &(f.ret.slot).output_outcomes().success,
                &outputs,
                true,
                &mut next_option_label,
                "return",
            );
            let consumes = f.input_nodes()?.any(takes_input_owners);
            errors::result_function(
                &export,
                error_ty,
                &outputs,
                &f.output_conversion()?.output_outcomes().success,
                params,
                cparams,
                &body,
                &context,
                module,
                pointers,
                &errors,
                consumes,
                &comments,
                &mut tokens,
                &mut header,
            )?;
            continue;
        }
        let mut fields = Vec::new();
        let mut writes = TokenStream::new();
        for (i, wire) in outputs.iter().enumerate() {
            let field = format_ident!("v{i}");
            let ty = wire.rust_type();
            fields.push((field.clone(), ty.clone()));
            if i > 0 {
                let pointer = format_ident!("out{i}");
                params.push(quote!(#pointer:*mut #ty));
                cparams.push(
                    format!("{} *", c_ty(wire, module, pointers, &context)),
                    pointer.to_string(),
                );

                writes.extend(quote!(std::ptr::write(#pointer, value.#field);));
            }
        }
        if fields.is_empty() {
            fields.push((syn::parse_quote!(unused), syn::parse_quote!(u8)));
        }
        let (return_type, c_return, returned) = match outputs.first() {
            Some(wire) => {
                let ty = wire.rust_type();
                (
                    quote!(->#ty),
                    c_ty(wire, module, pointers, &context),
                    quote!(value.v0),
                )
            }
            None => (quote!(), "void".into(), quote!()),
        };
        let value = if outputs.is_empty() {
            quote!()
        } else {
            quote!(let value=storage.assume_init();)
        };
        header.push_str(&format!("{c_return} {name}({});\n", cparams.render()));
        let definition = prebindgen_reprc::Record::new(result.clone(), fields)?.definition();
        tokens.extend(quote! {
         #definition
         #[doc = "# Safety\nAdditional output pointers must be writable and disjoint from live inputs. Input buffers must be readable for their lengths. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations. Opaque pointers must be live allocations of the declared type. Owned inputs transfer to Rust; borrowed inputs obey Rust aliasing rules. Binding errors and Rust panics abort this non-Result call."]
         #[allow(clippy::let_and_return,clippy::needless_range_loop,clippy::needless_borrow,clippy::let_unit_value,clippy::unnecessary_cast,clippy::useless_conversion)]
         #export_attr pub unsafe extern "C" fn #rust_name(#(#params),*) #return_type {
            let mut storage=std::mem::MaybeUninit::<#result>::uninit();
            let #out=storage.as_mut_ptr();
            if let Err(error)=::prebindgen_runtime::boundary(||{#body}) {panic!("C binding failed: {}",error);}
            #value
            #writes
            #returned
         }
        });
    }
    naming::check_header_names(&symbols)?;
    let guards = &flat.guards;
    let getters = &flat.metadata.constant_getters;
    tokens.extend(quote!(#(#getters)* #(#guards)*));
    header.push_str("#ifdef __cplusplus\n}\n#endif\n#endif\n");
    Ok(CGeneration {
        rust: prebindgen_conversions::rust_source(tokens)?,
        header,
    })
}

// A Rust reference may refer to a wrapper-reconstructed input, rather than C's
// persistent allocation. Such a pointer must not escape the generated call.
fn pointer_owns_value(pointer: &syn::Type, returned: &syn::Type) -> bool {
    let mut ty = prebindgen_flat::result_parts(returned).map_or(returned, |(ok, _)| ok);
    while let Some(inner) = prebindgen_flat::option_inner(ty) {
        ty = inner;
    }
    // Flat currently permits only nongeneric named owners. Do not silently
    // extend this proof to future lifetime-bearing owner types.
    matches!(ty, syn::Type::Path(p) if p.qself.is_none() && p.path.segments.iter().all(|s| matches!(s.arguments,syn::PathArguments::None)))
        && prebindgen_flat::same_type(pointer, ty)
}
fn validate_return_loans<I, O, M>(
    function: &prebindgen_conversions::BoundFunction<'_, I, O, M>,
    output: &COutputWireNode,
) -> Result<()>
where
    I: InputConversion<
        Wire = CWire,
        Chain = CInputWireChain,
        Branch = CInputWireBranch,
        Annotation = CInputWireAnnotation,
        Container = CInputWireContainer,
    >,
{
    if !borrowed::has_loans(output) {
        return Ok(());
    }
    // Owner-backed combinations create their loans only after this allocation
    // has reached its final address. Temporary source inputs cannot own it.
    // Getters take only the owner, and other non-static getter loans are rejected
    // by validate_getter_output; both restrictions are required for this bypass.
    if output.boundary_wires().any(|w| matches!(&w.kind,
        CWire::Pointer {pointer,..} if pointer.access == Access::Move && pointer_owns_value(&pointer.ty, function.ret.ty))) {
        return Ok(());
    }
    fn reference(ty: &syn::Type) -> Option<&syn::TypeReference> {
        if let syn::Type::Reference(r) = ty {
            return Some(r);
        }
        prebindgen_flat::option_inner(ty)
            .or_else(|| prebindgen_flat::box_inner(ty))
            .and_then(reference)
    }
    let returned = prebindgen_flat::result_parts(function.ret.ty)
        .map_or(function.ret.ty, |(success, _)| success);
    if reference(returned).is_some_and(|r| r.lifetime.as_ref().is_some_and(|l| l.ident == "static"))
    {
        return Ok(());
    }
    fn stable_input(ty: &syn::Type, node: &CInputWireNode) -> bool {
        if let (
            Some(inner),
            prebindgen_conversions::WireNode::Chain {
                meta: CInputWireChain::Optional(_),
                child,
                ..
            },
        ) = (prebindgen_flat::option_inner(ty), node)
        {
            return stable_input(inner, child);
        }
        if let Some(inner) = prebindgen_flat::box_inner(ty) {
            return stable_input(inner, node);
        }
        match (ty, node) {
            (syn::Type::Reference(r), prebindgen_conversions::WireNode::Leaf(wires))
                if wires.len() == 1 =>
            {
                matches!(&wires[0].kind,CWire::Pointer {pointer,..} if prebindgen_flat::same_type(&pointer.ty,&r.elem))
                    || (matches!(prebindgen_flat::type_key(&r.elem).as_str(), "str" | "[u8]")
                        && matches!(wires[0].kind, CWire::Buffer))
                    || (prebindgen_flat::type_key(&r.elem) == "[u8]"
                        && matches!(wires[0].kind, CWire::MutableView))
                    || matches!(&wires[0].kind,CWire::SliceView {element} | CWire::SliceViewMut {element, ..} if
                    match r.elem.as_ref() {
                        syn::Type::Slice(slice) => Primitive::from_type(&slice.elem)==Some(*element),
                        syn::Type::Array(array) => Primitive::from_type(&array.elem)==Some(*element),
                        _ => false,
                    })
                    || matches!(&wires[0].kind,CWire::Record{record,by_value:false,..} if prebindgen_flat::same_type(&record.ty,&r.elem))
                    || matches!(&wires[0].kind,CWire::RecordSlice{record} if matches!(&*r.elem,syn::Type::Slice(s) if prebindgen_flat::same_type(&record.ty,&s.elem)))
                    || matches!(&wires[0].kind,CWire::Owned{owner,by_value:false,..} if prebindgen_flat::same_type(&owner.ty,&r.elem))
            }
            _ => false,
        }
    }
    for parameter in &function.params {
        // Cow can carry a borrow of a constructor's decoded temporary. The
        // source type alone cannot prove this storage survives the FFI call.
        // Keep this scoped subset conservative instead of inventing an owner graph.
        if prebindgen_flat::contains_scoped_cow(parameter.ty.ty) {
            return Err(format!("C function `{}` cannot return borrowed storage with Cow input `{}`; use an explicit owning output projection or a 'static return because constructor backing storage may expire at the end of the call", function.name, parameter.name));
        }
        if reference(parameter.ty.ty).is_some()
            && !stable_input(parameter.ty.ty, parameter.ty.slot.input_node())
        {
            return Err(format!("C function `{}` cannot return a borrowed pointer with reconstructed reference input `{}`; use a direct opaque pointer input, an explicit owning output projection, or a 'static return", function.name,parameter.name));
        }
    }
    Ok(())
}

fn describe_groups<
    Chain: group::ChainMetadata,
    Branch: group::BranchMetadata,
    Annotation: group::AnnotationMetadata,
    Container: group::ContainerMetadata,
>(
    layout: &CWireNode<Chain, Branch, Annotation, Container>,
    wires: &[&Wire],
    output: bool,
    next_label: &mut usize,
    root: &str,
) -> String {
    fn visit<
        Chain: group::ChainMetadata,
        Branch: group::BranchMetadata,
        Annotation: group::AnnotationMetadata,
        Container: group::ContainerMetadata,
    >(
        node: &CWireNode<Chain, Branch, Annotation, Container>,
        names: &std::collections::BTreeMap<String, String>,
        parents: &mut Vec<String>,
        out: &mut String,
        next_label: &mut usize,
        field_path: &mut Vec<String>,
    ) {
        // A constructor can hide a fixed-array input behind a different
        // parameter type. Describe the actual wire at its point of use.
        if let prebindgen_conversions::WireNode::Leaf(wires) = node {
            for wire in wires {
                if let CWire::SliceViewMut {
                    input_extent: Some(extent),
                    ..
                } = &wire.kind
                {
                    let requirement = if parents.is_empty() {
                        "Fixed-array input"
                    } else {
                        "When present, fixed-array input"
                    };
                    out.push_str(&format!(
                        "/* {} ({}): {requirement} requires len == {extent}. If len is nonzero, data must be non-null and point to len initialized, correctly aligned elements. */\n",
                        names[&wire.name.to_string()], field_path.join(".")
                    ));
                }
            }
        }
        if matches!(
            node,
            prebindgen_conversions::WireNode::Container {
                meta,
                ..
            } if meta.tagged().is_some()
        ) {
            return;
        }
        if let prebindgen_conversions::WireNode::Branch {
            meta: branch,
            children: alternatives,
            ..
        } = node
        {
            if branch.is_alternatives() {
                for arm in alternatives {
                    visit(arm, names, parents, out, next_label, field_path);
                }
            }
        }
        if let prebindgen_conversions::WireNode::Container {
            wires: controls,
            child: element,
            meta: encoding,
            ..
        } = node
        {
            if let Some(metadata) = encoding.sequence() {
                let [carrier] = controls.as_slice() else {
                    return;
                };
                let path = field_path.join(".");
                if metadata == CSequence::Buffered {
                    out.push_str(&format!("/* Collection {path}: {} carries rows of {} ABI fields; element-owned fields are released separately from row storage. */\n",carrier.name,element.boundary_wires().count()));
                } else {
                    out.push_str(&format!("/* Callback sequence {path}: {} reports the delivered element count; the visitor receives {} fields per element. */\n",carrier.name,element.boundary_wires().count()));
                }
                let row_names = element
                    .boundary_wires()
                    .enumerate()
                    .map(|(i, w)| (w.name.to_string(), format!("row.v{i}")))
                    .collect();
                let original = field_path.last().cloned();
                if let Some(last) = field_path.last_mut() {
                    last.push_str("[]");
                }
                visit(element, &row_names, parents, out, next_label, field_path);
                if let (Some(last), Some(original)) = (field_path.last_mut(), original) {
                    *last = original;
                }
            }
        }
        if let prebindgen_conversions::WireNode::Chain {
            child: element,
            meta: encoding,
            ..
        } = node
        {
            if let Some(g) = encoding.optional() {
                let label = format!("option{}", *next_label);
                *next_label += 1;
                let discriminator = &names[&g.discriminator().to_string()];
                let rule = match g.niche() {
                    None => format!("{discriminator}: 0 = None, 1 = Some; other active flags are errors"),
                    Some(CNiche::Null) => format!("{discriminator} == NULL means None; non-null means Some"),
                    Some(CNiche::Integer(n)) => format!("{discriminator} == {n} means None; other values encode Some and must be valid payloads"),
                };
                let parent = if parents.is_empty() {
                    String::new()
                } else {
                    format!("; only when {} is present", parents.join(" and "))
                };
                out.push_str(&format!("/* Option {}: {rule}{parent}. */\n", label));
                parents.push(label);
                visit(element, names, parents, out, next_label, field_path);
                parents.pop();
            }
        }
        if let prebindgen_conversions::WireNode::Annotation {
            meta: metadata,
            child,
            ..
        } = node
        {
            if let Some(name) = metadata.field() {
                field_path.push(name.to_string().trim_start_matches("r#").into());
                let values = node
                    .boundary_wires()
                    .map(|w| names[&w.name.to_string()].clone())
                    .collect::<Vec<_>>();
                let values = if values.is_empty() {
                    "no boundary values".into()
                } else {
                    values.join(", ")
                };
                out.push_str(&format!(
                    "/* Field {}: {values}. */\n",
                    field_path.join(".")
                ));
                visit(child, names, parents, out, next_label, field_path);
                field_path.pop();
            }
        }
        if let prebindgen_conversions::WireNode::Branch {
            meta: metadata,
            children,
            ..
        } = node
        {
            if metadata.is_values() || metadata.is_fields() {
                for child in children {
                    visit(child, names, parents, out, next_label, field_path);
                }
            }
        }
    }
    let names = wires
        .iter()
        .enumerate()
        .map(|(i, w)| {
            (
                w.name.to_string(),
                if output {
                    format!("output->v{i}")
                } else {
                    w.name.to_string()
                },
            )
        })
        .collect();
    let mut out = String::new();
    visit(
        layout,
        &names,
        &mut Vec::new(),
        &mut out,
        next_label,
        &mut vec![root.trim_start_matches("r#").into()],
    );
    out
}

#[cfg(test)]
fn test_binding<'a>(flat: &'a CBindings, name: &str) -> &'a CBinding {
    flat.functions
        .values()
        .flat_map(|f| &f.metadata.bindings)
        .find(|b| b.name == name)
        .expect("export")
}
#[cfg(test)]
fn test_output<'a>(flat: &'a CBindings, name: &str) -> &'a COutputConverter {
    use prebindgen_declarations::{BindingState, ConfiguredSlot, ResolvedSlot};
    match &test_binding(flat, name).state {
        BindingState::Prepared(c) => &c.output,
        BindingState::Configured(c) => match &c.output {
            ConfiguredSlot::Prepared(p) => p,
            _ => panic!("unprepared output"),
        },
        BindingState::Resolved(c) => match &c.output {
            ResolvedSlot::Prepared(p) => p,
            _ => panic!("unprepared output"),
        },
    }
}
#[cfg(test)]
fn test_input<'a>(flat: &'a CBindings, name: &str, index: usize) -> &'a CInputConverter {
    use prebindgen_declarations::{BindingState, ConfiguredSlot, ResolvedSlot};
    match &test_binding(flat, name).state {
        BindingState::Prepared(c) => &c.inputs[index],
        BindingState::Configured(c) => match &c.inputs[index] {
            ConfiguredSlot::Prepared(p) => p,
            _ => panic!("unprepared input"),
        },
        BindingState::Resolved(c) => match &c.inputs[index] {
            ResolvedSlot::Prepared(p) => p,
            _ => panic!("unprepared input"),
        },
    }
}
#[cfg(test)]
fn test_export<'a>(
    flat: &'a CBindings,
    name: &str,
) -> prebindgen_conversions::BoundFunction<'a, CInputConverter, COutputConverter, CFunction> {
    bindings::views(flat)
        .unwrap()
        .into_iter()
        .find(|f| f.name == name)
        .expect("prepared export")
}
#[cfg(test)]
mod generation_tests {
    use super::*;

    fn error_model(source: &str) -> CBindings {
        let source = syn::parse_file(source).unwrap();
        CBindings::parse(
            source
                .items
                .into_iter()
                .map(|item| (item, Default::default())),
        )
        .unwrap()
    }

    #[test]
    fn uninit_c_storage_rejects_incompatible_representations_and_static_loans() {
        for (ty, expected) in [
            (
                "&mut std::mem::MaybeUninit<bool>",
                "directly compatible scalar",
            ),
            ("&mut MaybeUninit<Item>", "explicit opaque_owned_struct"),
        ] {
            let source =
                format!("pub struct Item {{ pub value: i32 }} pub fn apply(slot: {ty}) {{}}");
            let Err(error) = Cbindgen::new(error_model(&source))
                .opaque_ptr("item", syn::parse_quote!(Item))
                .function(crate::fun!(apply))
                .panic()
                .prepare()
            else {
                panic!("{ty}: incompatible storage should be rejected");
            };
            assert!(error.contains(expected), "{ty}: {error}");
        }

        let Err(error) = CCodec::raw().input_leaf(InputLeaf::new(
            &error_model(""),
            &syn::parse_quote!(&'static mut MaybeUninit<i32>),
            &(),
            syn::parse_quote!(wire),
            syn::parse_quote!(value),
            &Default::default(),
        )) else {
            panic!("foreign storage cannot supply a static reference");
        };
        assert!(error.contains("call-scoped mutable parameter"), "{error}");
    }

    #[test]
    fn uninit_c_storage_does_not_use_the_layout_of_a_referent() {
        let model =
            error_model("pub type Item = i64; pub fn apply(slot: &mut MaybeUninit<&Item>) {}");
        let Err(error) = Cbindgen::new(model)
            .opaque_owned_struct("item", syn::parse_quote!(Item), OpaqueLayout::auto::<i64>())
            .function(crate::fun!(apply))
            .panic()
            .prepare()
        else {
            panic!("inline storage for Item cannot hold a reference to Item");
        };
        assert!(error.contains("explicit opaque_owned_struct"), "{error}");
    }

    #[test]
    fn mutable_byte_views_preserve_ownership_and_optional_layers() {
        use crate::fun;
        let flat = Cbindgen::new(error_model("pub type Owner=String; pub fn bytes(o:&mut Owner)->&mut [u8]{} pub fn maybe(o:&mut Owner)->Option<&mut [u8]>{} pub fn nested(o:&mut Owner)->Option<Option<&mut [u8]>>{} pub fn fallible(o:&mut Owner)->Result<&mut [u8],String>{} pub fn optional(o:&mut Owner)->Result<Option<&mut [u8]>,String>{} pub fn message(e:&String)->String{}"))
            .opaque_ptr("owner", syn::parse_quote!(Owner))
            .opaque_error(syn::parse_quote!(String),fun!(message))
            .function(fun!(bytes)).panic().function(fun!(maybe)).panic()
            .function(fun!(nested)).panic().function(fun!(fallible)).function(fun!(optional))
            .prepare().unwrap();
        for name in ["bytes", "maybe", "nested", "fallible", "optional"] {
            let plan = test_output(&flat, name);
            let views = plan
                .outcomes
                .success
                .boundary_wires()
                .filter(|w| matches!(w.kind, CWire::MutableView))
                .count();
            assert_eq!(views, 1, "{name}");
            assert!(!plan.statements.to_string().contains("Clone"));
            assert!(!plan.statements.to_string().contains("Box"));
        }
        let generated = generate(&flat).unwrap();
        assert!(generated
            .header
            .contains("pb_buffer_view_mut pb_bytes(pb_owner *"));
        assert!(generated
            .header
            .contains("uint8_t *data; size_t len; } pb_buffer_view_mut"));
        assert!(generated.header.contains("pb_buffer_view_mut *out"));
        syn::parse_file(&generated.rust).unwrap();
    }

    #[test]
    fn mutable_byte_views_reject_temporary_owners_and_duplicate_views() {
        use crate::fun;
        let model = || {
            Cbindgen::new(error_model(
                "pub type Owner=String; pub fn bytes(o:&mut Owner)->&mut [u8]{}",
            ))
            .opaque_ptr("owner", syn::parse_quote!(Owner))
        };
        let error = Cbindgen::new(error_model("pub fn temp(o:&String)->&mut [u8]{}"))
            .function(fun!(temp).expand_param("o", crate::expand_param!(&String).reconstruct()))
            .panic()
            .build()
            .err()
            .unwrap();
        assert!(error.contains("reconstructed reference input"), "{error}");
        let error = model()
            .function(
                fun!(bytes).expand_return(expand_return!(&mut [u8]).field_self().field_self()),
            )
            .panic()
            .build()
            .err()
            .unwrap();
        assert!(
            error.contains("mutable reference cannot supply multiple output views"),
            "{error}"
        );
    }

    #[test]
    fn mutable_byte_views_reject_shared_getter_receivers_and_callback_arguments() {
        use crate::fun;
        let model = || {
            Cbindgen::new(error_model("pub fn borrowed(v:&Vec<u8>)->&Vec<u8>{} pub fn rows(v:&Vec<Vec<u8>>)->&Vec<Vec<u8>>{}"))
            .opaque_owned_struct("bytes",syn::parse_quote!(Vec<u8>),OpaqueLayout::auto::<Vec<u8>>())
            .opaque_ptr("vectors",syn::parse_quote!(Vec<Vec<u8>>))
        };
        let getter = || expand_return!(Vec<u8>).field(Cbindgen::owned_view_mut("bytes"));
        for (function, collection) in [(fun!(borrowed), false), (fun!(rows), true)] {
            let error = model()
                .function(function.expand_return(getter()))
                .panic()
                .build()
                .err()
                .unwrap();
            assert!(
                if collection {
                    error.contains("cannot allocate converted rows implicitly")
                } else {
                    error.contains("getter") && error.contains("must take exactly")
                },
                "{error}"
            );
        }
        let error=Cbindgen::new(error_model("pub type Owner=String; pub fn bytes(v:&mut Owner)->&mut [u8]{} pub fn peek(v:&&mut [u8])->&[u8]{}"))
            .opaque_ptr("owner",syn::parse_quote!(Owner))
            .function(fun!(bytes).expand_return(expand_return!(&mut [u8]).field_self().field(fun!(peek))))
            .panic().build().err().unwrap();
        assert!(
            error.contains("mutable reference cannot supply multiple output views"),
            "{error}"
        );
        for argument in ["&mut [u8]", "Option<&mut [u8]>", "Vec<&mut [u8]>"] {
            let source = format!("pub fn emit(cb:impl Fn({argument})){{}}");
            let error = Cbindgen::new(error_model(&source))
                .function(fun!(emit))
                .panic()
                .build()
                .err()
                .unwrap();
            assert!(
                error.contains("mutable callback arguments are unsupported"),
                "{argument}: {error}"
            );
        }
    }

    #[test]
    fn unsupported_composite_callback_borrows_remain_generation_errors() {
        use crate::fun;
        // Arrays use the same recursive collection guard. Other shapes have no
        // declared C representation and must not silently accept borrowed data.
        for argument in [
            "[&mut [u8]; 1]",
            "(&mut [u8],)",
            "Box<&mut [u8]>",
            "Result<&mut [u8],i64>",
        ] {
            let source = format!("pub fn emit(cb:impl Fn({argument})){{}}");
            let parsed = syn::parse_file(&source).unwrap();
            let result = CBindings::parse(
                parsed
                    .items
                    .into_iter()
                    .map(|item| (item, Default::default())),
            )
            .and_then(|flat| Cbindgen::new(flat).function(fun!(emit)).panic().build());
            assert!(result.is_err(), "{argument}");
        }
    }

    #[test]
    fn mutable_owned_byte_view_requires_a_single_getter_and_vec_storage() {
        use crate::fun;
        let model = || {
            Cbindgen::new(error_model("pub fn make()->Vec<u8>{}")).opaque_owned_struct(
                "bytes",
                syn::parse_quote!(Vec<u8>),
                OpaqueLayout::auto::<Vec<u8>>(),
            )
        };
        let expansion = || {
            expand_return!(Vec<u8>)
                .field_self_into()
                .field(Cbindgen::owned_view_mut("bytes"))
        };
        let generated = model()
            .function(fun!(make).expand_return(expansion()))
            .build()
            .unwrap();
        assert!(generated
            .header
            .contains("pb_buffer_view_mut pb_bytes_view_mut(pb_bytes *value)"));
        assert!(!generated.header.contains("pb_owned_string_view_mut"));
        let error = model()
            .function(fun!(make).expand_return(expansion().field(Cbindgen::owned_len("bytes"))))
            .build()
            .err()
            .unwrap();
        assert!(
            error.contains("mutable owner getter must be the only getter view"),
            "{error}"
        );
        let generated = Cbindgen::new(error_model("pub fn text()->String{}"))
            .function(fun!(text))
            .build()
            .unwrap();
        assert!(!generated.header.contains("pb_owned_string_view_mut"));
        let error = Cbindgen::new(error_model(
            "pub type Owner=String; pub fn text(o:&mut Owner)->&mut str{}",
        ))
        .opaque_ptr("owner", syn::parse_quote!(Owner))
        .function(fun!(text))
        .panic()
        .build()
        .err()
        .unwrap();
        assert!(
            error.contains("mutable-reference outputs are unsupported"),
            "{error}"
        );
    }

    #[test]
    fn direct_shared_returns_are_non_owning_nullable_const_pointers() {
        use crate::fun;
        let flat = Cbindgen::new(error_model("pub type Owner=String;pub type Child=String;pub fn child(owner:&Owner)->&Child{}pub fn maybe(owner:&Owner)->Option<&Child>{}pub fn nested(owner:&Owner)->Option<Option<&Child>>{}pub fn fallible(owner:&Owner)->Result<&Child,String>{}pub fn optional(owner:&Owner)->Result<Option<&Child>,String>{}pub fn message(error:&String)->String{}"))
            .opaque_ptr("owner", syn::parse_quote!(Owner))
            .opaque_ptr("child_t", syn::parse_quote!(Child))
            .function(fun!(child)).panic()
            .function(fun!(maybe)).panic()
            .function(fun!(nested)).panic()
            .function(fun!(fallible))
            .function(fun!(optional))
            .opaque_error(syn::parse_quote!(String), fun!(message))
            .prepare().unwrap();
        for name in ["child", "maybe", "nested", "fallible", "optional"] {
            let output = test_output(&flat, name);
            assert!(!output.statements.to_string().contains("Clone"));
            assert!(!output.statements.to_string().contains("Box"));
            let pointers = output
                .outcomes
                .success
                .boundary_wires()
                .filter_map(|w| match &w.kind {
                    CWire::Pointer { pointer, .. } => Some(pointer),
                    _ => None,
                })
                .collect::<Vec<_>>();
            assert_eq!(pointers.len(), 1);
            assert_eq!(pointers[0].access, Access::Shared);
        }
        assert_eq!(
            test_output(&flat, "nested")
                .outcomes
                .success
                .boundary_wires()
                .count(),
            2
        );
        let generated = generate(&flat).unwrap();
        assert!(generated.header.contains("const pb_child_t * pb_child("));
        assert!(generated.header.contains("const pb_child_t * pb_maybe("));
        assert!(generated.header.contains("const pb_child_t * pb_fallible("));
        assert!(generated.header.contains("bool pb_optional("));
        assert!(generated.header.contains("const pb_child_t * *out0"));
        assert!(generated.header.contains("never be freed or consumed"));
        syn::parse_file(&generated.rust).unwrap();
    }

    #[test]
    fn mutable_returns_preserve_exclusive_access_without_ownership_or_copying() {
        use crate::fun;
        let flat = Cbindgen::new(error_model("pub type Owner=String;pub type Child=String;pub fn child(owner:&mut Owner)->&mut Child{}pub fn maybe(owner:&mut Owner)->Option<&mut Child>{}pub fn fallible(owner:&mut Owner)->Result<&mut Child,String>{}pub fn optional(owner:&mut Owner)->Result<Option<&mut Child>,String>{}pub fn message(error:&String)->String{}"))
            .opaque_ptr("owner",syn::parse_quote!(Owner)).opaque_ptr("child_t",syn::parse_quote!(Child))
            .opaque_error(syn::parse_quote!(String),fun!(message))
            .function(fun!(child)).panic().function(fun!(maybe)).panic()
            .function(fun!(fallible)).function(fun!(optional)).prepare().unwrap();
        for name in ["child", "maybe", "fallible", "optional"] {
            let function = flat.function(name).unwrap();
            let output = &function.metadata.bindings[0].call().unwrap().output;
            assert!(!output.statements.to_string().contains("Clone"));
            assert!(!output.statements.to_string().contains("Box"));
            assert!(output.outcomes.success.boundary_wires()
                .all(|w| matches!(&w.kind,CWire::Pointer {pointer,..} if pointer.access==Access::Exclusive)));
        }
        let generated = generate(&flat).unwrap();
        assert!(generated
            .header
            .contains("pb_child_t * pb_child(pb_owner *"));
        assert!(generated
            .header
            .contains("pb_child_t * pb_maybe(pb_owner *"));
        assert!(generated
            .header
            .contains("pb_child_t * pb_fallible(pb_owner *"));
        assert!(generated.header.contains("pb_child_t * *out0"));
        assert!(generated
            .header
            .contains("mutable borrows require exclusive access"));
        syn::parse_file(&generated.rust).unwrap();
    }

    #[test]
    fn mutable_value_and_collection_outputs_have_no_copying_fallback() {
        use crate::fun;
        for returned in ["&mut i64", "&mut str", "&mut [bool]"] {
            let source =
                format!("pub type Owner=String;pub fn value(owner:&mut Owner)->{returned}{{}}");
            let error = Cbindgen::new(error_model(&source))
                .opaque_ptr("owner", syn::parse_quote!(Owner))
                .function(fun!(value))
                .panic()
                .build()
                .err()
                .unwrap();
            assert!(error.contains("mutable"), "{returned}: {error}");
        }
    }

    #[test]
    fn mutable_getter_expansions_are_rejected_instead_of_copied() {
        use crate::fun;
        let error = Cbindgen::new(error_model("pub type Owner=String;pub type Child=String;pub fn make()->Owner{}pub fn child(owner:&Owner)->&mut Child{}"))
            .opaque_ptr("child_t",syn::parse_quote!(Child))
            .function(fun!(make).expand_return(expand_return!(Owner).view(crate::COutputConfig::getter("child",crate::COutputConfig::Leaf(COutputLeafOp::Projected(prebindgen_declarations::Projection::borrowed()))))))
            .build().err().unwrap();
        assert!(
            error.contains("mutable-reference getter results are unsupported"),
            "{error}"
        );
    }

    #[test]
    fn owner_backed_getters_borrow_final_storage_and_keep_wire_order() {
        use crate::fun;
        for mutable in [false, true] {
            let qualifier = if mutable { "mut " } else { "" };
            let source=format!("pub type Owner=String;pub type Child=String;pub fn make()->Owner{{}}pub fn child(o:&{qualifier}Owner)->&{qualifier}Child{{}}");
            for reversed in [false, true] {
                let getter =
                    COutputConfig::getter("child", COutputConfig::Leaf(COutputLeafOp::Value));
                let expansion = if reversed {
                    expand_return!(Owner).view(getter).field_self_into()
                } else {
                    expand_return!(Owner).field_self_into().view(getter)
                };
                let flat = Cbindgen::new(error_model(&source))
                    .opaque_ptr("owner_t", syn::parse_quote!(Owner))
                    .opaque_ptr("child_t", syn::parse_quote!(Child))
                    .function(fun!(make).expand_return(expansion))
                    .prepare()
                    .unwrap();
                let output = test_output(&flat, "make");
                let code = output.statements.to_string();
                assert!(!code.contains("Clone"));
                assert!(
                    code.find("Box :: into_raw").unwrap() < code.find("crate :: child").unwrap()
                );
                let access = output
                    .outcomes
                    .success
                    .boundary_wires()
                    .map(|w| match &w.kind {
                        CWire::Pointer { pointer, .. } => pointer.access,
                        _ => panic!(),
                    })
                    .collect::<Vec<_>>();
                let loan = if mutable {
                    Access::Exclusive
                } else {
                    Access::Shared
                };
                assert_eq!(
                    access,
                    if reversed {
                        vec![loan, Access::Move]
                    } else {
                        vec![Access::Move, loan]
                    }
                );
                generate(&flat).unwrap();
            }
        }
    }

    #[test]
    fn owner_view_near_misses_are_diagnostics_not_implicit_clones() {
        use crate::fun;
        let source="pub type Owner=String;pub type Child=String;pub fn make()->Owner{}pub fn child(o:&Owner)->&Child{}pub fn mutate(o:&mut Owner)->&mut Child{}";
        let model = || {
            Cbindgen::new(error_model(source))
                .opaque_ptr("owner_t", syn::parse_quote!(Owner))
                .opaque_ptr("child_t", syn::parse_quote!(Child))
        };
        let cases = [
            (
                expand_return!(Owner).field(fun!(child)),
                "requires its opaque owner",
            ),
            (
                expand_return!(Owner)
                    .field_self_into()
                    .field(fun!(child))
                    .view(COutputConfig::Leaf(COutputLeafOp::Discard)),
                "supports only",
            ),
            (
                expand_return!(Owner)
                    .field_self_into()
                    .view(COutputConfig::getter(
                        "mutate",
                        COutputConfig::Leaf(COutputLeafOp::Value),
                    ))
                    .field(fun!(child)),
                "only getter view",
            ),
        ];
        for (expansion, message) in cases {
            let error = model()
                .function(fun!(make).expand_return(expansion))
                .build()
                .err()
                .unwrap();
            assert!(error.contains(message), "{error}");
        }
    }

    #[test]
    fn getter_expansions_and_explicit_projections_keep_owned_clones() {
        use crate::fun;
        let flat = Cbindgen::new(error_model("pub type Owner=String;pub type Child=String;pub fn make()->Owner{}pub fn child(owner:&Owner)->&Child{}"))
            .opaque_ptr("owner", syn::parse_quote!(Owner))
            .opaque_ptr("child", syn::parse_quote!(Child))
            .function(fun!(make).expand_return(expand_return!(Owner).view(crate::COutputConfig::getter("child",crate::COutputConfig::Leaf(COutputLeafOp::Projected(prebindgen_declarations::Projection::borrowed()))))))
            .function(fun!(child).expand_return(expand_return!(Child).field_self_cloned()))
            .panic()
            .prepare().unwrap();
        for name in ["make", "child"] {
            let output = test_output(&flat, name);
            assert!(
                output.statements.to_string().contains("Clone"),
                "{name}: {}",
                output.statements
            );
            assert!(output.outcomes.success.boundary_wires().all(
                |w| matches!(&w.kind,CWire::Pointer { pointer,..} if pointer.access == Access::Move)
            ));
        }
    }

    #[test]
    fn loans_reject_reconstructed_inputs_but_allow_static_returns_and_owned_copies() {
        use crate::fun;
        let source = "pub type Child=String;pub fn peek(value:&String)->&Child{}pub fn fixed(value:&String)->&'static Child{}pub fn first(values:&[Child])->&Child{}pub fn copy_child(child:&Child)->Child{}pub fn peek_child(child:&Child)->&Child{}";
        let model = || {
            Cbindgen::new(error_model(source))
                .opaque_ptr("child_t", syn::parse_quote!(Child))
                .expand(expand_param!(&String).reconstruct())
        };
        let bad = model().function(fun!(peek)).panic().build().err().unwrap();
        assert!(
            bad.contains("reconstructed reference input `value`"),
            "{bad}"
        );
        let bad = model()
            .function(
                fun!(peek_child).expand_param(
                    "child",
                    expand_param!(&Child)
                        .variant_with(crate::CInputConfig::call("copy_child").reconstruct())
                        .variant_self(),
                ),
            )
            .panic()
            .build()
            .err()
            .unwrap();
        assert!(
            bad.contains("reconstructed reference input `child`"),
            "{bad}"
        );
        let bad = model()
            .function(
                fun!(first).input(
                    "values",
                    crate::CInputConfig::Unary {
                        operation: CInputUnary::Sequence,
                        child: Box::new(crate::CInputConfig::call("copy_child")),
                    }
                    .reconstruct(),
                ),
            )
            .panic()
            .build()
            .err()
            .unwrap();
        assert!(
            bad.contains("reconstructed reference input `values`"),
            "{bad}"
        );
        model().function(fun!(fixed)).panic().build().unwrap();
        model()
            .function(fun!(peek).expand_return(expand_return!(Child).field_self_cloned()))
            .panic()
            .build()
            .unwrap();
    }

    #[test]
    fn expanded_reference_to_option_keeps_ordinary_value_conversion() {
        use crate::fun;
        let source = "pub type Child=String;pub type Owner=String;pub fn maybe(owner:&Owner)->&Option<Child>{}pub fn length(child:&Child)->i64{}pub fn fallible(owner:&Owner)->Result<&Option<Child>,String>{}pub fn message(error:&String)->String{}";
        let generated = Cbindgen::new(error_model(source))
            .opaque_ptr("owner", syn::parse_quote!(Owner))
            .function(fun!(maybe).expand_return(expand_return!(Child).field(fun!(length))))
            .panic()
            .function(fun!(fallible).expand_return(expand_return!(Child).field(fun!(length))))
            .opaque_error(syn::parse_quote!(String), fun!(message))
            .build()
            .unwrap();
        assert!(generated
            .header
            .contains("int32_t pb_maybe(const pb_owner *"));
        syn::parse_file(&generated.rust).unwrap();
    }

    #[test]
    fn callbacks_in_rows_are_registered_without_adding_parameters() {
        let model = error_model(
            "pub type Handler=String;
             pub fn make(cb:impl Fn(i64)->i64)->Handler{}
             pub fn nested(handlers:Vec<Handler>)->i64{}",
        );
        let prepared = Cbindgen::new(model)
            .function(crate::fun!(nested).expand_param(
                "handlers",
                CInputConfig::for_type(
                    syn::parse_quote!(Handler),
                    CInputConfig::constructor("make", [callback!(impl Fn(i64) -> i64).into()]),
                ),
            ))
            .panic()
            .prepare()
            .unwrap();
        let f = test_export(&prepared, "nested");
        let mut parameters = prebindgen_conversions::boundary_wires(f.input_nodes().unwrap());
        assert!(matches!(parameters.next().unwrap().kind, CWire::Rows));
        assert!(parameters.next().is_none());
        let callback = prebindgen_conversions::wire_definitions(f.input_nodes().unwrap())
            .find_map(|wire| match &wire.kind {
                CWire::Callback { callback } => Some(callback.public_name(&prepared.metadata)),
                _ => None,
            })
            .unwrap();
        let generated = generate(&prepared).unwrap();
        assert!(generated.header.contains(&format!("}} {callback};")));
        assert!(generated
            .header
            .contains(&format!("typedef {callback} pb_nested_handlers;")));
        let signature = generated
            .header
            .lines()
            .find(|line| line.contains(" pb_nested("))
            .unwrap();
        assert!(!signature.contains(','), "{signature}");
        syn::parse_file(&generated.rust).unwrap();
    }

    #[test]
    fn callback_borrows_copies_and_expansions_have_distinct_stable_abis() {
        use crate::fun;
        fn prepared(reverse: bool, global_copy: bool) -> CBindings {
            let mut declarations = vec![
                fun!(borrowed),
                fun!(copied).expand_param(
                    "cb",
                    callback!(impl Fn(&Handle))
                        .expand_param(0, expand_return!(Handle).field_self_cloned()),
                ),
                fun!(expanded).expand_param(
                    "cb",
                    callback!(impl Fn(&Handle))
                        .expand_param(0, expand_return!(Handle).field(fun!(number))),
                ),
            ];
            if reverse {
                declarations.reverse();
            }
            let mut builder=Cbindgen::new(error_model("pub type Handle=String;pub fn borrowed(cb:impl Fn(&Handle)){}pub fn copied(cb:impl Fn(&Handle)){}pub fn expanded(cb:impl Fn(&Handle)){}pub fn number(h:&Handle)->i64{}"))
                .opaque_ptr("handle",syn::parse_quote!(Handle));
            if global_copy {
                builder = builder.expand(expand_return!(&Handle).field_self_cloned());
            }
            for function in declarations {
                builder = builder.function(function).panic();
            }
            builder.prepare().unwrap()
        }
        fn callbacks(flat: &CBindings) -> std::collections::BTreeMap<String, String> {
            ["borrowed","copied","expanded"].into_iter().map(|name| {
                let function=test_export(flat,name);
                let wire=prebindgen_conversions::boundary_wires(function.input_nodes().unwrap()).next().unwrap();
                let CWire::Callback {callback}= &wire.kind else {panic!()};
                let field=callback.argument_fields().next().unwrap();
                match name {
                    "borrowed" => assert!(matches!(&field.kind,CWire::Pointer{pointer,..} if pointer.access==Access::Shared)),
                    "copied" => assert!(matches!(&field.kind,CWire::Pointer{pointer,..} if pointer.access==Access::Move)),
                    _ => assert!(matches!(&field.kind,CWire::Scalar{primitive:Primitive::I64,..})),
                }
                (name.into(),callback.name.clone())
            }).collect()
        }
        let first = callbacks(&prepared(false, false));
        assert_eq!(
            first
                .values()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            3
        );
        assert_eq!(first, callbacks(&prepared(true, false)));
        let global = prepared(false, true);
        let function = test_export(&global, "borrowed");
        let wire = prebindgen_conversions::boundary_wires(function.input_nodes().unwrap())
            .next()
            .unwrap();
        let CWire::Callback { callback } = &wire.kind else {
            panic!()
        };
        assert!(
            matches!(&callback.argument_fields().next().unwrap().kind,CWire::Pointer{pointer,..} if pointer.access==Access::Move)
        );
        assert_eq!(callback.name, first["copied"]);
    }

    #[test]
    fn optional_callback_references_preserve_their_borrow() {
        use crate::operations::{COutput, COutputLeafOp, COutputUnary};
        use prebindgen_declarations::compile_callback_argument;
        let output = compile_callback_argument(
            &error_model("pub type Child=String;"),
            &CCodec::raw(),
            &syn::parse_quote!(Option<&Child>),
            &COutput::Unary {
                operation: COutputUnary::Optional,
                child: Box::new(COutput::Leaf(COutputLeafOp::Value)),
            },
            0,
            false,
            &(),
        )
        .unwrap();
        assert!(!output.statements.to_string().contains("Clone"));
        assert!(output.outcomes.success.boundary_wires().all(
            |w| matches!(&w.kind, CWire::Pointer {pointer,..} if pointer.access == Access::Shared)
        ));
    }

    #[test]
    fn reclaiming_undelivered_outputs_does_not_destroy_loans() {
        let context = CContext {
            input_transfers: prebindgen_conversions::InputTransfers::Forbidden,
            row_types: Default::default(),
            acknowledgement: syn::parse_quote!(accepted),
            output_pointer: syn::parse_quote!(out),
            output_type: syn::parse_quote!(Returned),
            error_pointer: syn::parse_quote!(error),
            error_reported: syn::parse_quote!(reported),
            output_committed: quote!(),
            buffer_type: syn::parse_quote!(Buffer),
            wide_integer_type: syn::parse_quote!(Wide),
            read_buffer: syn::parse_quote!(read),
        };
        for reference in [syn::parse_quote!(&Child), syn::parse_quote!(&mut Child)] {
            let plan = CCodec::raw()
                .output_return_reference(
                    &error_model("pub type Child=String;"),
                    &reference,
                    &(),
                    syn::parse_quote!(child),
                    quote!(source),
                )
                .unwrap()
                .unwrap();
            let wire = plan.outcomes.success.boundary_wires().next().unwrap();
            let release = sequence::release(
                &plan.outcomes.success,
                &[(wire, quote!(child))],
                &context,
                false,
            );
            assert!(release.is_empty());
            let mut owned = wire.clone();
            if let CWire::Pointer { pointer, .. } = &mut owned.kind {
                pointer.access = Access::Move;
            }
            assert!(!sequence::release(
                &plan.outcomes.success,
                &[(&owned, quote!(child))],
                &context,
                false
            )
            .is_empty());
        }
    }
    #[test]
    fn opaque_declarations_override_builtin_and_collection_types() {
        use crate::fun;
        for ty in [syn::parse_quote!(String), syn::parse_quote!(Vec<Item>)] {
            let generated = Cbindgen::new(error_model("pub type Item=String;"))
                .opaque_ptr("native", ty)
                .build()
                .unwrap();
            assert!(generated.header.contains("pb_native"));
        }
        let generated = Cbindgen::new(error_model("pub fn f()->String{}"))
            .opaque_ptr("native", syn::parse_quote!(String))
            .function(fun!(f))
            .build()
            .unwrap();
        assert!(generated.header.contains("pb_native * pb_f("));
        for ty in [
            syn::parse_quote!(Option<Item>),
            syn::parse_quote!(&Item),
            syn::parse_quote!(Result<Item,Item>),
        ] {
            assert!(Cbindgen::new(error_model("pub type Item=String;"))
                .opaque_ptr("bad", ty)
                .prepare()
                .is_err());
        }
    }
    #[test]
    fn error_conversion_reads_current_flat_definition() {
        let codec = CCodec::declared();
        let mut flat =
            error_model("pub struct Failure{pub code:i64}pub fn f()->Result<i64,Failure>{}");
        let ty = flat.resolve_type(&syn::parse_quote!(Failure)).unwrap();
        flat.type_metadata_mut(&ty).unwrap().error = Some(std::rc::Rc::new(
            errors::ErrorBinding::declared("initial".into(), ty.clone()),
        ));
        let declarations = crate::CSourceResolver::new(&mut flat, vec![], vec![], vec![]).unwrap();
        errors::resolve(&mut flat, &codec, &declarations).unwrap();
        codec.compile_declarations(&mut flat, &()).unwrap();
        let error = flat.type_metadata_mut(&ty).unwrap().error.as_mut().unwrap();
        std::rc::Rc::make_mut(error).name = "updated".into();
        let code = codec
            .source_error(SourceError {
                flat: &flat,
                ty: &ty,
                extra: &(),
                value: quote!(source),
                message: None,
            })
            .unwrap()
            .propagate
            .to_string();
        assert!(code.contains("__pb_report_updated"));
        assert!(!code.contains("__pb_report_initial"));
    }
    #[test]
    fn prebound_function_policy_is_read_from_flat() {
        use crate::{bind_input, bind_output, CInputConfig as CInput, COutputConfig as COutput};
        let mut flat = error_model("pub type Item=String;pub fn inspect(value:&Item)->i64{}");
        flat.type_metadata_mut(&syn::parse_quote!(Item))
            .unwrap()
            .representation = Some(CRepresentation::Pointer {
            name: "item".into(),
            order: 0,
        });
        bindings::install(
            &mut flat,
            fun!(inspect),
            Some(CFunction {
                abort_on_failure: true,
                ..Default::default()
            }),
        )
        .unwrap();
        bind_input(
            &mut flat,
            &CCodec::raw(),
            "inspect",
            "value",
            &CInput::Leaf(CInputLeafOp::Value),
            &(),
        )
        .unwrap();
        bind_output(
            &mut flat,
            &CCodec::raw(),
            "inspect",
            &COutput::Leaf(COutputLeafOp::Value),
            &(),
        )
        .unwrap();
        let prepared = Cbindgen::new(flat).prepare().unwrap();
        assert!(
            prepared.function("inspect").unwrap().metadata.bindings[0]
                .metadata
                .abort_on_failure
        );
        assert!(generate(&prepared).unwrap().header.contains("pb_inspect"));
    }
    #[test]
    fn logical_outcomes_and_sequence_fields_are_independent_of_c_transport() {
        use crate::fun;

        let mut flat=error_model("pub struct Failure {pub code:i64,pub info:Option<String>} pub fn f(v:Option<Vec<i64>>)->Result<Option<Vec<Option<i64>>>,Failure>{}");
        let ty = flat.resolve_type(&syn::parse_quote!(Failure)).unwrap();
        let codec = CCodec::declared();
        flat.type_metadata_mut(&ty).unwrap().error = Some(std::rc::Rc::new(
            errors::ErrorBinding::declared("failure".into(), ty.clone()),
        ));
        let declarations = CSourceResolver::new(&mut flat, vec![], vec![], vec![]).unwrap();
        errors::resolve(&mut flat, &codec, &declarations).unwrap();
        let decl = fun!(f).callback_return();
        declarations.fill(&mut flat, &codec, &decl, &()).unwrap();
        let normal = test_export(&flat, "f");
        assert_eq!(
            prebindgen_conversions::wire_definitions(normal.input_nodes().unwrap()).count(),
            3
        );
        let mut parameters = prebindgen_conversions::boundary_wires(normal.input_nodes().unwrap());
        assert!(matches!(
            parameters.next().unwrap().kind,
            CWire::Scalar {
                primitive: Primitive::I32,
                ..
            }
        ));
        assert!(matches!(parameters.next().unwrap().kind, CWire::Rows));
        assert!(parameters.next().is_none());
        let output = normal.output_conversion().unwrap();
        let prebindgen_conversions::Outcomes {
            success,
            source_error: Some(errors),
            binding_failure: Some(binding_failure),
        } = output.output_outcomes()
        else {
            panic!("all three completion channels must be declared")
        };

        assert_eq!(success.wire_definitions().count(), 4);

        assert_eq!(errors.wire_definitions().count(), 3);
        assert_eq!(
            flat.type_info(&ty)
                .unwrap()
                .metadata
                .error
                .as_ref()
                .unwrap()
                .plan()
                .unwrap()
                .outcomes
                .success
                .boundary_wires()
                .count(),
            3
        );
        assert_eq!(binding_failure.wire_definitions().count(), 1);
        assert_ne!(
            prebindgen_conversions::wire_definitions([success, errors, binding_failure]).count(),
            output.values.len()
        );
        assert!(matches!(
            success.wire_definitions().last().unwrap().kind,
            CWire::Scalar {
                primitive: Primitive::I64,
                ..
            }
        ));
        let shape = |layout: &COutputWireNode| {
            let (_, element, _) = sequence::return_sequence(layout).unwrap();
            prebindgen_conversions::wire_definitions_with_paths(std::iter::once(element))
                .map(|e| (e.path, prebindgen_flat::type_key(&e.wire.rust_type())))
                .collect::<Vec<_>>()
        };
        let expected = shape(&output.output_outcomes().success);
        let expected_paths = prebindgen_conversions::wire_definitions_with_paths(std::iter::once(
            &output.output_outcomes().success,
        ))
        .map(|entry| entry.path)
        .collect::<Vec<_>>();
        sequence::callback_target(&(test_output(&flat, "f")).output_outcomes().success).unwrap();
        assert_eq!(flat.functions.len(), 1);
        let callback = test_output(&flat, "f_each");
        assert_eq!(shape(&callback.output_outcomes().success), expected);
        assert_eq!(
            prebindgen_conversions::wire_definitions_with_paths(std::iter::once(
                &callback.output_outcomes().success
            ))
            .map(|entry| entry.path)
            .collect::<Vec<_>>(),
            expected_paths
        );
        assert!(matches!(
            callback
                .output_outcomes()
                .success
                .boundary_wires()
                .nth(1)
                .unwrap()
                .kind,
            CWire::Scalar {
                primitive: Primitive::Usize,
                ..
            }
        ));
    }
    #[test]
    fn callback_return_rejects_unrelated_output_values() {
        use crate::fun;
        let source=syn::parse_file("pub fn values()->Option<Vec<i64>>{} pub fn number(v:&Option<Vec<i64>>)->i64{} pub fn view(v:&Option<Vec<i64>>)->Vec<i64>{}").unwrap();
        let flat = CBindings::parse(
            source
                .items
                .into_iter()
                .map(|item| (item, Default::default())),
        )
        .unwrap();
        let result = Cbindgen::new(flat)
            .function(
                fun!(values).callback_return().expand_return(
                    expand_return!(Option<Vec<i64>>)
                        .field(fun!(number))
                        .field(fun!(view)),
                ),
            )
            .panic()
            .build();
        assert!(result
            .err()
            .unwrap()
            .contains("callback_return requires exactly one outer sequence"));
    }

    #[test]
    fn callback_only_elements_require_declared_c_types() {
        let source =
            syn::parse_file("pub struct Undeclared {pub n:i32} pub fn values()->Vec<Undeclared>{}")
                .unwrap();
        let flat = CBindings::parse(
            source
                .items
                .into_iter()
                .map(|item| (item, Default::default())),
        )
        .unwrap();
        let error = Cbindgen::new(flat)
            .function(crate::fun!(values).callback_return_only())
            .panic()
            .build()
            .err()
            .unwrap();
        assert!(error.contains("declare a C opaque pointer"), "{error}");
    }

    #[test]
    fn callback_returns_preserve_buffers_and_require_explicit_abort_policy() {
        let flat = || {
            let source = syn::parse_file("pub fn values()->Vec<i64>{}").unwrap();
            CBindings::parse(
                source
                    .items
                    .into_iter()
                    .map(|item| (item, Default::default())),
            )
            .unwrap()
        };
        let builder = || Cbindgen::new(flat()).function(crate::fun!(values).callback_return());
        assert!(builder().build().err().unwrap().contains(".panic()"));
        let output = builder().panic().build().unwrap();
        assert!(output.header.contains("test_values") || output.header.contains("pb_values("));
        assert!(output.header.contains("pb_values_each("));
        assert!(output
            .header
            .contains("void (*callback)(void *context, int64_t v0)"));
        syn::parse_file(&output.rust).unwrap();
    }

    #[test]
    fn structured_error_registration_is_explicit_and_conflicts_are_rejected() {
        use crate::fun;
        let source="pub struct Error {pub code:i64} pub fn message(error:&Error)->String{} pub fn f()->Result<i64,Error>{}";
        assert!(Cbindgen::new(error_model(source))
            .function(fun!(f))
            .build()
            .err()
            .unwrap()
            .contains("explicit error_mapper"));
        assert!(Cbindgen::new(error_model(source))
            .error("error", syn::parse_quote!(Error))
            .error("other", syn::parse_quote!(Error))
            .function(fun!(f))
            .build()
            .is_err());
        assert!(Cbindgen::new(error_model(source))
            .error("error", syn::parse_quote!(Error))
            .error_mapper(syn::parse_quote!(Error), fun!(message))
            .function(fun!(f))
            .build()
            .err()
            .unwrap()
            .contains("cannot also select"));
        let generated = Cbindgen::new(error_model(source))
            .error("error", syn::parse_quote!(Error))
            .function(fun!(f))
            .build()
            .unwrap();
        assert!(generated
            .header
            .contains("bool pb_f(int64_t *out0, pb_error *error)"));
        assert!(!generated.header.contains("pb_f_result *"));
        assert!(generated.header.contains("int64_t code;"));
    }
    #[test]
    fn error_field_names_follow_wire_subtrees_and_avoid_c_keywords() {
        use crate::fun;
        let generated = Cbindgen::new(error_model(
            "pub struct Error {pub empty:(),pub value:Option<i64>} pub fn f()->Result<(),Error>{}",
        ))
        .error("error", syn::parse_quote!(Error))
        .function(fun!(f))
        .build()
        .unwrap();
        assert!(generated
            .header
            .contains("Field error.empty: no boundary values"));
        assert!(generated
            .header
            .contains("Field error.value: error->v0, error->v1"));
        let generated = Cbindgen::new(error_model(
            "pub struct Error {pub char:String,pub v0:i64} pub fn f()->Result<(),Error>{}",
        ))
        .error("error", syn::parse_quote!(Error))
        .function(fun!(f))
        .build()
        .unwrap();
        assert!(generated.header.contains("pb_owned_string v0;"));
        assert!(generated.header.contains("int64_t v1;"));
        assert!(!generated.header.contains("pb_buffer char;"));
    }

    #[test]
    fn unit_and_optional_handle_results_use_the_expected_explicit_outputs() {
        use crate::fun;
        let source="pub type Handle=String; pub struct Error {pub code:i64} pub fn unit()->Result<(),Error>{} pub fn make()->Result<Handle,Error>{} pub fn maybe()->Result<Option<Handle>,Error>{}";
        let generated = Cbindgen::new(error_model(source))
            .opaque_ptr("handle", syn::parse_quote!(Handle))
            .error("error", syn::parse_quote!(Error))
            .function(fun!(unit))
            .function(fun!(make))
            .function(fun!(maybe))
            .build()
            .unwrap();
        assert!(generated.header.contains("bool pb_unit(pb_error *error)"));
        assert!(generated
            .header
            .contains("pb_handle * pb_make(pb_error *error)"));
        assert!(generated
            .header
            .contains("bool pb_maybe(pb_handle * *out0, pb_error *error)"));
        assert!(generated.header.contains("NULL means failure"));
    }

    #[test]
    fn multiple_collection_observations_follow_the_actual_borrow() {
        use crate::{bind_output, COutputConfig as COutput};
        let seq = |copy: bool| COutput::Unary {
            operation: COutputUnary::Sequence {
                delivery: prebindgen_declarations::SequenceDelivery::Value,
                mode: copy.then_some(prebindgen_declarations::ProjectionMode::Borrowed),
            },
            child: Box::new(COutput::Leaf(COutputLeafOp::Value)),
        };
        for (source, recipe) in [
            (
                "pub fn f()->&Vec<i64> {}",
                COutput::combine([seq(false), seq(false)]),
            ),
            (
                "pub struct Record { pub values: Vec<i64> } pub fn f()->Record {}",
                COutput::fields([COutput::combine([seq(true), seq(true)])]),
            ),
        ] {
            let source = syn::parse_file(source).unwrap();
            let mut flat =
                CBindings::parse(source.items.into_iter().map(|i| (i, Default::default())))
                    .unwrap();
            bind_output(&mut flat, &CCodec::raw(), "f", &recipe, &()).unwrap();
            assert_eq!(
                test_output(&flat, "f")
                    .outcomes
                    .success
                    .boundary_wires()
                    .count(),
                2
            );
            Cbindgen::new(flat).build().unwrap();
        }
    }

    #[test]
    fn option_comment_labels_are_unique_across_parameters_and_result() {
        use crate::{bind_input, bind_output, CInputConfig as CInput, COutputConfig as COutput};
        let source = syn::parse_file("pub fn echo(a: Option<Option<char>>, b: Option<Option<char>>) -> Option<Option<char>> { a }").unwrap();
        let mut flat =
            CBindings::parse(source.items.into_iter().map(|i| (i, Default::default()))).unwrap();
        let input = CInput::Unary {
            operation: CInputUnary::Optional,
            child: Box::new(CInput::Unary {
                operation: CInputUnary::Optional,
                child: Box::new(CInput::Leaf(CInputLeafOp::Value)),
            }),
        };
        for param in ["a", "b"] {
            bind_input(&mut flat, &CCodec::raw(), "echo", param, &input, &()).unwrap();
        }
        let output = COutput::Unary {
            operation: COutputUnary::Optional,
            child: Box::new(COutput::Unary {
                operation: COutputUnary::Optional,
                child: Box::new(COutput::Leaf(COutputLeafOp::Value)),
            }),
        };
        bind_output(&mut flat, &CCodec::raw(), "echo", &output, &()).unwrap();
        let header = Cbindgen::new(flat)
            .function(crate::fun!(echo))
            .panic()
            .build()
            .unwrap()
            .header;
        for i in 0..6 {
            assert_eq!(header.matches(&format!("Option option{i}:")).count(), 1);
        }
        for parent in [0, 2, 4] {
            assert!(header.contains(&format!("only when option{parent} is present")));
        }
    }

    #[test]
    fn header_describes_shared_nested_empty_and_multiwire_fields() {
        use crate::{bind_output, COutputConfig as COutput};
        let source = syn::parse_file("pub struct Empty {} pub struct Pair { pub x: i32, pub y: i32 } pub struct Record { pub empty: Empty, pub pair: Pair, pub maybe: Option<i32> } pub fn make() -> Record { unreachable!() }").unwrap();
        let mut flat =
            CBindings::parse(source.items.into_iter().map(|i| (i, Default::default()))).unwrap();
        let recipe = COutput::Branch {
            operation: COutputBranch::Fields,
            children: vec![
                COutput::Branch {
                    operation: COutputBranch::Fields,
                    children: vec![],
                },
                COutput::Branch {
                    operation: COutputBranch::Fields,
                    children: vec![
                        COutput::Leaf(COutputLeafOp::Value),
                        COutput::Leaf(COutputLeafOp::Value),
                    ],
                },
                COutput::Unary {
                    operation: COutputUnary::Optional,
                    child: Box::new(COutput::Leaf(COutputLeafOp::Value)),
                },
            ],
        };
        bind_output(&mut flat, &CCodec::raw(), "make", &recipe, &()).unwrap();
        let header = Cbindgen::new(flat).build().unwrap().header;
        assert!(header.contains("Field return.empty: no boundary values."));
        assert!(header.contains("Field return.pair: return value, *out1."));
        assert!(header.contains("Field return.pair.x: return value."));
        assert!(header.contains("Field return.pair.y: *out1."));
        assert!(header.contains("Field return.maybe: *out2, *out3."));
    }

    #[test]
    fn character_niches_exhaust_at_the_carrier_limit() {
        let wire: CWire = CWire::scalar(Primitive::Char);
        assert!(wire
            .remaining_niche(&CNiche::Integer(u32::MAX as i64))
            .is_none());
        assert!(matches!(
            wire.remaining_niche(&CNiche::Integer(0x110000)),
            Some(CNiche::Integer(0x110001))
        ));
    }

    #[test]
    fn shared_compiler_suppresses_niches_in_selector_arms() {
        use crate::{bind_input, CInputConfig as CInput};
        for (payload, arm) in [
            ("char", CInput::Leaf(CInputLeafOp::Value)),
            (
                "Option<char>",
                CInput::Unary {
                    operation: CInputUnary::Optional,
                    child: Box::new(CInput::Leaf(CInputLeafOp::Value)),
                },
            ),
        ] {
            let source = syn::parse_file(&format!("pub fn echo(value: {payload}) {{}}")).unwrap();
            let mut flat =
                CBindings::parse(source.items.into_iter().map(|i| (i, Default::default())))
                    .unwrap();
            let selector = CInput::Branch {
                operation: CInputBranch::Selector,
                children: vec![arm.clone(), arm.clone()],
            };
            bind_input(&mut flat, &CCodec::raw(), "echo", "value", &selector, &()).unwrap();
            assert_eq!(
                test_input(&flat, "echo", 0)
                    .input_node()
                    .boundary_wires()
                    .count(),
                3
            );
            // Check suppression before an outer option can clear the arm niches.
            for wire in test_input(&flat, "echo", 0)
                .input_node()
                .boundary_wires()
                .skip(1)
            {
                assert!(matches!(
                    wire.kind,
                    CWire::Scalar {
                        primitive: Primitive::Char,
                        ..
                    }
                ));
                assert!(wire.kind.available_niche().is_none());
            }
            let source =
                syn::parse_file(&format!("pub fn echo(value: Option<{payload}>) {{}}")).unwrap();
            let mut flat =
                CBindings::parse(source.items.into_iter().map(|i| (i, Default::default())))
                    .unwrap();
            let recipe = CInput::Unary {
                operation: CInputUnary::Optional,
                child: Box::new(CInput::Branch {
                    operation: CInputBranch::Selector,
                    children: vec![arm.clone(), arm],
                }),
            };
            bind_input(&mut flat, &CCodec::raw(), "echo", "value", &recipe, &()).unwrap();
            let plan = test_input(&flat, "echo", 0);
            // Presence flag + selector + two char carriers. Even a remaining
            // niche of an optional arm cannot describe the outer option.
            assert_eq!(
                test_input(&flat, "echo", 0)
                    .input_node()
                    .boundary_wires()
                    .count(),
                4
            );
            let prebindgen_conversions::WireNode::Chain {
                meta: CInputWireChain::Optional(outer_metadata),
                ..
            } = &plan.node
            else {
                panic!()
            };
            let optional = outer_metadata;
            assert!(optional.niche().is_none());
            assert_eq!(
                *optional.discriminator(),
                test_input(&flat, "echo", 0)
                    .input_node()
                    .boundary_wires()
                    .next()
                    .unwrap()
                    .name
            );
        }
    }

    #[test]
    fn extending_flat_rejects_conflicting_c_representations_in_either_order() {
        for pointer_first in [false, true] {
            let flat = error_model("pub enum E { A, B }");
            let first = if pointer_first {
                Cbindgen::new(flat).opaque_ptr("handle", syn::parse_quote!(E))
            } else {
                Cbindgen::new(flat).enum_type("code", syn::parse_quote!(E))
            }
            .configure()
            .unwrap();
            let next = if pointer_first {
                Cbindgen::new(first).enum_type("code", syn::parse_quote!(E))
            } else {
                Cbindgen::new(first).opaque_ptr("handle", syn::parse_quote!(E))
            };
            assert!(next.configure().err().unwrap().contains("conflicting"));
        }
        let flat = error_model("pub struct Row { pub value: i64 }");
        let configured = Cbindgen::new(flat)
            .opaque_ptr("row", syn::parse_quote!(Row))
            .configure()
            .unwrap();
        assert!(matches!(
            configured
                .type_info(&syn::parse_quote!(crate::Row))
                .unwrap()
                .definition,
            prebindgen_flat::TypeDefinition::Record(_)
        ));
        assert!(matches!(
            configured
                .type_info(&syn::parse_quote!(crate::Row))
                .unwrap()
                .metadata
                .representation,
            Some(CRepresentation::Pointer { .. })
        ));
    }

    #[test]
    fn public_emission_rejects_invalid_c_type_names_without_panicking() {
        let mut prepared = Cbindgen::new(error_model("pub type Handle=String;pub enum E{A,B}"))
            .opaque_ptr("handle", syn::parse_quote!(Handle))
            .enum_type("choice", syn::parse_quote!(E))
            .prepare()
            .unwrap();
        prepared
            .type_info_mut(&syn::parse_quote!(crate::Handle))
            .unwrap()
            .metadata
            .representation = Some(CRepresentation::Pointer {
            name: "bad-name".into(),
            order: 0,
        });
        assert!(generate(&prepared).is_err());
        prepared
            .type_info_mut(&syn::parse_quote!(crate::Handle))
            .unwrap()
            .metadata
            .representation = Some(CRepresentation::Pointer {
            name: "handle".into(),
            order: 0,
        });
        let Some(CRepresentation::Enum(enumeration)) = &mut prepared
            .type_info_mut(&syn::parse_quote!(crate::E))
            .unwrap()
            .metadata
            .representation
        else {
            panic!("expected enum representation")
        };
        std::rc::Rc::make_mut(enumeration).name = "bad-name".into();
        assert!(generate(&prepared).is_err());
    }

    #[test]
    fn public_emission_validates_abort_policy_and_module_settings() {
        let flat = error_model("pub fn f(c:char)->char{}");
        let mut prepared = Cbindgen::new(flat)
            .function(crate::fun!(f))
            .panic()
            .prepare()
            .unwrap();
        prepared.function_mut("f").unwrap().metadata.bindings[0]
            .metadata
            .abort_on_failure = false;
        prepared.function_mut("f").unwrap().metadata.bindings[0]
            .metadata
            .requires_abort = true;
        assert!(generate(&prepared).err().unwrap().contains("abort policy"));
        prepared.function_mut("f").unwrap().metadata.bindings[0]
            .metadata
            .abort_on_failure = true;
        prepared.metadata.prefix = "invalid-prefix".into();
        assert!(generate(&prepared).is_err());
        prepared.metadata.prefix = "test".into();
        prepared
            .function_mut("f")
            .unwrap()
            .metadata
            .bindings
            .clear();
        assert!(!generate(&prepared).unwrap().header.contains("test_f("));
    }

    #[test]
    fn emission_reads_only_the_prepared_flat() {
        let source = syn::parse_file("pub enum E { A, B } pub fn echo(e:E)->E{}").unwrap();
        let flat =
            CBindings::parse(source.items.into_iter().map(|i| (i, Default::default()))).unwrap();
        let prepared = Cbindgen::new(flat)
            .prefix("custom")
            .enum_type("choice", syn::parse_quote!(E))
            .function(crate::fun!(echo))
            .panic()
            .prepare()
            .unwrap();
        assert!(prepared
            .type_info(&syn::parse_quote!(crate::E))
            .unwrap()
            .metadata
            .enumeration()
            .is_some());
        let first = generate(&prepared).unwrap();
        let second = generate(&prepared.clone()).unwrap();
        assert_eq!(first.rust, second.rust);
        assert_eq!(first.header, second.header);
        assert!(first.header.contains("custom_choice"));
        assert!(first.header.contains("custom_echo"));
    }

    #[test]
    fn rejects_invalid_pointer_names_during_preparation() {
        let source = syn::parse_file("pub type Handle = String;").unwrap();
        let flat = CBindings::parse(
            source
                .items
                .into_iter()
                .map(|item| (item, Default::default())),
        )
        .unwrap();
        let result = Cbindgen::new(flat)
            .opaque_ptr("invalid-name", syn::parse_quote!(Handle))
            .build();
        assert_eq!(result.err().unwrap(), "invalid identifier `invalid-name`");
    }

    #[test]
    fn recoverable_c_results_require_a_declared_binding_failure_channel() {
        use crate::fun;

        let mut flat = error_model("pub fn message(e:i64)->String{} pub fn f()->Result<i64,i64>{}");
        let declarations = CSourceResolver::new(&mut flat, vec![], vec![], vec![]).unwrap();
        declarations
            .fill(
                &mut flat,
                &CCodec::raw(),
                &fun!(f).on_error(fun!(message)),
                &(),
            )
            .unwrap();
        let output = &mut flat.function_mut("f").unwrap().metadata.bindings[0]
            .call_mut()
            .unwrap()
            .output;
        output.outcomes.binding_failure = None;
        flat.function_mut("f").unwrap().metadata.bindings[0].metadata = CFunction::default();
        let error = generate(&flat).err().unwrap();
        assert!(error.contains("binding-failure schema"));
    }

    #[test]
    fn emits_custom_slot_code_without_building_a_plan() {
        #[allow(clippy::type_complexity)] // Custom slot storage keeps every metadata type explicit.
        struct CountedOutput(
            std::rc::Rc<std::cell::Cell<usize>>,
            prebindgen_conversions::Outcomes<COutputWireNode>,
        );
        impl prebindgen_conversions::Conversion for CountedOutput {
            type Wire = CWire;
            type Chain = COutputWireChain;
            type Branch = COutputWireBranch;
            type Annotation = COutputWireAnnotation;
            type Container = COutputWireContainer;
            type SlotFragment<'a> = prebindgen_conversions::OutputFragment<'a, CContext>;

            fn code_fragment_slot(
                &self,
                mode: Self::SlotFragment<'_>,
                _: &syn::Type,
            ) -> Result<TokenStream> {
                use prebindgen_conversions::OutputFragment;
                Ok(match mode {
                    OutputFragment::Prepare { next, .. } => {
                        self.0.set(self.0.get() + 1);
                        quote!({ #next })
                    }
                    OutputFragment::Deliver { next, .. } => quote!({ #next }),
                    OutputFragment::Commit { .. } | OutputFragment::Result { .. } => quote!(()),
                })
            }
        }
        impl prebindgen_conversions::OutputConversion for CountedOutput {
            fn output_outcomes(&self) -> &prebindgen_conversions::Outcomes<COutputWireNode> {
                &self.1
            }
        }
        struct CountedSchema;
        impl prebindgen_flat::Schema for CountedSchema {
            type Parameter = ();
            type Return = ();
            type Module = CModule;
            type Function = CFunctionData<CInputPlan<CWire>, CountedOutput>;
            type Type = CType;
            type Field = ();
            type Variant = ();
            type Record = ();
            type Enum = ();
            type PayloadEnum = ();
        }
        let count = std::rc::Rc::new(std::cell::Cell::new(0));
        let source = syn::parse_file("pub fn noop() {}").unwrap();
        let mut flat = Flat::<CountedSchema>::parse(
            source
                .items
                .into_iter()
                .map(|item| (item, Default::default())),
        )
        .unwrap();
        flat.function_mut("noop")
            .unwrap()
            .metadata
            .bindings
            .push(CBinding {
                name: syn::parse_quote!(noop),
                metadata: CFunction::default(),
                state: prebindgen_declarations::BindingState::Prepared(
                    prebindgen_conversions::PreparedCall {
                        inputs: vec![],
                        output: CountedOutput(count.clone(), Default::default()),
                    },
                ),
            });
        flat.metadata.prefix = "test".into();
        let output = generate(&flat).unwrap();
        assert!(output.header.contains("test_noop("));
        assert_eq!(count.get(), 1);
    }
}

/// A wire value excluded from the representation of a present value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CNiche {
    /// Null address (pointer or integer-encoded handle).
    Null,
    /// An invalid integer representation, within the wire's integer range.
    Integer(i64),
}
impl CNiche {
    /// Expression recognizing the present case without decoding the payload.
    pub(crate) fn present(&self, value: TokenStream) -> TokenStream {
        match self {
            Self::Null => quote!((#value as usize) != 0),
            Self::Integer(n) => {
                let n = syn::parse_str::<syn::Expr>(&n.to_string()).unwrap();
                quote!(#value != #n)
            }
        }
    }
    /// Absence expression for a numeric wire. Pointer codecs supply a null pointer.
    pub(crate) fn integer_value(&self) -> TokenStream {
        match self {
            Self::Null => quote!(0),
            Self::Integer(n) => syn::parse_str::<TokenStream>(&n.to_string()).unwrap(),
        }
    }
}

#[cfg(test)]
mod abort_policy_tests {
    use super::*;
    use crate::fun;
    fn model(source: &str) -> CBindings {
        CBindings::parse(
            syn::parse_file(source)
                .unwrap()
                .items
                .into_iter()
                .map(|i| (i, Default::default())),
        )
        .unwrap()
    }
    #[test]
    fn direct_values_and_void_do_not_need_an_error_policy() {
        let generated = Cbindgen::new(model("pub fn identity(x:i64)->i64{} pub fn unit(){}"))
            .function(fun!(identity))
            .function(fun!(unit))
            .build()
            .unwrap();
        assert!(generated.header.contains("int64_t pb_identity(int64_t"));
        assert!(generated.header.contains("void pb_unit(void)"));
        assert!(!generated.header.contains("_result"));
        assert!(!generated.header.contains("last_error"));
        assert!(!generated.rust.contains("thread_local"));
        syn::parse_file(&generated.rust).unwrap();
    }
    #[test]
    fn trusted_input_representations_need_no_abort_policy_or_runtime_validation() {
        for ty in ["char", "&str", "&[u8]", "Option<i64>", "[i64;4]"] {
            let source = format!("pub fn f(value:{ty}){{}}");
            let generated = Cbindgen::new(model(&source))
                .function(fun!(f))
                .build()
                .unwrap();
            for forbidden in [
                "validate_pointer",
                "validate_slice",
                "invalid UTF-8",
                "invalid option",
                "wrong fixed array length",
                "invalid Unicode",
                "input_aliases",
            ] {
                assert!(!generated.rust.contains(forbidden), "{ty}: {forbidden}");
            }
        }
    }
    #[test]
    fn trusted_handles_rows_and_callback_results_emit_no_validation_support() {
        let generated = Cbindgen::new(model("pub struct H{pub n:i64} pub enum Tag{A,B} pub fn round(first:H,second:&H,third:&mut H,rows:Vec<H>,tag:Tag,callback:impl Fn()->Vec<H>)->H{}"))
            .opaque_ptr("handle",syn::parse_quote!(H))
            .enum_type("tag",syn::parse_quote!(Tag))
            .function(fun!(round)).build().unwrap();
        for forbidden in [
            "validate_pointer",
            "validate_slice",
            "input_aliases",
            "CallbackReturnAllocations",
            "null callback",
            "invalid enum discriminant",
        ] {
            assert!(!generated.rust.contains(forbidden), "{forbidden}");
        }
        assert!(generated.header.contains("Trusted C ABI"));
        assert!(generated.rust.contains("CallbackReturnCleanup"));
    }
    #[test]
    fn constructor_alternatives_retain_their_own_validation_policy() {
        let source="pub struct Number {pub value:i64} pub fn new(value:i64)->Number{} pub fn other(value:i64)->Number{} pub fn consume(value:Number){}";
        let bind = || {
            Cbindgen::new(model(source)).function(
                fun!(consume).expand_param(
                    "value",
                    expand_param!(Number)
                        .variant(fun!(new))
                        .variant(fun!(other)),
                ),
            )
        };
        bind().build().unwrap();
        bind().panic().build().unwrap();
    }
    #[test]
    fn manually_bound_fallible_output_requires_the_same_policy() {
        let mut flat = model("pub fn f()->i64{}");
        crate::bind_output(
            &mut flat,
            &CCodec::raw(),
            "f",
            &crate::COutputConfig::Leaf(COutputLeafOp::Value),
            &(),
        )
        .unwrap();
        let prebindgen_declarations::BindingState::Configured(call) =
            &mut flat.function_mut("f").unwrap().metadata.bindings[0].state
        else {
            panic!()
        };
        let prebindgen_declarations::ConfiguredSlot::Prepared(output) = &mut call.output else {
            panic!()
        };
        output.fallible = true;
        assert!(Cbindgen::new(flat.clone())
            .build()
            .err()
            .unwrap()
            .contains(".panic()"));
        Cbindgen::new(flat)
            .function(fun!(f))
            .panic()
            .build()
            .unwrap();
    }
}

fn takes_input_owners(node: &CInputWireNode) -> bool {
    node.wire_definitions().any(|w| match &w.kind {
        CWire::Pointer { pointer, .. } => pointer.access == Access::Move,
        CWire::Owned { access, .. } => *access == Access::Move,
        CWire::Callback { .. } => true,
        CWire::Record {
            record,
            access: Access::Move,
            ..
        } => record.owned(),
        CWire::Tagged { value, .. } => value.owned,
        _ => false,
    })
}

#[cfg(test)]
mod input_contract_tests;

#[cfg(test)]
mod canonical_tests;

#[cfg(test)]
mod resolved_arrow_tests {
    use super::*;
    use prebindgen_declarations::compile_input;

    #[test]
    fn a_manually_edited_arrow_reports_wrong_arity_without_panicking() {
        let items = syn::parse_file("pub fn take(cb:impl Fn(i64)->i64){}")
            .unwrap()
            .items;
        let mut flat =
            CBindings::parse(items.into_iter().map(|i| (i, Default::default()))).unwrap();
        let defaults = CSourceResolver::new(&mut flat, vec![], vec![], vec![]).unwrap();
        let ty = &flat.function("take").unwrap().params[0].ty.ty;
        let mut recipe = defaults
            .resolve_input(&flat, &CCodec::declared(), ty, &CInputConfig::auto(), &())
            .unwrap();
        let operations::CInput::Arrow { domain, .. } = &mut recipe else {
            panic!("expected arrow")
        };
        **domain = operations::COutput::None;
        let error =
            compile_input(&flat, &CCodec::declared(), "take", "cb", &recipe, &()).unwrap_err();
        assert!(error.contains("domain arity"), "{error}");
    }
}

mod compilation;
/// Resolved conversion operations interpreted by this adapter.
pub mod operations;

pub use operations::{
    CConstructorArguments, CInput, CInputArrow, CInputBranch, CInputConfig, CInputConfigArrow,
    CInputConfigBranch, CInputConfigLeafOp, CInputConfigOps, CInputConfigUnary, CInputFields,
    CInputLeafOp, CInputOps, CInputUnary, CNamedFields, COutput, COutputBranch, COutputConfig,
    COutputConfigBranch, COutputConfigLeafOp, COutputConfigOps, COutputConfigUnary, COutputLeafOp,
    COutputOps, COutputUnary, CVariantFields,
};

mod declarations;
pub use declarations::*;

#[macro_export]
/// Select a source function and configure its binding in this adapter.
macro_rules! fun {
    ($name:ident) => {
        $crate::DeclCFunction::new(
            $crate::__declaration_ident(stringify!($name)).expect("source identifier"),
        )
    };
    ($path:path) => {
        $crate::DeclCFunction::new_path(stringify!($path))
    };
}

/// Traits for constructing and inspecting this adapter's conversion trees.
pub mod prelude {
    pub use crate::{CInputConfigExt, CInputExt, COutputConfigExt, COutputExt};
}

/// The C adapter has no bulk transport, including in callback-delivery variants.
/// ```compile_fail
/// use prebindgen_c::{CInput, COutput, expand_return, fun};
/// let _ = fun!(rows).callback_return_only().expand_return(expand_return!(i64).field_self().bulk());
/// ```
/// ```compile_fail
/// use prebindgen_c::{CInputConfig, prelude::*};
/// let _ = CInputConfig::auto().bulk();
/// ```
/// ```compile_fail
/// use prebindgen_c::{COutputConfig, prelude::*};
/// let _ = COutputConfig::auto().bulk();
/// ```
const _: () = ();

#[cfg(test)]
mod borrowing_tests;
#[cfg(test)]
mod structural_tests;

use prebindgen_conversions::FunctionConversions as _;
