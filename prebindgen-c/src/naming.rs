//! Project naming for the public C API.

use crate::Result;
use std::rc::Rc;

/// The role of a name in the public C API.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CNameKind {
    /// An exported function, constant getter, or generated owner accessor.
    Function,
    /// A named opaque, enum, or typed error representation.
    Type,
    /// A typed destructor.
    Destructor,
    /// A tagged value's move operation.
    Take,
    /// A callback carrier, shared by uses of the same wire signature.
    Callback,
    /// A built-in buffer or error release function.
    Release,
}

type Policy = dyn Fn(CNameKind, &str, &str) -> String;

#[derive(Clone, Default)]
pub(crate) struct Naming(Option<Rc<Policy>>);

impl std::fmt::Debug for Naming {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Naming")
            .field("custom", &self.0.is_some())
            .finish()
    }
}

impl Naming {
    pub(crate) fn new(policy: impl Fn(CNameKind, &str, &str) -> String + 'static) -> Self {
        Self(Some(Rc::new(policy)))
    }

    pub(crate) fn apply(&self, kind: CNameKind, base: &str, default: String) -> String {
        match &self.0 {
            Some(policy) => policy(kind, base, &default),
            None => default,
        }
    }
}

pub(crate) fn validate(name: &str) -> Result<()> {
    if name == "_"
        || name.starts_with("__")
        || !name
            .as_bytes()
            .first()
            .is_some_and(|byte| byte.is_ascii_alphabetic() || *byte == b'_')
        || name
            .bytes()
            .any(|byte| !byte.is_ascii_alphanumeric() && byte != b'_')
        || crate::tagged::is_c_keyword(name)
    {
        return Err(format!("invalid public C identifier `{name}`"));
    }
    Ok(())
}

pub(crate) struct Export {
    pub(crate) name: String,
    pub(crate) attribute: syn::Attribute,
    pub(crate) rust: syn::Ident,
}

impl Export {
    // Keep existing Rust names for unchanged exports. Custom linker names
    // such as `drop` must not shadow names in generated Rust bodies.
    pub(crate) fn new(name: String, default: &str) -> Result<Self> {
        validate(&name)?;
        let (attribute, rust) = if name == default {
            (
                syn::parse_quote!(#[no_mangle]),
                prebindgen_declarations::ident(&name)?,
            )
        } else {
            (
                syn::parse_quote!(#[export_name = #name]),
                quote::format_ident!("__pb_export_{name}"),
            )
        };
        Ok(Self {
            name,
            attribute,
            rust,
        })
    }
}

pub(crate) fn reserve(
    symbols: &mut std::collections::BTreeSet<String>,
    name: &str,
    collision: &str,
) -> Result<()> {
    validate(name)?;
    if !symbols.insert(name.into()) {
        return Err(format!("{collision}: `{name}`"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{fun, CBindings, Cbindgen};
    use syn::parse_quote;

    fn model(source: &str) -> CBindings {
        CBindings::parse(
            syn::parse_file(source)
                .unwrap()
                .items
                .into_iter()
                .map(|item| (item, Default::default())),
        )
        .unwrap()
    }

    #[test]
    fn policy_and_literal_aliases_survive_staged_preparation() {
        let flat = Cbindgen::new(model(
            "pub type Item = String;
             pub enum Code { Good, Bad }
             pub fn read(value: &Item, callback: impl Fn(Code)) -> i64 {}
             pub fn checked() -> Result<i64, String> {}
             pub fn message(value: &String) -> String {}",
        ))
        .prefix("api")
        .function(fun!(read))
        .function(fun!(read).name("literal"))
        .function(fun!(checked).name("try_it"))
        .error_mapper(parse_quote!(String), fun!(message))
        .opaque_ptr("item", parse_quote!(Item))
        .enum_type("code", parse_quote!(Code))
        .naming_policy(|kind, base, default| match kind {
            CNameKind::Function => format!("project_{base}"),
            CNameKind::Type => format!("{base}_t"),
            CNameKind::Destructor => format!("{base}_destroy"),
            CNameKind::Callback => "code_listener_t".into(),
            CNameKind::Release => format!("project_{base}"),
            _ => default.into(),
        });
        let generated = flat
            .prepare()
            .and_then(|flat| crate::generate(&flat))
            .unwrap();
        for declaration in [
            "typedef struct item_t item_t;",
            "void item_destroy(item_t *ptr);",
            "#define code_t_Good ((code_t)(0))",
            "typedef code_listener_t project_read_callback;",
            "typedef code_listener_t api_literal_callback;",
            "void project_free_error(char *error);",
            "bool api_try_it(int64_t *out0, char * *error);",
        ] {
            assert!(generated.header.contains(declaration), "{declaration}");
        }
        assert!(generated
            .header
            .contains("int64_t project_read(const item_t *"));
        assert!(generated
            .header
            .contains("int64_t api_literal(const item_t *"));
        assert!(generated.rust.contains("#[export_name = \"project_read\"]"));
        assert!(generated.rust.contains("fn api_literal("));
        assert!(!generated.header.contains("int64_t api_read("));
    }

    #[test]
    fn policy_reports_invalid_names_and_collisions_with_literal_exports() {
        for name in ["", "9name", "a-b", "switch", "__pb_read", "r#read"] {
            let error = Cbindgen::new(model("pub fn read() {}"))
                .function(fun!(read))
                .naming_policy(move |kind, _, default| {
                    if kind == CNameKind::Function {
                        name.into()
                    } else {
                        default.into()
                    }
                })
                .build()
                .err()
                .unwrap();
            assert!(error.contains(&format!("invalid public C identifier `{name}`")));
        }
        let error = Cbindgen::new(model("pub fn first() {} pub fn second() {}"))
            .function(fun!(first).name("alias"))
            .function(fun!(second))
            .naming_policy(|kind, _, default| {
                if kind == CNameKind::Function {
                    "pb_alias".into()
                } else {
                    default.into()
                }
            })
            .build()
            .err()
            .unwrap();
        assert_eq!(error, "duplicate C export: `pb_alias`");
    }
}
