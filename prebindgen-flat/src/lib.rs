//! Rust source structure and typed data attached to its owners.
//! Flat captures names, types, definitions, signatures, locations and source guards.
//! Consumers choose and interpret attachment types; conversion and export policy
//! belong to libraries above this source model.
#![warn(missing_docs)]
use prebindgen::SourceLocation;
use quote::ToTokens;
use std::collections::{BTreeMap, BTreeSet};
use syn::{ext::IdentExt, visit_mut::VisitMut, Type};

mod map;
pub use map::MapAttachments;
mod type_ref;
pub use type_ref::TypeRef;
mod payload;
pub use payload::{PayloadEnum, PayloadVariant, VariantStyle};

mod primitive;
pub use primitive::Primitive;
mod callback;
pub use callback::{callback_signature, CallbackSignature};

/// A model or generation result with a diagnostic suitable for a build script.
pub type Result<T> = std::result::Result<T, String>;

/// Types of data attached to every owner in a flat binding model.
///
/// A consumer chooses the data carried by module, type, function, field, variant,
/// parameter and return owners. Record and enum definitions have additional slots
/// with independently selected types; opaque/external types use only the common
/// type slot. These are exact types: Flat adds no Option wrapper
/// and assigns no conversion semantics. Parsing initializes them with Default;
/// consumers can move source structure between schemas with MapAttachments.
pub trait Schema {
    /// Converter or other consumer data attached to one function parameter.
    type Parameter: Default;
    /// Converter or other consumer data attached to one function result.
    type Return: Default;
    /// Settings and generated infrastructure belonging to the binding module.
    type Module: Default;
    /// Export decisions, names and placement for a source function.
    type Function: Default;
    /// Representation and declaration information for one source type.
    type Type: Default;
    /// Data specific to a source record definition.
    type Record: Default;
    /// Data specific to a source fieldless enum definition.
    type Enum: Default;
    /// Data specific to a source payload enum definition.
    type PayloadEnum: Default;
    /// Declaration-level information for one source record field.
    type Field: Default;
    /// Declaration-level information for one source enum variant.
    type Variant: Default;
}
impl Schema for () {
    type Parameter = ();
    type Return = ();
    type Module = ();
    type Function = ();
    type Type = ();
    type Record = ();
    type Enum = ();
    type PayloadEnum = ();
    type Field = ();
    type Variant = ();
}

/// A concrete source type, its common data and its definition-specific data.
/// Source record/enum structure and consumer metadata share this owner,
/// including for opaque aliases that have neither fields nor variants.
/// `M` is common type data; `F` and `V` belong to fields and variants;
/// `R`, `E` and `P` belong to record, fieldless-enum and payload-enum definitions.
#[derive(Clone, Debug, PartialEq)]
pub struct TypeInfo<M = (), F = (), V = (), R = (), E = (), P = ()> {
    /// Captured source structure, owned by this type entry.
    pub definition: TypeDefinition<F, V, R, E, P>,
    /// Qualified Rust type. Alias implementations remain opaque.
    pub ty: Type,
    /// Generator-owned declaration information shared by every occurrence.
    pub metadata: M,
}

/// Source definition owned by one canonical type entry.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum TypeDefinition<F = (), V = (), R = (), E = (), P = ()> {
    /// A referenced type whose structural definition is unavailable.
    #[default]
    External,
    /// An explicitly captured opaque alias.
    Opaque,
    /// A source record.
    Record(Record<F, R>),
    /// A source enum without payloads.
    Enum(FieldlessEnum<V, E>),
    /// A source enum with payloads, including standard Result.
    PayloadEnum(PayloadEnum<V, F, P>),
}

/// One function parameter or result type, paired with consumer-defined data.
///
/// Two parameters of the same type have independent slots.
#[derive(Clone, Debug)]
pub struct TypeUse<S> {
    /// Qualified source type.
    pub ty: Type,
    /// Consumer-defined data for this occurrence.
    pub slot: S,
}
/// A named function parameter, in source declaration order.
#[derive(Clone, Debug)]
pub struct Param<S> {
    /// Source parameter name.
    pub name: syn::Ident,
    /// Its source type and occurrence slot.
    pub ty: TypeUse<S>,
}
/// A validated free function and its independently configurable type occurrences.
#[derive(Clone, Debug)]
pub struct Function<I, O, M = ()> {
    /// Export information owned by this function.
    pub metadata: M,
    /// Unqualified name used by binding declarations.
    pub name: syn::Ident,
    /// Qualified path used to call the source function from generated Rust.
    pub path: syn::Path,
    /// Parameters in call order.
    pub params: Vec<Param<I>>,
    /// Result occurrence; an omitted Rust return type becomes `()`.
    pub ret: TypeUse<O>,
    /// Origin recorded by source capture, for diagnostics and qualification.
    pub location: SourceLocation,
}
/// A captured named constant. Generated bindings refer to its qualified path
/// so the Rust compiler evaluates the initializer in the source crate.
#[derive(Clone, Debug)]
pub struct Constant {
    /// Qualified path of the source constant.
    pub path: syn::Path,
    /// Canonical source type.
    pub ty: Type,
    /// Captured source location.
    pub location: SourceLocation,
}
/// A named or tuple struct available for field construction and projection.
#[derive(Clone, Debug, PartialEq)]
pub struct Record<F = (), M = ()> {
    /// Consumer data specific to this record definition.
    pub metadata: M,
    /// Representation attributes retained for target layout checks.
    pub repr: Vec<syn::Attribute>,
    /// Qualified record type.
    pub ty: Type,
    /// Public fields in declaration order.
    pub fields: Vec<Field<F>>,
}
/// A named or positional member of a record or enum payload.
#[derive(Clone, Debug, PartialEq)]
pub struct Field<M = ()> {
    /// Generator-owned declaration information for this field.
    pub metadata: M,
    /// Rust field name or zero-based tuple index.
    pub member: syn::Member,
    /// Qualified source type.
    pub ty: Type,
}
/// Enum payloads and records share the same source member representation.
pub use Field as PayloadField;

impl<M> Field<M> {
    /// Source key for field overrides, such as `"type"` for `r#type` or `"0"` for `.0`.
    pub fn key(&self) -> String {
        match &self.member {
            syn::Member::Named(name) => name.unraw().to_string(),
            syn::Member::Unnamed(index) => index.index.to_string(),
        }
    }

    /// Public default property name, using `v0`, `v1`, ... for tuple fields.
    pub fn property(&self) -> String {
        member_ident(&self.member).unraw().to_string()
    }
}

/// Identifier for a field annotation. Keep raw Rust names and give positional
/// members the same identifiers as tuple enum properties.
pub fn member_ident(member: &syn::Member) -> syn::Ident {
    match member {
        syn::Member::Named(name) => name.clone(),
        syn::Member::Unnamed(index) => quote::format_ident!("v{}", index.index),
    }
}
/// A fieldless Rust enum, retaining source discriminant expressions.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldlessEnum<V = (), M = ()> {
    /// Consumer data specific to this fieldless enum definition.
    pub metadata: M,
    /// Representation attributes retained for target layout checks.
    pub repr: Vec<syn::Attribute>,
    /// Qualified source enum type.
    pub ty: Type,
    /// Variants in source order, without an imposed foreign representation.
    pub variants: Vec<EnumVariant<V>>,
}
/// A variant with no payload fields.
#[derive(Clone, Debug, PartialEq)]
pub struct EnumVariant<M = ()> {
    /// Generator-owned declaration information for this variant.
    pub metadata: M,
    /// Source variant name.
    pub name: syn::Ident,
    /// Explicit source discriminant, or an implicit successor when absent.
    pub discriminant: Option<syn::Expr>,
}

/// Source structure with consumer-selected typed attachments.
///
/// Every parameter carries `M::Parameter`; every result carries `M::Return`.
/// Record fields describe source structure. Slot payloads belong to the consumer;
/// the source model does not interpret that data. Source-only inspection uses `Flat<()>` with unit attachments.
///
/// Use [`Flat::parse`] or [`Flat::parse_selected`] to validate source syntax and
/// qualify declared names. Declared names are indexed without any `r#`
/// prefix. Rust paths retain the original identifiers. Aliases stay opaque.
/// Named types must have nonzero Rust size. Generated code must emit
/// [`Self::guards`] to enforce that rule.
///
/// ```
/// use prebindgen_flat::Flat;
/// let items = syn::parse_file("pub fn add(x: i64, y: i64) -> i64 { x + y }")?.items;
/// let flat = Flat::<()>::parse(
///     items.into_iter().map(|item| (item, Default::default())))?;
/// assert_eq!(flat.function("add")?.params[0].ty.slot, ());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub struct Flat<M: Schema = ()> {
    /// Generator-owned module settings and declarations without a source owner.
    pub metadata: M::Module,
    /// Captured functions indexed by unqualified name and binding-local functions by adapter key.
    #[allow(clippy::type_complexity)] // Keep the schema payloads explicit.
    pub functions: BTreeMap<String, Function<M::Parameter, M::Return, M::Function>>,
    /// Canonical source types and their metadata. Declared names (including opaque
    /// aliases) are keys; built-ins and composites registered through
    /// `Flat::type_metadata_mut` use their qualified type syntax as keys.
    #[allow(clippy::type_complexity)]
    // Keep the type, field and variant attachment roles explicit.
    pub types: BTreeMap<
        String,
        TypeInfo<M::Type, M::Field, M::Variant, M::Record, M::Enum, M::PayloadEnum>,
    >,
    /// Named constants indexed by unqualified source name.
    pub constants: BTreeMap<String, Constant>,
    /// Constants every adapter must emit: captured feature guards and generated
    /// layout and callable signature assertions.
    pub guards: Vec<syn::ItemConst>,
}

impl<M: Schema> Clone for Flat<M>
where
    M::Parameter: Clone,
    M::Return: Clone,
    M::Module: Clone,
    M::Function: Clone,
    M::Type: Clone,
    M::Record: Clone,
    M::Enum: Clone,
    M::PayloadEnum: Clone,
    M::Field: Clone,
    M::Variant: Clone,
{
    fn clone(&self) -> Self {
        Self {
            metadata: self.metadata.clone(),
            functions: self.functions.clone(),

            types: self.types.clone(),
            constants: self.constants.clone(),
            guards: self.guards.clone(),
        }
    }
}
impl<M: Schema> std::fmt::Debug for Flat<M>
where
    M::Parameter: std::fmt::Debug,
    M::Return: std::fmt::Debug,
    M::Module: std::fmt::Debug,
    M::Function: std::fmt::Debug,
    M::Type: std::fmt::Debug,
    M::Record: std::fmt::Debug,
    M::Enum: std::fmt::Debug,
    M::PayloadEnum: std::fmt::Debug,
    M::Field: std::fmt::Debug,
    M::Variant: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Flat")
            .field("metadata", &self.metadata)
            .field("functions", &self.functions)
            .field("types", &self.types)
            .field("constants", &self.constants)
            .field("guards", &self.guards)
            .finish()
    }
}

// Both `echo` and `r#echo` denote the same Rust name. Keep the original
// identifier in the model for emission and use this key for matching.
fn source_key(ident: &syn::Ident) -> String {
    ident.unraw().to_string()
}

impl<M: Schema> Flat<M> {
    /// Select the source declarations needed by this binding before validating
    /// the supported flat subset. Items outside the selection are skipped without validation.
    ///
    /// Dependency discovery follows unqualified declared type names and
    /// `dependency::Type` paths matching a captured Rust crate name. All
    /// selected names must be unique across sources. Other qualified paths
    /// need explicit selection by unqualified name. Opaque alias implementations
    /// are not inspected. Unnamed constant guards are retained. Selected items
    /// are validated by [`Self::parse`].
    ///
    /// # Arguments
    ///
    /// * `items` — captured source items with their locations, as returned by
    ///   `prebindgen::Source::items_all`.
    /// * `functions` — unqualified names of the functions to keep, including the
    ///   constructors and getters that declarations refer to.
    /// * `types` — further types to keep, with the types they refer to.
    pub fn parse_selected(
        items: impl IntoIterator<Item = (syn::Item, SourceLocation)>,
        functions: &[String],
        types: &[Type],
    ) -> Result<Self> {
        Self::parse_selected_with_constants(items, functions, types, &[])
    }

    /// Like [`Self::parse_selected`], also select the named constants and the
    /// declarations used by their value types.
    pub fn parse_selected_with_constants(
        items: impl IntoIterator<Item = (syn::Item, SourceLocation)>,
        functions: &[String],
        types: &[Type],
        constants: &[String],
    ) -> Result<Self> {
        let items: Vec<_> = items.into_iter().collect();
        let constants: BTreeSet<_> = constants
            .iter()
            .map(|name| name.trim_start_matches("r#"))
            .collect();
        fn name(item: &syn::Item) -> Option<String> {
            match item {
                syn::Item::Fn(i) => Some(source_key(&i.sig.ident)),
                syn::Item::Struct(i) => Some(source_key(&i.ident)),
                syn::Item::Enum(i) => Some(source_key(&i.ident)),
                syn::Item::Type(i) => Some(source_key(&i.ident)),
                _ => None,
            }
        }
        // A qualified path selects a capture only when its origin crate matches.
        // `std::io::Error` must not pull in an unrelated flat type named Error.
        let qualified: BTreeSet<_> = items
            .iter()
            .filter_map(|(item, location)| match item {
                syn::Item::Struct(_) | syn::Item::Enum(_) | syn::Item::Type(_) => Some((
                    location
                        .crate_name
                        .as_deref()
                        .unwrap_or("crate")
                        .trim_start_matches("r#")
                        .replace('-', "_"),
                    name(item).unwrap(),
                )),
                _ => None,
            })
            .collect();
        struct References<'a>(&'a mut BTreeSet<String>, &'a BTreeSet<(String, String)>);
        impl VisitMut for References<'_> {
            fn visit_type_path_mut(&mut self, path: &mut syn::TypePath) {
                if path.qself.is_none() {
                    let segments = &path.path.segments;
                    if segments.len() == 1 {
                        self.0.insert(source_key(&segments[0].ident));
                    } else if segments.len() == 2
                        && self.1.contains(&(
                            source_key(&segments[0].ident),
                            source_key(&segments[1].ident),
                        ))
                    {
                        self.0.insert(source_key(&segments[1].ident));
                    }
                }
                syn::visit_mut::visit_type_path_mut(self, path);
            }
        }
        let mut needed: BTreeSet<_> = functions
            .iter()
            .map(|name| name.trim_start_matches("r#").to_owned())
            .collect();
        for ty in types {
            References(&mut needed, &qualified).visit_type_mut(&mut ty.clone());
        }
        for (item, _) in &items {
            if let syn::Item::Const(c) = item {
                if constants.contains(source_key(&c.ident).as_str()) {
                    References(&mut needed, &qualified).visit_type_mut(&mut c.ty.as_ref().clone());
                }
            }
        }
        loop {
            let old = needed.len();
            for (item, _) in &items {
                if !name(item).is_some_and(|n| needed.contains(&n)) {
                    continue;
                }
                let mut visitor = References(&mut needed, &qualified);
                match item {
                    syn::Item::Fn(f) => visitor.visit_signature_mut(&mut f.sig.clone()),
                    syn::Item::Struct(s) => visitor.visit_fields_mut(&mut s.fields.clone()),
                    syn::Item::Enum(e) => {
                        for variant in &e.variants {
                            visitor.visit_fields_mut(&mut variant.fields.clone());
                        }
                    }
                    // Aliases are opaque: their implementation is not part of the boundary.
                    _ => {}
                }
            }
            if needed.len() == old {
                break;
            }
        }
        Self::parse(items.into_iter().filter(|(item, _)| {
            matches!(item, syn::Item::Const(c) if c.ident == "_" || constants.contains(source_key(&c.ident).as_str()))
                || name(item).is_some_and(|n| needed.contains(&n))
        }))
    }

    /// Read captured free functions, named constants, records, exhaustive enums and opaque aliases.
    /// Payload enums preserve source variant/field structure independently of ABI tags.
    /// Rejects duplicate names, non-public declarations, unsupported
    /// signatures and types, and inaccessible record fields.
    ///
    /// Attachments start with the defaults selected by the schema.
    /// Unqualified declared types and callable paths are qualified with the captured
    /// crate name (or `crate` if absent).
    /// Opaque alias implementations are not inspected. Rust layout and trait
    /// requirements are checked later when the generated code compiles.
    ///
    /// `items` are captured source items with their locations, as returned by
    /// `prebindgen::Source::items_all`.
    pub fn parse(items: impl IntoIterator<Item = (syn::Item, SourceLocation)>) -> Result<Self> {
        let items: Vec<_> = items.into_iter().collect();
        let mut names = BTreeSet::new();
        let mut types = BTreeMap::new();
        for (item, loc) in &items {
            let visibility = match item {
                syn::Item::Fn(f) => Some(&f.vis),
                syn::Item::Struct(s) => Some(&s.vis),
                syn::Item::Enum(e) => Some(&e.vis),
                syn::Item::Type(t) => Some(&t.vis),
                syn::Item::Const(c) if c.ident != "_" => Some(&c.vis),
                _ => None,
            };
            if visibility.is_some_and(|v| !matches!(v, syn::Visibility::Public(_))) {
                return Err("flat declarations must be public".into());
            }
            let id = match item {
                syn::Item::Fn(f) => &f.sig.ident,
                syn::Item::Struct(s) => &s.ident,
                syn::Item::Enum(e) => &e.ident,
                syn::Item::Type(t) => &t.ident,
                syn::Item::Const(_) => continue,
                _ => return Err(format!("unsupported flat item: {}", item.to_token_stream())),
            };
            let key = source_key(id);
            if !names.insert(key.clone()) {
                return Err(format!("duplicate flat name `{key}`"));
            }
            if !matches!(item, syn::Item::Fn(_)) {
                let module: syn::Path = syn::parse_str(
                    &loc.crate_name
                        .as_deref()
                        .unwrap_or("crate")
                        .replace('-', "_"),
                )
                .map_err(|e| e.to_string())?;
                types.insert(
                    key,
                    TypeInfo {
                        definition: TypeDefinition::External,
                        ty: syn::parse_quote!(#module::#id),
                        metadata: Default::default(),
                    },
                );
            }
        }
        let mut flat = Self {
            metadata: Default::default(),
            functions: BTreeMap::new(),

            types,
            constants: BTreeMap::new(),
            guards: Vec::new(),
        };
        for (item, location) in items {
            match item {
                syn::Item::Fn(f) => {
                    if !f.sig.generics.params.is_empty()
                        || f.sig.generics.where_clause.is_some()
                        || f.sig.asyncness.is_some()
                        || f.sig.unsafety.is_some()
                        || f.sig.variadic.is_some()
                        || f.sig.abi.is_some()
                    {
                        return Err(format!(
                            "`{}`: only safe, synchronous, nongeneric free functions are supported",
                            f.sig.ident
                        ));
                    }
                    let module: syn::Path = syn::parse_str(
                        &location
                            .crate_name
                            .as_deref()
                            .unwrap_or("crate")
                            .replace('-', "_"),
                    )
                    .map_err(|e| e.to_string())?;
                    let name = f.sig.ident;
                    let mut params = Vec::new();
                    for arg in f.sig.inputs {
                        let syn::FnArg::Typed(p) = arg else {
                            return Err("receivers are not flat parameters".into());
                        };
                        let syn::Pat::Ident(id) = *p.pat else {
                            return Err("a parameter must have a name".into());
                        };
                        if id.subpat.is_some() || id.by_ref.is_some() {
                            return Err("parameter patterns are unsupported".into());
                        }
                        params.push(Param {
                            name: id.ident,
                            ty: TypeUse {
                                ty: flat.resolve_parameter_type(&p.ty)?,
                                slot: Default::default(),
                            },
                        });
                    }
                    let ret = match f.sig.output {
                        syn::ReturnType::Default => syn::parse_quote!(()),
                        syn::ReturnType::Type(_, t) => *t,
                    };
                    let ret = TypeUse {
                        ty: flat.resolve_type(&ret)?,
                        slot: Default::default(),
                    };
                    flat.functions.insert(
                        source_key(&name),
                        Function {
                            metadata: Default::default(),
                            path: syn::parse_quote!(#module::#name),
                            name,
                            params,
                            ret,
                            location,
                        },
                    );
                }
                syn::Item::Struct(s) => {
                    if !s.generics.params.is_empty() || s.generics.where_clause.is_some() {
                        return Err("generic records are unsupported".into());
                    }
                    if matches!(s.fields, syn::Fields::Unit) {
                        return Err(
                            "unit structs are unsupported; use an alias for an opaque type".into(),
                        );
                    }
                    let ty = flat.types[&source_key(&s.ident)].ty.clone();
                    let mut out = Vec::new();
                    for (index, field) in s.fields.into_iter().enumerate() {
                        // A conditional tuple field could renumber every following member.
                        if field.ident.is_none()
                            && field
                                .attrs
                                .iter()
                                .any(|a| a.path().is_ident("cfg") || a.path().is_ident("cfg_attr"))
                        {
                            return Err("conditional tuple fields are unsupported".into());
                        }
                        if !matches!(field.vis, syn::Visibility::Public(_)) {
                            return Err("record fields must be public".into());
                        }
                        validate_input_lifetimes(&field.ty)?;
                        out.push(Field {
                            metadata: Default::default(),
                            member: field
                                .ident
                                .map(syn::Member::Named)
                                .unwrap_or_else(|| index.into()),
                            ty: flat.resolve_type(&field.ty)?,
                        });
                    }
                    flat.type_info_mut(&ty)?.definition = TypeDefinition::Record(Record {
                        repr: s
                            .attrs
                            .into_iter()
                            .filter(|a| a.path().is_ident("repr") || a.path().is_ident("cfg_attr"))
                            .collect(),
                        metadata: Default::default(),
                        ty: ty.clone(),
                        fields: out,
                    });
                }
                syn::Item::Enum(e) => {
                    if e.attrs.iter().any(|a| {
                        a.path().is_ident("non_exhaustive")
                            || a.path().is_ident("cfg")
                            || a.path().is_ident("cfg_attr")
                    }) {
                        return Err("conditional or non-exhaustive enums are unsupported".into());
                    }
                    if !e.generics.params.is_empty() || e.generics.where_clause.is_some() {
                        return Err("generic enums are unsupported".into());
                    }
                    if e.variants.is_empty() {
                        return Err("fieldless enums require at least one variant".into());
                    }
                    let ty = flat.types[&source_key(&e.ident)].ty.clone();
                    if e.variants
                        .iter()
                        .any(|v| !matches!(v.fields, syn::Fields::Unit))
                    {
                        let payload = flat.parse_payload(ty.clone(), e)?;
                        flat.type_info_mut(&ty)?.definition = TypeDefinition::PayloadEnum(payload);
                        continue;
                    }
                    let mut variants = Vec::new();
                    let mut names = BTreeSet::new();
                    for variant in e.variants {
                        if !matches!(variant.fields, syn::Fields::Unit) {
                            return Err("only fieldless enum variants are supported".into());
                        }
                        if variant.attrs.iter().any(|a| {
                            a.path().is_ident("cfg")
                                || a.path().is_ident("cfg_attr")
                                || a.path().is_ident("non_exhaustive")
                        }) {
                            return Err(
                                "conditional or non-exhaustive enum variants are unsupported"
                                    .into(),
                            );
                        }
                        if !names.insert(
                            variant
                                .ident
                                .to_string()
                                .trim_start_matches("r#")
                                .to_string(),
                        ) {
                            return Err("duplicate enum variant".into());
                        }
                        variants.push(EnumVariant {
                            metadata: Default::default(),
                            name: variant.ident,
                            discriminant: variant.discriminant.map(|(_, e)| e),
                        });
                    }
                    flat.type_info_mut(&ty)?.definition = TypeDefinition::Enum(FieldlessEnum {
                        repr: e
                            .attrs
                            .into_iter()
                            .filter(|a| a.path().is_ident("repr"))
                            .collect(),
                        metadata: Default::default(),
                        ty: ty.clone(),
                        variants,
                    });
                }
                syn::Item::Type(t) => {
                    if !t.generics.params.is_empty() || t.generics.where_clause.is_some() {
                        return Err("generic aliases are unsupported".into());
                    }
                    flat.types
                        .get_mut(&source_key(&t.ident))
                        .unwrap()
                        .definition = TypeDefinition::Opaque;
                    // The alias's contents remain opaque, as in the flat source contract.
                }
                syn::Item::Const(c) if c.ident == "_" => flat.guards.push(c),
                syn::Item::Const(c) => {
                    let name = c.ident;
                    if !c.generics.params.is_empty() || c.generics.where_clause.is_some() {
                        return Err(format!("generic constant `{name}` is unsupported"));
                    }
                    let module: syn::Path = syn::parse_str(
                        &location
                            .crate_name
                            .as_deref()
                            .unwrap_or("crate")
                            .replace('-', "_"),
                    )
                    .map_err(|e| e.to_string())?;
                    let ty = flat.resolve_type(&c.ty)?;
                    let constant = Constant {
                        path: syn::parse_quote!(#module::#name),
                        ty,
                        location,
                    };
                    let key = source_key(&name);
                    if flat.constants.insert(key.clone(), constant).is_some() {
                        return Err(format!("duplicate flat constant `{key}`"));
                    }
                }
                _ => unreachable!(),
            }
        }
        // Rust, not source syntax, determines layout (especially for opaque
        // aliases). Keep this flat-model invariant in the guards all adapters emit.
        for (name, named) in &flat.types {
            let ty = &named.ty;
            let message = format!("flat object `{name}` must have nonzero size");
            flat.guards.push(syn::parse_quote! {
                const _: () = assert!(::core::mem::size_of::<#ty>() != 0, #message);
            });
        }
        flat.register_results();
        Ok(flat)
    }
}

impl<M: Schema> Flat<M> {
    /// Look up a named source constant.
    pub fn constant(&self, name: &str) -> Result<&Constant> {
        self.constants
            .get(name.trim_start_matches("r#"))
            .ok_or_else(|| format!("unknown constant `{name}`"))
    }

    /// Look up a free function by its unqualified source name.
    ///
    /// Returns an error if it was not included in this model.
    pub fn function(&self, name: &str) -> Result<&Function<M::Parameter, M::Return, M::Function>> {
        self.functions
            .get(name.trim_start_matches("r#"))
            .ok_or_else(|| format!("unknown function `{name}`"))
    }
    /// Look up the canonical type entry by its qualified Rust type.
    #[allow(clippy::type_complexity)] // Keep the independently typed attachment roles explicit.
    pub fn type_info(
        &self,
        ty: &Type,
    ) -> Result<&TypeInfo<M::Type, M::Field, M::Variant, M::Record, M::Enum, M::PayloadEnum>> {
        self.types
            .values()
            .find(|named| same_type(&named.ty, ty))
            .ok_or_else(|| format!("unregistered source type `{}`", type_key(ty)))
    }
    /// Borrow the source record for a qualified type key.
    pub fn record_by_key(&self, key: &str) -> Option<&Record<M::Field, M::Record>> {
        self.types.values().find_map(|t| match &t.definition {
            TypeDefinition::Record(r) if type_key(&t.ty) == key => Some(r),
            _ => None,
        })
    }
    /// Mutably borrow a source record without a parallel record table.
    pub fn record_by_key_mut(&mut self, key: &str) -> Option<&mut Record<M::Field, M::Record>> {
        self.types
            .values_mut()
            .find_map(|t| match &mut t.definition {
                TypeDefinition::Record(r) if type_key(&t.ty) == key => Some(r),
                _ => None,
            })
    }
    /// Iterate captured records.
    pub fn records(&self) -> impl Iterator<Item = &Record<M::Field, M::Record>> {
        self.types.values().filter_map(|t| match &t.definition {
            TypeDefinition::Record(r) => Some(r),
            _ => None,
        })
    }
    /// Iterate fieldless enums.
    pub fn enums(&self) -> impl Iterator<Item = &FieldlessEnum<M::Variant, M::Enum>> {
        self.types.values().filter_map(|t| match &t.definition {
            TypeDefinition::Enum(e) => Some(e),
            _ => None,
        })
    }
    /// Borrow a fieldless enum by qualified type key.
    pub fn enum_by_key(&self, key: &str) -> Option<&FieldlessEnum<M::Variant, M::Enum>> {
        self.types.values().find_map(|t| match &t.definition {
            TypeDefinition::Enum(e) if type_key(&t.ty) == key => Some(e),
            _ => None,
        })
    }
    /// Mutably borrow a fieldless enum by qualified type key.
    pub fn enum_by_key_mut(
        &mut self,
        key: &str,
    ) -> Option<&mut FieldlessEnum<M::Variant, M::Enum>> {
        self.types
            .values_mut()
            .find_map(|t| match &mut t.definition {
                TypeDefinition::Enum(e) if type_key(&t.ty) == key => Some(e),
                _ => None,
            })
    }
    /// Iterate payload enums.
    pub fn payload_enums(
        &self,
    ) -> impl Iterator<Item = &PayloadEnum<M::Variant, M::Field, M::PayloadEnum>> {
        self.types.values().filter_map(|t| match &t.definition {
            TypeDefinition::PayloadEnum(e) => Some(e),
            _ => None,
        })
    }
    /// Borrow a payload enum by qualified type key.
    pub fn payload_enum_by_key(
        &self,
        key: &str,
    ) -> Option<&PayloadEnum<M::Variant, M::Field, M::PayloadEnum>> {
        self.types.values().find_map(|t| match &t.definition {
            TypeDefinition::PayloadEnum(e) if type_key(&t.ty) == key => Some(e),
            _ => None,
        })
    }
    /// Mutably borrow a payload enum by qualified type key.
    pub fn payload_enum_by_key_mut(
        &mut self,
        key: &str,
    ) -> Option<&mut PayloadEnum<M::Variant, M::Field, M::PayloadEnum>> {
        self.types
            .values_mut()
            .find_map(|t| match &mut t.definition {
                TypeDefinition::PayloadEnum(e) if type_key(&t.ty) == key => Some(e),
                _ => None,
            })
    }
    /// Configure the single metadata owner for a registered source type.
    #[allow(clippy::type_complexity)] // Keep the independently typed attachment roles explicit.
    pub fn type_info_mut(
        &mut self,
        ty: &Type,
    ) -> Result<&mut TypeInfo<M::Type, M::Field, M::Variant, M::Record, M::Enum, M::PayloadEnum>>
    {
        self.types
            .values_mut()
            .find(|named| same_type(&named.ty, ty))
            .ok_or_else(|| format!("unregistered source type `{}`", type_key(ty)))
    }
    /// Get or create metadata for a supported concrete source type.
    /// Declared types reuse their canonical entry; built-ins and composites can
    /// own declarations such as error handlers without creating another registry.
    pub fn type_metadata_mut(&mut self, ty: &Type) -> Result<&mut M::Type> {
        let ty = if matches!(ty, Type::ImplTrait(_)) {
            self.resolve_parameter_type(ty)?
        } else {
            self.resolve_type(ty)?
        };
        self.register_result(&ty);
        let key = self
            .types
            .iter()
            .find(|(_, entry)| same_type(&entry.ty, &ty))
            .map(|(key, _)| key.clone())
            .unwrap_or_else(|| type_key(&ty));
        Ok(&mut self
            .types
            .entry(key)
            .or_insert_with(|| TypeInfo {
                definition: TypeDefinition::External,
                ty,
                metadata: Default::default(),
            })
            .metadata)
    }
    /// Look up a function for occurrence-slot configuration.
    ///
    /// Returns an error for an unknown source name; changing slots does not change
    /// the original Rust parameter or result types.
    pub fn function_mut(
        &mut self,
        name: &str,
    ) -> Result<&mut Function<M::Parameter, M::Return, M::Function>> {
        self.functions
            .get_mut(name.trim_start_matches("r#"))
            .ok_or_else(|| format!("unknown function `{name}`"))
    }
    /// Look up a record by its qualified type syntax, `ty`.
    ///
    /// Use [`Self::resolve_type`] first for an unqualified declaration name. Opaque
    /// aliases have no record entry and return an error.
    pub fn record(&self, ty: &Type) -> Result<&Record<M::Field, M::Record>> {
        self.record_by_key(&type_key(ty))
            .ok_or_else(|| format!("`{}` is not a record", type_key(ty)))
    }
    /// Qualify the declared names in `ty` and validate the supported source-type grammar.
    ///
    /// Accepts primitives, declared types, unit, strings, byte vectors/slices and
    /// `Option<T>`, `Result<T, E>`, vectors, slices and `Box<T>` recursively,
    /// `Cow<'_, T>`/`Cow<'static, T>`, and references with elided or
    /// `'static` lifetimes. Placeholder reference lifetimes (`&'_ T`) normalize
    /// to elided spelling. A successful result does not mean a consumer can use
    /// the type in every position. Aliases remain opaque.
    pub fn resolve_type(&self, ty: &Type) -> Result<Type> {
        let mut ty = ty.clone();
        struct Names<'a, T, F, V, R, E, P>(&'a BTreeMap<String, TypeInfo<T, F, V, R, E, P>>);
        impl<T, F, V, R, E, P> VisitMut for Names<'_, T, F, V, R, E, P> {
            fn visit_type_reference_mut(&mut self, reference: &mut syn::TypeReference) {
                if reference.lifetime.as_ref().is_some_and(|l| l.ident == "_") {
                    reference.lifetime = None;
                }
                syn::visit_mut::visit_type_reference_mut(self, reference);
            }
            fn visit_type_mut(&mut self, ty: &mut Type) {
                if let Type::Path(p) = ty {
                    if p.qself.is_none() && p.path.segments.len() == 1 {
                        let seg = &p.path.segments[0];
                        if matches!(seg.arguments, syn::PathArguments::None) {
                            if let Some(named) = self.0.get(&source_key(&seg.ident)) {
                                *ty = named.ty.clone();
                                return;
                            }
                        }
                    }
                }
                syn::visit_mut::visit_type_mut(self, ty);
                if let Some(inner) = vec_inner(ty) {
                    let inner = inner.clone();
                    *ty = syn::parse_quote!(Vec<#inner>);
                }
                if let Some((ok, err)) = result_parts(ty) {
                    let (ok, err) = (ok.clone(), err.clone());
                    *ty = syn::parse_quote!(::core::result::Result<#ok, #err>);
                }
                if let Some(inner) = option_inner(ty) {
                    let inner = inner.clone();
                    *ty = syn::parse_quote!(Option<#inner>);
                }
                if let Some(inner) = maybe_uninit_inner(ty) {
                    let inner = inner.clone();
                    *ty = syn::parse_quote!(::core::mem::MaybeUninit<#inner>);
                }
                if let Some(inner) = box_inner(ty) {
                    *ty = syn::parse_quote!(::std::boxed::Box<#inner>);
                }
                if let Some((lifetime, inner)) = cow_parts(ty) {
                    *ty = if is_cow_bytes(ty) {
                        syn::parse_quote!(::std::borrow::Cow<#lifetime, [u8]>)
                    } else {
                        syn::parse_quote!(::std::borrow::Cow<#lifetime, #inner>)
                    };
                }
            }
        }
        Names(&self.types).visit_type_mut(&mut ty);
        self.validate_type(&ty)?;
        Ok(ty)
    }
    /// Qualify and validate a source function parameter type, including callable signatures.
    pub fn resolve_parameter_type(&self, ty: &Type) -> Result<Type> {
        validate_input_lifetimes(ty)?;
        if callback_signature(ty)?.is_none() {
            return self.resolve_type(ty);
        }
        let mut ty = ty.clone();
        let Type::ImplTrait(callback) = &mut ty else {
            unreachable!()
        };
        for bound in &mut callback.bounds {
            if let syn::TypeParamBound::Trait(bound) = bound {
                if let Some(segment) = bound.path.segments.last_mut() {
                    if segment.ident == "Fn" {
                        let syn::PathArguments::Parenthesized(signature) = &mut segment.arguments
                        else {
                            unreachable!()
                        };
                        for argument in &mut signature.inputs {
                            *argument = self.resolve_type(argument)?;
                        }
                        if let syn::ReturnType::Type(_, output) = &mut signature.output {
                            **output = self.resolve_type(output)?;
                        }
                    }
                }
            }
        }
        Ok(ty)
    }
    fn validate_type(&self, ty: &Type) -> Result<()> {
        if Primitive::from_type(ty).is_some() || self.types.values().any(|t| same_type(&t.ty, ty)) {
            return Ok(());
        }
        if let Some(inner) = option_inner(ty) {
            return self.validate_type(inner);
        }
        if let Some(inner) = vec_inner(ty) {
            return self.validate_type(inner);
        }
        if let Some(inner) = box_inner(ty) {
            return self.validate_type(inner);
        }
        if let Some((_, inner)) = cow_parts(ty) {
            return self.validate_type(inner);
        }
        if let Some((ok, err)) = result_parts(ty) {
            self.validate_type(ok)?;
            return self.validate_type(err);
        }
        if matches!(ty, Type::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == "Result"))
        {
            return Err("spell Result<T, E> with both arguments, optionally qualified by std::result or core::result".into());
        }
        match ty {
            Type::Tuple(t) if t.elems.is_empty() => Ok(()),
            Type::Reference(r) if r.lifetime.as_ref().is_none_or(|l| l.ident == "static") => {
                let inner = if r.mutability.is_some() {
                    maybe_uninit_inner(&r.elem).unwrap_or(&r.elem)
                } else {
                    &r.elem
                };
                self.validate_type(inner)
            }
            Type::Slice(s) => self.validate_type(&s.elem),
            Type::Array(a) => self.validate_type(&a.elem),
            Type::Path(_)
                if matches!(
                    type_key(ty).as_str(),
                    "String" | "str" | "u8" | "Vec < u8 >"
                ) =>
            {
                Ok(())
            }
            _ => Err(format!("unsupported source type `{}`", type_key(ty))),
        }
    }
    /// Transform occurrence values within the fixed schema, preserving source structure and guards.
    ///
    /// Functions are visited by name; within each function, parameters are visited
    /// in declaration order, followed by its result. Record declarations pass
    /// through unchanged. Stops on the first error.
    ///
    /// # Arguments
    ///
    /// * `input` — called for each parameter with its source type and old input
    ///   slot; returns the new slot.
    /// * `output` — called for each result with its source type and old output
    ///   slot; returns the new slot.
    pub fn map_slots(
        self,
        mut input: impl FnMut(&Type, M::Parameter) -> Result<M::Parameter>,
        mut output: impl FnMut(&Type, M::Return) -> Result<M::Return>,
    ) -> Result<Self> {
        let mut functions = BTreeMap::new();
        for (name, fun) in self.functions {
            let params = fun
                .params
                .into_iter()
                .map(|p| {
                    let slot = input(&p.ty.ty, p.ty.slot)?;
                    Ok(Param {
                        name: p.name,
                        ty: TypeUse { ty: p.ty.ty, slot },
                    })
                })
                .collect::<Result<_>>()?;
            let slot = output(&fun.ret.ty, fun.ret.slot)?;
            functions.insert(
                name,
                Function {
                    metadata: fun.metadata,
                    name: fun.name,
                    path: fun.path,
                    params,
                    ret: TypeUse {
                        ty: fun.ret.ty,
                        slot,
                    },
                    location: fun.location,
                },
            );
        }
        Ok(Flat {
            metadata: self.metadata,
            functions,

            types: self.types,
            constants: self.constants,
            guards: self.guards,
        })
    }
}

// Static loans can leave a source function, but accepting them as inputs would
// let source code retain caller-owned or wrapper-temporary storage forever.
fn validate_input_lifetimes(ty: &Type) -> Result<()> {
    struct Check(bool);
    impl VisitMut for Check {
        fn visit_type_reference_mut(&mut self, reference: &mut syn::TypeReference) {
            self.0 |= reference.lifetime.as_ref().is_some_and(|l| l.ident != "_");
            syn::visit_mut::visit_type_reference_mut(self, reference);
        }
    }
    let mut check = Check(false);
    check.visit_type_mut(&mut ty.clone());
    if check.0 {
        return Err("explicit reference lifetimes are supported only for 'static function returns, not inputs, callback signatures or record fields".into());
    }
    Ok(())
}

/// Return the token spelling of `ty`, used to index types.
///
/// This is syntactic identity, not Rust type equivalence or alias resolution.
pub fn type_key(ty: &Type) -> String {
    ty.to_token_stream().to_string()
}
/// Whether types `a` and `b` have the same token spelling; this does not resolve
/// aliases or normalize types.
pub fn same_type(a: &Type, b: &Type) -> bool {
    type_key(a) == type_key(b)
}

#[cfg(test)]
mod tests;

/// Extract the payload type of a standard `Option<T>` spelling.
pub fn option_inner(ty: &Type) -> Option<&Type> {
    let Type::Path(p) = ty else { return None };
    if p.qself.is_some() {
        return None;
    }
    let names = p
        .path
        .segments
        .iter()
        .map(|s| s.ident.to_string())
        .collect::<Vec<_>>()
        .join("::");
    if !matches!(
        names.as_str(),
        "Option" | "std::option::Option" | "core::option::Option"
    ) {
        return None;
    }
    let syn::PathArguments::AngleBracketed(a) = &p.path.segments.last()?.arguments else {
        return None;
    };
    if a.args.len() != 1 {
        return None;
    }
    match a.args.first()? {
        syn::GenericArgument::Type(t) => Some(t),
        _ => None,
    }
}

/// Extract the payload of a standard `MaybeUninit<T>` spelling.
pub fn maybe_uninit_inner(ty: &Type) -> Option<&Type> {
    let Type::Path(path) = ty else { return None };
    if path.qself.is_some() {
        return None;
    }
    let mut segments = path.path.segments.iter();
    let last = segments.next_back()?;
    if last.ident != "MaybeUninit" {
        return None;
    }
    match (segments.next(), segments.next(), segments.next()) {
        (None, None, None) => {}
        (Some(root), Some(module), None)
            if (root.ident == "std" || root.ident == "core")
                && module.ident == "mem"
                && matches!(root.arguments, syn::PathArguments::None)
                && matches!(module.arguments, syn::PathArguments::None) => {}
        _ => return None,
    }
    let syn::PathArguments::AngleBracketed(args) = &last.arguments else {
        return None;
    };
    let mut args = args.args.iter();
    match (args.next(), args.next()) {
        (Some(syn::GenericArgument::Type(inner)), None) => Some(inner),
        _ => None,
    }
}

/// Extract success and error types from a standard `Result<T, E>` spelling.
/// Custom aliases and similarly named types in other modules remain opaque.
pub fn result_parts(ty: &Type) -> Option<(&Type, &Type)> {
    let Type::Path(p) = ty else { return None };
    if p.qself.is_some() {
        return None;
    }
    let names = p
        .path
        .segments
        .iter()
        .map(|s| s.ident.to_string())
        .collect::<Vec<_>>()
        .join("::");
    if !matches!(
        names.as_str(),
        "Result" | "std::result::Result" | "core::result::Result"
    ) {
        return None;
    }
    // Generic arguments are permitted only on the final Result segment.
    if p.path
        .segments
        .iter()
        .take(p.path.segments.len() - 1)
        .any(|s| !matches!(s.arguments, syn::PathArguments::None))
    {
        return None;
    }
    let syn::PathArguments::AngleBracketed(args) = &p.path.segments.last()?.arguments else {
        return None;
    };
    if args.args.len() != 2 {
        return None;
    }
    let mut args = args.args.iter();
    match (args.next()?, args.next()?) {
        (syn::GenericArgument::Type(ok), syn::GenericArgument::Type(err)) => Some((ok, err)),
        _ => None,
    }
}

/// Payload of a standard Vec spelling; byte vectors are included here.
pub fn vec_inner(ty: &Type) -> Option<&Type> {
    let Type::Path(p) = ty else { return None };
    if p.qself.is_some() {
        return None;
    }
    let name = p
        .path
        .segments
        .iter()
        .map(|s| s.ident.to_string())
        .collect::<Vec<_>>()
        .join("::");
    if !matches!(name.as_str(), "Vec" | "std::vec::Vec" | "alloc::vec::Vec") {
        return None;
    }
    let syn::PathArguments::AngleBracketed(args) = &p.path.segments.last()?.arguments else {
        return None;
    };
    if args.args.len() != 1 {
        return None;
    }
    match args.args.first()? {
        syn::GenericArgument::Type(ty) => Some(ty),
        _ => None,
    }
}

/// Payload of a standard single-argument Box. Allocator arguments and
/// unrelated paths are not source wrappers.
pub fn box_inner(ty: &Type) -> Option<&Type> {
    let args = wrapper_args(ty, "boxed", "Box")?;
    match (args.len(), args.first()?) {
        (1, syn::GenericArgument::Type(inner)) => Some(inner),
        _ => None,
    }
}

fn wrapper_args<'a>(
    ty: &'a Type,
    module: &str,
    name: &str,
) -> Option<&'a syn::punctuated::Punctuated<syn::GenericArgument, syn::Token![,]>> {
    let Type::Path(path) = ty else { return None };
    let mut segments = path.path.segments.iter().rev();
    let last = segments.next()?;
    if path.qself.is_some() || last.ident != name {
        return None;
    }
    if let Some(parent) = segments.next() {
        let root = segments.next()?;
        if parent.ident != module
            || !(root.ident == "std" || root.ident == "alloc")
            || !parent.arguments.is_none()
            || !root.arguments.is_none()
            || segments.next().is_some()
        {
            return None;
        }
    }
    let syn::PathArguments::AngleBracketed(args) = &last.arguments else {
        return None;
    };
    Some(&args.args)
}

/// Standard Cow lifetime and view type. Omitted lifetimes normalize to `'_`.
pub fn cow_parts(ty: &Type) -> Option<(syn::Lifetime, &Type)> {
    let mut args = wrapper_args(ty, "borrow", "Cow")?.iter();
    match (args.next()?, args.next(), args.next()) {
        (syn::GenericArgument::Type(inner), None, None) => Some((syn::parse_quote!('_), inner)),
        (
            syn::GenericArgument::Lifetime(lifetime),
            Some(syn::GenericArgument::Type(inner)),
            None,
        ) if lifetime.ident == "_" || lifetime.ident == "static" => Some((lifetime.clone(), inner)),
        _ => None,
    }
}

/// Whether this is a standard byte Cow with an inferred or static lifetime.
pub fn is_cow_bytes(ty: &Type) -> bool {
    matches!(cow_parts(ty), Some((_, Type::Slice(bytes))) if Primitive::from_type(&bytes.elem) == Some(Primitive::U8))
}
/// Whether this source shape can carry a Cow borrowing call-scoped storage.
/// A static Cow can only lend static storage after it has been consumed.
pub fn contains_scoped_cow(ty: &Type) -> bool {
    if let Some((lifetime, inner)) = cow_parts(ty) {
        return lifetime.ident != "static" || contains_scoped_cow(inner);
    }
    if let Some(inner) = option_inner(ty)
        .or_else(|| vec_inner(ty))
        .or_else(|| box_inner(ty))
    {
        return contains_scoped_cow(inner);
    }
    if let Some((ok, error)) = result_parts(ty) {
        return contains_scoped_cow(ok) || contains_scoped_cow(error);
    }
    match ty {
        Type::Reference(r) => contains_scoped_cow(&r.elem),
        Type::Array(a) => contains_scoped_cow(&a.elem),
        Type::Slice(s) => contains_scoped_cow(&s.elem),
        _ => false,
    }
}

/// Which Rust collection view an occurrence uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SequenceView {
    /// An owned Vec, whose elements may be transferred.
    Owned,
    /// An owned fixed-size array.
    Array,
    /// A shared fixed-size array reference.
    ArrayReference,
    /// A shared Vec reference.
    Vector,
    /// A shared slice reference.
    Slice,
    /// A mutable collection view, requiring unsupported write-back semantics.
    Mutable,
}
impl SequenceView {
    /// Whether conversion owns and may move the elements.
    pub fn is_owned(self) -> bool {
        matches!(self, Self::Owned | Self::Array)
    }
}
/// Source collection shape, excluding byte vectors/slices which retain byte transport.
pub fn sequence_parts(ty: &Type) -> Option<(&Type, SequenceView)> {
    let payload = match ty {
        Type::Reference(r) => &*r.elem,
        _ => ty,
    };
    collection_parts(ty)
        .filter(|(element, _)| matches!(payload, Type::Array(_)) || type_key(element) != "u8")
}

/// Source collection shape, including buffers used by an explicit element conversion.
pub fn collection_parts(ty: &Type) -> Option<(&Type, SequenceView)> {
    let (inner, reference) = match ty {
        Type::Reference(r) => (r.elem.as_ref(), Some(r)),
        _ => (ty, None),
    };
    if let Type::Array(array) = inner {
        return Some((
            &array.elem,
            match reference {
                Some(r) if r.mutability.is_some() => SequenceView::Mutable,
                Some(_) => SequenceView::ArrayReference,
                None => SequenceView::Array,
            },
        ));
    }
    let (element, slice) = if let Some(element) = vec_inner(inner) {
        (element, false)
    } else if let Type::Slice(s) = inner {
        (s.elem.as_ref(), true)
    } else {
        return None;
    };
    let view = match reference {
        Some(r) if r.mutability.is_some() => SequenceView::Mutable,
        Some(_) if slice => SequenceView::Slice,
        Some(_) => SequenceView::Vector,
        None if slice => return None,
        None => SequenceView::Owned,
    };
    Some((element, view))
}

/// Return the length of an owned or shared fixed-size byte array.
pub fn fixed_byte_array_length(ty: &Type) -> Option<&syn::Expr> {
    let ty = match ty {
        Type::Reference(r) if r.mutability.is_none() => &*r.elem,
        _ => ty,
    };
    let Type::Array(array) = ty else {
        return None;
    };
    (Primitive::from_type(&array.elem) == Some(Primitive::U8)).then_some(&array.len)
}
