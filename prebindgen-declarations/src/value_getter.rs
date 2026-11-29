//! A typed Rust expression lowered to a nullary call for the standard output pipeline.
use prebindgen_flat::{Flat, Function, Result, Schema, TypeUse};
use syn::{visit_mut::VisitMut, Expr, Ident, ItemFn, Type};

/// Register a binding-local getter and return its implementation for adapter emission.
#[doc(hidden)]
pub fn install_value_getter<S: Schema>(
    flat: &mut Flat<S>,
    name: Ident,
    ty: &Type,
    expr: &Expr,
) -> Result<ItemFn> {
    let mut ty = flat.resolve_type(ty)?;
    if prebindgen_flat::result_parts(&ty).is_some() {
        return Err("a constant cannot return Result".into());
    }
    // Inferred lifetimes in const item types are static. A nullary function
    // returning that same type needs the lifetime spelled out.
    struct StaticLifetimes;
    impl VisitMut for StaticLifetimes {
        fn visit_lifetime_mut(&mut self, lifetime: &mut syn::Lifetime) {
            if lifetime.ident == "_" {
                *lifetime = syn::parse_quote!('static);
            }
        }

        fn visit_type_reference_mut(&mut self, reference: &mut syn::TypeReference) {
            if reference.lifetime.is_none() {
                reference.lifetime = Some(syn::parse_quote!('static));
            }
            syn::visit_mut::visit_type_reference_mut(self, reference);
        }
    }
    StaticLifetimes.visit_type_mut(&mut ty);
    let key = name.to_string();
    if flat.functions.contains_key(&key) {
        return Err(format!("duplicate constant getter `{name}`"));
    }
    let item = syn::parse_quote!(fn #name() -> #ty { #expr });
    flat.functions.insert(
        key,
        Function {
            metadata: Default::default(),
            path: syn::parse_quote!(#name),
            name,
            params: Vec::new(),
            ret: TypeUse {
                ty,
                slot: Default::default(),
            },
            location: Default::default(),
        },
    );
    Ok(item)
}
