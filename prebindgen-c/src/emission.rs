//! Bindings supplied by this language generator during slot emission.
use prebindgen_conversions::{render_template, TemplateContext};
use prebindgen_flat::Result;
use proc_macro2::TokenStream;
use quote::ToTokens;

/// Concrete wrapper bindings used by this language generator.
#[derive(Clone, Debug)]
pub struct CContext {
    /// Incoming ownership reporting selected by the wrapper boundary.
    pub input_transfers: prebindgen_conversions::InputTransfers,
    /// Generated ABI row types keyed by sequence carrier name in this function.
    pub row_types: std::collections::BTreeMap<String, syn::Ident>,
    /// Wrapper-local Cell counting acquired owned wire values.
    pub acknowledgement: syn::Ident,
    /// Wrapper parameter receiving the result structure.
    pub output_pointer: syn::Ident,
    /// Concrete result structure constructor.
    pub output_type: syn::Path,
    /// Optional explicit Result error output parameter.
    pub error_pointer: syn::Ident,
    /// Records that a source error has already been delivered.
    pub error_reported: syn::Ident,
    /// Infallible statements appended after output ownership commits.
    pub output_committed: TokenStream,
    /// Byte buffer carrier constructor.
    pub buffer_type: syn::Path,
    /// Wide integer carrier constructor.
    pub wide_integer_type: syn::Path,
    /// Helper that reads an input byte buffer.
    pub read_buffer: syn::Path,
}
impl TemplateContext for CContext {
    fn render(&self, code: &TokenStream) -> Result<TokenStream> {
        render_template(
            code,
            &|name| match name {
                "output_committed" => Ok(self.output_committed.clone()),
                "error_pointer" => Ok(self.error_pointer.to_token_stream()),
                "error_reported" => Ok(self.error_reported.to_token_stream()),
                "output_pointer" => Ok(self.output_pointer.to_token_stream()),
                "output_type" => Ok(self.output_type.to_token_stream()),
                "buffer_type" => Ok(self.buffer_type.to_token_stream()),
                "wide_integer_type" => Ok(self.wide_integer_type.to_token_stream()),
                "read_buffer" => Ok(self.read_buffer.to_token_stream()),
                _ if name.starts_with("row_") => self
                    .row_types
                    .get(&name[4..])
                    .map(ToTokens::to_token_stream)
                    .ok_or_else(|| format!("unknown collection row `{name}`")),
                _ => Err(format!("unknown emission parameter `{name}`")),
            },
            &|count| self.input_transfers.render(count),
        )
    }
}

struct CParameter {
    before_name: String,
    name: String,
    after_name: String,
}

/// A C prototype's parameter declarators in source order.
#[derive(Default)]
pub(crate) struct CParameters(Vec<CParameter>);

impl CParameters {
    pub(crate) fn push(&mut self, before_name: impl Into<String>, name: impl Into<String>) {
        self.0.push(CParameter {
            before_name: before_name.into(),
            name: name.into(),
            after_name: String::new(),
        });
    }

    pub(crate) fn push_callback(&mut self, name: &str, parameters: Self) {
        self.0.push(CParameter {
            before_name: "void (*".into(),
            name: name.into(),
            after_name: format!(")({})", parameters.render()),
        });
    }

    pub(crate) fn render(&self) -> String {
        if self.0.is_empty() {
            return "void".into();
        }
        let mut later_identifiers = std::collections::BTreeSet::new();
        let mut rendered = Vec::with_capacity(self.0.len());
        for CParameter {
            before_name,
            name,
            after_name,
        } in self.0.iter().rev()
        {
            // A prototype parameter enters scope after its declarator. Leave
            // the name implicit if it would hide a type used by a later one.
            rendered.push(if later_identifiers.contains(name.as_str()) {
                format!("{}{after_name}", before_name.trim_end())
            } else {
                format!("{before_name}{name}{after_name}")
            });
            later_identifiers.extend(
                [before_name, after_name]
                    .into_iter()
                    .flat_map(|part| part.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')),
            );
        }
        rendered.reverse();
        rendered.join(", ")
    }
}

impl CContext {
    pub(crate) fn carrier() -> Self {
        CContext {
            input_transfers: prebindgen_conversions::InputTransfers::Forbidden,
            row_types: Default::default(),
            acknowledgement: syn::parse_quote!(unused),
            output_pointer: syn::parse_quote!(unused),
            output_type: syn::parse_quote!(Unused),
            error_pointer: syn::parse_quote!(unused),
            error_reported: syn::parse_quote!(unused),
            output_committed: TokenStream::new(),
            buffer_type: syn::parse_quote!(__PbBuffer),
            wide_integer_type: syn::parse_quote!(__Pb128),
            read_buffer: syn::parse_quote!(__pb_read),
        }
    }
}
