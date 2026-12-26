//! Explicit Result error outputs. Message buffers and structured errors are caller-owned.
use super::*;
use prebindgen_conversions::Conversion;
use prebindgen_conversions::{OutputFragment, TemplateContext};

#[derive(Clone, Debug)]
pub(crate) struct ErrorBinding {
    pub name: String,
    pub ty: syn::Type,
    pub plan: Option<COutputPlan<CWire>>,
    recipe: Option<crate::operations::COutput>,
    pub fields: Vec<String>,
}
pub(crate) fn helper(name: &str) -> syn::Ident {
    format_ident!("__pb_report_{name}")
}
impl ErrorBinding {
    pub(crate) fn declared(name: String, ty: syn::Type) -> Self {
        Self {
            name,
            ty,
            plan: None,
            recipe: None,
            fields: Vec::new(),
        }
    }
    pub(crate) fn plan(&self) -> Result<&COutputPlan<CWire>> {
        self.plan
            .as_ref()
            .ok_or_else(|| format!("C error `{}` has no prepared conversion", self.name))
    }
}
/// Fill the conversions of error declarations already attached to their source types.
pub(crate) fn resolve(
    flat: &mut CBindings,
    codec: &CCodec,
    declarations: &crate::CSourceResolver,
) -> Result<()> {
    let mut types = flat
        .types
        .values()
        .filter_map(|t| {
            t.metadata
                .error
                .as_ref()
                .filter(|e| e.plan.is_none())
                .map(|e| (t.metadata.error_order, e.ty.clone()))
        })
        .collect::<Vec<_>>();
    types.sort_by_key(|(order, _)| *order);
    for (_, ty) in types {
        let recipe = declarations.owned_record_output(flat, codec, &ty, &())?;
        let error = flat.type_metadata_mut(&ty)?.error.as_mut().unwrap();
        std::rc::Rc::make_mut(error).recipe = Some(recipe);
    }
    Ok(())
}

pub(crate) fn compile(flat: &mut CBindings, codec: &CCodec) -> Result<()> {
    let mut types = flat
        .types
        .values()
        .filter_map(|t| {
            t.metadata
                .error
                .as_ref()
                .filter(|e| e.recipe.is_some())
                .map(|e| (t.metadata.error_order, e.ty.clone()))
        })
        .collect::<Vec<_>>();
    types.sort_by_key(|(order, _)| *order);
    for (_, ty) in types {
        let recipe = std::rc::Rc::make_mut(flat.type_metadata_mut(&ty)?.error.as_mut().unwrap())
            .recipe
            .take()
            .unwrap();
        let plan = prebindgen_declarations::compile_output_value(flat, codec, &ty, &recipe, &())?;
        let fields = field_names(&plan.outcomes.success);
        let binding = std::rc::Rc::make_mut(flat.type_metadata_mut(&ty)?.error.as_mut().unwrap());
        binding.plan = Some(plan);
        binding.fields = fields;
    }
    Ok(())
}

fn field_names(layout: &COutputWireNode) -> Vec<String> {
    use prebindgen_conversions::WireNode;
    let mut names = Vec::new();
    if let WireNode::Branch {
        meta: COutputWireBranch::Fields,
        children,
        ..
    } = layout
    {
        for node in children.as_slice() {
            if let WireNode::Annotation {
                meta: COutputWireAnnotation::Field(name),
                ..
            } = node
            {
                for _ in crate::group::record_fields(node) {
                    names.push(if crate::group::record_fields(node).len() == 1 {
                        name.to_string().trim_start_matches("r#").to_owned()
                    } else {
                        format!("v{}", names.len())
                    });
                }
            }
        }
    }
    let keywords="auto break case char const continue default do double else enum extern float for goto if inline int long register restrict return short signed sizeof static struct switch typedef union unsigned void volatile while _Alignas _Alignof _Atomic _Bool _Complex _Generic _Imaginary _Noreturn _Static_assert _Thread_local bool true false NULL";
    let mut unique = std::collections::BTreeSet::new();
    if names.len() != crate::group::result_packet_fields(layout).len()
        || names.iter().any(|name| {
            !name.is_ascii()
                || keywords.split_whitespace().any(|word| word == name)
                || !unique.insert(name.clone())
        })
    {
        return (0..crate::group::result_packet_fields(layout).len())
            .map(|i| format!("v{i}"))
            .collect();
    }
    names
}

pub(crate) fn emit<R, E, P>(
    errors: &[&ErrorBinding],
    module: &CModule,
    pointers: &std::collections::BTreeMap<
        String,
        prebindgen_flat::TypeInfo<CType, (), (), R, E, P>,
    >,
    symbols: &mut std::collections::BTreeSet<String>,
    tokens: &mut TokenStream,
    header: &mut String,
) -> Result<()> {
    for error in errors {
        let plan = error.plan()?;
        let name = &error.name;
        let c_name = module.type_name(name);
        let naming::Export {
            name: drop_name,
            attribute: drop_attr,
            rust: drop_rust,
        } = module.export(CNameKind::Destructor, name)?;
        for symbol in [&c_name, &drop_name] {
            naming::reserve(symbols, symbol, "C error type/destructor symbol collision")?;
        }
        let rust_name = format_ident!("__PbError_{name}");
        let source_ty = &error.ty;
        let helper = helper(name);
        let input = format_ident!("source_error");
        let context = CContext {
            input_transfers: prebindgen_conversions::InputTransfers::Forbidden,
            row_types: {
                let mut schemas = Vec::new();
                sequence::boundary_schemas((&plan.outcomes.success).into(), &mut schemas);
                schemas
                    .into_iter()
                    .map(|(wire, _, _)| {
                        (
                            wire.name.to_string(),
                            format_ident!("__PbRow_error_{}_{}", name, wire.name),
                        )
                    })
                    .collect()
            },
            acknowledgement: format_ident!("unused_acknowledgement"),
            output_pointer: format_ident!("error_output"),
            output_type: syn::parse_quote!(#rust_name),
            error_pointer: format_ident!("unused_error"),
            error_reported: format_ident!("unused_reported"),
            output_committed: TokenStream::new(),
            buffer_type: syn::parse_quote!(__PbBuffer),
            wide_integer_type: syn::parse_quote!(__Pb128),
            read_buffer: syn::parse_quote!(__pb_read),
        };
        let mut schemas = Vec::new();
        sequence::boundary_schemas((&plan.outcomes.success).into(), &mut schemas);
        let carriers = schemas
            .iter()
            .map(|(wire, _, _)| wire.name.to_string())
            .collect();
        sequence::emit_schemas(
            schemas, &carriers, &context, module, pointers, symbols, tokens, header,
        )?;
        let commit = plan.code_fragment_slot(
            OutputFragment::Commit {
                context: &context,
                source: &input,
            },
            source_ty,
        )?;
        let commit: syn::ExprBlock = syn::parse2(commit).map_err(|e| e.to_string())?;
        let commit = commit.block.stmts;
        let deliver = plan.code_fragment_slot(
            OutputFragment::Deliver {
                context: &context,
                source: &input,
                next: quote!(#(#commit)* *reported=true; Ok(())),
            },
            source_ty,
        )?;
        let prepare = plan.code_fragment_slot(
            OutputFragment::Prepare {
                context: &context,
                source: &input,
                next: deliver,
            },
            source_ty,
        )?;
        let mut fields = Vec::new();
        let mut drops = TokenStream::new();
        header.push_str("typedef struct {\n");
        for (i, wire) in crate::group::result_packet_fields(&plan.outcomes.success).enumerate() {
            let field = format_ident!("v{i}");
            let ty = wire.rust_type();
            fields.push((field, ty));
            let c_field = if error.fields.len()
                == crate::group::result_packet_fields(&plan.outcomes.success).len()
            {
                error.fields[i].trim_start_matches("r#").to_owned()
            } else {
                format!("v{i}")
            };
            prebindgen_declarations::ident(&c_field)?;
            header.push_str(&format!(
                "    {} {c_field};\n",
                c_ty(wire, module, pointers, &context)
            ));
        }
        let values = crate::group::result_packet_fields(&plan.outcomes.success)
            .enumerate()
            .map(|(i, wire)| {
                let field = format_ident!("v{i}");
                if !matches!(
                    wire.kind,
                    CWire::Buffer
                        | CWire::Pointer { .. }
                        | CWire::Rows
                        | CWire::Record { by_value: true, .. }
                        | CWire::Owned { by_value: true, .. }
                ) {
                    return (wire, quote!((*error).#field));
                }
                let empty = match &wire.kind {
                    CWire::Record { record, .. } => {
                        let ident = record.ident();
                        quote!(#ident::empty())
                    }
                    CWire::Owned { owner, .. } => {
                        let ident = owner.ident();
                        quote!(#ident::empty())
                    }
                    CWire::Buffer => quote!(__PbBuffer {
                        data: std::ptr::null(),
                        len: 0
                    }),
                    CWire::Rows => quote!(__PbRows {
                        data: std::ptr::null(),
                        len: 0
                    }),
                    CWire::Pointer { .. } => quote!(std::ptr::null_mut()),
                    _ => unreachable!(),
                };
                let local = format_ident!("owned_{i}");
                drops.extend(quote!(let #local=std::mem::replace(&mut (*error).#field,#empty);));
                (wire, quote!(#local))
            })
            .collect::<Vec<_>>();
        drops.extend(sequence::release(
            &plan.outcomes.success,
            &values,
            &context,
            false,
        ));
        if fields.is_empty() {
            fields.push((syn::parse_quote!(unused), syn::parse_quote!(u8)));
            header.push_str("    uint8_t unused;\n");
        }
        header.push_str(&format!("}} {c_name};\n/* Frees owned error fields and clears them; repeated calls are harmless. */\nvoid {drop_name}({c_name} *error);\n"));
        let wires = crate::group::result_packet_fields(&plan.outcomes.success).collect::<Vec<_>>();
        let mut comments = describe_groups(&plan.outcomes.success, &wires, true, &mut 0, "error");
        for i in (0..wires.len()).rev() {
            let field = if error.fields.len() == wires.len() {
                error.fields[i].trim_start_matches("r#").to_owned()
            } else {
                format!("v{i}")
            };
            comments = comments.replace(&format!("output->v{i}"), &format!("error->{field}"));
        }
        header.push_str(&comments);
        let drop_body = if drops.is_empty() {
            quote!(let _=error;)
        } else {
            quote!(if !error.is_null(){#drops})
        };
        let definition = prebindgen_reprc::Record::new(rust_name.clone(), fields)?.definition();
        tokens.extend(quote! {
            #definition
            #[allow(clippy::let_and_return,clippy::needless_range_loop,clippy::needless_borrow,clippy::let_unit_value,clippy::unnecessary_cast,clippy::useless_conversion)]
            unsafe fn #helper(#input:#source_ty,error_output:*mut #rust_name,reported:&mut bool)->Result<(),String>{
                if error_output.is_null(){return Ok(());}
                #prepare
            }
            #[doc="# Safety\nThe pointer must be null or writable storage containing a live error produced by this library."]
            #drop_attr pub unsafe extern "C" fn #drop_rust(error:*mut #rust_name) {
                if let Err(message)=::prebindgen_runtime::boundary(|| {#drop_body Ok(())}) {panic!("C error destructor failed: {}",message);}
            }
        });
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn result_function<
    Chain: group::ChainMetadata,
    Branch: group::BranchMetadata,
    Annotation: group::AnnotationMetadata,
    Container: group::ContainerMetadata,
    R,
    E,
    P,
>(
    export: &naming::Export,
    error_ty: &syn::Type,
    outputs: &[&Wire],
    function_output_layout: &CWireNode<Chain, Branch, Annotation, Container>,
    mut params: Vec<TokenStream>,
    mut cparams: emission::CParameters,
    body: &TokenStream,
    context: &CContext,
    module: &CModule,
    pointers: &std::collections::BTreeMap<
        String,
        prebindgen_flat::TypeInfo<CType, (), (), R, E, P>,
    >,
    errors: &[&ErrorBinding],
    consumes: bool,
    comments: &str,
    tokens: &mut TokenStream,
    header: &mut String,
) -> Result<()> {
    let naming::Export {
        name,
        attribute: export_attr,
        rust: rust_name,
    } = export;
    let internal = &context.output_type;
    let out = &context.output_pointer;
    let accepted = &context.acknowledgement;
    let error = &context.error_pointer;
    let reported = &context.error_reported;
    let typed = errors
        .iter()
        .find(|e| prebindgen_flat::type_key(&e.ty) == prebindgen_flat::type_key(error_ty));
    let (rust_error, c_error, report_binding) = if let Some(typed) = typed {
        let rust = format_ident!("__PbError_{}", typed.name);
        let report = helper(&typed.name);
        let mut empty_fields = crate::group::result_packet_fields(&typed.plan()?.outcomes.success)
            .enumerate()
            .map(|(i, wire)| {
                let field = format_ident!("v{i}");
                let value = context.render(&wire::absent_output_value(&wire.kind, None)?)?;
                Ok(quote!(#field:#value))
            })
            .collect::<Result<Vec<_>>>()?;
        if empty_fields.is_empty() {
            empty_fields.push(quote!(unused:0));
        }
        (
            quote!(#rust),
            module.type_name(&typed.name),
            quote! {
                let mut delivered=false;
                if ::prebindgen_runtime::boundary(|| unsafe {#report(<#error_ty as From<String>>::from(message),#error,&mut delivered)}).is_err() && !delivered {
                // Native owners need real empty Rust values, not zero bytes.
                std::ptr::write(#error,#rust{#(#empty_fields),*});
            }
            },
        )
    } else {
        (
            quote!(*mut std::ffi::c_char),
            "char *".into(),
            quote!(unsafe {__pb_report_message(message,#error)};),
        )
    };
    let niche = outputs
        .iter()
        .enumerate()
        .find_map(|(i, w)| w.kind.available_niche().map(|n| (i, n)));
    let return_position = niche.as_ref().map(|(i, _)| *i);
    let (rust_return, c_return, failure, success) = if let Some((i, niche)) = &niche {
        let wire = outputs[*i];
        let ty = wire.rust_type();
        let field = format_ident!("v{i}");
        let failure = wire::absent_output_value(&wire.kind, Some(niche))?;
        (
            quote!(#ty),
            c_ty(wire, module, pointers, context),
            failure,
            quote!(value.#field),
        )
    } else {
        (quote!(bool), "bool".into(), quote!(false), quote!(true))
    };
    let mut writes = TokenStream::new();
    let mut display = Vec::new();
    for (i, wire) in outputs.iter().enumerate() {
        if return_position == Some(i) {
            display.push("the return value".to_owned());
            continue;
        }
        let id = format_ident!("out{i}");
        let field = format_ident!("v{i}");
        let ty = wire.rust_type();
        params.push(quote!(#id:*mut #ty));
        cparams.push(
            format!("{} *", c_ty(wire, module, pointers, context)),
            id.to_string(),
        );
        writes.extend(quote!(std::ptr::write(#id,value.#field);));
        display.push(format!("*{id}"));
    }
    let acknowledgement = if consumes {
        params.push(quote!(ownership:*mut usize));
        cparams.push("size_t *", "ownership");
        quote!(std::ptr::write(ownership,#accepted.get());)
    } else {
        quote!()
    };
    params.push(quote!(#error:*mut #rust_error));
    cparams.push(format!("{c_error} *"), error.to_string());
    let mut comments = comments.to_owned();
    for (i, path) in display.iter().enumerate().rev() {
        comments = comments.replace(&format!("output->v{i}"), path);
    }
    header.push_str(&comments);
    if let Some((i, niche)) = &niche {
        let absent = match niche {
            CNiche::Null => "NULL".to_owned(),
            CNiche::Integer(value) => value.to_string(),
        };
        header.push_str(&format!(
            "/* Result: success field v{i} is returned directly; {absent} means failure. */\n"
        ));
    } else {
        header.push_str("/* Result: true = success; false = failure. Success outputs are unchanged on failure. */\n");
    }
    if consumes {
        header.push_str("/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */\n");
    }
    header.push_str("/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */\n");
    header.push_str(&format!("{c_return} {name}({});\n", cparams.render()));
    let rollback = sequence::release(
        function_output_layout,
        &outputs
            .iter()
            .enumerate()
            .map(|(i, wire)| {
                let field = format_ident!("v{i}");
                (*wire, quote!(value.#field))
            })
            .collect::<Vec<_>>(),
        context,
        true,
    );
    let incoming_counter = consumes.then(|| quote!(let #accepted=::core::cell::Cell::new(0usize);));
    tokens.extend(quote! {
        #[doc="# Safety\nSuccess, ownership and nonnull error outputs must be writable and pairwise disjoint, with no unreleased prior error. Input allocations must satisfy their declared provenance, aliasing and ownership contract. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations."]
        #[allow(clippy::let_and_return,clippy::needless_range_loop,clippy::needless_borrow,clippy::let_unit_value,clippy::unnecessary_cast,clippy::useless_conversion)]
        #export_attr pub unsafe extern "C" fn #rust_name(#(#params),*)->#rust_return {
            #incoming_counter
            #[allow(unused_mut)]let mut #reported=false;
            let mut success_committed=false;
            let mut storage=std::mem::MaybeUninit::<#internal>::uninit();
            let #out=storage.as_mut_ptr();
            let outcome=::prebindgen_runtime::boundary(|| {  #body});
            #acknowledgement
            match outcome {
                Ok(())=>{let value=storage.assume_init();#writes #success}
                Err(message)=>{
                    if success_committed {let value=storage.assume_init();#rollback}
                    if !#reported && !#error.is_null(){#report_binding}#failure
                }
            }
        }
    });
    Ok(())
}
