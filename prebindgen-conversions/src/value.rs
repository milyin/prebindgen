//! Leaf conversions for values the adapter copies across the boundary.
//! [`Value::of`] classifies a source type;
//! [`input`] and [`output`] build
//! the conversion around the adapter's own decode and encode expressions.
use prebindgen_flat::{type_key, Primitive, Result};

use crate::Wire;
use crate::{InputPlan, OutputPlan};
use proc_macro2::TokenStream;
use quote::quote;
use syn::Type;

/// A source type that has a by-value carrier: owned, or behind a shared reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Value {
    /// A Rust primitive.
    Scalar(Primitive),
    /// `String`, `&String` or `&str`.
    Text,
    /// Byte vectors, fixed-size byte arrays, and shared byte views.
    Bytes,
}
impl Value {
    /// Classify `ty`; `None` means it is not a value type, including `&mut` views.
    ///
    /// ```
    /// use prebindgen_conversions::value::Value;
    /// assert_eq!(Value::of(&syn::parse_quote!(&str)), Some(Value::Text));
    /// assert_eq!(Value::of(&syn::parse_quote!(&mut String)), None);
    /// ```
    pub fn of(ty: &Type) -> Option<Self> {
        let (core, borrowed) = match ty {
            Type::Reference(r) if r.mutability.is_none() => (&*r.elem, true),
            Type::Reference(_) => return None,
            _ => (ty, false),
        };
        if let Some(p) = Primitive::from_type(core) {
            return Some(Self::Scalar(p));
        }
        if prebindgen_flat::collection_parts(ty)
            .is_some_and(|(element, _)| Primitive::from_type(element) == Some(Primitive::U8))
        {
            return Some(Self::Bytes);
        }
        match type_key(core).as_str() {
            "String" => Some(Self::Text),
            "str" if borrowed => Some(Self::Text),
            _ => None,
        }
    }
}

/// Decode one wire into the value type `ty` inside its conversion scope.
///
/// The enclosing optional/selector invokes this operation only when active.
/// Owned targets and the backing values for shared owned types use `Into`.
/// Text and slice views use `AsRef` to borrow the decoded storage.
/// A fixed byte array can also be decoded directly from a shared byte-slice wire
/// when `decode` is the wire identifier. Use [`input_fixed_bytes`] when a
/// decoder expression reads a different wire type or produces the byte storage.
///
/// # Arguments
///
/// * `ty` — the source parameter type; it must satisfy [`Value::of`].
/// * `wire` — identifier of the boundary parameter `decode` reads.
/// * `var` — identifier of the Rust local that holds the argument.
/// * `decode` — Rust expression that reads `wire` and yields the owned value or,
///   for text and bytes, a view (`&str`, `&[u8]`). It runs during conversion and
///   may return a `String` error with `?`.
/// * `kind` — the adapter's [`Wire::kind`] for the wire.
///
/// The returned plan has `fallible = true`. Clear it only when both the adapter's
/// decoder and the generated conversion cannot return an error.
///
/// ```
/// use prebindgen_conversions::{value};
/// use quote::quote;
/// let input = value::input::<syn::Type, (), (), (), (), ()>(
///     &syn::parse_quote!(&str), syn::parse_quote!(raw), syn::parse_quote!(text),
///     quote::quote!(read(raw)?), syn::parse_quote!(&str),
/// )?;
/// assert_eq!(prebindgen_flat::type_key(&prebindgen_conversions::wire_definitions(std::iter::once(&input.node)).next().unwrap().rust_type()), "& str");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn input<W: crate::WireKind, C, N, B, A, T>(
    ty: &Type,
    wire: syn::Ident,
    var: syn::Ident,
    decode: TokenStream,
    kind: W,
) -> Result<InputPlan<W, C, N, B, A, T>> {
    if Value::of(ty).is_none() {
        return Err(format!("`{}` is not a value type", type_key(ty)));
    }
    // The wire type also describes the decoded value for a direct passthrough.
    if prebindgen_flat::fixed_byte_array_length(ty).is_some()
        && syn::parse2::<syn::Ident>(decode.clone()).is_ok_and(|ident| ident == wire)
        && matches!(kind.rust_type(), Type::Reference(r) if r.mutability.is_none()
            && matches!(r.elem.as_ref(), Type::Slice(s)
                if Primitive::from_type(&s.elem) == Some(Primitive::U8)))
    {
        return input_fixed_bytes(ty, wire, var, decode, kind);
    }
    let (storage, code, value) = match ty {
        Type::Reference(r) => {
            let owned = &r.elem;
            let (decode, value) = if type_key(owned) == "str"
                || matches!(owned.as_ref(), Type::Slice(_))
            {
                (
                    decode,
                    quote!(::core::convert::AsRef::<#owned>::as_ref(#var.as_ref().expect("active value"))),
                )
            } else {
                (
                    quote!(::core::convert::Into::<#owned>::into(#decode)),
                    quote!(#var.as_ref().expect("active value")),
                )
            };
            (
                quote!(#[allow(unused_mut,unused_assignments)] let mut #var=None;),
                quote!(#var=Some(#decode);),
                value,
            )
        }
        _ => (
            quote!(),
            quote!(let #var:#ty=::core::convert::Into::into(#decode);),
            quote!(#var),
        ),
    };
    let mut plan = InputPlan::new(
        crate::WireNode::Leaf(vec![Wire { name: wire, kind }]),
        code,
        value,
    );
    plan.storage = storage;
    plan.fallible = true;
    Ok(plan)
}

/// Decode byte storage into an owned or shared fixed-size byte array.
///
/// The arguments match [`input`]. For owned targets, `decode` supplies a value
/// convertible with `TryInto`, such as a slice or a vector. For shared targets,
/// it supplies storage implementing `AsRef<[u8]>`. The plan keeps the storage
/// in scope so the shared array borrows its bytes without copying.
/// A slice of the wrong length returns a `String` binding error.
pub fn input_fixed_bytes<W: crate::WireKind, C, N, B, A, T>(
    ty: &Type,
    wire: syn::Ident,
    var: syn::Ident,
    decode: TokenStream,
    kind: W,
) -> Result<InputPlan<W, C, N, B, A, T>> {
    if prebindgen_flat::fixed_byte_array_length(ty).is_none() {
        return Err(format!("`{}` is not a fixed byte array type", type_key(ty)));
    }
    let width_error =
        quote!(.map_err(|_| ::std::string::String::from("wrong fixed array length"))?);
    let (storage, code, value) = match ty {
        Type::Reference(r) => {
            let owned = &r.elem;
            let slice = quote!(::core::convert::AsRef::<[u8]>::as_ref(#var.as_ref().expect("active value")));
            (
                quote!(#[allow(unused_mut,unused_assignments)] let mut #var=None;),
                quote!(#var=Some(#decode);),
                quote!(<& #owned as ::core::convert::TryFrom<&[u8]>>::try_from(#slice) #width_error),
            )
        }
        _ => (
            quote!(),
            quote!(let #var = ::core::convert::TryInto::<#ty>::try_into(#decode) #width_error;),
            quote!(#var),
        ),
    };
    let mut plan = InputPlan::new(
        crate::WireNode::Leaf(vec![Wire { name: wire, kind }]),
        code,
        value,
    );
    plan.storage = storage;
    plan.fallible = true;
    Ok(plan)
}

/// Deliver an owned value type. A borrowed `value` is copied first: scalars by
/// dereference, text and bytes by `Clone`.
///
/// The adapter may adjust the result, for example to defer an allocation's
/// transfer to `commit`. The returned plan conservatively sets `fallible = true`
/// for the adapter-supplied encoding; clear it when that encoding is infallible.
///
/// # Arguments
///
/// * `ty` — the owned source type; it must satisfy [`Value::of`].
/// * `wire` — identifier of the delivered wire, also used for the local holding it.
/// * `value` — Rust expression producing the value.
/// * `borrowed` — `true` when `value` is a shared reference to `ty`, `false` when
///   it is owned.
/// * `encode` — maps a Rust expression of the owned value to the expression
///   delivered on the wire.
/// * `kind` — the adapter's [`Wire::kind`] for the wire.
pub fn output<W: crate::WireKind, C, N, B, A, T>(
    ty: &Type,
    wire: syn::Ident,
    value: TokenStream,
    borrowed: bool,
    encode: impl FnOnce(TokenStream) -> TokenStream,
    kind: W,
) -> Result<OutputPlan<W, C, N, B, A, T>> {
    let Some(class) = Value::of(ty).filter(|_| !matches!(ty, Type::Reference(_))) else {
        return Err(format!("`{}` is not an owned value type", type_key(ty)));
    };
    let mut statements = TokenStream::new();
    let value = match (borrowed, class) {
        (false, _) => value,
        // Bound first: dereferencing `&place` in place is `clippy::deref_addrof`.
        (true, Value::Scalar(_)) => {
            statements.extend(quote!(let #wire: &#ty = #value;));
            quote!(*#wire)
        }
        (true, _) => quote!(::core::clone::Clone::clone(#value)),
    };
    let expr = encode(value);
    statements.extend(quote!(let #wire = #expr;));
    Ok(OutputPlan {
        fallible: true,
        context: Default::default(),
        delivery: Default::default(),
        outcomes: crate::Outcomes {
            success: crate::WireNode::Leaf(vec![Wire {
                name: wire.clone(),
                kind,
            }]),
            source_error: None,
            binding_failure: None,
        },
        statements,
        values: vec![(wire.clone(), quote!(#wire))],
        commit: quote!(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_buffers_accept_qualified_u8_and_one_shared_reference() {
        for ty in [
            syn::parse_quote!(Vec<core::primitive::u8>),
            syn::parse_quote!(&[std::primitive::u8]),
            syn::parse_quote!([::core::primitive::u8; 3]),
            syn::parse_quote!(&[u8; 3]),
        ] {
            assert_eq!(Value::of(&ty), Some(Value::Bytes));
        }
        assert_eq!(Value::of(&syn::parse_quote!(&&[u8; 3])), None);
        assert_eq!(Value::of(&syn::parse_quote!(&mut [u8; 3])), None);
    }
}
