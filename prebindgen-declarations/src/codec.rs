//! Declaration compilation operations implemented by a language adapter.
use super::*;

/// Compile adapter-specific conversion trees against source facts in the selected schema.
/// Adapters select their operation vocabularies and dispatch to concrete helpers.
/// Optional features reject unsupported work or decline a specialization.
/// All operations run during generation; the returned fragments run in the library.
#[allow(clippy::type_complexity)]
pub trait Codec {
    /// Input vocabulary interpreted by this adapter.
    type InOps: InputOps;
    /// Output vocabulary interpreted by this adapter.
    type OutOps: OutputOps;
    /// Adapter-owned state scoped to one conversion compilation.
    type CompileState: Default;

    /// Interpret one resolved input operation.
    #[allow(clippy::too_many_arguments)]
    fn compile_input_tree(
        &self,
        cx: &Compiler<'_, Self>,
        ty: &Type,
        tree: &ResolvedInput<Self>,
        extra: &Self::Extra,
        active: &Condition,
        names: Option<(&syn::Ident, &syn::Ident)>,
    ) -> Result<CodecInputPlan<Self>>
    where
        Self: Sized;
    /// Interpret one resolved output operation.
    #[allow(clippy::too_many_arguments)]
    fn compile_output_tree(
        &self,
        cx: &Compiler<'_, Self>,
        ty: &Type,
        tree: &ResolvedOutput<Self>,
        extra: &Self::Extra,
        value: TokenStream,
        borrowed: bool,
        wire: Option<&syn::Ident>,
    ) -> Result<CodecOutputPlan<Self>>
    where
        Self: Sized;
    /// Interpret a function or callback result, including its error channel.
    #[allow(clippy::too_many_arguments)]
    fn compile_output_root(
        &self,
        cx: &Compiler<'_, Self>,
        ty: &Type,
        tree: &ResolvedOutput<Self>,
        extra: &Self::Extra,
        value: TokenStream,
        borrowed: bool,
        reference_return: bool,
    ) -> Result<Self::Output>
    where
        Self: Sized,
    {
        let plan = if reference_return {
            self.compile_output_return(cx, ty, tree, extra, value, borrowed)?
        } else {
            cx.output(ty, tree, extra, value, borrowed)?
        };
        cx.finish_output_plan(plan, extra)
    }
    /// Interpret a Rust return or getter result with its reference lifetime.
    fn compile_output_return(
        &self,
        cx: &Compiler<'_, Self>,
        ty: &Type,
        tree: &ResolvedOutput<Self>,
        extra: &Self::Extra,
        value: TokenStream,
        borrowed: bool,
    ) -> Result<CodecOutputPlan<Self>>
    where
        Self: Sized,
    {
        cx.output(ty, tree, extra, value, borrowed)
    }

    /// Source attachment types read by conversion hooks; independent of Input and Output.
    type Schema: Schema;
    /// Prepared conversion for a function parameter.
    type Input: prebindgen_conversions::InputConversion<
            Wire: Clone + std::fmt::Debug,
            Chain: Clone,
            Branch: Clone,
            Annotation: Clone,
            Container: Clone,
        > + From<CodecInputPlan<Self>>;
    /// Prepared conversion for a function return.
    type Output: prebindgen_conversions::OutputConversion<
            Wire: Clone + std::fmt::Debug,
            Chain: Clone,
            Branch: Clone,
            Annotation: Clone,
            Container: Clone,
        > + From<CodecOutputPlan<Self>>;
    /// Names supplied by the language's Rust wrapper emitter.
    type Context: prebindgen_conversions::TemplateContext + 'static;
    /// Borrowed occurrence settings used while preparing nested conversions.
    type Extra;

    /// Compile standalone declarations, such as callback interfaces, stored in Flat.
    /// Called before function plans; implementations consume only resolved model data.
    fn compile_declarations(
        &self,
        _flat: &mut Flat<Self::Schema>,
        _extra: &Self::Extra,
    ) -> Result<()> {
        Ok(())
    }

    /// Whether declared scalar ranges are checked during value conversion.
    /// Unchecked adapters rely on their callers' representation contract.
    fn checks_scalar_ranges(&self) -> bool {
        false
    }

    /// Decode a leaf in the compiler-selected physical representation and scope.
    fn input_leaf(&self, request: InputLeaf<'_, Self>) -> Result<CodecInputPlan<Self>>;
    /// Prepare the source expression and defer owned output transfers until commit.
    fn output_leaf(&self, request: OutputLeaf<'_, Self>) -> Result<CodecOutputPlan<Self>>;
    /// Whether a leaf moves its source. Must agree with output_leaf and is needed
    /// before ordering observations and moves of the same source value.
    fn output_consumes(&self, flat: &Flat<Self::Schema>, ty: &Type, extra: &Self::Extra) -> bool;
    /// Describe an ordered list of input conversion subtrees.
    fn input_group(&self, kind: GroupKind) -> Result<CodecInputBranch<Self>>;
    /// Describe an ordered list of output conversion subtrees.
    fn output_group(&self, kind: GroupKind) -> Result<CodecOutputBranch<Self>>;
    /// Label the single subtree decoding a source field. The identifier names
    /// that field (or an enum tuple field's generated property), not a wire.
    fn input_field(&self, name: &syn::Ident) -> Result<CodecInputAnnotation<Self>>;
    /// Label the single subtree encoding a source field.
    fn output_field(&self, name: &syn::Ident) -> Result<CodecOutputAnnotation<Self>>;
    /// Name one output projection subtree, which may produce several wire values.
    /// Adapters without named output views reject this operation.
    fn output_named(&self, _name: &str) -> Result<CodecOutputAnnotation<Self>> {
        Err("named output views are unsupported".into())
    }
    /// Explicit opt-in to bulk conversion for this direction. JNI dispatch and
    /// reusable sequence helpers check it before selecting bulk transport.
    fn supports_bulk(&self, _direction: Direction) -> bool {
        false
    }
    /// Select a flag or niche, retire inactive offers, and prepare metadata and
    /// inactive output values. Input niches require a test; output niches do not.
    fn input_optional(
        &self,
        _request: InputOptional<'_, Self>,
    ) -> Result<OptionalEncoding<CodecInputWire<Self>, CodecInputChain<Self>>> {
        Err("optional conversion is unsupported by this codec".into())
    }
    /// Prepare output absence and inactive expressions using the output payload tree.
    fn output_optional(
        &self,
        _request: OutputOptional<'_, Self>,
    ) -> Result<OptionalEncoding<CodecOutputWire<Self>, CodecOutputChain<Self>>> {
        Err("optional conversion is unsupported by this codec".into())
    }
    /// Create an i32-compatible selector kind, before its source path is prefixed.
    fn input_selector(&self, _extra: &Self::Extra) -> Result<CodecInputWire<Self>> {
        Err("selector tags are unsupported by this codec".into())
    }
    /// Create an output selector kind before prefixing its source path.
    fn output_selector(&self, _extra: &Self::Extra) -> Result<CodecOutputWire<Self>> {
        Err("selector tags are unsupported by this codec".into())
    }
    /// Validate the already-prefixed selector representation and retire inactive
    /// arm offers. Runtime tag validation remains the shared compiler's policy.
    fn alternatives(&self, _request: Alternatives<'_, Self>) -> Result<CodecInputBranch<Self>> {
        Err("input alternatives are unsupported by this codec".into())
    }
    /// Interpret a selected source variant and its recursively compiled payload.
    fn input_enum_variants(
        &self,
        _request: InputEnumVariants<'_, Self>,
    ) -> Result<EnumEncoding<CodecInputBranch<Self>>> {
        Err("payload enums are unsupported by this codec".into())
    }
    /// Interpret converted source variants using output branch metadata.
    fn output_enum_variants(
        &self,
        _request: OutputEnumVariants<'_, Self>,
    ) -> Result<EnumEncoding<CodecOutputBranch<Self>>> {
        Err("payload enums are unsupported by this codec".into())
    }
    /// Wrap an ordinary enum input in the adapter's public value carrier.
    #[allow(clippy::too_many_arguments)]
    fn input_enum(
        &self,
        _flat: &Flat<Self::Schema>,
        _ty: &Type,
        _extra: &Self::Extra,
        _wire: syn::Ident,
        plan: CodecInputPlan<Self>,
        _active: &Condition,
        _role: InputRole,
    ) -> Result<CodecInputPlan<Self>> {
        Ok(plan)
    }
    /// Wrap an ordinary enum output in the adapter's public value carrier.
    fn output_enum(
        &self,
        _flat: &Flat<Self::Schema>,
        _ty: &Type,
        _extra: &Self::Extra,
        _wire: syn::Ident,
        plan: CodecOutputPlan<Self>,
    ) -> Result<CodecOutputPlan<Self>> {
        Ok(plan)
    }
    /// Choose ordinary or bulk input row transport; preserve row-local lifetimes.
    fn sequence_input(
        &self,
        _request: SequenceInputRequest<'_, Self>,
    ) -> Result<SequenceInput<CodecInputWire<Self>, CodecInputContainer<Self>>> {
        Err("collections are unsupported by this codec".into())
    }
    /// Choose ordinary/bulk output storage and the explicit element delivery.
    fn sequence_output(
        &self,
        _request: SequenceOutputRequest<'_, Self>,
    ) -> Result<SequenceOutput<CodecOutputWire<Self>, CodecOutputContainer<Self>>> {
        Err("collections are unsupported by this codec".into())
    }
    /// Optionally collect an owned vector with infallible element conversion.
    /// The shared loop maps each element to the expression ending `store` and
    /// binds the resulting Vec to `request.wire` before `finish`. This lets
    /// Rust reuse the source allocation. Each mapped value must own its
    /// resources on unwind until final delivery. Requires `commit_each` and
    /// an infallible transport. Returning None keeps the ordinary loop.
    fn collected_sequence_output(
        &self,
        _request: &SequenceOutputRequest<'_, Self>,
    ) -> Result<Option<SequenceOutput<CodecOutputWire<Self>, CodecOutputContainer<Self>>>> {
        Ok(None)
    }
    /// Prepare matching source-error wires and propagation. The default preserves
    /// mapped String errors without requiring a complete typed-error implementation.
    fn source_error(&self, request: SourceError<'_, Self>) -> Result<SourceErrorPlan<Self>> {
        prepare_mapped_source_error(self, request)
    }
    /// Route an explicitly mapped String error through this adapter's channel.
    fn mapped_error(
        &self,
        _flat: &Flat<Self::Schema>,
        _ty: &Type,
        _message: TokenStream,
        _extra: &Self::Extra,
    ) -> Result<TokenStream> {
        Err("Result error routing is unsupported by this codec".into())
    }

    /// Whether foreign tags and array lengths need runtime validation.
    /// Trusted raw-pointer adapters may require valid representations from callers.
    fn validates_inputs(&self) -> bool {
        true
    }

    /// Group a compiled native expansion into its physical bulk input carrier.
    fn bulk_input(
        &self,
        _flat: &Flat<Self::Schema>,
        _ty: &Type,
        _extra: &Self::Extra,
        _wire: syn::Ident,
        _child: CodecInputPlan<Self>,
    ) -> Result<CodecInputPlan<Self>> {
        Err("bulk inputs are unsupported by this codec".into())
    }

    /// Group a compiled native expansion into its physical bulk output carrier.
    fn bulk_output(
        &self,
        _flat: &Flat<Self::Schema>,
        _ty: &Type,
        _extra: &Self::Extra,
        _wire: syn::Ident,
        _child: CodecOutputPlan<Self>,
    ) -> Result<CodecOutputPlan<Self>> {
        Err("bulk outputs are unsupported by this codec".into())
    }

    /// Compile a callback whose two conversion directions are already resolved.
    fn input_arrow(&self, _request: InputArrow<'_, Self>) -> Result<CodecInputPlan<Self>> {
        Err("configured callbacks are unsupported by this codec".into())
    }

    /// Select bulk for automatically materialized output sequences.
    /// Explicit ordinary rows and per-row callbacks bypass this default.
    fn default_output_sequence_is_bulk(
        &self,
        _flat: &Flat<Self::Schema>,
        _extra: &Self::Extra,
    ) -> bool {
        false
    }

    /// Annotate an already compiled foreign-record input; structural expansion is complete.
    fn input_record_metadata(
        &self,
        _flat: &prebindgen_flat::Flat<Self::Schema>,
        _ty: &Type,
        _wire: &syn::Ident,
        _active: &Condition,
        _plan: &mut CodecInputPlan<Self>,
        _extra: &Self::Extra,
    ) -> Result<()> {
        Err("foreign record inputs are unsupported by this codec".into())
    }

    /// Annotate an already compiled foreign-record output with its selected representation.
    fn output_record_metadata(
        &self,
        _flat: &prebindgen_flat::Flat<Self::Schema>,
        _ty: &Type,
        _wire: &syn::Ident,
        _plan: &mut CodecOutputPlan<Self>,
        _extra: &Self::Extra,
    ) -> Result<()> {
        Err("foreign record outputs are unsupported by this codec".into())
    }

    /// Borrow an input collection directly before preparing its element conversions.
    /// Called only for reference sequence occurrences. The resolved `element`
    /// recipe must be compatible with the borrowed storage. Return None to retain
    /// ordinary sequence marshalling, or reject unsupported borrowing explicitly.
    #[allow(clippy::too_many_arguments)]
    fn input_borrowed_sequence(
        &self,
        _flat: &Flat<Self::Schema>,
        _ty: &Type,
        _extra: &Self::Extra,
        _wire: syn::Ident,
        _var: syn::Ident,
        _element: &ResolvedInput<Self>,
        _active: &Condition,
    ) -> Result<Option<CodecInputPlan<Self>>> {
        Ok(None)
    }

    /// Logical binding-failure payload, independently of how the adapter delivers
    /// it. None means this codec declares no binding-failure channel.
    fn binding_failure_layout(
        &self,
        _extra: &Self::Extra,
    ) -> Result<Option<CodecOutputNode<Self>>> {
        Ok(None)
    }

    /// Validate a prepared input before installing it or embedding it in a sequence.
    /// The default accepts every structural shape. Adapters interpret their own
    /// metadata and enforce semantic rules, such as requiring nonempty alternatives.
    fn validate_input(&self, _plan: &CodecInputPlan<Self>) -> Result<()> {
        Ok(())
    }

    /// Validate named success expressions against the adapter's output representation.
    fn validate_output(&self, plan: &CodecOutputPlan<Self>) -> Result<()> {
        prebindgen_conversions::validate_value_bindings(&plan.values)
    }

    /// Prepend a semantic source path to one prepared occurrence. Override when
    /// wire definitions carry paths, or elements have a separate
    /// path context. Codecs without source-path metadata need no implementation.
    fn prefix_input(&self, _layout: &mut CodecInputNode<Self>, _segment: ComponentSegment) {}
    /// Attach a source component path to an output tree.
    fn prefix_output(&self, _layout: &mut CodecOutputNode<Self>, _segment: ComponentSegment) {}

    /// Complete a composed parameter plan before it is stored in a slot.
    /// Called once per bound parameter, including records and selectors. The
    /// tree is complete when this hook runs. Edits to it or its metadata are
    /// immediately visible to adapter operations; no secondary layout needs refreshing.
    /// The compiler validates the tree before installing the finished slot.
    fn finish_input(&self, _plan: &mut CodecInputPlan<Self>, _extra: &Self::Extra) -> Result<()> {
        Ok(())
    }

    /// Complete a composed result plan, including unit and multi-wire results.
    /// Install call-level delivery here, after all output expressions are known.
    /// The logical schema already includes the composed payload and error channels.
    /// Edits to the tree or its adapter metadata are preserved and validated.
    fn finish_output(&self, _plan: &mut CodecOutputPlan<Self>, _extra: &Self::Extra) -> Result<()> {
        Ok(())
    }

    /// Convert a reference supplied directly by the Rust return value.
    ///
    /// Unlike observing an owned value through a getter, this reference already
    /// has the source function's lifetime contract. Adapters may expose it as a
    /// non-owning foreign pointer. `reference` preserves the referent and mutability;
    /// `value` produces exactly that Rust reference.
    /// This also applies inside optional and successful Result returns and to
    /// getter results whose receiver remains alive. Callback arguments supplied as references
    /// also use this hook: their loan lasts only for the foreign invocation.
    /// The foreign caller must preserve the referenced storage and Rust aliasing
    /// rules. No runtime lifetime tracking is implied.
    ///
    /// Return `None` to use ordinary borrowed leaf conversion (the default).
    fn output_return_reference(
        &self,
        _flat: &prebindgen_flat::Flat<Self::Schema>,
        _reference: &syn::TypeReference,
        _extra: &Self::Extra,
        _wire: syn::Ident,
        _value: TokenStream,
    ) -> Result<Option<CodecOutputPlan<Self>>> {
        Ok(None)
    }

    /// Select an address-preserving representation of a borrowed collection.
    ///
    /// Called before element conversion when a sequence is borrowed and neither
    /// its own policy nor an enclosing projection explicitly permits copying.
    /// `value` is a reference to the collection; `element` is its resolved output
    /// recipe. An adapter may return a non-owning view or reject an unsupported
    /// borrow instead of allocating converted rows. `None` retains ordinary
    /// sequence conversion, which may be required by the foreign representation.
    /// `temporary` means the receiver backing this observation is destroyed
    /// after the generated call; a view must not escape that receiver.
    #[allow(clippy::too_many_arguments)]
    fn output_borrowed_sequence(
        &self,
        _flat: &Flat<Self::Schema>,
        _ty: &Type,
        _extra: &Self::Extra,
        _wire: syn::Ident,
        _value: TokenStream,
        _element: &ResolvedOutput<Self>,
        _delivery: SequenceDelivery,
        _temporary: bool,
    ) -> Result<Option<CodecOutputPlan<Self>>> {
        Ok(None)
    }

    /// Place an owned value in its final foreign allocation before getter views.
    ///
    /// Returns its owning output conversion and a Rust `*mut ty` expression from
    /// which getter receivers can be borrowed. That address must remain valid
    /// across conversion, delivery and ownership commit. Until commit, the plan
    /// must reclaim the allocation on failure. The default keeps ordinary output
    /// conversion and observation-before-move ordering.
    fn output_owner(
        &self,
        _flat: &Flat<Self::Schema>,
        _ty: &Type,
        _extra: &Self::Extra,
        _wire: syn::Ident,
        _value: TokenStream,
    ) -> Result<Option<(CodecOutputPlan<Self>, TokenStream)>> {
        Ok(None)
    }

    /// Check a getter loan while its owning output is being delivered.
    fn validate_owner_getter(
        &self,
        _flat: &Flat<Self::Schema>,
        _owner: &Type,
        _getter: &str,
        _plan: &CodecOutputPlan<Self>,
    ) -> Result<()> {
        Ok(())
    }

    /// Check whether a getter's converted outputs can outlive its temporary owner.
    /// Owner-backed views are compiled separately and already retain their owner.
    fn validate_getter_output(
        &self,
        _flat: &Flat<Self::Schema>,
        _receiver: &Type,
        _borrowed: bool,
        _ty: &Type,
        _plan: &CodecOutputPlan<Self>,
        _extra: &Self::Extra,
    ) -> Result<()> {
        Ok(())
    }

    /// Explicit projection; the default preserves field-policy and reference
    /// rejection. An adapter override keeps its own existing type-specific rules.
    fn output_projected(
        &self,
        mut request: OutputLeaf<'_, Self>,
        projection: &Projection,
    ) -> Result<CodecOutputPlan<Self>> {
        if !projection.fields.is_empty() {
            return Err("this output converter does not support field projection overrides".into());
        }
        let mut payload = request.ty;
        while let Some(inner) = option_inner(payload) {
            payload = inner;
        }
        if projection.mode == ProjectionMode::Owned && matches!(payload, Type::Reference(_)) {
            return Err("owned projection cannot consume a reference payload".into());
        }
        request.access = if projection.mode == ProjectionMode::Borrowed {
            ValueAccess::Shared
        } else {
            ValueAccess::Owned
        };
        self.output_leaf(request)
    }
}

/// Prepare the ordinary mapped-String error path, also usable by a codec that
/// overrides typed source errors and needs the default for undeclared types.
pub fn prepare_mapped_source_error<C: Codec + ?Sized>(
    codec: &C,
    request: SourceError<'_, C>,
) -> Result<SourceErrorPlan<C>> {
    let SourceError {
        flat,
        ty,
        extra,
        value: _,
        message,
    } = request;
    let message = message.ok_or_else(|| {
        format!(
            "Result error `{}` requires an explicit error_mapper or on_error mapper",
            type_key(ty)
        )
    })?;
    let propagate = codec.mapped_error(flat, ty, message, extra)?;
    let text = syn::parse_quote!(String);
    let output = codec.output_leaf(OutputLeaf::new(
        flat,
        &text,
        extra,
        format_ident!("source_error_message"),
        quote!(source_error_message),
        ValueAccess::Owned,
    ))?;
    Ok(SourceErrorPlan {
        payload: output.outcomes.success,
        propagate,
    })
}
