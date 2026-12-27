//! Visible records. Conversion and layout decisions live on the source type.
//! Only a verified mirror may lend its storage to Rust.
use super::*;
use prebindgen_conversions::{TemplateContext, WireNode};
use prebindgen_declarations::Compiler;
use prebindgen_flat::{type_key, TypeDefinition};
use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};
use syn::{Ident, Type};

/// A named C record and its preparation state.
#[derive(Clone, Debug)]
pub struct CRecord {
    /// Public type stem.
    pub name: String,
    /// Qualified source type.
    pub ty: Type,
    /// Whether the record is a direct mirror.
    pub direct: bool,
    state: State,
}

#[derive(Clone, Debug)]
enum State {
    Declared,
    Resolved(Vec<(CInput, COutput)>),
    Prepared { order: usize, fields: Vec<Field> },
}
#[derive(Clone, Debug)]
pub(crate) struct Field {
    wire: Wire,
    pub(crate) nodes: Option<(CInputWireNode, COutputWireNode)>,
    input: TokenStream,
    output: TokenStream,
    commit: TokenStream,
    value: TokenStream,
    input_fallible: bool,
    output_fallible: bool,
}

impl CRecord {
    pub(crate) fn ident(&self) -> Ident {
        format_ident!("__PbRecord_{}", self.name)
    }
    pub(crate) fn guard(&self) -> Ident {
        format_ident!("__PbRecordGuard_{}", self.name)
    }
    pub(crate) fn slice_ident(&self) -> Ident {
        format_ident!("__PbRecordSlice_{}", self.name)
    }
    pub(crate) fn slice_name(&self, module: &CModule) -> String {
        module.type_name(&format!("{}_slice_view", self.name))
    }
    pub(crate) fn fields(&self) -> Result<&[Field]> {
        match &self.state {
            State::Prepared { fields, .. } => Ok(fields),
            _ => Err(format!("C record `{}` has no prepared layout", self.name)),
        }
    }
    pub(crate) fn owned(&self) -> bool {
        self.fields()
            .expect("prepared record wire")
            .iter()
            .any(|f| tagged::is_owner(&f.wire.kind))
    }
}
pub(crate) fn declaration(flat: &CBindings, ty: &Type) -> Option<Rc<CRecord>> {
    flat.type_info(owned::referent(ty))
        .ok()?
        .metadata
        .record()
        .cloned()
}
/// Only an exact source match can use the native element stride.
pub(crate) fn direct<'a, R, E, P>(
    ty: &Type,
    types: &'a BTreeMap<String, prebindgen_flat::TypeInfo<CType, (), (), R, E, P>>,
) -> Option<&'a Rc<CRecord>> {
    types
        .values()
        .find(|t| prebindgen_flat::same_type(ty, &t.ty))?
        .metadata
        .record()
        .filter(|r| r.direct)
}
fn exact_repr(attrs: &[syn::Attribute], repr: &str) -> bool {
    matches!(attrs,[attr] if attr.path().is_ident("repr") && attr.parse_args::<Ident>().is_ok_and(|i|i==repr))
}
pub(crate) fn declare(flat: &mut CBindings, name: String, ty: Type, direct: bool) -> Result<()> {
    prebindgen_declarations::ident(&name)?;
    let ty = flat.resolve_type(&ty)?;
    let source = flat.record(&ty)?;
    if direct && !exact_repr(&source.repr, "C") {
        return Err(format!("repr_c_struct `{name}` requires plain #[repr(C)]"));
    }
    if source.fields.is_empty() {
        return Err(format!("C record `{name}` cannot be empty"));
    }
    for field in &source.fields {
        let member = field.property();
        if naming::validate(&member).is_err() || naming::mandatory_header_identifier(&member) {
            return Err(format!("unsupported C record member `{name}.{member}`"));
        }
    }
    let slot = &mut flat.type_metadata_mut(&ty)?.representation;
    if slot.is_some() {
        return Err(format!(
            "duplicate or conflicting C record declaration `{name}`"
        ));
    }
    *slot = Some(CRepresentation::Record(Rc::new(CRecord {
        name,
        ty,
        direct,
        state: State::Declared,
    })));
    Ok(())
}

pub(crate) fn resolve(
    flat: &mut CBindings,
    codec: &CCodec,
    resolver: &CSourceResolver,
) -> Result<()> {
    let records = flat
        .types
        .values()
        .filter_map(|t| t.metadata.record().cloned())
        .collect::<Vec<_>>();
    for record in records {
        let ty = &record.ty;
        let info = flat.type_info(ty)?;
        if info.metadata.conversion.input.is_some() || info.metadata.conversion.output.is_some() {
            return Err(format!(
                "conflicting canonical conversion for C record `{}`",
                record.name
            ));
        }
        let mut recipes = vec![];
        if !record.direct {
            for field in &flat.record(ty)?.fields {
                let input = resolver.record_field(flat, codec, &field.ty)?;
                let output = resolver.resolve_output(
                    flat,
                    codec,
                    &field.ty,
                    &COutputConfig::value(),
                    &(),
                )?;
                recipes.push((input, output));
            }
        }
        set_state(flat, ty, State::Resolved(recipes))?;
    }
    Ok(())
}
fn set_state(flat: &mut CBindings, ty: &Type, state: State) -> Result<()> {
    let Some(CRepresentation::Record(record)) = &mut flat.type_metadata_mut(ty)?.representation
    else {
        return Err("missing C record".into());
    };
    Rc::make_mut(record).state = state;
    Ok(())
}

// Follow inline dependencies through nested tagged alternatives and canonical
// conversions. A direct Box is an opaque pointer, never an inline dependency.
fn visit(
    flat: &CBindings,
    ty: &Type,
    stack: &mut BTreeSet<String>,
    order: &mut Vec<Type>,
) -> Result<()> {
    let key = type_key(ty);
    if order.iter().any(|t| type_key(t) == key) {
        return Ok(());
    }
    if !stack.insert(key.clone()) {
        return Err(format!("recursive inline C layout for `{key}`"));
    }
    if let Some(inner) =
        prebindgen_flat::option_inner(ty).or_else(|| prebindgen_flat::box_inner(ty))
    {
        visit(flat, inner, stack, order)?;
    } else if let Ok(info) = flat.type_info(ty) {
        if let Some(r) = info.metadata.record() {
            for field in &flat.record(ty)?.fields {
                if !r.direct || declaration(flat, &field.ty).is_some() {
                    visit(flat, &field.ty, stack, order)?;
                }
            }
            order.push(ty.clone());
        } else if info.metadata.tagged().is_some() {
            for variant in &flat.payload_enum(ty)?.variants {
                for field in &variant.fields {
                    visit(flat, &field.ty, stack, order)?;
                }
            }
        } else {
            for conversion in [
                &info.metadata.conversion.input,
                &info.metadata.conversion.output,
            ]
            .into_iter()
            .flatten()
            {
                visit(flat, &conversion.representation, stack, order)?;
            }
        }
    }
    stack.remove(&key);
    Ok(())
}
pub(crate) fn compile(flat: &mut CBindings, codec: &CCodec) -> Result<()> {
    let mut order = vec![];
    for info in flat
        .types
        .values()
        .filter(|t| t.metadata.record().is_some())
    {
        visit(flat, &info.ty, &mut BTreeSet::new(), &mut order)?;
    }
    for (order, ty) in order.into_iter().enumerate() {
        let record = declaration(flat, &ty).unwrap();
        let State::Resolved(recipes) = &record.state else {
            return Err("resolve C records before compilation".into());
        };
        let cx = Compiler::new(flat, codec, "member".into());
        cx.input_role.set(InputRole::EnumField);
        let mut fields = vec![];
        for (index, field) in flat.record(&ty)?.fields.iter().enumerate() {
            let name = prebindgen_flat::member_ident(&field.member);
            let plan = if record.direct {
                mirror_field(flat, &field.ty, name)
            } else {
                converted_field(&cx, field, &recipes[index], name)
            };
            fields.push(
                plan.map_err(|e| format!("C record `{}.{}`: {e}", record.name, field.property()))?,
            );
        }
        set_state(flat, &ty, State::Prepared { order, fields })?;
    }
    Ok(())
}

fn mirror_field(flat: &CBindings, ty: &Type, name: Ident) -> Result<Field> {
    let kind = if let Some(p) =
        Primitive::from_type(ty).filter(|p| borrowed::compatible(*p) || *p == Primitive::Bool)
    {
        CWire::scalar(p)
    } else if let Some(inner) =
        prebindgen_flat::box_inner(prebindgen_flat::option_inner(ty).unwrap_or(ty))
    {
        if !owned::pointer_declared(flat, inner) {
            return Err("Box pointee requires opaque_ptr".into());
        }
        CWire::pointer(CPointer {
            ty: inner.clone(),
            access: Access::Move,
        })
    } else if let Some(record) = direct(ty, &flat.types).cloned() {
        record.fields()?;
        CWire::Record {
            record,
            access: Access::Move,
            by_value: true,
        }
    } else if let Ok(info) = flat.type_info(ty) {
        match (&info.definition, info.metadata.enumeration()) {
            (TypeDefinition::Enum(e), Some(mapping)) if exact_repr(&e.repr, "i32") => {
                CWire::enumeration(&mapping.name, mapping.mapping.clone())
            }
            _ => return Err("incompatible direct field; use a scalar, repr(i32) enum, direct record or opaque Box".into()),
        }
    } else {
        return Err(format!("unsupported direct field `{}`", type_key(ty)));
    };
    Ok(Field {
        wire: Wire { name, kind },
        nodes: None,
        input: quote!(),
        output: quote!(),
        commit: quote!(),
        value: quote!(),
        input_fallible: false,
        output_fallible: false,
    })
}

// A field owns one self-contained carrier in both directions. Pointer-to-slot
// inputs use the address of that member, never a pointer field in the record.
fn converted_field(
    cx: &Compiler<'_, CCodec>,
    field: &prebindgen_flat::Field,
    recipes: &(CInput, COutput),
    name: Ident,
) -> Result<Field> {
    let member = &field.member;
    let input = cx.input(&field.ty, &recipes.0, &(), &Default::default())?;
    let output = cx.output(&field.ty, &recipes.1, &(), quote!(source.#member), false)?;
    let mut incoming = input.node.boundary_wires();
    let mut outgoing = output.outcomes.success.boundary_wires();
    let (Some(i), Some(o), None, None) = (
        incoming.next(),
        outgoing.next(),
        incoming.next(),
        outgoing.next(),
    ) else {
        return Err("a converted field requires one C value in each direction".into());
    };
    let slot = quote!(::core::ptr::addr_of_mut!(remaining.0.#name));
    let local = &i.name;
    let setup = match (&i.kind, &o.kind) {
        (CWire::Scalar { primitive: a, .. }, CWire::Scalar { primitive: b, .. }) if a == b => {
            quote!(let #local=remaining.0.#name;)
        }
        (CWire::Enum { name: a, .. }, CWire::Enum { name: b, .. }) if a == b => {
            quote!(let #local=remaining.0.#name;)
        }
        (CWire::Pointer { pointer: a, .. }, CWire::Pointer { pointer: b, .. })
            if a.access == Access::Move
                && b.access == Access::Move
                && prebindgen_flat::same_type(&a.ty, &b.ty) =>
        {
            let saved = format_ident!("{local}_enum_slot");
            quote!(let #saved=#slot;let #local=remaining.0.#name;)
        }
        (
            CWire::Owned {
                owner: a,
                by_value: false,
                access: Access::Move,
            },
            CWire::Owned {
                owner: b,
                by_value: true,
                access: Access::Move,
            },
        ) if a.name == b.name && !a.explicit => quote!(let #local=#slot;),
        (CWire::Tagged { value: a, by_value }, CWire::Tagged { value: b, .. })
            if a.name == b.name && a.owned == b.owned =>
        {
            if *by_value {
                quote!(let #local=remaining.0.#name;)
            } else {
                quote!(let #local=#slot;)
            }
        }
        (
            CWire::Record {
                record: a,
                by_value,
                access: Access::Move,
            },
            CWire::Record {
                record: b,
                access: Access::Move,
                ..
            },
        ) if Rc::ptr_eq(a, b) => {
            if *by_value {
                quote!(let #local=remaining.0.#name;)
            } else {
                quote!(let #local=#slot;)
            }
        }
        _ => return Err("incompatible or unsupported converted field carriers".into()),
    };
    let target = format_ident!("decoded");
    let decode = input.bind(&target, quote!(#target))?;
    let wire = Wire {
        name,
        kind: o.kind.clone(),
    };
    let value = output
        .values
        .iter()
        .find(|(key, _)| key == &o.name)
        .ok_or("missing converted record field")?
        .1
        .clone();
    drop((incoming, outgoing));
    Ok(Field {
        wire,
        nodes: Some((input.node, output.outcomes.success)),
        input: quote!({#setup #decode}),
        output: output.statements,
        commit: output.commit,
        value,
        input_fallible: input.fallible,
        output_fallible: output.fallible,
    })
}

fn access(record: &CRecord, ty: &Type) -> Result<Access> {
    match ty {
        Type::Reference(_) if !record.direct => Err(
            "converted C records cannot lend storage; use repr_c_struct for direct references"
                .into(),
        ),
        Type::Reference(r) if r.mutability.is_some() => Ok(Access::Exclusive),
        Type::Reference(_) => Ok(Access::Shared),
        _ => Ok(Access::Move),
    }
}

pub(crate) fn input(
    record: Rc<CRecord>,
    ty: &Type,
    wire: Ident,
    var: Ident,
    role: InputRole,
) -> Result<CInputPlan<CWire>> {
    let access = access(&record, ty)?;
    let fields = record.fields()?;
    let by_value = access == Access::Move && (!record.owned() || role == InputRole::CallbackResult);
    let native = &record.ty;
    let carrier = record.ident();
    let code = match access {
        Access::Shared => quote!(let #var: #ty=unsafe{&*#wire.cast::<#native>()};),
        Access::Exclusive => quote!(let #var: #ty=unsafe{&mut *#wire.cast::<#native>()};),
        Access::Move => {
            let value = if by_value {
                quote!(#wire)
            } else {
                quote!(unsafe{::core::ptr::replace(#wire,#carrier::empty())})
            };
            let transfer = record
                .owned()
                .then(|| prebindgen_conversions::record_input_transfer(quote!(1usize)));
            quote!(let #var=#value; #transfer let #var=unsafe{#var.into_rust()}?;)
        }
    };
    let fallible = fields.iter().any(|f| f.input_fallible) && access == Access::Move;
    let mut plan = CInputPlan::new(
        WireNode::Leaf(vec![Wire {
            name: wire,
            kind: CWire::Record {
                record,
                access,
                by_value,
            },
        }]),
        code,
        quote!(#var),
    );
    plan.fallible = fallible;
    Ok(plan)
}

pub(crate) fn output(
    record: Rc<CRecord>,
    ty: &Type,
    wire: Ident,
    value: TokenStream,
    borrowed: bool,
) -> Result<COutputPlan<CWire>> {
    let access = access(&record, ty)?;
    if borrowed && access == Access::Move {
        return Err(explicit_copy_error(ty));
    }
    let native = &record.ty;
    let carrier = record.ident();
    let value = if borrowed { quote!(*(#value)) } else { value };
    let (statements, expression, commit) = match access {
        Access::Shared => (
            quote!(let #wire=(#value as *const #native).cast::<#carrier>();),
            quote!(#wire),
            quote!(),
        ),
        Access::Exclusive => (
            quote!(let #wire=(#value as *mut #native).cast::<#carrier>();),
            quote!(#wire),
            quote!(),
        ),
        Access::Move => (
            quote!(let #wire=#carrier::from_rust(#value)?;),
            quote!(#wire.0),
            quote!(::core::mem::forget(#wire);),
        ),
    };
    let fallible = record.fields()?.iter().any(|f| f.output_fallible) && access == Access::Move;
    Ok(COutputPlan {
        fallible,
        context: Default::default(),
        delivery: Default::default(),
        outcomes: prebindgen_conversions::Outcomes {
            success: WireNode::Leaf(vec![Wire {
                name: wire.clone(),
                kind: CWire::Record {
                    record,
                    access,
                    by_value: access == Access::Move,
                },
            }]),
            source_error: None,
            binding_failure: None,
        },
        statements,
        values: vec![(wire, expression)],
        commit,
    })
}

pub(crate) fn emit<S: prebindgen_flat::Schema<Module = CModule, Type = CType, Field = ()>>(
    flat: &Flat<S>,
    seen: &mut BTreeMap<String, String>,
    symbols: &mut BTreeSet<String>,
    tokens: &mut TokenStream,
    header: &mut String,
) -> Result<()> {
    let mut records = vec![];
    for record in flat.types.values().filter_map(|t| t.metadata.record()) {
        let State::Prepared { order, .. } = &record.state else {
            return Err("unprepared C record declaration".into());
        };
        records.push((*order, record));
    }
    records.sort_by_key(|(order, _)| *order);
    let module = &flat.metadata;
    let enums = flat
        .types
        .values()
        .filter_map(|t| t.metadata.enumeration())
        .map(|e| (&e.name, e.mapping.as_ref()))
        .collect::<Vec<_>>();
    let mut context = CContext::carrier();
    // The enclosing slot acknowledges the entire record at acquisition.
    context.input_transfers = prebindgen_conversions::InputTransfers::Abort;
    for (_, record) in records {
        let fields = record.fields()?;
        let native = &record.ty;
        let carrier = record.ident();
        let guard = record.guard();
        let name = module.type_name(&record.name);
        naming::reserve(symbols, &name, "duplicate C record name")?;
        let mut members = String::new();
        let source = flat.record(native)?;
        for (field, source_field) in fields.iter().zip(&source.fields) {
            if let Some((input, output)) = &field.nodes {
                tagged::emit(flat, input, seen, symbols, tokens, header)?;
                tagged::emit(flat, output, seen, symbols, tokens, header)?;
            }
            validate_wire_declaration(&field.wire, &flat.types, &enums)?;
            if record.direct && matches!(field.wire.kind, CWire::Pointer { .. }) {
                members.push_str(
                    if prebindgen_flat::option_inner(&source_field.ty).is_some() {
                        "    /* Unique Rust Box, or NULL for None. */\n"
                    } else {
                        "    /* Required unique Rust Box. */\n"
                    },
                );
            }
            let c_type = c_ty(&field.wire, module, &flat.types, &context);
            let member = field.wire.name.to_string();
            let member = member.trim_start_matches("r#");
            let base = c_type.trim_end_matches(" *");
            if fields
                .iter()
                .any(|f| f.wire.name.to_string().trim_start_matches("r#") == base)
            {
                members.push_str(&format!("#ifdef __cplusplus\n    ::{c_type} {member};\n#else\n    {c_type} {member};\n#endif\n"));
            } else {
                members.push_str(&format!("    {c_type} {member};\n"));
            }
        }
        let layout = prebindgen_reprc::Record::new(
            carrier.clone(),
            fields
                .iter()
                .map(|f| (f.wire.name.clone(), f.wire.rust_type())),
        )?;
        let definition = layout.definition();
        let names = fields.iter().map(|f| &f.wire.name).collect::<Vec<_>>();
        let empty = fields
            .iter()
            .map(|f| wire::absent_output_value(&f.wire.kind, None))
            .collect::<Result<Vec<_>>>()?;
        let (checks, encode, decode) = if record.direct {
            header.push_str("/* Direct mirror. Preserve valid Rust fields (bool 0 or 1, declared enum values) and unique Box ownership. Loans require stable storage and mutable loans are exclusive. */\n");
            let checks = mirror_checks(record, source, &layout)?;
            (
                checks,
                quote! {
                    let source=::core::mem::ManuallyDrop::new(source);
                    Ok(#guard(unsafe{::core::ptr::read(::core::ptr::addr_of!(*source).cast::<Self>())}))
                },
                quote! {Ok(::core::ptr::read(::core::ptr::addr_of!(self).cast::<#native>()))},
            )
        } else {
            header.push_str(
                "/* Converted field values. This record cannot be borrowed as Rust storage. */\n",
            );
            let members = source.fields.iter().map(|f| &f.member);
            let inputs = fields.iter().map(|f| &f.input);
            let outputs = fields.iter().map(|f| &f.output);
            let values = fields.iter().map(|f| &f.value);
            let commits = fields.iter().map(|f| &f.commit);
            (
                quote!(),
                quote! {
                    #(#outputs)*
                    let value=Self{#(#names: #values,)*};
                    #(#commits)*
                    Ok(#guard(value))
                },
                quote! {
                    #[allow(unused_mut)] let mut remaining=#guard(self);
                    Ok(#native{#(#members: #inputs,)*})
                },
            )
        };
        let encode = context.render(&encode)?;
        let decode = context.render(&decode)?;
        let empty = context.render(&quote!(Self{#(#names: #empty,)*}))?;
        let wires = fields.iter().map(|f| f.wire.clone()).collect::<Vec<_>>();
        let values = wires
            .iter()
            .map(|w| {
                let n = &w.name;
                (w, quote!(self.0.#n))
            })
            .collect::<Vec<_>>();
        let node = COutputWireNode::Leaf(wires.clone());
        let cleanup = sequence::release_fields(&node, &values, &values, &|_| unreachable!(), true);
        tokens.extend(quote! {
            #[allow(non_camel_case_types)] #[derive(Clone,Copy)] #definition
            #checks
            #[allow(non_camel_case_types)] struct #guard(#carrier);
            impl Drop for #guard {
                #[allow(unused_unsafe)] fn drop(&mut self){unsafe{#cleanup}}
            }
            #[allow(dead_code,clippy::let_and_return,clippy::unnecessary_cast,clippy::useless_conversion,clippy::needless_borrow)] impl #carrier {
                fn empty()->Self {#empty}
                fn from_rust(source:#native)->::prebindgen_runtime::Result<#guard>{#encode}
                unsafe fn into_rust(self)->::prebindgen_runtime::Result<#native>{#decode}
            }
        });
        header.push_str(&format!("typedef struct {{\n{members}}} {name};\n"));
        if record.owned() {
            let naming::Export {
                name: drop_name,
                rust: drop_rust,
                attribute: drop_attr,
            } = module.export(CNameKind::Destructor, &record.name)?;
            let naming::Export {
                name: take_name,
                rust: take_rust,
                attribute: take_attr,
            } = module.export(CNameKind::Take, &record.name)?;
            for symbol in [&drop_name, &take_name] {
                naming::reserve(symbols, symbol, "duplicate C record operation")?;
            }
            header.push_str(&format!("/* Unique owner. Never copy ownership or drop a loan. Consuming calls and take leave a drop-safe empty slot. Reinitialize before reuse. */\nvoid {drop_name}({name} *value);\n{name} {take_name}({name} *value);\n"));
            tokens.extend(quote!{
                #[doc="# Safety\nPass a live or emptied record of this type, or null."]
                #drop_attr pub unsafe extern "C" fn #drop_rust(value:*mut #carrier){
                    if !value.is_null(){drop(#guard(::core::ptr::replace(value,#carrier::empty())));}
                }
                #[doc="# Safety\nPass exclusive storage of one live owning record."]
                #take_attr pub unsafe extern "C" fn #take_rust(value:*mut #carrier)->#carrier{
                    ::core::ptr::replace(value,#carrier::empty())
                }
            });
        }
        if record.direct {
            let slice = record.slice_ident();
            let slice_name = record.slice_name(module);
            naming::reserve(symbols, &slice_name, "duplicate C record view name")?;
            header.push_str(&format!("/* Shared loan. Keep all records and their pointees alive and immutable. */\ntypedef struct {{ const {name} *data; size_t len; }} {slice_name};\n"));
            tokens.extend(quote!(#[repr(C)] #[derive(Clone,Copy)] #[allow(non_camel_case_types)] pub struct #slice {pub data:*const #carrier,pub len:usize}));
        }
    }
    Ok(())
}

fn mirror_checks<R>(
    record: &CRecord,
    source: &prebindgen_flat::Record<(), R>,
    layout: &prebindgen_reprc::Record,
) -> Result<TokenStream> {
    let ty = &record.ty;
    let actual = layout.layout();
    let members = source.fields.iter().map(|f| &f.member).collect::<Vec<_>>();
    let types = source.fields.iter().map(|f| &f.ty);
    let mut checks = quote!();
    for (index, (field, (_, wire))) in source.fields.iter().zip(layout.fields()).enumerate() {
        let offset = index + 2;
        let member = &field.member;
        let native = &field.ty;
        checks.extend(quote! {
            assert!(layout[#offset]==::core::mem::offset_of!(#ty,#member));
            assert!(::core::mem::size_of::<#native>()==::core::mem::size_of::<#wire>());
            assert!(::core::mem::align_of::<#native>()==::core::mem::align_of::<#wire>());
        });
    }
    let plain = (!record.owned()).then(|| quote!(assert!(!::core::mem::needs_drop::<#ty>());));
    // Moving each owner out also rejects a custom Drop that field cleanup
    // would bypass. Exhaustive matching catches a stale captured field list.
    let locals = (0..members.len())
        .map(|i| format_ident!("field_{i}"))
        .collect::<Vec<_>>();
    Ok(quote! {
        const _:()={
            let layout=#actual;
            assert!(layout[0]==::core::mem::size_of::<#ty>());
            assert!(layout[1]==::core::mem::align_of::<#ty>());
            #checks #plain
            #[allow(dead_code)] fn check_fields(value:#ty){
                let #ty{#(#members:#locals,)*}=value;
                #(let _: #types=#locals;)*
            }
        };
    })
}

#[cfg(test)]
mod tests;
