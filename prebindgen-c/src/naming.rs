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

// These names can already be in scope through the mandatory stdint.h,
// stddef.h and stdbool.h includes. Check final spellings, including companions.
pub(crate) fn check_header_names(symbols: &std::collections::BTreeSet<String>) -> Result<()> {
    for name in symbols {
        if mandatory_header_identifier(name) {
            return Err(format!(
                "public C identifier `{name}` conflicts with a standard header"
            ));
        }
    }
    Ok(())
}

pub(crate) fn mandatory_header_identifier(name: &str) -> bool {
    if matches!(
        name,
        "size_t"
            | "ptrdiff_t"
            | "max_align_t"
            | "wchar_t"
            | "nullptr_t"
            | "rsize_t"
            | "offsetof"
            | "NULL"
            | "std"
            | "bool"
            | "true"
            | "false"
            | "PTRDIFF_MIN"
            | "PTRDIFF_MAX"
            | "PTRDIFF_WIDTH"
            | "SIZE_MAX"
            | "SIZE_WIDTH"
            | "RSIZE_MAX"
            | "SIG_ATOMIC_MIN"
            | "SIG_ATOMIC_MAX"
            | "SIG_ATOMIC_WIDTH"
            | "WCHAR_MIN"
            | "WCHAR_MAX"
            | "WCHAR_WIDTH"
            | "WINT_MIN"
            | "WINT_MAX"
            | "WINT_WIDTH"
    ) {
        return true;
    }

    // stdint.h permits integer typedefs and companion macros for extended widths.
    let width = |part: &str| {
        matches!(part.as_bytes().first(), Some(b'1'..=b'9'))
            && part.bytes().all(|byte| byte.is_ascii_digit())
    };
    if let Some(base) = name.strip_suffix("_t") {
        return ["uint", "int"].into_iter().any(|stem| {
            base.strip_prefix(stem).is_some_and(|part| {
                matches!(part, "ptr" | "max")
                    || width(
                        part.strip_prefix("_least")
                            .or_else(|| part.strip_prefix("_fast"))
                            .unwrap_or(part),
                    )
            })
        });
    }
    let Some((base, suffix)) = name.rsplit_once('_') else {
        return false;
    };
    ["UINT", "INT"].into_iter().any(|stem| {
        base.strip_prefix(stem).is_some_and(|part| {
            let extended = part
                .strip_prefix("_LEAST")
                .or_else(|| part.strip_prefix("_FAST"));
            match suffix {
                "MAX" | "WIDTH" => matches!(part, "PTR" | "MAX") || width(extended.unwrap_or(part)),
                "MIN" => {
                    stem == "INT"
                        && (matches!(part, "PTR" | "MAX") || width(extended.unwrap_or(part)))
                }
                "C" => part == "MAX" || width(part),
                _ => false,
            }
        })
    })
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
    fn callback_header(name: &'static str) -> Result<crate::CGeneration> {
        Cbindgen::new(model(
            "pub enum Code { Good, Bad } pub fn call(callback: impl Fn(i64, Code)) {}",
        ))
        .enum_type("code", parse_quote!(Code))
        .function(fun!(call))
        .naming_policy(move |kind, _, default| {
            if kind == CNameKind::Type {
                name.into()
            } else {
                default.into()
            }
        })
        .build()
    }

    fn rows_header() -> crate::CGeneration {
        use crate::{COutputConfig, COutputConfigExt, COutputUnary};
        use prebindgen_declarations::{ProjectionMode, SequenceDelivery};

        let copied_rows = || COutputConfig::Unary {
            operation: COutputUnary::Sequence {
                delivery: SequenceDelivery::Value,
                mode: Some(ProjectionMode::Borrowed),
            },
            child: Box::new(COutputConfig::auto()),
        };
        Cbindgen::new(model(
            "pub fn rows() -> &'static [bool] {} pub fn other() -> &'static [bool] {}",
        ))
        .function(fun!(rows).output(copied_rows()))
        .panic()
        .function(fun!(other).name("rows").output(copied_rows()))
        .panic()
        .naming_policy(|kind, base, default| {
            if kind == CNameKind::Function {
                format!("project_{base}")
            } else {
                default.into()
            }
        })
        .build()
        .unwrap()
    }

    #[test]
    fn collection_companions_follow_the_final_export_names() {
        let generated = rows_header();
        for name in ["pb_rows", "project_rows"] {
            assert!(generated
                .header
                .contains(&format!("{name}_ret_w0_rows {name}(void);")));
            assert!(generated.header.contains(&format!(
                "void {name}_ret_w0_rows_free({name}_ret_w0_rows rows);"
            )));
        }
        assert!(generated.rust.contains("pub struct __PbRow_rows_ret_w0"));
        assert!(generated
            .rust
            .contains("pub struct __PbExportRow_project_rows_ret_w0"));
    }

    #[test]
    fn callback_parameter_names_preserve_typedef_visibility() {
        for (typedef, signature) in [
            (
                "code_t",
                "void (*run)(void *context, int64_t arg0, code_t arg1);",
            ),
            (
                "context",
                "void (*run)(void *, int64_t arg0, context arg1);",
            ),
            ("arg0", "void (*run)(void *context, int64_t, arg0 arg1);"),
        ] {
            let generated = callback_header(typedef).unwrap();
            assert!(generated.header.contains(signature), "{signature}");
        }
    }

    #[test]
    fn final_names_respect_mandatory_header_identifiers() {
        for name in [
            "uint8_t",
            "uint_fast16_t",
            "ptrdiff_t",
            "max_align_t",
            "offsetof",
            "INTMAX_C",
        ] {
            assert_eq!(
                callback_header(name).err().unwrap(),
                format!("public C identifier `{name}` conflicts with a standard header")
            );
        }
        let error = Cbindgen::new(model("pub enum Code { MAX }"))
            .enum_type("code", parse_quote!(Code))
            .naming_policy(|kind, _, default| {
                if kind == CNameKind::Type {
                    "UINT8".into()
                } else {
                    default.into()
                }
            })
            .build()
            .err()
            .unwrap();
        assert_eq!(
            error,
            "public C identifier `UINT8_MAX` conflicts with a standard header"
        );

        let generated = Cbindgen::new(model("pub enum Code { Good } pub fn call() {}"))
            .enum_type("uint8_t", parse_quote!(Code))
            .function(fun!(call).name("size_t"))
            .build()
            .unwrap();
        assert!(generated.header.contains("typedef int32_t pb_uint8_t;"));
        assert!(generated.header.contains("void pb_size_t(void);"));
        assert!(callback_header("uint8_t_value").is_ok());
    }

    fn tagged_payload_header(name: &'static str) -> crate::CGeneration {
        Cbindgen::new(model(
            "pub enum Code { Good, Bad }
             pub enum Event { One { code: Code }, Empty }
             pub fn make_event() -> Event {}",
        ))
        .enum_type("code", parse_quote!(Code))
        .tagged_union("event", parse_quote!(Event))
        .function(fun!(make_event))
        .panic()
        .naming_policy(move |kind, base, default| {
            if kind == CNameKind::Type && base == "code" {
                name.into()
            } else {
                default.into()
            }
        })
        .build()
        .unwrap()
    }

    #[test]
    fn tagged_payload_preserves_policy_selected_typedef_visibility() {
        for name in ["tag", "payload", "One", "code"] {
            let header = tagged_payload_header(name).header;
            assert!(header.contains(&format!("typedef int32_t {name};")));
            assert!(header.contains(&format!(
                "#ifdef __cplusplus\n        ::{name} code;\n#else\n        {name} code;\n#endif"
            )));
        }
        let default = tagged_payload_header("pb_code").header;
        assert!(default.contains("        pb_code code;"));
        assert!(!default.contains("::pb_code code;"));
    }

    #[test]
    #[ignore = "requires C11 and C++11 compilers"]
    fn naming_policy_headers_compile() {
        let dir = tempfile::tempdir().unwrap();
        for (file, generated) in [
            ("control.h", callback_header("code_t").unwrap()),
            ("context.h", callback_header("context").unwrap()),
            ("arg0.h", callback_header("arg0").unwrap()),
            ("collections.h", rows_header()),
            ("tagged-control.h", tagged_payload_header("pb_code")),
            ("tagged-tag.h", tagged_payload_header("tag")),
            ("tagged-payload.h", tagged_payload_header("payload")),
            ("tagged-variant.h", tagged_payload_header("One")),
            ("tagged-field.h", tagged_payload_header("code")),
        ] {
            let header = dir.path().join(file);
            generated.write_header(&header).unwrap();
            for (env, default, language, standard) in [
                ("CC", "cc", "c", "-std=c11"),
                ("CXX", "c++", "c++", "-std=c++11"),
            ] {
                let compiler = std::env::var_os(env).unwrap_or_else(|| default.into());
                let output = std::process::Command::new(compiler)
                    .args([
                        standard,
                        "-Wall",
                        "-Wextra",
                        "-Werror",
                        "-fsyntax-only",
                        "-x",
                        language,
                        "-",
                    ])
                    .arg("-include")
                    .arg(&header)
                    .stdin(std::process::Stdio::null())
                    .output()
                    .unwrap();
                assert!(
                    output.status.success(),
                    "{file} ({language}): {}",
                    String::from_utf8_lossy(&output.stderr)
                );
                println!("{file} ({language}) passed");
            }
        }
    }
}
