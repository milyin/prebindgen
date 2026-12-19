//! Constant declarations share the ordinary nullary JNI output conversion.
use super::*;

#[derive(Clone, Debug)]
enum Value {
    Source,
    Function(String),
    Local(syn::Type, syn::Path),
    Expression(syn::Type, syn::Expr),
}

/// A lazy Kotlin property backed by a captured or binding-local Rust value.
#[derive(Clone, Debug)]
pub struct DeclJniConstant {
    source: String,
    name: String,
    value: Value,
}

impl DeclJniConstant {
    /// Select a named Rust constant with the same default Kotlin name.
    pub fn new(source: impl Into<String>) -> Self {
        let source = source.into();
        Self {
            name: source.trim_start_matches("r#").to_owned(),
            source,
            value: Value::Source,
        }
    }

    /// Override the Kotlin property name.
    ///
    /// If two constants in one package would share a JVM getter because their
    /// names differ in the case of the first letter, the lowercase property
    /// gets a case-preserving JVM getter (for example, `foo` gets `getfoo`).
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// Evaluate a captured nullary function with its declared Rust return type.
    pub fn fun(self, function: DeclJniFunction) -> Self {
        self.with_source(Value::Function(function.source_name()))
    }

    /// Evaluate a binding-local nullary function with an explicit Rust return type.
    pub fn with(self, ty: syn::Type, function: syn::Path) -> Self {
        self.with_source(Value::Local(ty, function))
    }

    /// Evaluate a binding-local Rust expression with an explicit Rust type.
    ///
    /// With one capture directory its public names are in scope. With multiple
    /// directories, qualify source names with their Rust crate paths.
    /// Rust paths may also refer to the binding crate.
    pub fn expr(self, ty: syn::Type, expr: syn::Expr) -> Self {
        self.with_source(Value::Expression(ty, expr))
    }

    fn with_source(mut self, value: Value) -> Self {
        assert!(
            matches!(self.value, Value::Source),
            "constant `{}`: value source already set",
            self.name
        );
        self.value = value;
        self
    }

    pub(crate) fn source_constant(&self) -> Option<String> {
        matches!(self.value, Value::Source).then(|| self.source.clone())
    }

    pub(crate) fn source_function(&self) -> Option<String> {
        match &self.value {
            Value::Function(name) => Some(name.clone()),
            _ => None,
        }
    }

    pub(crate) fn explicit_type(&self) -> Option<syn::Type> {
        match &self.value {
            Value::Local(ty, _) | Value::Expression(ty, _) => Some(ty.clone()),
            _ => None,
        }
    }

    pub(crate) fn install(
        self,
        flat: &mut JniBindings,
        names: &mut names::Names,
        module: Option<&syn::Path>,
        package: &str,
        order: usize,
    ) -> Result<()> {
        validate_name(&self.name)?;
        let result = (|| {
            let (ty, expr) = match self.value {
                Value::Source => {
                    let constant = flat.constant(&self.source)?;
                    let path = &constant.path;
                    (constant.ty.clone(), syn::parse_quote!(#path))
                }
                Value::Function(function) => {
                    let function = flat.function(&function)?;
                    if !function.params.is_empty() {
                        return Err("a constant function must be nullary".into());
                    }
                    let path = &function.path;
                    (function.ret.ty.clone(), syn::parse_quote!(#path()))
                }
                Value::Local(ty, path) => (ty, syn::parse_quote!(#path())),
                Value::Expression(ty, expr) => {
                    let expr = match module {
                        Some(module) => syn::parse_quote!({
                            #[allow(unused_imports)]
                            use #module::*;
                            #expr
                        }),
                        None => expr,
                    };
                    (ty, expr)
                }
            };
            let name = names.name(
                "__pb_constant",
                &self.name.to_ascii_lowercase(),
                &[package, &self.name],
            )?;
            let getter = prebindgen_declarations::install_value_getter(
                flat,
                format_ident!("{name}"),
                &ty,
                &expr,
            )?;
            flat.metadata.constant_getters.push(getter);
            bindings::install(
                flat,
                DeclJniFunction::new(format_ident!("{name}")),
                Some(JniFunction {
                    package: package.into(),
                    name: self.name.clone(),
                    order,
                    constant: true,
                    ..Default::default()
                }),
            )
        })();
        result.map_err(|error| format!("constant `{package}.{}`: {error}", self.name))
    }
}

pub(crate) fn case_preserving_getter(name: &str, names: &BTreeSet<&str>) -> Option<String> {
    // Constant names are validated ASCII identifiers.
    let first = name.as_bytes()[0];
    // Kotlin uses the property name itself as the getter for names such as
    // isReady and is_Ready. Their capitalized counterparts get the "get" prefix.
    let uses_is_prefix = name.starts_with("is")
        && name
            .as_bytes()
            .get(2)
            .is_some_and(|c| !c.is_ascii_lowercase());
    if !first.is_ascii_lowercase() || uses_is_prefix {
        return None;
    }
    let capitalized = format!("{}{}", first.to_ascii_uppercase() as char, &name[1..]);
    names
        .contains(capitalized.as_str())
        .then(|| format!("get{name}"))
}

// Keep the source-type restriction even if a configured conversion replaces
// the opaque handle with a value wire.
pub(crate) fn has_handle_type(types: &metadata::JniTypes, mut ty: &syn::Type) -> bool {
    loop {
        ty = match ty {
            syn::Type::Reference(reference) => &reference.elem,
            _ => match prebindgen_flat::option_inner(ty)
                .or_else(|| prebindgen_flat::sequence_parts(ty).map(|(element, _)| element))
            {
                Some(inner) => inner,
                None => return metadata::source_handle(types, ty).is_ok(),
            },
        };
    }
}

#[macro_export]
/// Select a named source constant or name a Kotlin value to configure with
/// [`DeclJniConstant::fun`], [`DeclJniConstant::with`] or [`DeclJniConstant::expr`].
macro_rules! constant {
    ($name:ident) => {
        $crate::DeclJniConstant::new(stringify!($name))
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    fn generate(source: &str, package: DeclJniPackage) -> Result<JniGen> {
        JniGen::builder()
            .items(
                syn::parse_file(source)
                    .unwrap()
                    .items
                    .into_iter()
                    .map(|item| (item, Default::default())),
            )
            .set_package_prefix("test.api")
            .package(package)
            .build()
    }

    #[test]
    fn selected_values_are_lazy_and_reuse_the_source_path() {
        let bindings = generate(
            "pub const VALUE: u64 = private_value();
             pub const SKIPPED: Unsupported = never_called();
             #[cfg(any())] const _: () = assert!(false);
             pub fn runtime() -> String { String::new() }",
            package!("values")
                .constant(constant!(VALUE).name("MAX_UNSIGNED"))
                .constant(constant!(RUNTIME).fun(fun!(runtime)))
                .constant(constant!(LOCAL).with(parse_quote!(i64), parse_quote!(crate::local)))
                .constant(constant!(EXPR).expr(parse_quote!(String), parse_quote!(format!("x"))))
                .fun(fun!(runtime)),
        )
        .unwrap();
        let kotlin = &bindings.kotlin["test/api/values/Functions.kt"];
        assert!(kotlin.contains("public val MAX_UNSIGNED: ULong by kotlin.lazy"));
        assert!(kotlin.contains("public val RUNTIME: String by kotlin.lazy"));
        assert!(kotlin.contains("public val LOCAL: Long by kotlin.lazy"));
        assert!(kotlin.contains("public val EXPR: String by kotlin.lazy"));
        let baseline = generate(
            "pub fn runtime() -> String { String::new() }",
            package!("values").fun(fun!(runtime)),
        )
        .unwrap();
        let signature = |text: &str| {
            text.lines()
                .find(|line| line.starts_with("public fun runtime("))
                .unwrap()
                .to_owned()
        };
        assert_eq!(
            signature(kotlin),
            signature(&baseline.kotlin["test/api/values/Functions.kt"]),
        );
        assert!(bindings.rust.contains("crate::VALUE"));
        assert!(bindings.rust.contains("crate::local()"));
        assert!(bindings
            .rust
            .contains("#[cfg(any())]\nconst _: () = assert!(false);"));
        assert!(!bindings.rust.contains("private_value"));
        assert!(!bindings.rust.contains("SKIPPED"));
    }

    #[test]
    fn rejects_non_nullary_and_result_sources() {
        for (params, output, expected) in [
            ("value: i64", "i64", "must be nullary"),
            ("", "Result<i64, String>", "cannot return Result"),
        ] {
            let error = generate(
                &format!("pub fn source({params}) -> {output} {{ todo!() }}"),
                package!().constant(constant!(VALUE).fun(fun!(source))),
            )
            .err()
            .unwrap();
            assert!(error.contains(expected), "{error}");
        }
    }

    #[test]
    fn rejects_handles_in_all_value_sources_and_nested_outputs() {
        let source = "pub type Handle = String;
                      pub struct Record { pub handle: Option<Handle> }
                      pub const HANDLE: Handle = String::new();
                      pub fn owned() -> Record { todo!() }";
        for declaration in [
            constant!(HANDLE),
            constant!(NESTED).fun(fun!(owned)),
            constant!(EXPR).expr(parse_quote!(Handle), parse_quote!(String::new())),
            constant!(LOCAL).with(parse_quote!(Handle), parse_quote!(crate::local)),
        ] {
            let error = generate(
                source,
                package!()
                    .class(ptr_class!(Handle))
                    .class(data_class!(Record))
                    .constant(declaration),
            )
            .err()
            .unwrap();
            assert!(error.contains("non-handle value"), "{error}");
        }
    }

    #[test]
    #[should_panic(expected = "value source already set")]
    fn rejects_multiple_value_sources() {
        let _ = constant!(VALUE)
            .fun(fun!(source))
            .expr(parse_quote!(i64), parse_quote!(1));
    }
}
