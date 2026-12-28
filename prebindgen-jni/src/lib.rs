//! Generate Rust/JNI and Kotlin from exports attached to source functions.
//! Supported declarations include `package!`, `ptr_class!`, `data_class!`, `fun!`,
//! expansion declarations, retained `impl Fn` inputs, `.name()`, source selection,
//! package prefix and native initialization.
//! Declaration processing prepares each export's converters before wrappers are generated.
//! A function's `Result<T, E>` completes through ordinary output conversions for
//! both payloads. The `Ok` payload keeps its normal direct or callback delivery;
//! the `Err` payload supplies a typed Kotlin handler invoked after JNI and locks.
//! `.result_as_value()` instead transports the whole Result as ordinary enum data.
//!
//! # Kotlin naming precedence
//!
//! The builder attaches Kotlin names and placement to [`JniBindings`], the JNI
//! Flat model. Output expansion labels enter the declaration tree and are carried
//! by the prepared conversions. Use the rule for the identifier being emitted.
//!
//! | Concern | Current rule |
//! | --- | --- |
//! | Explicit declaration name | `.name(...)` sets the spelling for that declaration. A function override applies to that export alone and bypasses the member naming hook. For example, `.method(fun!(key_as_str).name("asStr"))` emits `Key.asStr`. A separate `.fun(...)` declaration chooses its own name. Classes with no override normally take the last segment of the declared Rust type. |
//! | Member names in output expansions | Record projections use the source record's field names. Getter labels are local to the expansion occurrence, independent of any Kotlin method name declared elsewhere for the same Rust function. For example, `expand_return!(T).field(fun!(getter).name("label"))` supplies `label` for a generated callback parameter, such as a builder or domain error handler parameter. Unnamed getter outputs use positional labels such as `v0`. |
//! | Contextual prefix stripping | Prefix stripping is opt-in. The default retains the full Rust function name in camel case, so `storage_len` on `Storage` becomes `Storage.storageLen`. To expose `Storage.len`, return `len` from the member hook for the appropriate package and class, or use `.name("len")` on the method declaration. |
//! | Package functions | [`JniGenBuilder::set_fun_name_mangle`] receives the qualified package and camel-cased Rust name for `.fun(...)`. |
//! | Classes | [`JniGenBuilder::set_ptr_class_name_mangle`], [`JniGenBuilder::set_data_class_name_mangle`] and [`JniGenBuilder::set_enum_name_mangle`] receive the qualified package and short Rust type name. The enum hook includes payload enums. |
//! | Contracts | [`JniGenBuilder::set_interface_name_mangle`] receives the qualified package and final class name for `.interface()`. The default appends `Api`. A literal `.interface_name(...)` takes precedence. |
//! | Members | [`JniGenBuilder::set_method_name_mangle`] receives the qualified package, final class name and camel-cased Rust name for instance methods and companion factories. |
//! | Native object | [`JniGenBuilder::set_harness_name_mangle`] receives `JNINative`. JNI symbols escape the chosen name. Internal call and drop names retain their source identities. |
//! | Package resolution | [`JniGenBuilder::set_package_prefix`] sets the root. [`package!`] with no argument uses that root, while `package!("model")` appends `.model`. Package and class declarations determine placement before the member hook runs. The resolved package qualifies the chosen short name. |
//!
//! Hooks return short names. Register them before or after the packages. Each
//! explicit `.name(...)` bypasses the corresponding hook. Use deterministic
//! mappings so that reordering declarations preserves the same names.
//! Preparation and emission validate Kotlin names and reject conflicting
//! declarations, including duplicate named output parameters.
#![warn(missing_docs)]

use prebindgen_conversions::{Conversion, OutputConversion, WireKind};
use prebindgen_flat::{type_key, Flat, Result};

pub use prebindgen_declarations::{
    convert, from, into, sig, try_from, try_into, DeclConvert, DeclConvertSource, Projection,
    ProjectionMode,
};
mod bindings;
mod bulk;
mod interfaces;
mod metadata;
mod naming;
#[cfg(test)]
mod naming_tests;
pub use metadata::{JniBinding, JniFunction, JniModule, JniPlacement, JniSchema, JniType};
mod data;
mod enums;
#[cfg(test)]
mod preparation_tests;
mod sealed;
mod selected;
pub use sealed::DeclJniSealedClass;
#[cfg(test)]
mod payload_tests;
pub use enums::{DeclJniEnumClass, JniEnum};
mod callback;
mod callback_rows;
#[cfg(test)]
mod callback_tests;
mod cleanup;
mod optional;
mod sequence;
mod sequence_callback;
mod typed_rows;
pub use callback::JniCallback;
pub use optional::JniNiche;
mod group;
mod primitive_array;
mod returns;
mod scalar;
pub use data::{DeclJniClass, DeclJniDataClass, JniField};
pub use group::{
    JniInputWireAnnotation, JniInputWireBranch, JniInputWireChain, JniInputWireContainer,
    JniOutputWireAnnotation, JniOutputWireBranch, JniOutputWireChain, JniOutputWireContainer,
    JniPresence,
};
use prebindgen_conversions::boxed::BoxedWire;
use prebindgen_conversions::value::Value;
use prebindgen_flat::Primitive;
pub use primitive_array::JniArrayKind;
mod wire;
use prebindgen_conversions::Access;
use prebindgen_declarations::{
    Alternatives, Codec, Condition, Direction, GroupKind, InputLeaf, InputOptional,
    OptionalEncoding, OutputLeaf, OutputOptional, Presence, Representation, SequenceInputRequest,
    SequenceOutputRequest, SourceError, SourceErrorPlan, ValueAccess,
};
pub use wire::{JniArgument, JniWire};
mod emission;
mod errors;
pub use errors::{bind_error_output, bind_export_error_output};
pub use result_output::JniDomainError;
mod handles;
mod names;
mod parameter_names;
mod result_output;
pub use emission::JniContext;
/// Prepared input tree exposed by input converters.
///
/// Input and output trees cannot be swapped:
/// ```compile_fail
/// use prebindgen_jni::{JniInputWireNode, JniOutputWireNode};
/// fn accept_input(_: JniInputWireNode) {}
/// let output: JniOutputWireNode = prebindgen_conversions::WireNode::Leaf(vec![]);
/// accept_input(output);
/// ```
pub type JniInputWireNode = prebindgen_conversions::WireNode<
    JniWire,
    JniInputWireChain,
    JniInputWireBranch,
    JniInputWireAnnotation,
    JniInputWireContainer,
>;
type JniInputPlan<WireType> = prebindgen_conversions::InputPlan<
    WireType,
    JniContext,
    JniInputWireChain,
    JniInputWireBranch,
    JniInputWireAnnotation,
    JniInputWireContainer,
>;
/// Prepared output tree exposed by output converters.
pub type JniOutputWireNode = prebindgen_conversions::WireNode<
    JniWire,
    JniOutputWireChain,
    JniOutputWireBranch,
    JniOutputWireAnnotation,
    JniOutputWireContainer,
>;
type JniOutputPlan<WireType> = prebindgen_conversions::OutputPlan<
    WireType,
    JniContext,
    JniOutputWireChain,
    JniOutputWireBranch,
    JniOutputWireAnnotation,
    JniOutputWireContainer,
>;
type JniWireNode<Chain, Branch, Annotation, Container> =
    prebindgen_conversions::WireNode<JniWire, Chain, Branch, Annotation, Container>;
mod converters;
pub use converters::{JniInputConverter, JniOutputConverter};
mod kotlin;
pub use kotlin::{
    JniReturnDelivery, KotlinBinding, KotlinContext, KotlinHandleInput, KotlinInput,
    KotlinInputConversion, KotlinOutput, KotlinOutputConversion, KotlinReturnContext,
};
/// Flat source model with JNI conversion data for wrapper emission.
///
/// Defaults retain [`JniInputConverter`] and [`JniOutputConverter`] containers. Their `new`
/// constructors accept independent implementations of the same conversion
/// contracts, including per-function overrides in [`JniGenBuilder::on_configure`] callbacks.
/// `Flat<JniSchema<MyInput, MyOutput>>` selects concrete export argument/result converters;
/// JNI declaration metadata and wire representations remain adapter-specific.
///
/// Use [`JniCodec`] when binding conversions. Rust rejects a C codec because its
/// wire type belongs to a different adapter:
/// ```compile_fail
/// use prebindgen_jni::{JniBindings,JniInput};
/// use prebindgen_jni::bind_input;
/// fn wrong(flat: &mut JniBindings) {
///     bind_input(flat, &prebindgen_c::CCodec::raw(), "echo", "x", &JniInput::Leaf(prebindgen_jni::JniInputLeafOp::Value), &()).unwrap();
/// }
/// ```
/// A completed JNI model also cannot be passed to the C generator:
/// ```compile_fail
/// fn wrong(flat: prebindgen_jni::JniBindings) {
///     prebindgen_c::Cbindgen::new(flat);
/// }
/// ```
pub type JniBindings<InConverter = JniInputConverter, OutConverter = JniOutputConverter> =
    Flat<JniSchema<InConverter, OutConverter>>;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use std::collections::{BTreeMap, BTreeSet};

/// A Kotlin owning handle class for one nonzero-sized source type.
///
/// Generated code requires `Send` because the handle can be closed on any JVM
/// thread. Explicit owning output copies also require `Clone`. Inputs may own,
/// share or exclusively borrow the source value. Borrowed opaque outputs require
/// an explicit owning-copy projection or a field expansion.
#[derive(Clone)]
pub struct DeclJniPtrClass {
    pub(crate) interfaces: interfaces::Declaration,
    /// Source type, resolved against the selected flat model.
    pub ty: syn::Type,
    /// Literal Kotlin class name; absent means the last segment of the source type.
    pub name: Option<String>,
    /// Release abandoned native allocations with a JVM Cleaner; disabled by default.
    pub gc_managed: bool,
    pub(crate) members: Vec<(members::Kind, DeclJniFunction)>,
}
impl DeclJniPtrClass {
    /// Declare a handle class with a name derived from the source type.
    ///
    /// `ty` is the source type the class owns, as written in the source crate.
    pub fn new(ty: syn::Type) -> Self {
        Self {
            interfaces: Default::default(),
            ty,
            name: None,
            gc_managed: false,
            members: Vec::new(),
        }
    }
    /// Release this class's abandoned native handles with `java.lang.ref.Cleaner`.
    ///
    /// Explicit `close()` still releases immediately. `take()` and consuming
    /// native calls cancel cleanup on the old wrapper because ownership moved.
    /// Cleanup is asynchronous and is not guaranteed before JVM exit; use
    /// `close()` when timely release matters. Requires a JVM/runtime providing
    /// `java.lang.ref.Cleaner` (Java 9 or newer).
    ///
    /// This opt-in adds an atomic release state and Cleaner registration per
    /// wrapper. Borrowed calls retain the existing raw pointer reads and locks;
    /// classes without this option do not register cleanup actions.
    /// Callback-return constructors must move these handles: borrowed constructor
    /// inputs cannot keep their Kotlin owner alive after the callback returns.
    pub fn gc_managed(mut self) -> Self {
        self.gc_managed = true;
        self
    }
    /// Override the Kotlin short class name with `name`, validated during build.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
    /// Expose a Rust function as an instance method. The first argument of this
    /// class's source type (owned, shared or mutable) is supplied by Kotlin's `this`.
    pub fn method(mut self, function: DeclJniFunction) -> Self {
        self.members.push((members::Kind::Method, function));
        self
    }
    /// Expose a function returning this source type or `Result<Self, E>` as a
    /// factory on the Kotlin class's companion object.
    pub fn constructor(mut self, function: DeclJniFunction) -> Self {
        self.members.push((members::Kind::Companion, function));
        self
    }
}
mod constants;
pub use constants::DeclJniConstant;

/// A Kotlin package containing classes, functions and lazy values.
///
/// Its name is relative to [`JniGenBuilder::set_package_prefix`].
#[derive(Clone, Default)]
pub struct DeclJniPackage {
    /// Relative dotted package name; empty means the root package prefix.
    pub name: String,
    /// Handle and data classes to emit in this package.
    pub classes: Vec<DeclJniClass>,
    /// Source functions to export as top-level Kotlin functions.
    pub functions: Vec<DeclJniFunction>,
    /// Top-level Kotlin properties evaluated on first access.
    pub constants: Vec<DeclJniConstant>,
}
impl DeclJniPackage {
    /// Create an empty package relative to the configured root prefix.
    ///
    /// `name` is a dotted package name relative to that prefix, or empty for the
    /// prefix itself.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Default::default()
        }
    }
    /// Add a handle or data class. Duplicate source types or names fail during build.
    pub fn class(mut self, class: impl Into<DeclJniClass>) -> Self {
        self.classes.push(class.into());
        self
    }
    /// Add a lazy Kotlin property with a single non-handle value type.
    pub fn constant(mut self, constant: DeclJniConstant) -> Self {
        self.constants.push(constant);
        self
    }
    /// Add a top-level Kotlin function with optional occurrence overrides.
    ///
    /// Names default to camel case; [`DeclJniFunction::name`] overrides that spelling.
    pub fn fun(mut self, f: DeclJniFunction) -> Self {
        self.functions.push(f);
        self
    }
}
#[macro_export]
/// Declare a handle class from Rust type syntax, without requiring that type in scope.
///
/// Returns [`DeclJniPtrClass`]. Invalid type syntax panics. See [`JniGen`] for an example.
macro_rules! ptr_class {($($ty:tt)+)=>{$crate::DeclJniPtrClass::new($crate::__type(stringify!($($ty)+)))};}
#[macro_export]
/// Create a [`DeclJniPackage`] at the root prefix (`package!()`) or a relative
/// dotted package (`package!("example.api")`).
macro_rules! package {
    () => {
        $crate::DeclJniPackage::new("")
    };
    ($name:expr) => {
        $crate::DeclJniPackage::new($name)
    };
}
#[doc(hidden)]
pub fn __type(s: &str) -> syn::Type {
    syn::parse_str(s).expect("type syntax")
}

/// Generated Rust/JNI bindings and their Kotlin source files.
///
/// Start with [`Self::builder`]. Source capture, expansion declarations and package
/// placement are resolved before wrapper emission. Data classes map supported
/// record fields to Kotlin properties, including owning handle members in returns.
/// Handle classes own native allocations.
/// Selectors keep all alternatives in one native signature. Multiple outputs
/// use a Kotlin builder callback. See [`expand_return!`] for a worked example
/// of required and optional results.
///
/// ```
/// use prebindgen_jni::{JniInput, JniOutput, JniGen, package, ptr_class, fun};
/// let source = syn::parse_file(r#"
///     pub struct Counter { pub value: i64 }
///     pub fn new_counter(value: i64) -> Counter { Counter { value } }
/// "#)?;
/// let generated = JniGen::builder()
///     .items(source.items.into_iter().map(|item| (item, Default::default())))
///     .set_package_prefix("org.example")
///     .package(package!()
///         .class(ptr_class!(Counter))
///         .fun(fun!(new_counter)))
///     .build()?;
/// assert!(generated.kotlin.contains_key("org/example/Counter.kt"));
/// assert!(generated.kotlin["org/example/Functions.kt"].contains("newCounter"));
/// syn::parse_file(&generated.rust)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// In `build.rs`, replace `.items(...)` with `.source(flat_crate::PREBINDGEN_OUT_DIR)`,
/// then write both outputs. Add the source crate as both a build dependency and
/// a normal dependency. Include the Rust file in a binding crate depending on
/// `prebindgen-runtime`, `prebindgen-jni-runtime` and `konst` (used by captured
/// source feature guards). Compile all generated Kotlin
/// files together. Calls must go through those wrappers: their locks, consumed
/// state and ownership acknowledgement are part of the native safety contract.
pub struct JniGen {
    /// Formatted native Rust source, including conversion code and flat-model guards.
    pub rust: String,
    /// Kotlin sources keyed by package-relative paths such as `org/example/Counter.kt`.
    pub kotlin: BTreeMap<String, String>,
}
impl JniGen {
    /// Start configuring sources, declarations and output placement.
    pub fn builder() -> JniGenBuilder {
        JniGenBuilder::default()
    }
}
type ConfigureHook = Box<dyn FnOnce(&mut JniBindings) -> Result<()>>;
/// Collect declarations before resolving a JNI/Kotlin binding.
///
/// Supply capture directories ([`Self::source`], [`Self::source_named`]), [`Self::items`] or [`Self::flat`], plus
/// a nonempty package prefix. Type-wide expansions are order-independent. Custom
/// configuration callbacks run in registration order before declarations fill slots.
#[derive(Default)]
pub struct JniGenBuilder {
    configure_hooks: Vec<ConfigureHook>,
    naming: naming::Naming,
    flat: Option<JniBindings>,
    sources: prebindgen::Sources,
    items: Option<Vec<(syn::Item, prebindgen::SourceLocation)>>,
    conversions: Vec<prebindgen_declarations::DeclConvert>,
    inputs: Vec<crate::JniInputConfig>,
    outputs: Vec<crate::JniOutputConfig>,
    error_mappers: Vec<(syn::Type, String)>,
    prefix: String,
    init: String,
    packages: Vec<DeclJniPackage>,
    error_classes: Vec<(syn::Type, String)>,
    bulk_collection_outputs: Option<bool>,
}
impl JniGenBuilder {
    /// Create an empty builder; equivalent to [`JniGen::builder`].
    pub fn new() -> Self {
        Self::default()
    }
    /// Use bulk transport by default for materialized collection outputs.
    ///
    /// Enabled by default for Rust-to-Kotlin collections, including callback
    /// arguments. Direct byte buffers retain their existing representation.
    /// Explicit ordinary collection expansions and callback/fold delivery bypass
    /// this default; nested automatic collections inherit an ordinary choice.
    /// Set `false` to keep collection outputs ordinary by default. This setting
    /// leaves automatic record list input packing and explicit `.bulk()` intact.
    pub fn set_bulk_collection_outputs(mut self, enabled: bool) -> Self {
        self.bulk_collection_outputs = Some(enabled);
        self
    }
    /// Register a callback to adjust Flat while [`Self::configure`] applies declarations.
    ///
    /// `f` receives the model and may attach converters to it.
    ///
    /// Use this to attach converters with [`crate::bind_input`] and
    /// [`crate::bind_output`], using [`JniCodec`]. Callbacks run in
    /// registration order; errors stop generation. Source selection and registration
    /// of module settings, class declarations, function placement and `error_class`
    /// policies have already happened. Callbacks run before class completion, error
    /// preparation and converter filling; their placement edits are revalidated.
    /// References introduced here must already exist in the selected source model.
    /// These edits apply after function declarations are attached. To let a later
    /// declaration replace a native converter, bind it before passing Flat to the builder.
    ///
    /// Class and function packages are fully qualified at registration. Changing
    /// `flat.metadata.package` changes native infrastructure and the fallback error
    /// handler package; it does not relocate already declared classes or functions.
    ///
    /// ```
    /// use prebindgen_jni::{JniInputConfig, JniOutputConfig, JniBindings, JniGen, JniCodec, fun, package};
    /// use prebindgen_jni::{bind_input,bind_output};
    /// let source = syn::parse_file("pub fn echo(x: i64) -> i64 { x }")?;
    /// let mut flat = JniBindings::parse(
    ///     source.items.into_iter().map(|item| (item, Default::default())),
    /// )?;
    /// let generated = JniGen::builder().flat(flat)
    ///     .set_package_prefix("example")
    ///     .on_configure(|flat| {
    ///         bind_input(flat, &JniCodec::raw(), "echo", "x", &JniInputConfig::Leaf(prebindgen_jni::JniInputLeafOp::Value), &())?;
    ///         bind_output(flat, &JniCodec::raw(), "echo", &JniOutputConfig::Leaf(prebindgen_jni::JniOutputLeafOp::Value), &())
    ///     })
    ///     .package(package!().fun(fun!(echo)))
    ///     .build()?;
    /// syn::parse_file(&generated.rust)?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn on_configure(
        mut self,
        f: impl FnOnce(&mut JniBindings) -> Result<()> + 'static,
    ) -> Self {
        self.configure_hooks.push(Box::new(f));
        self
    }
    /// Append captured items, each paired with its source location.
    ///
    /// `items` usually comes from `prebindgen::Source::items_all`.
    ///
    /// Calls accumulate items. Only declared functions, expansion helpers and required
    /// types are selected for validation (see [`Flat::parse_selected`]).
    /// Mutually exclusive with capture directories and flat input.
    pub fn items(
        mut self,
        items: impl IntoIterator<Item = (syn::Item, prebindgen::SourceLocation)>,
    ) -> Self {
        self.items.get_or_insert_with(Vec::new).extend(items);
        self
    }
    /// Append a capture directory (the crate's `PREBINDGEN_OUT_DIR`).
    ///
    /// Repeated calls accumulate instead of replacing the previous path.
    /// Each dependency needs a unique Rust name. Selected declarations must
    /// be unambiguous across captures (see [`Flat::parse_selected`]).
    /// Capture directories cannot be combined with [`Self::items`] or [`Self::flat`].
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
    pub fn expand(self, decl: impl Into<crate::DeclJniExpand>) -> Self {
        use crate::DeclJniExpand;
        match decl.into() {
            DeclJniExpand::Param(decl) => self.input(decl),
            DeclJniExpand::Return(decl) => self.output(decl),
            DeclJniExpand::Error(decl) => self.error_mapper(decl.ty, decl.mapper),
        }
    }
    /// Register a type-wide explicit input tree, or a convertible input builder.
    ///
    /// Per-function overrides replace defaults. Duplicate declarations for the same
    /// type and direction are rejected during build.
    pub fn input(mut self, tree: impl Into<crate::JniInputConfig>) -> Self {
        self.inputs.push(tree.into());
        self
    }
    /// Register a type-wide direct output conversion tree.
    pub fn output(mut self, tree: impl Into<crate::JniOutputConfig>) -> Self {
        self.outputs.push(tree.into());
        self
    }
    /// Select a default source error-message mapper for Result returns using `ty`.
    /// The helper takes exactly E or &E and returns String. A function's
    /// `on_error(...)` overrides this default. Duplicate resolved types are rejected.
    pub fn error_mapper(
        mut self,
        ty: syn::Type,
        mapper: impl Into<crate::DeclJniFunction>,
    ) -> Self {
        self.error_mappers.push((ty, mapper.into().source_name()));
        self
    }

    /// Supply an already parsed model with input and output conversion slots.
    ///
    /// Bound functions still need a Kotlin package declaration. Mutually
    /// exclusive with source and item input.
    pub fn flat(mut self, flat: JniBindings) -> Self {
        self.flat = Some(flat);
        self
    }
    /// Set the required nonempty root Kotlin package, such as `org.example.bindings`.
    ///
    /// All package declarations are relative to this prefix. The last setting wins.
    pub fn set_package_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = prefix.into();
        self
    }
    /// Set Kotlin statements for the generated native object's initialization.
    ///
    /// Typically loads the native library, e.g. `System.loadLibrary("bindings")`.
    /// The text is emitted verbatim and checked by the Kotlin compiler.
    pub fn set_jni_native_init(mut self, init: impl Into<String>) -> Self {
        self.init = init.into();
        self
    }
    /// Supply an optional throwing default for the Kotlin domain-error callback.
    ///
    /// `class` is a fully qualified dotted JVM binary name; use `$` between
    /// nested classes (for example `example.Errors$Rejected`). The class must exist at
    /// Kotlin compile time, extend Throwable, and provide a public String constructor.
    /// Result-returning functions also require `error_mapper` or
    /// `DeclJniFunction::on_error` to select their message mapper. Kotlin invokes this
    /// default after JNI and handle locks finish; callers can replace `onError`
    /// with a recovering callback. Without this setting `onError` is required.
    /// Binding failures use the separate `onBindingError` callback.
    /// Duplicate registrations for the same resolved source type are rejected.
    pub fn error_class(mut self, ty: syn::Type, class: impl Into<String>) -> Self {
        self.error_classes.push((ty, class.into()));
        self
    }
    /// Append a package's class and function declarations.
    ///
    /// Multiple declarations may share a package, but their exported names must be unique.
    pub fn package(mut self, package: DeclJniPackage) -> Self {
        self.packages.push(package);
        self
    }
    /// Select source items and attach declarations to a self-contained Flat model.
    ///
    /// Canonical type names and value-conversion declarations are normalized here.
    /// Class properties, enum mappings and call recipes are resolved by [`resolve`];
    /// converters are built by [`compile`]. This model is not ready for emission.
    pub fn configure(mut self) -> Result<JniBindings> {
        for package in &self.packages {
            let namespace = if package.name.is_empty() {
                self.prefix.clone()
            } else {
                format!("{}.{}", self.prefix, package.name)
            };
            for class in &package.classes {
                if let DeclJniClass::Callback(declaration) = class {
                    let mut declaration = declaration.clone();
                    declaration.namespace = Some(namespace.clone());
                    self.inputs.push(declaration.into());
                }
            }
        }
        let functions = self.packages.iter().flat_map(|p| {
            p.functions.iter().chain(
                p.classes
                    .iter()
                    .flat_map(|c| c.members().iter().map(|(_, f)| f)),
            )
        });
        let mut references = crate::declarations::source_items(
            &self.inputs,
            &self.outputs,
            &self.error_mappers,
            functions.clone(),
        );
        references
            .names
            .extend(self.conversions.iter().flat_map(|c| c.functions()));
        let constants = self.packages.iter().flat_map(|p| &p.constants);
        references.names.extend(
            constants
                .clone()
                .filter_map(DeclJniConstant::source_function),
        );
        let source_constants = constants
            .clone()
            .filter_map(DeclJniConstant::source_constant)
            .collect::<Vec<_>>();
        let types: Vec<_> = self
            .packages
            .iter()
            .flat_map(|p| p.classes.iter().map(|c| c.ty().clone()))
            .chain(
                self.conversions
                    .iter()
                    .flat_map(|c| std::iter::once(c.ty.clone()).chain(c.representation_types())),
            )
            .chain(functions.flat_map(DeclJniFunction::signature_types))
            .chain(references.getter_types())
            .chain(constants.filter_map(DeclJniConstant::explicit_type))
            .chain(self.error_classes.iter().map(|(ty, _)| ty.clone()))
            .chain(self.error_mappers.iter().map(|(ty, _)| ty.clone()))
            .collect();
        let select = |items: Vec<_>, module| -> Result<_> {
            let callbacks = callback::source_parameters(&items);
            let flat = Flat::parse_selected_with_constants(
                items,
                &references.names,
                &types,
                &source_constants,
            )?;
            Ok((flat, callbacks, module))
        };
        let (mut flat, mut callback_sources, source_module) =
            match (self.flat, self.items, self.sources.is_empty()) {
                (Some(flat), None, true) => (flat, Vec::new(), None),
                (None, Some(items), true) => select(items, None)?,
                (None, None, false) => {
                    let sources = self.sources.load(None)?;
                    // Only one directory gives binding-local expressions an implicit module.
                    let module = match sources.as_slice() {
                        [source] => Some(source.crate_ident()?.into()),
                        _ => None,
                    };
                    select(
                        sources
                            .iter()
                            .flat_map(prebindgen::Source::items_all)
                            .collect(),
                        module,
                    )?
                }
                _ => {
                    return Err(
                        "choose one input: capture directories, an item stream or a flat model"
                            .into(),
                    )
                }
            };
        references.prepare_getters(&mut flat)?;
        validate_package(&self.prefix)?;
        flat.metadata = JniModule {
            package: self.prefix,
            harness: self.naming.take_harness(),
            native_init: self.init,
            bulk_collection_outputs: self.bulk_collection_outputs.unwrap_or(true),
            constant_getters: flat.metadata.constant_getters,
        };
        let mut order = 0;
        let mut constant_names = names::Names::default();
        let mut class_types = BTreeSet::new();
        let mut callback_types = vec![];
        for p in self.packages {
            let pkg = if p.name.is_empty() {
                flat.metadata.package.clone()
            } else {
                format!("{}.{}", flat.metadata.package, p.name)
            };
            validate_package(&pkg)?;
            for c in p.classes {
                if let DeclJniClass::Callback(declaration) = c {
                    callback_types.push((declaration.ty, declaration.foreign));
                    continue;
                }
                let ty = flat.resolve_type(c.ty())?;
                if matches!(&c,DeclJniClass::Sealed(d) if d.name.is_none())
                    && matches!(&ty,syn::Type::Path(p) if p.path.segments.iter().any(|s|!matches!(s.arguments,syn::PathArguments::None)))
                {
                    return Err(
                        "generic sealed_class declarations require an explicit .name(...)".into(),
                    );
                }
                let (declared_class, name) = self.naming.class(&pkg, &c)?;
                validate_class_name(&name)?;
                if !class_types.insert(type_key(&ty)) {
                    return Err("duplicate class for source type".into());
                }
                let (representation, members, interfaces) = match c {
                    DeclJniClass::Ptr(c) => (
                        ClassRepresentation::Handle {
                            gc_managed: c.gc_managed,
                        },
                        c.members,
                        c.interfaces,
                    ),
                    DeclJniClass::Data(c) => {
                        (ClassRepresentation::ConfiguredData, c.members, c.interfaces)
                    }
                    DeclJniClass::Enum(c) => (
                        ClassRepresentation::ConfiguredEnum {
                            variant_names: c.variant_names,
                        },
                        Vec::new(),
                        c.interfaces,
                    ),
                    DeclJniClass::Sealed(c) => (
                        ClassRepresentation::ConfiguredSealed {
                            variant_names: c.variant_names,
                        },
                        Vec::new(),
                        c.interfaces,
                    ),
                    DeclJniClass::Callback(_) => unreachable!(),
                };
                let class = Class {
                    interfaces: interfaces.resolve(&pkg, &name, &self.naming)?,
                    pkg: pkg.clone(),
                    name,
                    representation,
                };
                for (kind, mut f) in members {
                    let rust_name = f.prepare_callable(&mut flat)?;
                    let placement = |owner: String| match kind {
                        members::Kind::Method => JniPlacement::Method(owner),
                        members::Kind::Companion => JniPlacement::Companion(owner),
                    };
                    let metadata = self.naming.function(
                        &pkg,
                        placement(class.name.clone()),
                        placement(declared_class.clone()),
                        &rust_name,
                        f.foreign.as_deref(),
                        order,
                    );
                    bindings::install(&mut flat, f, Some(metadata))?;
                    order += 1;
                }
                flat.type_metadata_mut(&ty)?.class = Some(std::rc::Rc::new(class));
            }
            for mut f in p.functions {
                let rust_name = f.prepare_callable(&mut flat)?;
                let metadata = self.naming.function(
                    &pkg,
                    JniPlacement::Package,
                    JniPlacement::Package,
                    &rust_name,
                    f.foreign.as_deref(),
                    order,
                );
                validate_name(&metadata.name)?;
                bindings::install(&mut flat, f, Some(metadata))?;
                order += 1;
            }
            for constant in p.constants {
                constant.install(
                    &mut flat,
                    &mut constant_names,
                    source_module.as_ref(),
                    &pkg,
                    order,
                )?;
                order += 1;
            }
        }
        for (ty, class) in self.error_classes {
            let mut parts = class.split('$');
            validate_package(parts.next().unwrap())?;
            for nested in parts {
                validate_name(nested)?;
            }
            let ty = flat.resolve_type(&ty)?;
            if flat
                .type_metadata_mut(&ty)?
                .error_class
                .replace(class)
                .is_some()
            {
                return Err("duplicate exception class for source error type".into());
            }
        }
        for hook in self.configure_hooks {
            hook(&mut flat)?;
        }
        callback_sources.extend(
            flat.functions
                .values()
                .flat_map(|function| &function.params)
                .filter(|parameter| matches!(&parameter.ty.ty, syn::Type::ImplTrait(_)))
                .map(|parameter| parameter.ty.ty.clone()),
        );
        validate_package(&flat.metadata.package)?;
        validate_declaration_names(&flat)?;
        prebindgen_declarations::prepare_value_conversions(
            &mut flat,
            &self.conversions,
            |t| &t.conversion,
            |t| &mut t.conversion,
        )?;
        crate::JniSourceResolver::new(&mut flat, self.inputs, self.outputs, self.error_mappers)?;
        for (ty, name) in callback_types {
            let ty = flat.resolve_parameter_type(&ty)?;
            let ty = prebindgen_declarations::callback::input_type(&flat, &ty)?;
            callback::validate_source_occurrence(&flat, &ty, name.as_deref(), &callback_sources)?;
            flat.type_metadata_mut(&ty)?.callback =
                Some(prebindgen_conversions::BindingState::Configured(()));
        }

        for source in flat.functions.values_mut() {
            for binding in &mut source.metadata {
                if binding.metadata.callback_return
                    && matches!(
                        binding.state,
                        prebindgen_declarations::BindingState::Configured(_)
                    )
                {
                    binding.metadata.order += order;
                }
            }
        }
        bindings::canonicalize_names(&mut flat)?;
        validate_declaration_names(&flat)?;
        Ok(flat)
    }
    /// Apply declarations, then resolve and compile every export using only Flat.
    pub fn prepare(self) -> Result<JniBindings> {
        prepare(self.configure()?)
    }
    /// Prepare a complete Flat model, then emit its Rust/JNI and Kotlin bindings.
    pub fn build(self) -> Result<JniGen> {
        generate(&self.prepare()?)
    }
}
/// A foreign class representation, independent of its Rust definition kind.
#[derive(Clone, Debug)]
pub(crate) enum ClassRepresentation {
    Handle {
        gc_managed: bool,
    },
    /// A data-class declaration whose properties have not been resolved.
    ConfiguredData,
    /// Resolved properties live on the source record's fields.
    Data {
        has_handles: bool,
    },
    ConfiguredEnum {
        variant_names: Vec<(String, String)>,
    },
    Enum(std::rc::Rc<JniEnum>),
    /// A sealed-class declaration whose variants/properties await resolution.
    ConfiguredSealed {
        variant_names: Vec<(String, String)>,
    },
    /// Resolved properties live on the source enum's variant fields.
    Sealed {
        variant_names: Vec<(String, String)>,
        has_handles: bool,
    },
}
#[derive(Clone, Debug)]
pub(crate) struct Class {
    interfaces: interfaces::Interfaces,
    pkg: String,
    name: String,
    representation: ClassRepresentation,
}
impl Class {
    fn gc_managed(&self) -> bool {
        matches!(
            self.representation,
            ClassRepresentation::Handle { gc_managed: true }
        )
    }
    fn has_handles(&self) -> bool {
        matches!(
            self.representation,
            ClassRepresentation::Data { has_handles: true }
                | ClassRepresentation::Sealed {
                    has_handles: true,
                    ..
                }
        )
    }
    fn foreign_names(&self) -> impl Iterator<Item = String> + '_ {
        std::iter::once(self.fqn()).chain(
            self.interfaces
                .generated
                .iter()
                .map(|name| format!("{}.{name}", self.pkg)),
        )
    }
    fn fqn(&self) -> String {
        format!("{}.{}", self.pkg, self.name)
    }
}
/// Validate the declarations currently held by Flat, including configuration edits.
fn validate_declaration_names(flat: &JniBindings) -> Result<()> {
    validate_harness(flat)?;
    let mut names = BTreeSet::new();
    let member_classes = members::class_types(flat);
    for ty in flat.types.values() {
        if let Some(class) = &ty.metadata.class {
            validate_package(&class.pkg)?;
            validate_name(&class.name)?;
            for name in class.foreign_names() {
                if !names.insert(name.clone()) {
                    return Err(format!("duplicate foreign name `{name}`"));
                }
            }
        }
    }
    let mut member_names = BTreeSet::new();
    for function in flat.functions.values() {
        for binding in &function.metadata {
            let m = &binding.metadata;
            validate_package(&m.package)?;
            validate_name(&m.name)?;
            if let Some(class) = m.placement.class() {
                let &(ty, _) = member_classes
                    .get(&(m.package.as_str(), class))
                    .ok_or_else(|| {
                        format!(
                            "missing pointer or data class for member `{}.{class}.{}`",
                            m.package, m.name
                        )
                    })?;
                match m.placement {
                    JniPlacement::Method(_) => {
                        members::receiver(ty, function.params.iter().map(|p| &p.ty.ty), &m.name)?;
                    }
                    JniPlacement::Companion(_) => {
                        let ret = prebindgen_flat::result_parts(&function.ret.ty)
                            .map_or(&function.ret.ty, |(ok, _)| ok);
                        if !prebindgen_flat::same_type(ty, ret) {
                            return Err(format!("constructor `{}` must return its owning class type or Result of that type", m.name));
                        }
                    }
                    JniPlacement::Package => unreachable!(),
                }
                if !member_names.insert((&m.package, &m.placement, &m.name)) {
                    return Err(format!(
                        "duplicate foreign member name `{}.{class}.{}`",
                        m.package, m.name
                    ));
                }
            } else if !names.insert(format!("{}.{}", m.package, m.name)) {
                return Err("duplicate foreign function name".into());
            }
        }
    }
    Ok(())
}
fn validate_harness<I, O>(flat: &JniBindings<I, O>) -> Result<()> {
    if flat.metadata.harness != naming::DEFAULT_HARNESS {
        validate_class_name(&flat.metadata.harness)?;
    }
    let name = flat.metadata.harness_fqn();
    if declared_name_exists(flat, &name) {
        return Err(format!("duplicate foreign name `{name}` for JNI harness"));
    }
    Ok(())
}
/// Check a prospective generated declaration against the harness, classes and functions.
fn foreign_name_exists(flat: &JniBindings, name: &str) -> bool {
    name == flat.metadata.harness_fqn() || declared_name_exists(flat, name)
}
fn declared_name_exists<I, O>(flat: &JniBindings<I, O>, name: &str) -> bool {
    flat.types.values().any(|t| {
        t.metadata
            .class
            .as_ref()
            .is_some_and(|c| c.foreign_names().any(|n| n == name))
    }) || flat.functions.values().any(|f| {
        f.metadata.iter().any(|binding| {
            binding.metadata.placement == JniPlacement::Package
                && format!("{}.{}", binding.metadata.package, binding.metadata.name) == name
        })
    })
}
/// Conversions and slot glue used by [`JniGen`].
/// Prepared code explicitly references the emission context's JNI environment
/// and ownership acknowledgement parameter. Output delivery owns its result local.
/// The writer supplies the error boundary and matching Kotlin protocol.
/// Use with [`crate::bind_input`] and [`crate::bind_output`]
/// to fill [`JniBindings`] manually.
#[derive(Clone, Copy, Debug, Default)]
pub struct JniCodec {
    declared: bool,
    callback_argument: bool,
}
impl JniCodec {
    /// Preserve manual low-level conversion, without declaration reinterpretation.
    pub const fn raw() -> Self {
        Self {
            declared: false,
            callback_argument: false,
        }
    }
    /// Honor representation declarations stored in Flat.
    pub const fn declared() -> Self {
        Self {
            declared: true,
            callback_argument: false,
        }
    }
    // A projection may switch to raw value conversion within an upcall.
    // Keep using the enclosing callback's local-reference scope.
    fn without_declarations(self) -> Self {
        Self {
            declared: false,
            ..self
        }
    }
    fn require_resolved_classes(&self, flat: &JniBindings) -> Result<()> {
        if self.declared {
            data::validate_resolved(flat)?;
        }
        Ok(())
    }
}
impl Codec for JniCodec {
    type Input = JniInputConverter;
    type Output = JniOutputConverter;

    type InOps = operations::JniInputOps;
    type OutOps = operations::JniOutputOps;
    type CompileState = compilation::JniCompileState;

    fn checks_scalar_ranges(&self) -> bool {
        true
    }

    fn compile_input_tree(
        &self,
        cx: &prebindgen_declarations::Compiler<'_, Self>,
        ty: &syn::Type,
        tree: &operations::JniInput,
        extra: &Self::Extra,
        active: &prebindgen_declarations::Condition,
        names: Option<(&syn::Ident, &syn::Ident)>,
    ) -> Result<prebindgen_declarations::CodecInputPlan<Self>> {
        self.require_resolved_classes(cx.flat)?;
        compilation::JniCompiler { cx }.input_named(ty, tree, extra, active, names)
    }
    fn compile_output_tree(
        &self,
        cx: &prebindgen_declarations::Compiler<'_, Self>,
        ty: &syn::Type,
        tree: &operations::JniOutput,
        extra: &Self::Extra,
        value: TokenStream,
        borrowed: bool,
        wire: Option<&syn::Ident>,
    ) -> Result<prebindgen_declarations::CodecOutputPlan<Self>> {
        self.require_resolved_classes(cx.flat)?;
        compilation::JniCompiler { cx }.output_named(ty, tree, extra, value, borrowed, wire)
    }
    fn compile_output_root(
        &self,
        cx: &prebindgen_declarations::Compiler<'_, Self>,
        ty: &syn::Type,
        tree: &operations::JniOutput,
        extra: &Self::Extra,
        value: TokenStream,
        borrowed: bool,
        reference_return: bool,
    ) -> Result<Self::Output> {
        self.require_resolved_classes(cx.flat)?;
        if let Some(output) =
            result_output::compile(cx, ty, tree, value.clone(), borrowed, reference_return)?
        {
            return Ok(output);
        }
        compilation::JniCompiler { cx }.output_root(
            ty,
            tree,
            extra,
            value,
            borrowed,
            reference_return,
        )
    }
    fn compile_output_return(
        &self,
        cx: &prebindgen_declarations::Compiler<'_, Self>,
        ty: &syn::Type,
        tree: &operations::JniOutput,
        extra: &Self::Extra,
        value: TokenStream,
        borrowed: bool,
    ) -> Result<prebindgen_declarations::CodecOutputPlan<Self>> {
        self.require_resolved_classes(cx.flat)?;
        compilation::JniCompiler { cx }.output_return(ty, tree, extra, value, borrowed)
    }

    fn compile_declarations(&self, flat: &mut JniBindings, _: &()) -> Result<()> {
        self.require_resolved_classes(flat)?;
        callback::compile_declarations(flat, self)?;
        Ok(())
    }

    fn input_enum_variants(
        &self,
        request: prebindgen_declarations::InputEnumVariants<'_, Self>,
    ) -> Result<prebindgen_declarations::EnumEncoding<JniInputWireBranch>> {
        let k_name = request
            .selector
            .name
            .to_string()
            .strip_suffix("_tag")
            .expect("enum selector suffix")
            .to_owned();
        sealed::encoding(request, Direction::Input, |r_type, form| match form {
            prebindgen_declarations::EnumForm::Value => {
                JniInputWireBranch::KSealed { r_type, k_name }
            }
            prebindgen_declarations::EnumForm::Fields => JniInputWireBranch::KEnumParams { r_type },
        })
    }
    fn output_enum_variants(
        &self,
        request: prebindgen_declarations::OutputEnumVariants<'_, Self>,
    ) -> Result<prebindgen_declarations::EnumEncoding<JniOutputWireBranch>> {
        sealed::encoding(request, Direction::Output, |r_type, form| match form {
            prebindgen_declarations::EnumForm::Value => JniOutputWireBranch::KSealed { r_type },
            prebindgen_declarations::EnumForm::Fields => {
                JniOutputWireBranch::KEnumParams { r_type }
            }
        })
    }
    fn bulk_input(
        &self,
        flat: &JniBindings,
        ty: &syn::Type,
        _: &(),
        w: syn::Ident,
        child: JniInputPlan<JniWire>,
    ) -> Result<JniInputPlan<JniWire>> {
        let slice = prebindgen_flat::sequence_parts(ty)
            .is_some_and(|(_, view)| view == prebindgen_flat::SequenceView::Slice);
        bulk::input(w, child, &flat.types, slice)
    }
    fn bulk_output(
        &self,
        flat: &JniBindings,
        _: &syn::Type,
        _: &(),
        w: syn::Ident,
        child: JniOutputPlan<JniWire>,
    ) -> Result<JniOutputPlan<JniWire>> {
        bulk::output(w, child, &flat.types)
    }

    type Schema = JniSchema;

    fn prefix_input(
        &self,
        node: &mut JniInputWireNode,
        segment: prebindgen_declarations::ComponentSegment,
    ) {
        if let prebindgen_declarations::ComponentSegment::Argument(name) = segment {
            *node = prebindgen_conversions::WireNode::Annotation {
                meta: JniInputWireAnnotation::RParam { name },
                child: Box::new(std::mem::take(node)),
            };
        }
    }
    fn prefix_output(
        &self,
        _node: &mut JniOutputWireNode,
        _segment: prebindgen_declarations::ComponentSegment,
    ) {
    }

    fn binding_failure_layout(&self, _: &()) -> Result<Option<JniOutputWireNode>> {
        Ok(Some(prebindgen_conversions::WireNode::Leaf(vec![
            prebindgen_conversions::Wire {
                name: syn::parse_quote!(message),
                kind: JniWire::text(),
            },
        ])))
    }

    type Extra = ();
    type Context = JniContext;
    fn finish_input(&self, plan: &mut JniInputPlan<JniWire>, _: &()) -> Result<()> {
        group::validate_fragment(&plan.node)
    }
    fn finish_output(&self, plan: &mut JniOutputPlan<JniWire>, _: &()) -> Result<()> {
        plan.fallible = true;
        group::validate_fragment(&plan.outcomes.success)?;
        plan.commit
            .extend(prebindgen_conversions::template_parameter(
                "output_committed",
            ));
        plan.delivery = returns::packet_delivery(&plan.outcomes.success, &plan.values)?;
        Ok(())
    }

    fn default_output_sequence_is_bulk(&self, flat: &JniBindings, _: &()) -> bool {
        flat.metadata.bulk_collection_outputs
    }
    fn sequence_input(
        &self,
        request: SequenceInputRequest<'_, Self>,
    ) -> Result<prebindgen_declarations::SequenceInput<JniWire, JniInputWireContainer>> {
        if !request.view.is_owned() && takes_input_owners(request.element) {
            return Err("borrowed collection inputs cannot consume elements; declare an element constructor using borrowed inputs, or use Vec<T>".into());
        }
        let SequenceInputRequest {
            flat,
            extra: _,
            view: _,
            wire,
            length,
            index,
            element,
            active,
            representation,
        } = request;
        if representation == Representation::Bulk {
            bulk::sequence_input(wire, length, index, element, active, &flat.types)
        } else {
            sequence::input(wire, length, index, element, active)
        }
    }
    fn sequence_output(
        &self,
        request: SequenceOutputRequest<'_, Self>,
    ) -> Result<prebindgen_declarations::SequenceOutput<JniWire, JniOutputWireContainer>> {
        let SequenceOutputRequest {
            flat,
            extra: _,
            wire,
            length,
            index,
            element,
            values,
            delivery,
            representation,
        } = request;
        if representation == Representation::Bulk {
            if delivery != prebindgen_declarations::SequenceDelivery::Value {
                return Err(
                    "bulk collection delivery cannot also use per-element callbacks".into(),
                );
            }
            bulk::sequence_output(wire, length, index, element, values, &flat.types)
        } else {
            match delivery {
                prebindgen_declarations::SequenceDelivery::Auto
                | prebindgen_declarations::SequenceDelivery::Value => {
                    sequence::output(wire, length, index, element, values, &flat.types)
                }
                prebindgen_declarations::SequenceDelivery::Callback => {
                    sequence_callback::transport(wire, length, element, values)
                }
            }
        }
    }

    fn input_selector(&self, _: &()) -> Result<JniWire> {
        Ok(JniWire::selector())
    }
    fn output_selector(&self, _: &()) -> Result<JniWire> {
        Ok(JniWire::selector())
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
            if _flat
                .type_info(ty)
                .ok()
                .and_then(|t| t.metadata.class.as_ref())
                .is_some_and(|c| matches!(c.representation, ClassRepresentation::Data { .. }))
                || self.enum_type(_flat, ty).is_some()
            {
                return false;
            }
        }

        if let Some(inner) = prebindgen_declarations::option_inner(ty) {
            return self.output_consumes(_flat, inner, &());
        }
        // Owned text/bytes are moved into their encoder. Keep observing getters
        // before that move and reject two consuming views, as for opaque objects.
        !matches!(ty, syn::Type::Reference(_)) && !matches!(Value::of(ty), Some(Value::Scalar(_)))
    }
    fn input_leaf(&self, request: InputLeaf<'_, Self>) -> Result<JniInputPlan<JniWire>> {
        self.input_value(request)
    }

    fn output_leaf(&self, request: OutputLeaf<'_, Self>) -> Result<JniOutputPlan<JniWire>> {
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
        if let Some(array) = primitive_array::fixed(ty) {
            return Ok(array.output(w, v, representation));
        }
        if representation == Representation::Bulk {
            if let Some(e) = self.enum_type(_flat, ty) {
                if matches!(ty,syn::Type::Reference(r) if r.mutability.is_some()) {
                    return Err("mutable-reference outputs are unsupported".into());
                }
                return Ok(e.output(w, v));
            }
            return bulk::output_leaf(_flat, ty, w, v, borrowed);
        }
        if self.declared {
            if Self::source_record(_flat, ty)?.is_some() {
                return Err(
                    "resolve the data-class JniOutputBranch::Record before leaf compilation".into(),
                );
            }
            if let Some(e) = self.enum_type(_flat, ty) {
                if matches!(ty,syn::Type::Reference(r) if r.mutability.is_some()) {
                    return Err("mutable-reference outputs are unsupported".into());
                }
                return Ok(e.output(w, v));
            }
        }

        if Value::of(ty) != Some(Value::Bytes) && prebindgen_flat::sequence_parts(ty).is_some() {
            return Err("collections require a Sequence recipe, not an opaque leaf; use an alias for opaque storage".into());
        }
        // Materialize JVM buffers while their source is still in scope. Optional
        // payloads, getter temporaries and collection rows may be dropped before
        // final delivery, so carrying a borrowed Rust view that far is unsound.
        if let Some(value_kind @ (Value::Text | Value::Bytes)) = output_value_kind(ty) {
            let env = prebindgen_conversions::template_parameter("environment");
            let (encode, kind) = match value_kind {
                Value::Text if self.callback_argument => (
                    quote!(callback_text(&mut #env, ::core::convert::AsRef::<str>::as_ref(&#w))?),
                    JniWire::text(),
                ),
                Value::Text => (
                    quote!(::prebindgen_jni_runtime::text_object(
                        &mut #env, ::core::convert::AsRef::<str>::as_ref(&#w))?),
                    JniWire::text(),
                ),
                Value::Bytes => (
                    quote!(::prebindgen_jni_runtime::bytes_object(
                        &mut #env, ::core::convert::AsRef::<[u8]>::as_ref(&#w))?),
                    JniWire::bytes(),
                ),
                Value::Scalar(_) => unreachable!(),
            };
            // A callback selects its text encoder after seeing all arguments.
            let ty = (!self.callback_argument || value_kind != Value::Text)
                .then(|| quote!(: ::prebindgen_jni_runtime::jni::objects::JObject<'_>));
            return Ok(JniOutputPlan {
                fallible: true,
                context: Default::default(),
                delivery: Default::default(),
                outcomes: prebindgen_conversions::Outcomes {
                    success: prebindgen_conversions::WireNode::Leaf(vec![
                        prebindgen_conversions::Wire {
                            name: w.clone(),
                            kind,
                        },
                    ]),
                    source_error: None,
                    binding_failure: None,
                },
                statements: quote!(let #w #ty = {
                    let #w = #v; #encode
                };),
                values: vec![(w.clone(), quote!(#w))],
                commit: quote!(),
            });
        }
        if let syn::Type::Reference(reference) = ty {
            if reference.mutability.is_some() {
                return Err("mutable-reference outputs are unsupported".into());
            }
            let value = if borrowed { quote!(*#v) } else { v };
            return self.without_declarations().output_leaf(OutputLeaf::new(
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
            Some(Value::Scalar(p)) => prebindgen_conversions::value::output(
                ty,
                w,
                v,
                borrowed,
                |v| scalar::encode(p, v),
                JniWire::scalar(p),
            ),
            Some(Value::Text | Value::Bytes) => unreachable!("buffers prepared above"),
            None if borrowed => Err(format!(
                "borrowed opaque JNI output `{}` would clone and allocate; select field_self_cloned() for an explicit owning copy, or expand its fields",
                type_key(ty)
            )),
            None => prebindgen_conversions::boxed::output(&storage(), ty, w, v, false, |b| {
                JniWire::handle(b, "true")
            }),
        }
    }

    fn output_projected(
        &self,
        request: OutputLeaf<'_, Self>,
        projection: &Projection,
    ) -> Result<JniOutputPlan<JniWire>> {
        let OutputLeaf {
            flat,
            ty,
            extra: _,
            wire,
            mut value,
            representation,
            ..
        } = request;
        if self.declared
            && representation == Representation::Ordinary
            && Self::source_record(flat, ty)?.is_some()
        {
            return Err("resolve data-class projections before leaf compilation".into());
        }
        if let Some(e) = self.enum_type(flat, ty) {
            if projection.mode == ProjectionMode::Owned && matches!(ty, syn::Type::Reference(_)) {
                return Err("owned projection cannot consume a reference payload".into());
            }
            if !projection.fields.is_empty() {
                return Err("enum values do not have projection fields".into());
            }
            return Ok(e.output(wire, value));
        }
        if representation == Representation::Bulk {
            if !projection.fields.is_empty() {
                return Err("bulk leaf projection has field overrides".into());
            }
            if output_value_kind(ty).is_none() && primitive_array::fixed(ty).is_none() {
                self.without_declarations().output_projected(
                    OutputLeaf::new(
                        flat,
                        ty,
                        &(),
                        wire,
                        value,
                        if projection.mode == ProjectionMode::Borrowed {
                            ValueAccess::Shared
                        } else {
                            ValueAccess::Owned
                        },
                    ),
                    projection,
                )
            } else {
                self.without_declarations().output_leaf(OutputLeaf {
                    representation: Representation::Bulk,
                    ..OutputLeaf::new(
                        flat,
                        ty,
                        &(),
                        wire,
                        value,
                        if projection.mode == prebindgen_declarations::ProjectionMode::Borrowed {
                            ValueAccess::Shared
                        } else {
                            ValueAccess::Owned
                        },
                    )
                })
            }
        } else {
            use prebindgen_declarations::ProjectionMode;
            if !projection.fields.is_empty() {
                return Err(
                    "this output converter does not support field projection overrides".into(),
                );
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
            if borrowed
                && output_value_kind(payload).is_none()
                && primitive_array::fixed(payload).is_none()
            {
                // The explicit projection, rather than the existence of a borrow,
                // authorizes cloning into the Kotlin handle's owned allocation.
                return self.without_declarations().output_leaf(OutputLeaf::new(
                    flat,
                    payload,
                    &(),
                    wire,
                    quote!(::core::clone::Clone::clone(#value)),
                    ValueAccess::Owned,
                ));
            }
            self.without_declarations().output_leaf(OutputLeaf::new(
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
    }

    fn validate_input(&self, plan: &prebindgen_declarations::CodecInputPlan<Self>) -> Result<()> {
        sequence::validate_buffered(&plan.node)?;
        crate::group::validate_fragment(&plan.node)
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
            crate::group::validate_fragment(node)?;
        }
        prebindgen_conversions::match_output_fields(
            plan.outcomes.success.boundary_wires(),
            &plan.values,
        )?;
        Ok(())
    }

    fn input_record_metadata(
        &self,
        flat: &prebindgen_flat::Flat<Self::Schema>,
        ty: &syn::Type,
        wire: &syn::Ident,
        _active: &Condition,
        plan: &mut JniInputPlan<JniWire>,
        _: &(),
    ) -> Result<()> {
        if !self.declared {
            return Err("foreign record inputs are unsupported by this codec".into());
        }

        Self::source_record(flat, ty)?.ok_or("missing data-class representation")?;
        data::mark(
            &mut plan.node,
            JniInputWireBranch::KDataClass {
                k_name: wire.to_string(),
                r_type: flat.type_ref(ty)?,
            },
        )
    }
    fn output_record_metadata(
        &self,
        flat: &prebindgen_flat::Flat<Self::Schema>,
        ty: &syn::Type,
        _wire: &syn::Ident,
        plan: &mut JniOutputPlan<JniWire>,
        _: &(),
    ) -> Result<()> {
        if !self.declared {
            return Err("foreign record outputs are unsupported by this codec".into());
        }

        Self::source_record(flat, ty)?.ok_or("missing data-class representation")?;
        data::mark(
            &mut plan.outcomes.success,
            JniOutputWireBranch::KDataClass {
                r_type: flat.type_ref(ty)?,
            },
        )
    }

    fn supports_bulk(&self, _: Direction) -> bool {
        true
    }
    fn input_group(&self, kind: GroupKind) -> Result<JniInputWireBranch> {
        Ok(match kind {
            GroupKind::Values => JniInputWireBranch::KValues,
            GroupKind::Fields => JniInputWireBranch::RFields,
        })
    }
    fn output_group(&self, kind: GroupKind) -> Result<JniOutputWireBranch> {
        Ok(match kind {
            GroupKind::Values => JniOutputWireBranch::KValues,
            GroupKind::Fields => JniOutputWireBranch::RFields,
        })
    }
    fn input_field(&self, name: &syn::Ident) -> Result<JniInputWireAnnotation> {
        Ok(JniInputWireAnnotation::RField { name: name.clone() })
    }
    fn output_field(&self, name: &syn::Ident) -> Result<JniOutputWireAnnotation> {
        Ok(JniOutputWireAnnotation::RField { name: name.clone() })
    }
    fn output_named(&self, name: &str) -> Result<JniOutputWireAnnotation> {
        validate_name(name)?;
        Ok(JniOutputWireAnnotation::KParamName { name: name.into() })
    }
    fn input_optional(
        &self,
        request: InputOptional<'_, Self>,
    ) -> Result<OptionalEncoding<JniWire, JniInputWireChain>> {
        group::prepare_optional(request, Direction::Input, |presence| {
            JniInputWireChain::ROption { presence }
        })
    }
    fn output_optional(
        &self,
        request: OutputOptional<'_, Self>,
    ) -> Result<OptionalEncoding<JniWire, JniOutputWireChain>> {
        group::prepare_optional(request, Direction::Output, |presence| {
            JniOutputWireChain::ROption { presence }
        })
    }
    fn alternatives(&self, request: Alternatives<'_, Self>) -> Result<JniInputWireBranch> {
        group::validate_selector(request.selector)?;
        for arm in request.arms {
            group::retire_niches(arm, None)?;
        }
        Ok(JniInputWireBranch::RChoices)
    }
    fn source_error(&self, request: SourceError<'_, Self>) -> Result<SourceErrorPlan<Self>> {
        if !self.declared {
            return prebindgen_declarations::prepare_mapped_source_error(self, request);
        }
        Err("declared JNI domain errors must be compiled as a Result output branch".into())
    }

    fn input_arrow(
        &self,
        request: prebindgen_declarations::InputArrow<'_, Self>,
    ) -> Result<JniInputPlan<JniWire>> {
        if !self.declared {
            return Err("configured callbacks are unsupported by this codec".into());
        }
        callback::input(request)
    }
}

impl JniCodec {
    fn input_value(&self, request: InputLeaf<'_, Self>) -> Result<JniInputPlan<JniWire>> {
        let InputLeaf {
            flat,
            ty,
            extra,
            wire,
            target: var,
            active,
            representation,
            ..
        } = request;
        if let Some(array) = primitive_array::fixed(ty) {
            return Ok(array.input(wire, var, representation));
        }
        if representation == Representation::Bulk {
            if let Some(e) = self.enum_type(flat, ty) {
                return e.input(ty, wire, var, active);
            }
            return bulk::input_leaf(flat, ty, wire, var, active);
        }
        if self.declared {
            if prebindgen_flat::callback_signature(ty)?.is_some() {
                return Err("resolve Callback operations before leaf compilation".into());
            }
            if Self::source_record(flat, ty)?.is_some() {
                return Err(
                    "resolve the data-class JniInputBranch::Record before leaf compilation".into(),
                );
            }
            if let Some(e) = self.enum_type(flat, ty) {
                return e.input(ty, wire, var, active);
            }
        }
        let _ = extra;
        let _flat = flat;
        let w = wire;
        let v = var;

        if Value::of(ty) != Some(Value::Bytes) && prebindgen_flat::sequence_parts(ty).is_some() {
            return Err("collections require a Sequence recipe, not an opaque leaf; use an alias for opaque storage".into());
        }
        if prebindgen_declarations::option_inner(ty).is_some() {
            return Err("resolve Optional operations before leaf compilation".into());
        }
        if prebindgen_flat::cow_parts(ty).is_some() {
            let kind = if prebindgen_flat::is_cow_bytes(ty) {
                "Cow byte"
            } else {
                "Cow"
            };
            return Err(format!("JNI {kind} inputs have no implicit conversion; select an explicit source constructor instead of silently constructing an owned Cow"));
        }
        let env = prebindgen_conversions::template_parameter("environment");
        let (decode, kind) = match Value::of(ty) {
            Some(Value::Scalar(p)) => (scalar::decode(p, &w), JniWire::scalar(p)),
            Some(Value::Text) => (
                quote!(::prebindgen_jni_runtime::text(&mut #env,&#w)?),
                JniWire::text(),
            ),
            Some(Value::Bytes) => {
                if let Some(width) = prebindgen_flat::fixed_byte_array_length(ty) {
                    let decode = quote!(::prebindgen_jni_runtime::fixed_bytes(&mut #env, &#w, const { #width })?);
                    return prebindgen_conversions::value::input_fixed_bytes(
                        ty,
                        w,
                        v,
                        decode,
                        JniWire::bytes(),
                    );
                }
                (
                    quote!(::prebindgen_jni_runtime::bytes(&mut #env, &#w)?),
                    JniWire::bytes(),
                )
            }
            None => {
                return prebindgen_conversions::boxed::input(&storage(), ty, w, v, |b| {
                    JniWire::handle(b, kotlin_condition(active))
                })
            }
        };
        prebindgen_conversions::value::input(ty, w, v, decode, kind)
    }
}

// Cow bytes can be observed directly during output encoding. Keep this separate
// from Value::of: decoding an input into Cow::Owned is a different operation and
// must not become an implicit consequence of supporting borrowed byte outputs.
fn output_value_kind(ty: &syn::Type) -> Option<Value> {
    Value::of(ty).or_else(|| prebindgen_flat::is_cow_bytes(ty).then_some(Value::Bytes))
}

pub(crate) fn encode_array(
    fields: Vec<(&prebindgen_conversions::Wire<JniWire>, &TokenStream)>,
    array: &syn::Ident,
    offset: usize,
) -> TokenStream {
    let env = prebindgen_conversions::template_parameter("environment");
    let mut encode = TokenStream::new();
    for (i, (wire, value)) in fields.into_iter().enumerate() {
        let expr = wire.kind.output_object(value);
        let i = (i + offset) as i32;
        encode.extend(quote! {
            let object = #expr;
            #env.set_object_array_element(&#array, #i, &object).map_err(|e|e.to_string())?;
            #env.delete_local_ref(object).map_err(|e|e.to_string())?;
        });
    }

    encode
}
fn storage() -> prebindgen_conversions::boxed::Storage {
    prebindgen_conversions::boxed::Storage::Wrapped(syn::parse_quote!(
        ::prebindgen_jni_runtime::Allocation
    ))
}
/// Another name for the generated Rust and Kotlin sources in [`JniGen`].
pub type JniGeneration = JniGen;
impl JniGen {
    /// Write native Rust source, returning the destination path.
    ///
    /// Relative paths resolve under Cargo's `OUT_DIR`; absolute paths are used
    /// directly. Creates parent directories and overwrites an existing file.
    /// Returns an error if `OUT_DIR` is needed but absent, or filesystem access fails.
    pub fn write_rust(&self, path: impl AsRef<std::path::Path>) -> Result<std::path::PathBuf> {
        let path = path.as_ref();
        let path = if path.is_absolute() {
            path.to_owned()
        } else {
            std::path::PathBuf::from(std::env::var_os("OUT_DIR").ok_or("OUT_DIR is not set")?)
                .join(path)
        };
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, &self.rust).map_err(|e| e.to_string())?;
        Ok(path)
    }
    /// R8/ProGuard rules preserving row constructors and fields used from JNI.
    ///
    /// Save this text as a `.pro` file and include it in the Android library's
    /// `consumerProguardFiles` (or the application's `proguardFiles`). These rules
    /// cover generated raw row storage and its native registration entry point;
    /// retain the project's other JNI rules as well.
    pub fn proguard_rules(&self) -> String {
        let mut rules = String::new();
        // One generation can combine Kotlin trees from several binding modules.
        for (path, text) in &self.kotlin {
            if !text.contains("internal class SequenceRow_") {
                continue;
            }
            let Some(stem) = path.strip_suffix(".kt") else {
                continue;
            };
            let owner = stem.replace('/', ".");
            rules.push_str(&format!(
                "-keep class {owner} {{ *; }}\n-keep class {owner}$SequenceRow_* {{ *; }}\n"
            ));
            if text.contains("internal class SequenceCollector_") {
                rules.push_str(&format!("-keep class {owner}$SequenceSink_* {{ *; }}\n-keep class {owner}$SequenceCollector_* {{ *; }}\n-keep interface {owner}$SequenceCapacity {{ *; }}\n"));
            }
        }
        rules
    }
    /// Write all Kotlin files beneath `root`, creating package directories.
    ///
    /// Relative roots use the current directory, not `OUT_DIR`. Existing generated
    /// paths are overwritten; stale files are not removed. Returns the written paths
    /// or a filesystem error. Earlier writes remain if a later write fails.
    pub fn write_kotlin(&self, root: &std::path::Path) -> Result<Vec<std::path::PathBuf>> {
        let mut written = Vec::new();
        for (path, text) in &self.kotlin {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
            std::fs::write(&path, text).map_err(|e| e.to_string())?;
            written.push(path);
        }
        Ok(written)
    }
}
fn validate_class_name(name: &str) -> Result<()> {
    validate_name(name)?;
    if name == "AutoCloseable" {
        return Err("generated type `AutoCloseable` would shadow the Kotlin close contract".into());
    }
    if [
        naming::DEFAULT_HARNESS,
        "Functions",
        "NativeHandle",
        "GcNativeHandle",
        "NativeCleaner",
        "JniErrorHandler",
        "HandleValidationFailure",
        "BulkRuntime",
        "BulkLayouts",
        "BulkLayout",
        "BulkRange",
        "BulkWriter",
        "BulkReader",
        "BulkInputRow",
        "BulkHandleWriter",
        "BulkInputs",
        "InputRows",
        "CollectionOwners",
        "PreparedInput",
        "InputValidation",
    ]
    .contains(&name)
    {
        return Err("reserved generated class name".into());
    }
    Ok(())
}
fn kotlin_keyword(name: &str) -> bool {
    [
        "as",
        "break",
        "class",
        "continue",
        "do",
        "else",
        "false",
        "for",
        "fun",
        "if",
        "in",
        "interface",
        "is",
        "null",
        "object",
        "package",
        "return",
        "super",
        "this",
        "throw",
        "true",
        "try",
        "typealias",
        "typeof",
        "val",
        "var",
        "when",
        "while",
    ]
    .contains(&name)
}
/// Render an already validated declaration/component name. Unicode letter and
/// decimal-digit categories follow Kotlin's identifier grammar, rather than
/// Rust's broader Unicode identifier rules. All keyword spellings are escaped
/// by this helper, including soft keywords, to keep the rule independent of context.
fn kotlin_identifier(name: &str) -> String {
    static PLAIN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"\A[\p{L}_][\p{L}\p{Nd}_]*\z").expect("Kotlin identifier grammar")
    });
    let reserved = kotlin_keyword(name)
        || [
            "abstract",
            "actual",
            "annotation",
            "by",
            "catch",
            "companion",
            "const",
            "constructor",
            "context",
            "crossinline",
            "data",
            "delegate",
            "dynamic",
            "enum",
            "expect",
            "external",
            "field",
            "file",
            "final",
            "finally",
            "get",
            "import",
            "infix",
            "init",
            "inline",
            "inner",
            "internal",
            "lateinit",
            "noinline",
            "open",
            "operator",
            "out",
            "override",
            "param",
            "private",
            "property",
            "protected",
            "public",
            "receiver",
            "reified",
            "sealed",
            "set",
            "setparam",
            "suspend",
            "tailrec",
            "value",
            "vararg",
            "where",
        ]
        .contains(&name);
    if !reserved && !name.chars().all(|c| c == '_') && PLAIN.is_match(name) {
        name.to_owned()
    } else {
        format!("`{name}`")
    }
}
fn validate_name(s: &str) -> Result<()> {
    if s.is_empty()
        || s.chars().all(|c| c == '_')
        || kotlin_keyword(s)
        || !s
            .chars()
            .enumerate()
            .all(|(i, c)| c == '_' || c.is_ascii_alphabetic() || (i > 0 && c.is_ascii_digit()))
    {
        return Err(format!("invalid Kotlin name `{s}`"));
    }
    Ok(())
}
fn validate_package(s: &str) -> Result<()> {
    for p in s.split('.') {
        validate_name(p)?;
    }
    Ok(())
}
fn camel(s: &str) -> String {
    let mut out = String::new();
    let mut upper = false;
    for c in s.chars() {
        if c == '_' {
            upper = true;
        } else if upper {
            out.extend(c.to_uppercase());
            upper = false;
        } else {
            out.push(c);
        }
    }
    out
}
/// JNI escaping is defined over UTF-16, including underscores in identifiers.
fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.encode_utf16() {
        match c {
            46 | 47 => out.push('_'),
            95 => out.push_str("_1"),
            59 => out.push_str("_2"),
            91 => out.push_str("_3"),
            c if (c as u8).is_ascii_alphanumeric() && c < 128 => out.push(char::from(c as u8)),
            c => out.push_str(&format!("_0{c:04x}")),
        }
    }
    out
}
fn symbol(module: &JniModule, method: &str) -> syn::Ident {
    format_ident!("Java_{}_{}", escape(&module.harness_fqn()), escape(method))
}

/// Resolve class properties and enum mappings, then callback and export recipes.
/// Every stage reads source and configuration attached to Flat. Classes are
/// resolved first because call recipes depend on their representation and ownership.
pub fn resolve(mut flat: JniBindings) -> Result<JniBindings> {
    validate_declaration_names(&flat)?;
    data::resolve_declarations(&mut flat)?;
    let resolver = JniSourceResolver::default();
    let codec = JniCodec::declared();
    callback::resolve_declarations(&mut flat, &resolver, &codec)?;
    bindings::resolve_with(&mut flat, &resolver, &codec, &())?;
    Ok(flat)
}
/// Compile resolved exports and shared declarations; retain the same source owners.
/// Configured bindings must first pass through [`resolve`].
pub fn compile(mut flat: JniBindings) -> Result<JniBindings> {
    let codec = JniCodec::declared();
    codec.compile_declarations(&mut flat, &())?;
    bindings::compile_with(&mut flat, &codec, &())?;
    validate_declaration_names(&flat)?;
    bindings::views(&flat)?;
    Ok(flat)
}
/// Resolve and compile the configured JNI exports attached to this Flat.
pub fn prepare(flat: JniBindings) -> Result<JniBindings> {
    compile(resolve(flat)?)
}

/// Emit Rust/JNI and Kotlin using only the prepared Flat model.
/// All project-dependent settings and declarations are read from its metadata.
/// Built-in and independent inputs use this same emitter. Inputs must provide
/// native wire ownership and matching Kotlin handle snapshots
/// and ownership updates; incomplete descriptions return a generation error.
pub fn generate<I: KotlinInputConversion, O: KotlinOutputConversion>(
    flat: &Flat<JniSchema<I, O>>,
) -> Result<JniGen> {
    data::validate_resolved(flat)?;
    validate_harness(flat)?;
    let harness = &flat.metadata.harness;
    let prefix = &flat.metadata.package;
    validate_package(prefix)?;
    let mut functions = bindings::views(flat)?;
    let mut constant_names = BTreeMap::<&str, BTreeSet<&str>>::new();
    for f in &functions {
        validate_package(&f.metadata.package)?;
        validate_name(&f.metadata.name)?;
        if f.metadata.constant {
            constant_names
                .entry(&f.metadata.package)
                .or_default()
                .insert(&f.metadata.name);
        }
    }
    let member_classes = members::class_types(flat);
    let mut class_members = BTreeMap::<(&str, &str), members::KotlinMembers>::new();
    let init = &flat.metadata.native_init;
    let mut gc_managed = false;
    let mut claimed_ids = BTreeMap::new();
    for (ty, class) in metadata::handle_classes(&flat.types) {
        gc_managed |= class.gc_managed();
        let id = handles::allocation_type_id(ty);
        let key = type_key(ty);
        if let Some(previous) = claimed_ids.insert(id, key.clone()) {
            return Err(format!(
                "allocation-type identity collision between `{previous}` and `{key}`"
            ));
        }
    }
    functions.sort_by_key(|f| f.metadata.order);
    let errors = functions
        .iter()
        .filter_map(|f| f.ret.slot.domain_error())
        .collect::<Vec<_>>();
    let mut files = BTreeMap::new();
    for t in flat.types.values() {
        if let Some(class) = &t.metadata.class {
            if matches!(class.representation, ClassRepresentation::Sealed { .. }) {
                files.insert(
                    format!("{}/{}.kt", class.pkg.replace('.', "/"), class.name),
                    sealed::render(flat, class, &t.ty)?,
                );
            }
            if matches!(class.representation, ClassRepresentation::Enum(_)) {
                files.insert(
                    format!("{}/{}.kt", class.pkg.replace('.', "/"), class.name),
                    t.metadata
                        .enumeration()
                        .map(std::rc::Rc::as_ref)
                        .ok_or("missing prepared enum declaration")?
                        .render(class)?,
                );
            }
        }
    }
    let mut rust = TokenStream::new();
    let mut packages: BTreeMap<String, String> = BTreeMap::new();
    errors::interfaces(prefix, &mut files)?;
    let mut native = format!("package {prefix}\n\ninternal object {harness} {{\n");
    if !init.is_empty() {
        native.push_str(&format!("    init {{ {init} }}\n"));
    }
    let mut facades = interfaces::Facades::new(flat);
    facades.register(prefix, "NativeHandle")?;
    files.insert(
        format!("{}/NativeHandle.kt", prefix.replace('.', "/")),
        native_handle(prefix, gc_managed),
    );
    if gc_managed {
        facades.register(prefix, "GcNativeHandle")?;
        files.insert(
            format!("{}/GcNativeHandle.kt", prefix.replace('.', "/")),
            include_str!("gc_native_handle.kt").replace("PACKAGE", prefix),
        );
    }
    let mut names = names::Names::default();
    let mut row_captures = BTreeSet::new();
    let mut capacity_registered = false;
    let mut handle_files = Vec::new();
    for (ty, c) in metadata::handle_classes(&flat.types) {
        let id = handles::allocation_type_id(ty);
        let handle_type = wire::jvm::long_literal(id);
        let method = handles::drop_method(ty, &mut names)?;
        let sym = symbol(&flat.metadata, &method);
        rust.extend(quote!{#[doc = "# Safety\nOnly generated Kotlin ownership release paths may call this entry point. The pointer must be a live allocation of the declared type with no outstanding native access; an opted-in Cleaner may release an unreachable wrapper without its monitor."]
#[no_mangle]pub unsafe extern "system" fn #sym(env: ::prebindgen_jni_runtime::jni::JNIEnv<'_>,_class: ::prebindgen_jni_runtime::jni::objects::JClass<'_>,id:i64){unsafe {::prebindgen_jni_runtime::drop_handle::<#ty>(env,id)}}});
        native.push_str(&format!("    @JvmStatic external fun {method}(id: Long)\n"));
        let base = if c.gc_managed() {
            format!("{prefix}.GcNativeHandle(raw, {{ {prefix}.{harness}.{method}(it) }})")
        } else {
            format!("{prefix}.NativeHandle(raw)")
        };
        let base = c.supertypes(Some(&base));
        let modifier = c.interfaces.modifier();
        let text=format!("public class {} internal constructor(raw: Long){base} {{\n    override val handleType: Long get() = {handle_type}\n    public {modifier}fun take(): {} = synchronized(this) {{ check(!isClosed) {{ \"closed or consumed handle\" }}; val owner = {}(raw); markConsumed(); owner }}\n    override fun freeNative(raw: Long) {{ {prefix}.{harness}.{method}(raw) }}\n",c.name,c.name,c.name);
        handle_files.push((c, text));
    }
    typed_rows::emit(flat, &mut rust, &mut native, &mut names, &mut row_captures)?;
    sealed::emit_tags(flat, &mut rust, &mut native, &mut files, &mut facades)?;
    bulk::emit(flat, &mut rust, &mut native, &mut files)?;
    rust.extend(cleanup::emit(flat)?);
    callback::files(flat, &mut files)?;
    errors::handler_files(
        &errors,
        &KotlinContext {
            package: prefix,
            harness,
            source_types: &flat.types,
            bulk: false,
            result: "result",
            failure: "failure",
            cleanup_failure: None,
            output_prefix: "errorOutput",
        },
        &mut files,
    )?;
    let parameter_package_roots = parameter_names::package_roots(flat)?;
    for f in &functions {
        let source = f.name.to_string();
        let placement = f.metadata;
        let pkg = &placement.package;
        let name = &placement.name;
        let mut receiver_param = None;
        let mut receiver_source = None;
        let callback =
            sequence::callback_delivery(&f.output_conversion()?.output_outcomes().success)?;
        let error = f.output_conversion()?.domain_error();
        let outcomes = f.output_conversion()?.output_outcomes();
        let logical = &outcomes.success;
        if let (Some(declared), Some(error)) = (&outcomes.source_error, error) {
            if group::error_wire_shape(declared)?
                != group::error_wire_shape(&error.output().output_outcomes().success)?
            {
                return Err(format!(
                    "`{source}`: domain-error converter differs from the declared error wires"
                ));
            }
        }
        // Reuse this slice for slot accounting, emission and receiver shape checks.
        let parameters =
            prebindgen_conversions::boundary_wires(f.input_nodes()?).collect::<Vec<_>>();
        let parameters = parameters.as_slice();
        let input_slots: usize = parameters.iter().map(|w| w.kind.parameter_slots()).sum();
        let kotlin_context = KotlinContext {
            package: prefix,
            harness,
            source_types: &flat.types,
            bulk: false,
            result: "result",
            failure: "failure",
            cleanup_failure: None,
            output_prefix: "output",
        };
        let inputs = f.input_conversions()?;
        let (mut kotlin_inputs, releases): (Vec<_>, Vec<_>) = inputs
            .iter()
            .zip(&f.params)
            .map(|(input, param)| input.kotlin_call(&kotlin_context, param.ty.ty))
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .unzip();
        // Kotlin ownership updates determine the hidden receipt parameter before
        // choosing return transport. Native acknowledgement is checked below
        // using the final emission context.
        let acknowledgement = usize::from(kotlin_inputs.iter().any(|i| !i.consumed.is_empty()));
        // Keep the packet protocol when the extra capture would exceed the
        // existing native parameter limit; previously valid signatures stay valid.
        let native_return = returns::select(f.output_conversion()?)
            .filter(|_| input_slots + acknowledgement + 2 * usize::from(callback) < 255)
            .filter(|_| error.is_none_or(|e| returns::select(e.output()).is_some()));
        let native_result_type = native_return.as_ref().map_or_else(
            || syn::parse_quote!(::prebindgen_jni_runtime::jni::sys::jobjectArray),
            returns::NativeReturn::rust_type,
        );
        let return_sink = format_ident!("__pb_return");
        for node in std::iter::once(logical)
            .chain(outcomes.source_error.iter())
            .chain(outcomes.binding_failure.iter())
        {
            group::validate_layout(node)?;
        }
        for error in outcomes
            .source_error
            .iter()
            .chain(outcomes.binding_failure.iter())
        {
            sequence::validate_buffered(error)?;
        }
        if placement.constant && placement.placement != JniPlacement::Package {
            return Err(format!(
                "constant `{pkg}.{name}` requires package placement"
            ));
        }
        if placement.constant
            && (!f.params.is_empty()
                || callback
                || error.is_some()
                || constants::has_handle_type(&flat.types, f.ret.ty)
                || kotlin::has_handles(logical, false))
        {
            return Err(format!("constant `{pkg}.{name}` must return a non-handle value from a nullary, non-Result call"));
        }
        let has_source_error = outcomes.source_error.is_some();
        let has_binding_failure = outcomes.binding_failure.is_some();
        if has_source_error != error.is_some() {
            return Err("JNI source-error schema must match its configured error converter".into());
        }
        // Every JNI wrapper has a separate binding-error callback, including
        // functions without a source Result. Manual schemas must declare it.
        if !has_binding_failure {
            return Err("JNI native delivery requires a declared binding-failure schema".into());
        }

        let exception = if let Some((_, ty)) = prebindgen_flat::result_parts(f.ret.ty) {
            flat.type_info(ty)
                .ok()
                .and_then(|t| t.metadata.error_class.as_deref())
        } else {
            None
        };
        let throws = error.map_or_else(String::new, |error| error.throws(exception));
        let env = format_ident!("jni_environment");
        let ownership = format_ident!("ownership_accepted");
        let mut context = JniContext {
            input_transfers: if inputs.iter().any(|i| takes_input_owners(i.input_node())) {
                prebindgen_conversions::InputTransfers::Report(format_ident!("__pb_input_consumed"))
            } else {
                prebindgen_conversions::InputTransfers::Forbidden
            },
            return_delivery: crate::JniReturnDelivery::Packet,
            prepared_delivery: None,
            environment: env.clone(),
            domain_output: format_ident!("domain_output"),
            return_sink: native_return.as_ref().map(|_| return_sink.clone()),
            is_domain_error: false,
            output_committed: if native_return.is_some() {
                if matches!(native_return, Some(returns::NativeReturn::Direct(_))) {
                    quote!(direct_output = __pb_direct_result; success_transferred = true;)
                } else {
                    quote!(success_transferred = true;)
                }
            } else {
                quote!()
            },
        };
        context.return_delivery =
            native_return
                .as_ref()
                .map_or(JniReturnDelivery::Packet, |kind| match kind {
                    returns::NativeReturn::Callback => JniReturnDelivery::Capture,
                    _ => JniReturnDelivery::Direct,
                });
        returns::prepare(f.output_conversion()?, &mut context)?;
        let source = format_ident!("source_value");

        let mut params = Vec::new();
        let mut raw_params = Vec::new();
        let binding_name = if error.is_some() {
            "onBindingError"
        } else {
            "onError"
        };
        let mut kt_params = Vec::new();
        let mut kt_args = Vec::new();
        let mut setup = String::new();
        let mut consumed = Vec::new();
        for w in parameters {
            let n = &w.name;
            let rt = w.kind.rust_type();
            params.push(quote!(#n:#rt));
            raw_params.push(format!("{n}: {}", w.kind.kotlin_type()));
        }
        let source_names = f
            .params
            .iter()
            .map(|p| p.name.to_string())
            .collect::<Vec<_>>();
        parameter_names::apply(&source_names, &mut kotlin_inputs, &parameter_package_roots)?;
        if let JniPlacement::Method(class) = &placement.placement {
            let receiver = members::receiver(
                member_classes
                    .get(&(pkg.as_str(), class.as_str()))
                    .ok_or_else(|| {
                        format!("missing pointer or data class for `{pkg}.{class}.{name}`")
                    })?
                    .0,
                f.params.iter().map(|p| p.ty.ty),
                name,
            )?;
            let expected = format!("{pkg}.{class}");
            if !matches!(kotlin_inputs[receiver].parameters.as_slice(), [param]
                if param.split_once(": ").is_some_and(|(_, ty)| ty == expected))
            {
                return Err(format!(
                    "method `{name}` receiver must convert from one `{expected}` value"
                ));
            }
            receiver_source = Some(receiver);
            receiver_param = Some(
                kotlin_inputs[..receiver]
                    .iter()
                    .map(|code| code.parameters.len())
                    .sum(),
            );
        }
        let overload_inputs = overloads::Inputs::new(
            placement,
            &inputs,
            &kotlin_inputs,
            &source_names,
            &parameter_package_roots,
            &kotlin_context,
            receiver_source,
        )?;
        let mut delegated_handles = false;
        for (parameter, input) in f.params.iter().zip(&inputs) {
            delegated_handles |= crate::kotlin::has_handles(input.input_node(), false);
            handles::require_preflight(*input).map_err(|error| {
                format!(
                    "function `{}` parameter `{}`: {error}",
                    f.name, parameter.name
                )
            })?;
        }
        let handle_locks = handles::HandleLocks::new(
            inputs.iter().copied().zip(&mut kotlin_inputs),
            &kotlin_context,
        )
        .map_err(|error| format!("function `{}`: {error}", f.name))?;
        let delegated_callbacks = prebindgen_conversions::wire_definitions(f.input_nodes()?).any(|wire| {
            matches!(&wire.kind,JniWire::KCallback{callback} if callback.requires_preflight())
        });
        let path_identity = names::path_identity(f.path);
        let function_identity = f.name.to_string();
        let mut identity = vec![path_identity.as_str(), function_identity.as_str()];
        if delegated_handles || delegated_callbacks {
            identity.push("kotlin-handle-preflight-v1");
        }
        let method = names.name("call", &function_identity, &identity)?;
        let sym = symbol(&flat.metadata, &method);
        let mut input_cleanup = Vec::new();
        for (code, mut release) in kotlin_inputs.into_iter().zip(releases) {
            kt_params.extend(code.parameters);
            kt_args.extend(code.arguments);
            for binding in code.setup {
                setup.push_str(&format!("val {} = try {{ {} }} catch (failure: {prefix}.HandleValidationFailure) {{ return@run {binding_name}.run(failure.message) }}\n", binding.name, binding.expression));
                if release.as_ref() == Some(&binding.name) {
                    setup.push_str("try {\n");
                    input_cleanup.push(format!("\n}} finally {{ {}.release() }}", binding.name));
                    release = None;
                }
            }
            if release.is_some() {
                return Err("missing Kotlin input release binding".into());
            }
            consumed.extend(code.consumed);
        }
        if kt_args.len() != parameters.len() {
            return Err("Kotlin input argument/parameter count differs".into());
        }
        let has_consumes = !consumed.is_empty();
        debug_assert_eq!(acknowledgement != 0, has_consumes);
        let has_acknowledgement = inputs.iter().any(|i| takes_input_owners(i.input_node()));
        if has_acknowledgement != has_consumes {
            return Err("JNI acknowledgement does not match slot ownership updates".into());
        }
        if has_consumes {
            params.push(
                quote!(#ownership: ::prebindgen_jni_runtime::jni::objects::JLongArray<'local>),
            );
            raw_params.push("ownership: LongArray".into());
            kt_args.push("ownership".into());
        }
        if callback {
            if !capacity_registered {
                sequence_callback::emit_capacity(
                    &flat.metadata,
                    &mut rust,
                    &mut native,
                    &mut names,
                )?;
                capacity_registered = true;
            }
            let sink = names.name(
                "SequenceSink",
                &f.name.to_string(),
                &[&names::path_identity(f.path), &f.name.to_string()],
            )?;
            let (_, element, _) =
                sequence::return_sequence(&f.output_conversion()?.output_outcomes().success)
                    .ok_or("missing callback sequence")?;
            let fields = element
                .boundary_wires()
                .enumerate()
                .map(|(i, w)| format!("v{i}: {}", w.kind.kotlin_type()))
                .collect::<Vec<_>>();
            params.push(
                quote!(__pb_callback: ::prebindgen_jni_runtime::jni::objects::JObject<'local>),
            );
            raw_params.push(format!("callback: {sink}"));
            let arguments = (0..fields.len())
                .map(|i| format!("v{i}"))
                .collect::<Vec<_>>()
                .join(", ");
            let (storage, declaration) = sequence_callback::capture(element, &mut names)?;
            if row_captures.insert(storage.clone()) {
                native.push_str(&declaration);
            }
            let collector = names.name(
                "SequenceCollector",
                &f.name.to_string(),
                &[&names::path_identity(f.path), &f.name.to_string()],
            )?;
            native.push_str(&format!(
                "    internal interface {sink} : SequenceCapacity {{ fun run({}) }}\n    internal class {collector} : {sink} {{\n        @JvmField val rows = kotlin.collections.ArrayList<{storage}>()\n        override fun reserve(capacity: Int) {{ rows.ensureCapacity(capacity) }}\n        override fun run({}) {{ rows.add({storage}({arguments})) }}\n    }}\n",
                fields.join(", "), fields.join(", ")
            ));
            setup.push_str(&format!("val __pb_sink = {prefix}.{harness}.{collector}()\nval __pb_rows = __pb_sink.rows\n"));
            kt_args.push("__pb_sink".into());
            params.push(quote!(__pb_output_accepted: ::prebindgen_jni_runtime::jni::objects::JBooleanArray<'local>));
            raw_params.push("outputAccepted: BooleanArray".into());
            setup.push_str("val __pb_outputAccepted = BooleanArray(1)\n");
            kt_args.push("__pb_outputAccepted".into());
        }
        if native_return.is_some() {
            params.push(
                quote!(#return_sink: ::prebindgen_jni_runtime::jni::objects::JObject<'local>),
            );
        }
        let slots: usize = usize::from(has_consumes)
            + usize::from(native_return.is_some())
            + 2 * usize::from(callback)
            + input_slots;
        if slots > 255 {
            return Err(format!(
                "`{source}` needs {slots} JVM parameter slots; the limit is 255"
            ));
        }
        // Prepared buffer objects and collection carriers live until packet
        // delivery. Include the result packet, a boxing class lookup and the
        // temporary boxed value. JNI class lookups themselves create local refs.
        // JNI guarantees 16 spare local slots; small outputs need no extra call.
        let reference_capacity = std::iter::once(logical)
            .chain(outcomes.source_error.iter())
            .map(|node| {
                node.boundary_wires()
                    .filter(|w| w.kind.is_reference())
                    .count()
                    + 3
            })
            .max()
            .unwrap_or(3);
        let reserve_outputs = if reference_capacity > 16 {
            let capacity =
                i32::try_from(reference_capacity).map_err(|_| "too many JNI reference outputs")?;
            quote!(#env.ensure_local_capacity(#capacity).map_err(|e|e.to_string())?;)
        } else {
            TokenStream::new()
        };
        let incoming_counter =
            has_consumes.then(|| quote!(let __pb_input_consumed=::core::cell::Cell::new(0usize);));
        let body = prebindgen_conversions::staged::emit_call(
            f,
            &context,
            &source,
            &native_result_type,
            &parameters
                .iter()
                .map(|w| w.name.clone())
                .collect::<Vec<_>>(),
        )?;
        let receipt_ready=has_consumes.then(||quote!(if #env.get_array_length(&#ownership).map_err(|e|e.to_string())? != 1 {return Err("invalid ownership acknowledgement".into());} __pb_receipt_valid.set(true);));
        let body = quote!(#receipt_ready #body);
        let body = if callback {
            quote!(if #env.get_array_length(&__pb_output_accepted).map_err(|e|e.to_string())? != 1 {return Err("invalid sequence output acknowledgement".into());} if __pb_callback.is_null(){return Err("null sequence callback".into());} #body)
        } else {
            body
        };
        let fold = if callback {
            Some(sequence_callback::fold(
                f.output_conversion()?,
                &kotlin_context,
            )?)
        } else {
            None
        };
        let callback_cleanup = fold.as_ref().is_some_and(|fold| !fold.discard.is_empty());
        if let Some(fold) = &fold {
            setup.push_str(&fold.discard);
        }

        let return_values = if native_return.is_some() {
            logical
                .boundary_wires()
                .enumerate()
                .map(|(i, _)| {
                    if matches!(native_return, Some(returns::NativeReturn::Direct(_))) {
                        "nativeResult".into()
                    } else {
                        format!("returnCapture.s{i}")
                    }
                })
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        let kotlin_output = f.output_conversion()?.kotlin_return(&KotlinReturnContext {
            kotlin: &kotlin_context,
            delivery: context.return_delivery,
            values: &return_values,
            sequence: fold.as_ref().map(|fold| &fold.output),
        })?;
        if placement.constant
            && (kotlin_output.delivered.len() != 1 || kotlin_output.result_types == ["Unit"])
        {
            return Err(format!(
                "constant `{pkg}.{name}` must return one Kotlin value"
            ));
        }
        if kotlin_output.nullable_builder && kotlin_output.delivered.len() < 2 {
            return Err("a nullable builder return requires multiple Kotlin results".into());
        }
        let build_parameters = kotlin_output.callback_type_parameters()?;
        let KotlinOutput {
            nullable_builder,
            delivered,
            result_types,
            output_locals,
            materialize,
            cleanup,
            ..
        } = kotlin_output;
        if delivered.len() != result_types.len() {
            return Err("Kotlin output expression/type count differs".into());
        }
        // A direct scalar from scalar arguments or one shared handle needs
        // no result frame. The synchronous sink throws on binding failure,
        // which the wrapper catches before calling the user's handler.
        let scalar_result = matches!(
            native_return,
            Some(returns::NativeReturn::Direct(JniWire::RScalar { .. }))
        ) && (parameters
            .iter()
            .all(|wire| matches!(wire.kind, JniWire::RScalar { .. }))
            || matches!(parameters, [wire] if matches!(&wire.kind,
                JniWire::RHandle { handle, .. } if handle.access == Access::Shared)));
        let unit_write = matches!(native_return, Some(returns::NativeReturn::Unit))
            && matches!(parameters, [receiver, args @ ..]
                if matches!(&receiver.kind, JniWire::RHandle { handle, .. }
                    if handle.access == Access::Exclusive)
                && args.iter().all(|arg| matches!(arg.kind,
                    JniWire::RScalar { .. } | JniWire::KString { .. })));
        let stateless_error = (scalar_result || unit_write)
            && error.is_none()
            && !callback
            && !has_consumes
            && cleanup.is_empty();
        let capture_name = if stateless_error {
            raw_params.push("returns: HandleValidationFailure.Companion".into());
            kt_args.push(format!("{prefix}.HandleValidationFailure"));
            None
        } else if let Some(kind) = &native_return {
            let success = if matches!(kind, returns::NativeReturn::Callback) {
                logical.boundary_wires().collect::<Vec<_>>()
            } else {
                Vec::new()
            };
            let domain = outcomes
                .source_error
                .as_ref()
                .map(|node| node.boundary_wires().collect::<Vec<_>>())
                .unwrap_or_default();
            let signature = |fields: &[&prebindgen_conversions::Wire<JniWire>]| {
                fields
                    .iter()
                    .map(|w| w.kind.jvm_descriptor())
                    .collect::<String>()
            };
            let label = |fields: &[&prebindgen_conversions::Wire<JniWire>]| {
                if fields.is_empty() {
                    "Empty".into()
                } else {
                    format!(
                        "{}{}",
                        fields
                            .iter()
                            .take(3)
                            .map(|w| w.kind.kotlin_type().trim_end_matches('?'))
                            .collect::<Vec<_>>()
                            .join("_"),
                        fields.len()
                    )
                }
            };
            let short = names.name(
                "Return",
                &format!("{}_Error{}", label(&success), label(&domain)),
                &[&signature(&success), &signature(&domain)],
            )?;
            let content = format!(
                "package {prefix}\n\n{}",
                returns::capture(&short, &success, &domain)
            );
            if let Some(previous) = files.insert(
                format!("{}/{}.kt", prefix.replace('.', "/"), short),
                content.clone(),
            ) {
                if previous != content {
                    return Err("return capture class collision".into());
                }
            }
            raw_params.push(format!("returns: {short}"));
            kt_args.push("returnCapture".into());
            Some(short)
        } else {
            None
        };
        let failure = if let Some(kind) = &native_return {
            returns::binding_failure(&env, &return_sink, kind)
        } else {
            quote! {
                if let Some(result) = domain_output { result } else {
                    match ::prebindgen_jni_runtime::binding_packet(&mut #env, &e) {
                        Ok(result) => result.into_raw(),
                        Err(message) => { ::prebindgen_jni_runtime::fail(&mut #env, &message); std::ptr::null_mut() }
                    }
                }
            }
        };
        let native_signature_return = if matches!(
            native_return,
            Some(returns::NativeReturn::Unit | returns::NativeReturn::Callback)
        ) {
            TokenStream::new()
        } else {
            quote!(-> #native_result_type)
        };
        let success_tracking = native_return.as_ref().map(|kind| {
            let direct = if let returns::NativeReturn::Direct(wire) = kind {
                let empty = if wire.is_reference() {
                    quote!(std::ptr::null_mut())
                } else {
                    quote!(Default::default())
                };
                Some(quote!(let mut direct_output: #native_result_type = #empty;))
            } else {
                None
            };
            quote!(let mut success_transferred = false; #direct)
        });
        let receipt = has_consumes.then(|| quote!(
            if __pb_receipt_valid.get() {
                let count=__pb_input_consumed.get() as i64;
                let value=if outcome.is_ok() {count} else {-1-count};
                ::prebindgen_jni_runtime::write_input_receipt(&mut #env, &#ownership, value, outcome.is_err());
            }
        ));
        rust.extend(quote!{
   # [allow(clippy::let_and_return,clippy::needless_borrow, clippy::borrow_deref_ref, clippy::let_unit_value, clippy::unnecessary_cast, clippy::useless_conversion)]
   #[doc = "# Safety\nThe caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases."]
#[no_mangle]pub unsafe extern "system" fn #sym<'local>(mut #env: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,_class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,#(#params),*) #native_signature_return {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    #success_tracking
    #incoming_counter
    let __pb_receipt_valid=::core::cell::Cell::new(false);
    let outcome=::prebindgen_runtime::boundary(||{
     #reserve_outputs
     #body
    });
    #receipt
    match outcome {Ok(result)=>result,Err(e)=>{
        #failure
    }}
   }
  });
        native.push_str(&format!(
            "    @JvmStatic external fun {method}({}): {}\n",
            raw_params.join(", "),
            native_return
                .as_ref()
                .map_or("Array<Any?>", returns::NativeReturn::kotlin_type)
        ));
        let (mut generic, ret, end) = match delivered.len() {
            0 => ("", "Unit".into(), "return@run".into()),
            1 => ("", result_types[0].clone(), delivered[0].clone()),
            _ => {
                kt_params.push(format!("build: ({build_parameters}) -> R"));
                (
                    "<R> ",
                    if nullable_builder { "R?" } else { "R" }.into(),
                    format!("build({})", delivered.join(", ")),
                )
            }
        };
        if fold.is_some() {
            generic = "<A> ";
            kt_params.push("initial: A".into());
        }
        let failure = kotlin_context.failure;
        let result = kotlin_context.result;
        let discard_success = if cleanup.is_empty() || callback {
            String::new()
        } else {
            format!("if (returnCapture.discardSuccess) {{ val {failure} = IllegalArgumentException(returnCapture.message); {output_locals} {cleanup} }}")
        };
        let end = if cleanup.is_empty() {
            if output_locals.is_empty() && materialize.is_empty() {
                end
            } else {
                format!("{output_locals}{materialize}\n{end}")
            }
        } else {
            format!("{output_locals}        try {{\n{materialize}            {end}\n        }} catch ({failure}: Throwable) {{\n{cleanup}            throw {failure}\n        }}")
        };
        let argument_locals = kt_args.iter().enumerate().map(|(i, arg)| format!("val nativeArgument{i} = try {{ {arg} }} catch (failure: IllegalArgumentException) {{ throw {prefix}.HandleValidationFailure(failure.message ?: \"invalid input\") }}")).collect::<Vec<_>>().join("; ");
        let argument_names = (0..kt_args.len())
            .map(|i| format!("nativeArgument{i}"))
            .collect::<Vec<_>>()
            .join(", ");
        let call =
            format!("run {{ {argument_locals}; {prefix}.{harness}.{method}({argument_names}) }}");
        let call = if has_consumes {
            {
                let consume = consumed.join("; ");
                format!("val ownership = LongArray(1) {{ -1L }}\n        try {{ {call} }} finally {{ if (ownership[0] >= 0L) {{ val __pb_consume: ({prefix}.NativeHandle) -> Unit = {{ it.markConsumed() }}; {consume} }} else {{ var remaining = -1L - ownership[0]; val __pb_consume: ({prefix}.NativeHandle) -> Unit = {{ handle -> if (remaining > 0L) {{ handle.markConsumed(); remaining-- }} }}; {consume} }} }}")
            }
        } else {
            call
        };
        let build = if delivered.len() > 1 {
            kt_params.pop()
        } else {
            None
        };
        kt_params.push(format!("{binding_name}: {prefix}.JniErrorHandler<{ret}> = {prefix}.JniErrorHandler {{ message -> throw IllegalArgumentException(message) }}"));
        if let Some(error) = error {
            kt_params.push(error.parameter(&ret, exception));
        }
        if let Some(build) = build {
            kt_params.push(build);
        }
        if let Some(fold) = &fold {
            kt_params.push(fold.parameter.clone());
        }
        let call = handle_locks.wrap(&call);
        let call = if callback_cleanup {
            format!("try {{ {call} }} catch (failure: Throwable) {{ if (__pb_outputAccepted[0]) __pb_discard(failure); throw failure }}")
        } else {
            call
        };
        // A handler may return an existing owner. Joining that result with a
        // fresh wrapper on the JNI exception edge prevents HotSpot from scalar
        // replacing the wrapper even when validation never fails. Share the
        // capture's normal binding-error branch instead. No pointer transferred.
        let validation_failure = match native_return {
            Some(returns::NativeReturn::Direct(JniWire::RHandle { .. })) => {
                "returnCapture.bindingError(failure.message, false); 0L".to_owned()
            }
            _ => format!("return@run {binding_name}.run(failure.message)"),
        };
        let call = format!("try {{ {call} }} catch (failure: {prefix}.HandleValidationFailure) {{ {validation_failure} }}");
        let domain = if let Some(error) = error {
            let mut delivery = errors::delivery(error, &kotlin_context)?;
            if native_return.is_some() {
                let fields = error
                    .output()
                    .output_outcomes()
                    .success
                    .boundary_wires()
                    .collect::<Vec<_>>();
                let values = (0..fields.len())
                    .map(|i| format!("returnCapture.d{i}"))
                    .collect::<Vec<_>>();
                delivery =
                    returns::remap_text(&delivery, kotlin_context.result, &fields, 1, &values);
                format!("if (returnCapture.status == 3) return@run run {{ {delivery} }}")
            } else {
                format!("true -> {{ {delivery} }}")
            }
        } else {
            String::new()
        };
        let callback_failure = if callback_cleanup {
            format!("if (__pb_outputAccepted[0]) __pb_discard(IllegalArgumentException({result}[0] as String)); ")
        } else {
            String::new()
        };
        let native_call = if stateless_error {
            format!("val nativeResult = {call}\n    {end}")
        } else if native_return.is_some() {
            let callback_discard = if callback_cleanup {
                "if (__pb_outputAccepted[0]) __pb_discard(IllegalArgumentException(returnCapture.message));"
            } else {
                ""
            };
            format!("val nativeResult = {call}\n    if (returnCapture.status == 2) {{ {callback_discard}{discard_success}\n        return@run {binding_name}.run(returnCapture.message) }}\n    {domain}\n    {end}")
        } else {
            format!("val {result} = {call}\n    when ({result}[0]) {{\n        null -> {{ {end} }}\n        {domain}\n        is String -> {{ {callback_failure}{binding_name}.run({result}[0] as String) }}\n        else -> error(\"invalid native result channel\")\n    }}")
        };
        let mut native_call = if let Some(name) = &capture_name {
            format!("val returnCapture = {prefix}.{name}.acquire()\n    try {{\n{native_call}\n    }} finally {{ returnCapture.release() }}")
        } else {
            native_call
        };
        for finally in input_cleanup.into_iter().rev() {
            native_call.push_str(&finally);
        }
        let native_call = native_call
            .lines()
            .map(str::trim_end)
            .collect::<Vec<_>>()
            .join("\n");
        let overloads = overload_inputs.render(&kt_params, receiver_param, generic)?;
        if let Some(class) = placement.placement.class() {
            let Some(&(_, owner)) = member_classes.get(&(pkg.as_str(), class)) else {
                return Err(format!(
                    "missing pointer or data class for `{pkg}.{class}.{name}`"
                ));
            };
            class_members.entry((pkg, class)).or_default().push(
                owner,
                members::KotlinFunction {
                    throws: &throws,
                    generic,
                    name,
                    params: &kt_params,
                    ret: &ret,
                    body: &format!("{setup}{native_call}"),
                },
                &format!("__pb_{method}"),
                receiver_param,
                &overloads,
            )?;
        } else {
            let text = packages.entry(pkg.clone()).or_default();
            let identifier = kotlin_identifier(name);
            if placement.constant {
                if let Some(getter) = constant_names
                    .get(pkg.as_str())
                    .and_then(|names| constants::case_preserving_getter(name, names))
                {
                    text.push_str(&format!("@get:kotlin.jvm.JvmName(\"{getter}\")\n"));
                }
                text.push_str(&format!(
                    "public val {identifier}: {ret} by kotlin.lazy {{\n    val {binding_name} = {prefix}.JniErrorHandler<{ret}> {{ message -> kotlin.error(message ?: \"constant binding failed\") }}\n    run {{\n    {setup}{native_call}\n    }}\n}}\n\n"
                ));
            } else {
                text.push_str(&format!(
                    "{throws}public fun {generic}{identifier}({}): {ret} = run {{\n    {setup}{native_call}\n}}\n\n",
                    kt_params.join(", ")
                ));
                for overload in overloads {
                    text.push_str(&format!(
                        "{throws}public fun {generic}{identifier}({}): {ret} = {pkg}.{identifier}({})\n\n",
                        overload.params.join(", "), overload.arguments
                    ));
                }
            }
        }
    }
    let empty = members::KotlinMembers::default();
    for (class, mut text) in handle_files {
        let members = class_members
            .get(&(class.pkg.as_str(), class.name.as_str()))
            .unwrap_or(&empty);
        let contract = class.interfaces.render(
            true,
            &format!(
                "    public val isClosed: kotlin.Boolean\n    public fun take(): {}\n{}",
                class.name, members.contract
            ),
        );
        text = format!("package {}\n\n{contract}{text}", class.pkg);
        text.push_str(&members.body());
        text.push_str("}\n");
        members.write_class(&mut files, class, text)?;
    }
    for ty in flat.types.values() {
        if let Some(class) = &ty.metadata.class {
            if matches!(class.representation, ClassRepresentation::Data { .. }) {
                let members = class_members
                    .get(&(class.pkg.as_str(), class.name.as_str()))
                    .unwrap_or(&empty);
                let text = data::render_record(flat, class, &ty.ty, members)?;
                members.write_class(&mut files, class, text)?;
            }
        }
    }
    native.push_str("}\n");
    let native_path = format!("{}/{harness}.kt", prefix.replace('.', "/"));
    if files.insert(native_path, native).is_some() {
        return Err(format!(
            "Kotlin file collision for JNI harness `{prefix}.{harness}`"
        ));
    }
    for (pkg, body) in packages {
        facades.register(&pkg, "Functions")?;
        let body = body.trim_end();
        let path = format!("{}/Functions.kt", pkg.replace('.', "/"));
        if files
            .insert(
                path,
                format!("{}package {pkg}\n\n{body}\n", members::WRAPPER_SUPPRESS),
            )
            .is_some()
        {
            return Err("Kotlin file collision".into());
        }
    }
    for &(pkg, class) in class_members.keys() {
        facades.register(pkg, class)?;
    }
    let guards = &flat.guards;
    let getters = &flat.metadata.constant_getters;
    rust.extend(quote!(#(#getters)* #(#guards)*));
    Ok(JniGen {
        rust: prebindgen_conversions::rust_source(rust)?,
        kotlin: files,
    })
}

#[cfg(test)]
mod borrowing_tests;
#[cfg(test)]
mod canonical_tests;
#[cfg(test)]
mod declaration_api_tests;
#[cfg(test)]
mod input_contract_tests;
#[cfg(test)]
mod member_tests;
mod members;
#[cfg(test)]
mod output_contract_tests;
mod overloads;
#[cfg(test)]
mod overloads_tests;
#[cfg(test)]
mod tests;

fn kotlin_condition(condition: &prebindgen_declarations::Condition) -> String {
    if condition.0.is_empty() {
        return "true".into();
    }
    condition
        .0
        .iter()
        .map(|(tag, index)| format!("{tag} == {index}"))
        .collect::<Vec<_>>()
        .join(" && ")
}
fn native_handle(prefix: &str, gc_managed: bool) -> String {
    let source = include_str!("native_handle.kt").replace("PACKAGE", prefix);
    if gc_managed {
        source.replace(
            "internal fun markConsumed()",
            "internal open fun markConsumed()",
        )
    } else {
        source
    }
}

fn takes_input_owners(node: &JniInputWireNode) -> bool {
    node.wire_definitions()
        .any(|w| matches!(&w.kind,JniWire::RHandle{handle,..} if handle.access==Access::Move))
}

mod compilation;
/// Resolved conversion operations interpreted by this adapter.
pub mod operations;

pub use operations::{
    JniConstructorArguments, JniInput, JniInputArrow, JniInputBranch, JniInputConfig,
    JniInputConfigArrow, JniInputConfigBranch, JniInputConfigLeafOp, JniInputConfigOps,
    JniInputConfigUnary, JniInputFields, JniInputLeafOp, JniInputOps, JniInputUnary,
    JniNamedFields, JniOutput, JniOutputBranch, JniOutputConfig, JniOutputConfigBranch,
    JniOutputConfigLeafOp, JniOutputConfigOps, JniOutputConfigUnary, JniOutputLeafOp, JniOutputOps,
    JniOutputUnary, JniVariantFields,
};

mod declarations;
pub use declarations::*;

#[macro_export]
/// Select a source function and configure its binding in this adapter.
macro_rules! fun {
    ($name:ident) => {
        $crate::DeclJniFunction::new(
            $crate::__declaration_ident(stringify!($name)).expect("source identifier"),
        )
    };
    ($path:path) => {
        $crate::DeclJniFunction::new_path(stringify!($path))
    };
}

/// Traits for constructing and inspecting this adapter's conversion trees.
pub mod prelude {
    pub use crate::{
        JniBulkExpansion, JniFunctionOverloads, JniInputConfigExt, JniInputExpansion, JniInputExt,
        JniInputOverloads, JniOutputConfigExt, JniOutputExpansion, JniOutputExt,
    };
}

use prebindgen_conversions::FunctionConversions as _;

#[cfg(test)]
fn test_export<'a>(
    flat: &'a JniBindings,
    name: &str,
) -> prebindgen_conversions::BoundFunction<'a, JniInputConverter, JniOutputConverter, JniFunction> {
    bindings::views(flat)
        .unwrap()
        .into_iter()
        .find(|f| f.name == name)
        .expect("prepared export")
}

#[cfg(test)]
mod source_facts_tests;

#[cfg(test)]
mod bulk_scope_tests;
