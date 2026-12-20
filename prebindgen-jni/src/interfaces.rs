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

// Kotlin/JVM imports AutoCloseable and aliases the Java interface.
fn auto_closeable(name: &str) -> bool {
    matches!(
        name,
        "AutoCloseable" | "java.lang.AutoCloseable" | "kotlin.AutoCloseable"
    )
}

impl Declaration {
    pub(crate) fn resolve(
        self,
        pkg: &str,
        class: &str,
        naming: &naming::Naming,
    ) -> Result<Interfaces> {
        let generated = self
            .enabled
            .then(|| self.name.unwrap_or_else(|| naming.interface(pkg, class)));
        if let Some(name) = &generated {
            validate_class_name(name)?;
            if name == "AutoCloseable" {
                return Err(
                    "generated interface `AutoCloseable` would shadow the Kotlin close contract"
                        .into(),
                );
            }
        }
        let mut seen = BTreeSet::new();
        for name in generated.iter().chain(&self.implements) {
            validate_package(name)?;
            let qualified = if auto_closeable(name) {
                "java.lang.AutoCloseable".into()
            } else if name.contains('.') {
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

    pub(crate) fn render(&self, closeable: bool, members: &str) -> String {
        let Some(name) = &self.generated else {
            return String::new();
        };
        let base = if closeable { " : AutoCloseable" } else { "" };
        format!("public interface {name}{base} {{\n{members}}}\n\n")
    }
}

impl Class {
    pub(crate) fn supertypes(&self, native_base: Option<&str>) -> String {
        // Only resolved sealed classes know whether their variants need close().
        // Handles inherit it from NativeHandle. Sealed values inherit it from
        // their generated contract when present, otherwise directly.
        let sealed_owner = matches!(
            self.representation,
            ClassRepresentation::Sealed {
                has_handles: true,
                ..
            }
        );
        let inherited_close = native_base.is_some() || sealed_owner;
        let api = self.interfaces.generated.as_deref();
        let close = (sealed_owner && api.is_none()).then_some("AutoCloseable");
        let extra = self
            .interfaces
            .implements
            .iter()
            .map(String::as_str)
            .filter(|name| !(inherited_close && auto_closeable(name)));
        let types = native_base
            .into_iter()
            .chain(close)
            .chain(api)
            .chain(extra)
            .collect::<Vec<_>>();
        if types.is_empty() {
            String::new()
        } else {
            format!(" : {}", types.join(", "))
        }
    }
}

// Top-level functions and properties create a JVM class named after the
// capitalized file stem plus Kt. A file containing only types has no facade.
pub(crate) fn validate_facades<'a, I, O>(
    flat: &JniBindings<I, O>,
    files: &BTreeMap<String, String>,
    wrappers: impl Iterator<Item = (&'a str, &'a str)>,
) -> Result<()> {
    let mut names = BTreeSet::new();
    let module = &flat.metadata;
    let classes = flat
        .types
        .values()
        .filter_map(|ty| ty.metadata.class.as_ref());
    let declarations = classes.flat_map(|class| {
        std::iter::once(&class.name)
            .chain(&class.interfaces.generated)
            .map(|name| (class.pkg.as_str(), name))
    });
    for (pkg, name) in
        declarations.chain(std::iter::once((module.package.as_str(), &module.harness)))
    {
        let Some(stem) = name.strip_suffix("Kt") else {
            continue;
        };
        if matches!(
            stem,
            "NativeHandle" | "GcNativeHandle" | "Functions" | "PayloadTags"
        ) && files.contains_key(&format!("{}/{stem}.kt", pkg.replace('.', "/")))
        {
            return Err(facade_collision(pkg, stem));
        }
        names.insert((pkg, stem));
    }
    if !names.is_empty() {
        for (pkg, class) in wrappers {
            let mut stem = class.to_owned();
            // The declaration validator accepts ASCII identifiers only.
            stem[..1].make_ascii_uppercase();
            if names.contains(&(pkg, stem.as_str())) {
                return Err(facade_collision(pkg, &stem));
            }
        }
    }
    Ok(())
}

fn facade_collision(pkg: &str, stem: &str) -> String {
    format!("generated name `{pkg}.{stem}Kt` conflicts with the JVM file facade")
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
