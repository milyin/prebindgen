//! Single-value conversion declarations and preparation into Flat.
use crate::DeclFunction;
use prebindgen_conversions::{LocalValueFunction, ScalarRange, ValueConversion, ValueSource};
use prebindgen_flat::{same_type, type_key, Flat, Primitive, Result, Schema};
use syn::Type;

/// Declare a Rust type's canonical single-value representation.
#[macro_export]
macro_rules! convert {($($ty:tt)+)=>{$crate::DeclConvert::<::std::convert::Infallible>::new($crate::declarations::parse_type(stringify!($($ty)+)))};}
/// Construct a source value through `Repr: Into<T>`.
#[macro_export]
macro_rules! from {($($ty:tt)+)=>{$crate::DeclConvertSource::input($crate::declarations::parse_type(stringify!($($ty)+)),false)};}
/// Construct a source value through `Repr: TryInto<T>`.
#[macro_export]
macro_rules! try_from {($($ty:tt)+)=>{$crate::DeclConvertSource::input($crate::declarations::parse_type(stringify!($($ty)+)),true)};}
/// Produce a representation through `T: Into<Repr>`.
#[macro_export]
macro_rules! into {($($ty:tt)+)=>{$crate::DeclConvertSource::output($crate::declarations::parse_type(stringify!($($ty)+)),false)};}
/// Produce a representation through `T: TryInto<Repr>`.
#[macro_export]
macro_rules! try_into {($($ty:tt)+)=>{$crate::DeclConvertSource::output($crate::declarations::parse_type(stringify!($($ty)+)),true)};}

/// One function or direction-specific trait conversion source.
#[derive(Clone, Debug)]
pub struct DeclConvertSource {
    source: ValueSource,
    representation: Option<Type>,
    input: Option<bool>,
    signature: Option<Box<syn::TypeBareFn>>,
    result_value: bool,
}
impl DeclConvertSource {
    /// Construct an input trait conversion (normally written with `from!`).
    pub fn input(representation: Type, fallible: bool) -> Self {
        Self {
            source: ValueSource::Into { fallible },
            representation: Some(representation),
            input: Some(true),
            signature: None,
            result_value: false,
        }
    }
    /// Construct an output trait conversion (normally written with `into!`).
    pub fn output(representation: Type, fallible: bool) -> Self {
        Self {
            source: ValueSource::Into { fallible },
            representation: Some(representation),
            input: Some(false),
            signature: None,
            result_value: false,
        }
    }
    /// Check the source signature and resolve its representation type.
    pub fn resolve<S: Schema>(
        &self,
        flat: &Flat<S>,
        ty: &Type,
        input: bool,
    ) -> Result<ValueConversion> {
        if self.input.is_some_and(|i| i != input) {
            return Err("conversion trait source has the wrong direction".into());
        }
        let source = self.resolve_source(flat)?;
        let representation = match conversion_function(flat, &source)? {
            Some(helper) => resolve_helper_representation(ty, input, &helper, self.result_value)?,
            None => flat.resolve_type(self.representation.as_ref().unwrap())?,
        };
        let conversion = ValueConversion {
            representation,
            source,
            valid_range: None,
        };
        let representation = &conversion.representation;
        if same_type(
            match representation {
                Type::Reference(r) => &r.elem,
                _ => representation,
            },
            ty,
        ) {
            return Err(format!(
                "conversion for `{}` must use a different representation type",
                type_key(ty)
            ));
        }
        Ok(conversion)
    }

    fn resolve_source<S: Schema>(&self, flat: &Flat<S>) -> Result<ValueSource> {
        let ValueSource::Function(name) = &self.source else {
            return Ok(self.source.clone());
        };
        let Some(signature) = &self.signature else {
            if syn::parse_str::<syn::Ident>(name).is_err() {
                return Err(format!(
                    "binding-local conversion `{name}` requires an explicit signature"
                ));
            }
            return Ok(self.source.clone());
        };
        if signature.inputs.len() != 1 {
            return Err(format!(
                "conversion `{name}` requires exactly one parameter"
            ));
        }
        if signature.unsafety.is_some()
            || signature.abi.is_some()
            || signature.variadic.is_some()
            || signature.lifetimes.is_some()
        {
            return Err(format!("conversion `{name}` requires a safe Rust signature without explicit lifetime binders"));
        }
        let param = &signature.inputs[0].ty;
        let ret = signature_return(signature);
        let resolve_type = |ty: &Type| {
            flat.resolve_type(ty)
                .map_err(|error| format!("conversion `{name}` signature: {error}"))
        };
        Ok(ValueSource::LocalFunction(Box::new(LocalValueFunction {
            path: syn::parse_str(name).map_err(|e| format!("conversion path `{name}`: {e}"))?,
            param: resolve_type(param)?,
            ret: resolve_type(&ret)?,
        })))
    }
}

fn signature_return(signature: &syn::TypeBareFn) -> Type {
    match &signature.output {
        syn::ReturnType::Type(_, ty) => *ty.clone(),
        syn::ReturnType::Default => syn::parse_quote!(()),
    }
}

pub(crate) struct ConversionFunction<'a> {
    pub path: &'a syn::Path,
    pub param: &'a Type,
    pub ret: &'a Type,
    local: bool,
    name: Option<&'a str>,
}

impl ConversionFunction<'_> {
    pub(crate) fn name(&self) -> String {
        use quote::ToTokens;
        self.name.map_or_else(
            || self.path.to_token_stream().to_string().replace(' ', ""),
            str::to_owned,
        )
    }

    pub(crate) fn call(&self, argument: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
        use quote::quote;
        let Self {
            path, param, ret, ..
        } = self;
        if self.local {
            // Let rustc check the declaration against the real helper without
            // introducing a function pointer into the generated runtime call.
            quote!({ const _: fn(#param) -> #ret = #path; #path(#argument) })
        } else {
            quote!(#path(#argument))
        }
    }
}

pub(crate) fn conversion_function<'a, S: Schema>(
    flat: &'a Flat<S>,
    source: &'a ValueSource,
) -> Result<Option<ConversionFunction<'a>>> {
    Ok(Some(match source {
        ValueSource::LocalFunction(f) => ConversionFunction {
            path: &f.path,
            param: &f.param,
            ret: &f.ret,
            local: true,
            name: None,
        },
        ValueSource::Function(name) => {
            let f = flat.function(name)?;
            if f.params.len() != 1 {
                return Err(format!(
                    "conversion `{name}` requires exactly one parameter"
                ));
            }
            ConversionFunction {
                path: &f.path,
                param: &f.params[0].ty.ty,
                ret: &f.ret.ty,
                local: false,
                name: Some(name),
            }
        }
        ValueSource::Into { .. } => return Ok(None),
    }))
}

// A resolved tree names one finite conversion operation. In particular a
// message formatter may take String and return String. Canonical defaults
// additionally reject self-representations to avoid recursive resolution.
fn resolve_helper_representation(
    ty: &Type,
    input: bool,
    helper: &ConversionFunction<'_>,
    result_value: bool,
) -> Result<Type> {
    let param = match helper.param {
        Type::Reference(r) if r.mutability.is_none() => &*r.elem,
        Type::Reference(_) if input || !same_type(helper.param, ty) => {
            return Err("conversion helpers cannot take mutable references".into());
        }
        param => param,
    };
    let result = prebindgen_flat::result_parts(helper.ret)
        .filter(|_| !(result_value || input && same_type(helper.ret, ty)))
        .map_or(helper.ret, |(ok, _)| ok);
    if input {
        if !same_type(result, ty) {
            return Err(format!(
                "input conversion `{}` must return `{}` or Result of that type",
                helper.name(),
                type_key(ty)
            ));
        }
        Ok(helper.param.clone())
    } else {
        if !same_type(param, ty) && !same_type(helper.param, ty) {
            return Err(format!(
                "output conversion `{}` must take `{}` or its shared reference",
                helper.name(),
                type_key(ty)
            ));
        }
        Ok(result.clone())
    }
}
impl<InTree, OutTree, Extension> From<DeclFunction<InTree, OutTree, Extension>>
    for DeclConvertSource
{
    fn from(mut f: DeclFunction<InTree, OutTree, Extension>) -> Self {
        let result_value = f.result_value;
        f.result_value = false;
        let signature = f.signature.take();
        Self {
            source: ValueSource::Function(f.conversion_reference_name(false)),
            signature,
            representation: None,
            input: None,
            result_value,
        }
    }
}
/// Canonical conversions for one source type. Directions are independent.
#[derive(Clone, Debug)]
pub struct DeclConvert<Extension = std::convert::Infallible> {
    /// Adapter-defined canonical conversion settings.
    pub extension: Option<Extension>,
    /// Source type whose representation is selected.
    pub ty: Type,
    /// Canonical incoming representation, when selected.
    pub input: Option<DeclConvertSource>,
    /// Canonical outgoing representation, when selected.
    pub output: Option<DeclConvertSource>,
    valid_range: Option<ScalarRange>,
    duplicate: bool,
}
impl<Extension> DeclConvert<Extension> {
    /// Start a single-value conversion declaration for a source type.
    pub fn new(ty: Type) -> Self {
        Self {
            extension: None,
            ty,
            input: None,
            output: None,
            valid_range: None,
            duplicate: false,
        }
    }
    /// Configure adapter-specific conversion settings.
    pub fn with_extension<Next>(self, extension: Next) -> DeclConvert<Next> {
        DeclConvert {
            extension: Some(extension),
            ty: self.ty,
            input: self.input,
            output: self.output,
            valid_range: self.valid_range,
            duplicate: self.duplicate,
        }
    }
    /// Convert one representation into the source value.
    pub fn input(mut self, source: impl Into<DeclConvertSource>) -> Self {
        self.duplicate |= self.input.is_some();
        self.input = Some(source.into());
        self
    }
    /// Convert a source value into its representation.
    pub fn output(mut self, source: impl Into<DeclConvertSource>) -> Self {
        self.duplicate |= self.output.is_some();
        self.output = Some(source.into());
        self
    }
    /// Set the inclusive valid domain of the fixed-width integer representation.
    ///
    /// Checked adapters can reject invalid payloads and reserve excluded values
    /// for absence. Trusted C retains its existing unchecked conversion policy.
    pub fn valid_range(mut self, range: std::ops::RangeInclusive<impl Into<i128>>) -> Self {
        self.valid_range = Some(ScalarRange::new(range));
        self
    }

    /// Resolve one selected direction, including the declared domain.
    pub fn resolve_direction<S: Schema>(
        &self,
        flat: &Flat<S>,
        ty: &Type,
        input: bool,
    ) -> Result<ValueConversion> {
        let source = if input { &self.input } else { &self.output };
        let mut conversion = source
            .as_ref()
            .ok_or(if input {
                "local input conversion has no input source"
            } else {
                "local output conversion has no output source"
            })?
            .resolve(flat, ty, input)?;
        if let Some(range) = self.valid_range {
            range.validate(&conversion.representation)?;
        }
        conversion.valid_range = self.valid_range;
        Ok(conversion)
    }

    /// Reject duplicate or directionally invalid conversion declarations.
    pub fn validate(&self) -> Result<()> {
        if self.duplicate {
            return Err("duplicate conversion direction".into());
        }
        if self.input.is_none() && self.output.is_none() {
            return Err("conversion declaration requires an input or output source".into());
        }
        Ok(())
    }
    /// Captured helper names needed when selecting a source stream.
    pub fn functions(&self) -> Vec<String> {
        [&self.input, &self.output]
            .into_iter()
            .flatten()
            .filter_map(|s| match &s.source {
                ValueSource::Function(f)
                    if s.signature.is_none() && syn::parse_str::<syn::Ident>(f).is_ok() =>
                {
                    Some(f.clone())
                }
                _ => None,
            })
            .collect()
    }
    /// Types explicitly named by trait conversions or local signatures.
    pub fn representation_types(&self) -> Vec<Type> {
        [&self.input, &self.output]
            .into_iter()
            .flatten()
            .flat_map(|s| {
                let mut types: Vec<_> = s.representation.iter().cloned().collect();
                if let Some(signature) = &s.signature {
                    types.extend(signature.inputs.iter().map(|arg| arg.ty.clone()));
                    types.push(signature_return(signature));
                }
                types
            })
            .collect()
    }
}
/// Resolve canonical value conversions into the authoritative Flat type table.
/// Declarations remain borrowed so the adapter can interpret and retain their extension settings.
pub fn prepare_value_conversions<S: Schema, Extension>(
    flat: &mut Flat<S>,
    decls: &[DeclConvert<Extension>],
    read: impl Fn(&S::Type) -> &prebindgen_conversions::ValueConversions,
    write: impl Fn(&mut S::Type) -> &mut prebindgen_conversions::ValueConversions,
) -> Result<()> {
    let mut selected = std::collections::BTreeMap::new();
    for decl in decls {
        decl.validate()?;
        let ty = flat.resolve_type(&decl.ty)?;
        if !matches!(ty, Type::Path(_))
            || Primitive::from_type(&ty).is_some()
            || prebindgen_flat::option_inner(&ty).is_some()
            || prebindgen_flat::sequence_parts(&ty).is_some()
            || matches!(type_key(&ty).as_str(), "String" | "str" | "()")
            || flat.type_info(&ty).is_err()
        {
            return Err(
                "canonical conversions require a named domain type, not a built-in representation"
                    .into(),
            );
        }
        let key = type_key(&ty);
        let pair = selected.entry(key.clone()).or_insert_with(|| {
            flat.type_info(&ty)
                .map(|i| read(&i.metadata).clone())
                .unwrap_or_default()
        });
        for (input, source) in [(true, decl.input.as_ref()), (false, decl.output.as_ref())] {
            if source.is_some() {
                let dest = if input {
                    &mut pair.input
                } else {
                    &mut pair.output
                };
                if dest.is_some() {
                    return Err(format!("duplicate conversion for `{key}`"));
                }
                *dest = Some(decl.resolve_direction(flat, &ty, input)?);
            }
        }
    }
    // Traverse the representation shape as well as its root. `A -> Vec<A>`
    // is just as recursive as `A -> B -> A`, even when no function uses A.
    fn check<S: Schema>(
        flat: &Flat<S>,
        selected: &std::collections::BTreeMap<String, prebindgen_conversions::ValueConversions>,
        ty: &Type,
        input: bool,
        active: &mut Vec<String>,
        read: &impl Fn(&S::Type) -> &prebindgen_conversions::ValueConversions,
    ) -> Result<()> {
        let key = type_key(ty);
        let pair = selected
            .get(&key)
            .cloned()
            .or_else(|| flat.type_info(ty).ok().map(|i| read(&i.metadata).clone()));
        if let Some(conversion) = pair.and_then(|p| if input { p.input } else { p.output }) {
            if active.contains(&key) {
                return Err(format!("recursive canonical conversion `{key}`"));
            }
            active.push(key);
            check(
                flat,
                selected,
                &conversion.representation,
                input,
                active,
                read,
            )?;
            active.pop();
        } else if let Some(inner) = prebindgen_flat::option_inner(ty) {
            check(flat, selected, inner, input, active, read)?;
        } else if let Some((inner, _)) = prebindgen_flat::sequence_parts(ty) {
            check(flat, selected, inner, input, active, read)?;
        } else if !input {
            if let Some(inner) = crate::output_referent(ty) {
                check(flat, selected, inner, input, active, read)?;
            }
        }
        Ok(())
    }
    for key in selected.keys() {
        for input in [true, false] {
            let ty = syn::parse_str(key).map_err(|e| format!("conversion type: {e}"))?;
            check(flat, &selected, &ty, input, &mut Vec::new(), &read)?;
        }
    }
    for (key, pair) in selected {
        let ty = syn::parse_str(&key).map_err(|e| format!("conversion type: {e}"))?;
        *write(&mut flat.type_info_mut(&ty)?.metadata) = pair;
    }
    Ok(())
}

/// Whether a source conversion observes its value through a shared reference.
pub fn conversion_borrows<S: Schema>(flat: &Flat<S>, conversion: &ValueConversion) -> Result<bool> {
    Ok(conversion_function(flat, &conversion.source)?
        .is_some_and(|f| matches!(f.param, Type::Reference(r) if r.mutability.is_none())))
}

/// Whether this operation passes its argument by value.
pub fn conversion_consumes<S: Schema>(flat: &Flat<S>, conversion: &ValueConversion) -> bool {
    conversion_function(flat, &conversion.source)
        .is_ok_and(|helper| helper.is_none_or(|f| !matches!(f.param, Type::Reference(_))))
}

/// Verify a resolved conversion against its source signature and representation.
pub fn validate_conversion<S: Schema>(
    flat: &Flat<S>,
    ty: &Type,
    conversion: &ValueConversion,
    input: bool,
) -> Result<()> {
    if let Some(range) = conversion.valid_range {
        range.validate(&conversion.representation)?;
    }
    let representation = match conversion_function(flat, &conversion.source)? {
        Some(helper) => {
            let result_value = same_type(
                helper.ret,
                if input {
                    ty
                } else {
                    &conversion.representation
                },
            );
            resolve_helper_representation(ty, input, &helper, result_value)?
        }
        None => flat.resolve_type(&conversion.representation)?,
    };
    if !same_type(&representation, &conversion.representation) {
        return Err("conversion representation does not match its helper signature".into());
    }
    Ok(())
}

/// Adapter construction of a locally selected single-value conversion.
///
/// The implementation preserves the declaration's source-type scope around the
/// conversion leaf. This keeps later selectors, projections and representation
/// modifiers scoped to the same source type. The recipe may be incoming or
/// outgoing; the adapter's operation set selects the direction.
pub trait LocalConversion<Recipe, Extension = std::convert::Infallible> {
    /// Construct the complete scoped recipe, with children on structural edges.
    fn local_conversion(declaration: DeclConvert<Extension>) -> Recipe;
}

impl<I: crate::InputOps, O: crate::OutputOps, E> From<DeclConvert<E>> for crate::InputNode<I, O>
where
    I: LocalConversion<crate::InputNode<I, O>, E>,
{
    fn from(declaration: DeclConvert<E>) -> Self {
        I::local_conversion(declaration)
    }
}
impl<I: crate::InputOps, O: crate::OutputOps, E> From<DeclConvert<E>> for crate::OutputNode<I, O>
where
    O: LocalConversion<crate::OutputNode<I, O>, E>,
{
    fn from(declaration: DeclConvert<E>) -> Self {
        O::local_conversion(declaration)
    }
}
