//! Language-owned configuration and source resolution.
use super::*;
use prebindgen_conversions::ValueConversion;
use prebindgen_declarations::{option_inner, result_parts, sequence_parts};
use prebindgen_declarations::{CallbackArgumentOwnership, DeclConvert};
use prebindgen_declarations::{
    InputNode, OutputNode, Projection, ProjectionMode, SequenceDelivery,
};
use prebindgen_declarations::{ResolvedInput, ResolvedOutput};
use prebindgen_flat::{same_type, type_key, Flat, Result};
use std::collections::BTreeMap;
use syn::Type;
/// Function binding choices containing this adapter's conversion trees.
/// A C declaration cannot be registered with JNI:
/// ```compile_fail
/// use prebindgen_jni::package;
/// let _ = package!().fun(prebindgen_c::fun!(send));
/// ```
pub type DeclJniFunction =
    prebindgen_declarations::DeclFunction<JniInputConfig, JniOutputConfig, JniFunctionOptions>;

/// Kotlin-specific function declaration options.
#[derive(Clone, Debug, Default)]
pub struct JniFunctionOptions {
    pub(crate) split_parameters: Vec<String>,
    pub(crate) build_if_present: bool,
}

/// Configure the Kotlin builder for a projected function result.
///
/// For example, if `Summary` expands to a count and a total, a function
/// returning `Box<Option<Summary>>` normally takes `build: (Long?, Double?) -> R`.
/// The following declaration gives it `build: (Long, Double) -> R` and returns
/// `R?`. A present summary with two zero fields still calls the builder.
///
/// ```
/// use prebindgen_jni::{fun, prelude::*};
/// let _ = fun!(boxed_latest).build_if_present();
/// ```
pub trait JniReturnBuilder: Sized {
    /// For an outer Option whose payload projects to multiple values, return
    /// `R?` and invoke the builder only for Some. Its arguments keep the
    /// payload's own nullability. By default the builder also runs for None
    /// with nullable fields. Transparent boxes do not affect this choice.
    fn build_if_present(self) -> Self;
}
impl JniReturnBuilder for DeclJniFunction {
    fn build_if_present(mut self) -> Self {
        self.extension
            .get_or_insert_with(Default::default)
            .build_if_present = true;
        self
    }
}

/// Generate typed Kotlin overloads for an exported function.
///
/// ```
/// use prebindgen_jni::{expand_param, fun, prelude::*};
/// let send = fun!(send)
///     .expand_param("value", expand_param!(Message).variant(fun!(from_text)).variant_self())
///     .split_on_param("value");
/// ```
pub trait JniFunctionOverloads: Sized {
    /// Keep the selector wrapper and add one overload for each alternative of
    /// this Rust parameter. Repeated calls on different parameters generate
    /// the Cartesian product. An optional selector contributes its single-value
    /// alternatives, where a null argument selects absence.
    fn split_on_param(self, parameter: impl AsRef<str>) -> Self;
}
impl JniFunctionOverloads for DeclJniFunction {
    fn split_on_param(mut self, parameter: impl AsRef<str>) -> Self {
        self.extension
            .get_or_insert_with(Default::default)
            .split_parameters
            .push(parameter.as_ref().to_owned());
        self
    }
}

mod configuration;
pub use configuration::*;
mod builders;
pub use builders::*;
mod resolution;
pub use resolution::*;
mod references;
pub(crate) use references::source_items;
#[macro_export]
/// Start a typed input declaration using the production builder API.
macro_rules! expand_param {($($ty:tt)+)=>{$crate::expand_param($crate::__declaration_type(stringify!($($ty)+)))};}
#[macro_export]
/// Start a typed output declaration using the production builder API.
macro_rules! expand_return {($($ty:tt)+)=>{$crate::expand_return($crate::__declaration_type(stringify!($($ty)+)))};}
#[macro_export]
/// Declare named output fields of the source record, or of a selected accessor result.
macro_rules! fields {
    () => {
        $crate::fields(None)
    };
    ($name:ident) => {
        $crate::fields($crate::__declaration_ident(stringify!($name)).expect("function identifier"))
    };
}

/// Declare a callback interface, defaults, or a callback occurrence override.
#[macro_export]
macro_rules! callback {
    ($($ty:tt)+) => { $crate::DeclJniCallback::new($crate::__declaration_type(stringify!($($ty)+))) };
}

#[doc(hidden)]
pub fn __declaration_ident(name: &str) -> Result<syn::Ident> {
    prebindgen_declarations::ident(name)
}

/// Resolve and bind one input with no generator-wide defaults.
pub fn bind_input(
    flat: &mut JniBindings,
    codec: &JniCodec,
    function: &str,
    parameter: &str,
    tree: &JniInputConfig,
    extra: &(),
) -> Result<()> {
    let defaults = JniSourceResolver::new(flat, vec![], vec![], vec![])?;
    let ty = &flat
        .function(function)?
        .params
        .iter()
        .find(|p| p.name == parameter)
        .ok_or("unknown parameter")?
        .ty
        .ty;
    let tree = defaults.resolve_input(flat, codec, ty, tree, extra)?;
    crate::bindings::set_input(
        flat,
        function,
        parameter,
        prebindgen_declarations::compile_input(flat, codec, function, parameter, &tree, extra)?,
    )
}
/// Resolve and bind one output with no generator-wide defaults.
pub fn bind_output(
    flat: &mut JniBindings,
    codec: &JniCodec,
    function: &str,
    tree: &JniOutputConfig,
    extra: &(),
) -> Result<()> {
    let defaults = JniSourceResolver::new(flat, vec![], vec![], vec![])?;
    let tree =
        defaults.resolve_output(flat, codec, &flat.function(function)?.ret.ty, tree, extra)?;
    crate::bindings::set_output(
        flat,
        function,
        prebindgen_declarations::compile_output(flat, codec, function, &tree, extra)?,
    )
}

#[doc(hidden)]
pub fn __declaration_type(text: &str) -> syn::Type {
    prebindgen_declarations::declarations::parse_type(text)
}

/// Configure source-record or enum-variant input fields by name.
#[macro_export]
macro_rules! param_fields {
    () => {
        $crate::param_fields()
    };
}

/// The view of either arm is always a shared reference. Resolution uses
/// the referent's defaults when the ordinary reference compiler peels it.
pub(crate) fn cow_view(ty: &Type) -> Result<Type> {
    let (_, inner) = prebindgen_flat::cow_parts(ty).ok_or("Cow view requires Cow<T>")?;
    Ok(syn::parse_quote!(&#inner))
}
