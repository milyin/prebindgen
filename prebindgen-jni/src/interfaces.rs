//! Class-level Kotlin contracts. Keep defaults in the same file as their private helpers.
use super::*;

#[derive(Clone, Default)]
pub(crate) struct Declaration {
    enabled: bool,
    name: Option<String>,
    implements: Vec<String>,
}

macro_rules! class_interfaces {
    ($($decl:ty),+) => {$(
        impl $decl {
            /// Generate a Kotlin interface for the public instance members and implement it.
            /// Defaults to the final class name followed by `Api`. Companion factories
            /// stay on the class. Ownership and error handling are unchanged.
            pub fn interface(mut self) -> Self {
                self.interfaces.enabled = true;
                self
            }

            /// Enable the generated interface and set its literal short name in the class package.
            pub fn interface_name(mut self, name: impl Into<String>) -> Self {
                self.interfaces.name = Some(name.into());
                self.interface()
            }

            /// Add a same-package or fully qualified Kotlin interface. Repeat for several.
            /// For default methods using generated members, extend this class's generated
            /// interface in your Kotlin code. Kotlin checks external declarations at compile time.
            pub fn implements(mut self, name: impl Into<String>) -> Self {
                self.interfaces.implements.push(name.into());
                self
            }
        }
    )+};
}
class_interfaces!(
    DeclJniPtrClass,
    DeclJniDataClass,
    DeclJniEnumClass,
    DeclJniSealedClass
);

#[derive(Clone, Debug, Default)]
pub(crate) struct Interfaces {
    pub(crate) generated: Option<String>,
    implements: Vec<String>,
}

impl Declaration {
    pub(crate) fn resolve(self, pkg: &str, class: &str) -> Result<Interfaces> {
        let generated = self
            .enabled
            .then(|| self.name.unwrap_or_else(|| format!("{class}Api")));
        if let Some(name) = &generated {
            validate_class_name(name)?;
        }
        let mut seen = BTreeSet::new();
        for name in generated.iter().chain(&self.implements) {
            validate_package(name)?;
            let qualified = if name.contains('.') {
                name.clone()
            } else {
                format!("{pkg}.{name}")
            };
            if qualified == format!("{pkg}.{class}") || !seen.insert(qualified) {
                return Err(format!(
                    "self or duplicate Kotlin supertype `{name}` on `{pkg}.{class}`"
                ));
            }
        }
        Ok(Interfaces {
            generated,
            implements: self.implements,
        })
    }
}

impl Interfaces {
    pub(crate) fn modifier(&self) -> &'static str {
        if self.generated.is_some() {
            "override "
        } else {
            ""
        }
    }

    pub(crate) fn supertypes(&self, base: Option<&str>) -> String {
        let types = base
            .into_iter()
            .chain(
                self.generated
                    .iter()
                    .chain(&self.implements)
                    .map(String::as_str),
            )
            .collect::<Vec<_>>();
        if types.is_empty() {
            String::new()
        } else {
            format!(" : {}", types.join(", "))
        }
    }

    pub(crate) fn render(&self, closeable: bool, members: &str) -> String {
        let Some(name) = &self.generated else {
            return String::new();
        };
        let base = if closeable { " : AutoCloseable" } else { "" };
        format!("public interface {name}{base} {{\n{members}}}\n\n")
    }
}

pub(crate) fn validate_method(api: &str, name: &str, params: &[String]) -> Result<()> {
    // Kotlin's static $default method takes the dispatch receiver,
    // all public arguments, one mask per 32 parameters and a marker.
    // Every JNI method has at least the default binding handler.
    let wide = params
        .iter()
        .filter(|param| {
            let ty = overloads::parameter_type(param);
            matches!(
                ty.strip_prefix("kotlin.").unwrap_or(ty),
                "Long" | "ULong" | "Double"
            )
        })
        .count();
    let slots = 1 + params.len() + wide + params.len().div_ceil(32) + 1;
    if slots > 255 {
        return Err(format!("Kotlin interface `{api}.{name}` default dispatch needs {slots} JVM parameter slots; the limit is 255"));
    }
    Ok(())
}
