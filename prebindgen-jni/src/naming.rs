//! Apply project naming defaults once, when declarations acquire their Kotlin placement.
use super::*;

pub(crate) const DEFAULT_HARNESS: &str = "JNINative";
type HarnessHook = Box<dyn FnOnce(&str) -> String + Send + Sync>;
type NameHook = Box<dyn Fn(&str, &str) -> String + Send + Sync>;
type MemberHook = Box<dyn Fn(&str, &str, &str) -> String + Send + Sync>;

#[derive(Default)]
pub(super) struct Naming {
    harness: Option<HarnessHook>,
    function: Option<NameHook>,
    pointer: Option<NameHook>,
    data: Option<NameHook>,
    enumeration: Option<NameHook>,
    interface: Option<NameHook>,
    member: Option<MemberHook>,
}

impl JniGenBuilder {
    /// Name the root package's internal JNI object. Receives the default `JNINative`.
    /// Its name also determines the native export symbols and row keep rules.
    pub fn set_harness_name_mangle(
        mut self,
        mangle: impl FnOnce(&str) -> String + Send + Sync + 'static,
    ) -> Self {
        self.naming.harness = Some(Box::new(mangle));
        self
    }

    /// Name package functions from the qualified Kotlin package and camel-cased Rust name.
    pub fn set_fun_name_mangle(
        mut self,
        mangle: impl Fn(&str, &str) -> String + Send + Sync + 'static,
    ) -> Self {
        self.naming.function = Some(Box::new(mangle));
        self
    }

    /// Name handle classes from the qualified Kotlin package and short Rust type name.
    pub fn set_ptr_class_name_mangle(
        mut self,
        mangle: impl Fn(&str, &str) -> String + Send + Sync + 'static,
    ) -> Self {
        self.naming.pointer = Some(Box::new(mangle));
        self
    }

    /// Name data classes from the qualified Kotlin package and short Rust type name.
    pub fn set_data_class_name_mangle(
        mut self,
        mangle: impl Fn(&str, &str) -> String + Send + Sync + 'static,
    ) -> Self {
        self.naming.data = Some(Box::new(mangle));
        self
    }

    /// Name fieldless and payload enums from the qualified Kotlin package and short Rust type name.
    pub fn set_enum_name_mangle(
        mut self,
        mangle: impl Fn(&str, &str) -> String + Send + Sync + 'static,
    ) -> Self {
        self.naming.enumeration = Some(Box::new(mangle));
        self
    }

    /// Name generated `.interface()` contracts from the package and final class name.
    /// Defaults to appending `Api`. A literal `.interface_name(...)` bypasses this hook.
    pub fn set_interface_name_mangle(
        mut self,
        mangle: impl Fn(&str, &str) -> String + Send + Sync + 'static,
    ) -> Self {
        self.naming.interface = Some(Box::new(mangle));
        self
    }

    /// Set the default name policy for instance methods and companion factories.
    ///
    /// The arguments are the qualified Kotlin package, final short class name,
    /// and camel-cased Rust function name. Explicit `.name(...)` takes precedence.
    pub fn set_method_name_mangle(
        mut self,
        mangle: impl Fn(&str, &str, &str) -> String + Send + Sync + 'static,
    ) -> Self {
        self.naming.member = Some(Box::new(mangle));
        self
    }
}

impl Naming {
    pub(super) fn take_harness(&mut self) -> String {
        self.harness
            .take()
            .map_or_else(|| DEFAULT_HARNESS.into(), |hook| hook(DEFAULT_HARNESS))
    }

    pub(super) fn class(&self, pkg: &str, class: &DeclJniClass) -> Result<String> {
        if let Some(name) = class.name() {
            return Ok(name.clone());
        }
        let syn::Type::Path(path) = class.ty() else {
            return Err("class needs a name".into());
        };
        let default = path.path.segments.last().unwrap().ident.to_string();
        let hook = match class {
            DeclJniClass::Ptr(_) => &self.pointer,
            DeclJniClass::Data(_) => &self.data,
            DeclJniClass::Enum(_) | DeclJniClass::Sealed(_) => &self.enumeration,
            DeclJniClass::Callback(_) => unreachable!("callbacks have their own naming rules"),
        };
        Ok(match hook {
            Some(mangle) => mangle(pkg, &default),
            None => default,
        })
    }

    pub(super) fn interface(&self, pkg: &str, class: &str) -> String {
        match &self.interface {
            Some(mangle) => mangle(pkg, class),
            None => format!("{class}Api"),
        }
    }

    pub(super) fn function(&self, pkg: &str, class: Option<&str>, rust_name: &str) -> String {
        let default = camel(rust_name);
        match class {
            Some(owner) => match &self.member {
                Some(mangle) => mangle(pkg, owner, &default),
                None => default,
            },
            None => match &self.function {
                Some(mangle) => mangle(pkg, &default),
                None => default,
            },
        }
    }
}
