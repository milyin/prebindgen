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

/// Choose how a Kotlin builder receives an optional Rust return value.
///
/// See [`build_if_present`](Self::build_if_present) for a comparison of the
/// two generated Kotlin signatures and their callers.
pub trait JniReturnBuilder: Sized {
    /// Return Kotlin `null` for Rust `None` and call `build` only for `Some`.
    ///
    /// Use this when the **whole value** is optional and its fields are
    /// required by a Kotlin constructor. The default builder receives nullable
    /// fields so it can also compute a fallback for `None`. Checking for nulls
    /// inside that builder still runs it, including any side effects.
    ///
    /// # One Rust function, two Kotlin signatures
    ///
    /// In the Kotlin coverage example, `storage_get(s: &Storage) -> Option<Payload>`
    /// returns the first stored item. The binding uses `payload_to_struct` to
    /// expose four fields in order, `id: i64`, `seq: i32`, `value: f64` and
    /// `flag: bool`.
    ///
    /// Both exports share this field expansion. [`name`](DeclJniFunction::name)
    /// lets them coexist in one package. If you only need the second behavior,
    /// use `fun!(storage_get).build_if_present()` to keep the name `storageGet`.
    ///
    /// ```
    /// use prebindgen_jni::{expand_return, fields, fun, package, prelude::*};
    ///
    /// let payload = expand_return!(Payload).fields(fields!(payload_to_struct));
    /// let storage = package!("storage")
    ///     .fun(fun!(storage_get))
    ///     .fun(fun!(storage_get).name("storageGetIfPresent").build_if_present());
    /// # use prebindgen_jni::{JniGen, ptr_class};
    /// # let source = syn::parse_file("
    /// #     pub type Storage = String;
    /// #     pub struct Payload { pub id: i64, pub seq: i32, pub value: f64, pub flag: bool }
    /// #     pub fn storage_get(s: &Storage) -> Option<Payload> {}
    /// #     pub fn payload_to_struct(value: &Payload) -> Payload {}
    /// # ")?;
    /// # let builder = JniGen::builder()
    /// #     .items(source.items.into_iter().map(|item| (item, Default::default())))
    /// #     .set_package_prefix("example")
    /// #     .package(package!().class(ptr_class!(Storage)));
    ///
    /// // Add these declarations to the builder configured with your Rust source.
    /// let generated = builder.expand(payload).package(storage).build()?;
    /// # let kotlin = &generated.kotlin["example/storage/Functions.kt"];
    /// # assert!(kotlin.lines().any(|line| line.contains("storageGet(")
    /// #     && line.contains("build: (Long?, Int?, Double?, Boolean?) -> R): R =")));
    /// # assert!(kotlin.lines().any(|line| line.contains("storageGetIfPresent(")
    /// #     && line.contains("build: (Long, Int, Double, Boolean) -> R): R? =")));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// Compare where `?` appears in the generated Kotlin signatures. For
    /// clarity these omit package qualifiers and the defaulted `onError`
    /// parameter.
    ///
    /// ```kotlin
    /// fun <R> storageGet(
    ///     s: Storage,
    ///     build: (Long?, Int?, Double?, Boolean?) -> R
    /// ): R
    ///
    /// fun <R> storageGetIfPresent(
    ///     s: Storage,
    ///     build: (Long, Int, Double, Boolean) -> R
    /// ): R?
    /// ```
    ///
    /// | Rust result | `storageGet` | `storageGetIfPresent` |
    /// | --- | --- | --- |
    /// | `None` | Returns `build(null, null, null, null)` | Returns `null` without calling `build` |
    /// | `Some` with all fields zero or false | Returns `build(0L, 0, 0.0, false)` | Returns `build(0L, 0, 0.0, false)` |
    ///
    /// # Calling from Kotlin
    ///
    /// Use the default to choose a label even when storage is empty. To get
    /// a `Payload?` instead, pass `::Payload` to `storageGetIfPresent`. Its four
    /// arguments match the constructor without any null checks.
    ///
    /// ```kotlin
    /// import io.prebindgen.covertest.collections.Payload
    /// import io.prebindgen.covertest.collections.storagePutSlice
    /// import io.prebindgen.covertest.storage.*
    ///
    /// fun main() = storageNew().use { storage ->
    ///     val label: String = storageGet(storage) { id, _, _, _ ->
    ///         id?.toString() ?: "empty"
    ///     }
    ///     check(label == "empty")
    ///
    ///     val first: Payload? = storageGetIfPresent(storage, build = ::Payload)
    ///     check(first == null)
    ///
    ///     val zero = Payload(0L, 0, 0.0, false)
    ///     storagePutSlice(storage, listOf(zero))
    ///     check(storageGetIfPresent(storage, build = ::Payload) == zero)
    /// }
    /// ```
    ///
    /// # Scope
    ///
    /// * The setting applies to one export. Its successful result must have an
    ///   outer `Option` whose payload produces at least two builder arguments.
    ///   Transparent boxes such as `Box<Option<Summary>>` work the same way.
    /// * Each `Some` calls the builder once. An optional field inside the
    ///   payload keeps its nullable Kotlin type.
    /// * An empty result is a successful read. If the storage handle is closed,
    ///   `storageGetIfPresent` calls `onError: JniErrorHandler<R?>` instead.
    ///   The default handler throws.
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
