//! Fixed-width primitive arrays are one value, even inside a record or list.
use super::*;
use prebindgen_conversions::{template_parameter, Wire, WireNode};

/// JVM element kind of a fixed primitive array. Signed and unsigned integers
/// of the same width share a carrier and preserve their bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JniArrayKind {
    /// BooleanArray
    Boolean,
    /// ByteArray
    Byte,
    /// ShortArray
    Short,
    /// IntArray
    Int,
    /// LongArray
    Long,
    /// FloatArray
    Float,
    /// DoubleArray
    Double,
}

impl JniArrayKind {
    pub(crate) fn scalar(self) -> Primitive {
        match self {
            Self::Boolean => Primitive::Bool,
            Self::Byte => Primitive::I8,
            Self::Short => Primitive::I16,
            Self::Int => Primitive::I32,
            Self::Long => Primitive::I64,
            Self::Float => Primitive::F32,
            Self::Double => Primitive::F64,
        }
    }

    pub(crate) fn kotlin(self) -> String {
        format!("{}Array", scalar::kotlin(self.scalar()))
    }

    fn wire(self, representation: Representation) -> JniWire {
        if representation == Representation::Bulk {
            JniWire::FramePrimitiveArray(self)
        } else {
            JniWire::KPrimitiveArray {
                kind: self,
                null_niche_available: true,
            }
        }
    }
}

pub(crate) struct FixedArray<'a> {
    pub kind: JniArrayKind,
    array: &'a syn::TypeArray,
    borrowed: bool,
}

pub(crate) fn is_array_value(ty: &syn::Type) -> bool {
    Value::of(ty) == Some(Value::Bytes) || fixed(ty).is_some()
}

// u8 keeps the dedicated byte-buffer path shared with vectors and slices.
pub(crate) fn fixed(ty: &syn::Type) -> Option<FixedArray<'_>> {
    let (ty, borrowed) = match ty {
        syn::Type::Reference(r) if r.mutability.is_none() => (&*r.elem, true),
        _ => (ty, false),
    };
    let syn::Type::Array(array) = ty else {
        return None;
    };
    use Primitive::*;
    let kind = match Primitive::from_type(&array.elem)? {
        Bool => JniArrayKind::Boolean,
        I8 => JniArrayKind::Byte,
        I16 | U16 => JniArrayKind::Short,
        I32 | U32 => JniArrayKind::Int,
        I64 | U64 => JniArrayKind::Long,
        F32 => JniArrayKind::Float,
        F64 => JniArrayKind::Double,
        _ => return None,
    };
    Some(FixedArray {
        kind,
        array,
        borrowed,
    })
}

impl FixedArray<'_> {
    fn needs_conversion(&self) -> bool {
        self.kind == JniArrayKind::Boolean
            || Primitive::from_type(&self.array.elem) != Some(self.kind.scalar())
    }

    pub fn input(
        &self,
        wire: syn::Ident,
        var: syn::Ident,
        representation: Representation,
    ) -> JniInputPlan<JniWire> {
        let array = self.array;
        let width = &array.len;
        let elem = &array.elem;
        let carrier = JniWire::scalar(self.kind.scalar()).rust_type();
        let method = scalar::kotlin(self.kind.scalar()).to_lowercase();
        let check = quote! {
            if len != const { #width } { return Err("wrong fixed array length".into()); }
        };
        let read = if representation == Representation::Bulk {
            let reader = template_parameter("bulk_reader");
            quote! {
                let stride = ::core::mem::size_of::<#carrier>();
                let (start, len) = #reader.rows(#wire, stride)?;
                #check
                let mut values = ::std::vec::Vec::with_capacity(len);
                for i in 0..len { values.push(#reader.read::<#carrier>(start + i * stride)?); }
            }
        } else {
            let env = template_parameter("environment");
            let get = format_ident!("get_{method}_array_region");
            quote! {
                let len = #env.get_array_length(&#wire).map_err(|e| e.to_string())? as usize;
                #check
                let mut values = ::std::vec![<#carrier>::default(); len];
                #env.#get(&#wire, 0, &mut values).map_err(|e| e.to_string())?;
            }
        };
        // A jboolean is a byte. Never treat its storage as Rust bools.
        let convert = match self.kind {
            JniArrayKind::Boolean => quote!(values
                .into_iter()
                .map(|v| v != 0)
                .collect::<::std::vec::Vec<_>>()),
            _ if self.needs_conversion() => {
                quote!(values.into_iter().map(|v| v as #elem).collect::<::std::vec::Vec<_>>())
            }
            _ => quote!(values),
        };
        let decode = quote!({ #read #convert });
        let checked = quote!(.try_into().map_err(|_| "wrong fixed array length")?);
        let (storage, code, value) = if self.borrowed {
            // Keep the backing vector alive through the call without moving a
            // potentially large borrowed array onto the stack.
            (
                quote!(#[allow(unused_mut,unused_assignments)] let mut #var = None;),
                quote!(#var = Some(#decode);),
                quote!(#var.as_deref().expect("active array") #checked),
            )
        } else {
            (
                quote!(),
                quote!(let #var: #array = #decode #checked;),
                quote!(#var),
            )
        };
        let mut plan = JniInputPlan::new(
            WireNode::Leaf(vec![Wire {
                name: wire,
                kind: self.kind.wire(representation),
            }]),
            code,
            value,
        );
        plan.storage = storage;
        plan.fallible = true;
        plan
    }

    pub fn output(
        &self,
        wire: syn::Ident,
        value: TokenStream,
        representation: Representation,
    ) -> JniOutputPlan<JniWire> {
        let carrier = JniWire::scalar(self.kind.scalar()).rust_type();
        let encode = if representation == Representation::Bulk {
            let writer = template_parameter("bulk_writer");
            quote! {
                let stride = ::core::mem::size_of::<#carrier>();
                let range = #writer.rows(values.len(), stride, ::core::mem::align_of::<#carrier>())?;
                for (i, &v) in values.iter().enumerate() {
                    #writer.write(range.offset as usize + i * stride, v as #carrier)?;
                }
                Some(range)
            }
        } else {
            let env = template_parameter("environment");
            let method = scalar::kotlin(self.kind.scalar()).to_lowercase();
            let new = format_ident!("new_{method}_array");
            let set = format_ident!("set_{method}_array_region");
            let buffer = if self.needs_conversion() {
                quote!(let buffer = values.iter().map(|&v| v as #carrier).collect::<::std::vec::Vec<_>>();)
            } else {
                quote!(let buffer = values.as_slice();)
            };
            quote! {
                let len = i32::try_from(values.len()).map_err(|_| "array exceeds JVM array limit")?;
                let array = #env.#new(len).map_err(|e| e.to_string())?;
                #buffer
                #env.#set(&array, 0, &buffer).map_err(|e| e.to_string())?;
                ::prebindgen_jni_runtime::jni::objects::JObject::from(array)
            }
        };
        JniOutputPlan {
            fallible: true,
            context: Default::default(),
            delivery: Default::default(),
            outcomes: prebindgen_conversions::Outcomes {
                success: WireNode::Leaf(vec![Wire {
                    name: wire.clone(),
                    kind: self.kind.wire(representation),
                }]),
                source_error: None,
                binding_failure: None,
            },
            statements: quote!(let #wire = { let values = #value; #encode };),
            values: vec![(wire.clone(), quote!(#wire))],
            commit: quote!(),
        }
    }
}
