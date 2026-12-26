//! One C boundary value and its remaining niche availability.
use super::*;

/// One self-sufficient C value and its conversion information.
///
/// Constructors initialize niche availability once. An enclosing optional node
/// reserves a sentinel and advances or clears that state; reading it must never
/// restore a consumed niche. Use [`Self::set_niche`] to check updates.
#[derive(Clone, Debug)]
pub enum CWire {
    /// A visible C record, moved inline or addressed through caller storage.
    Record {
        /// Canonical declaration.
        record: std::rc::Rc<CRecord>,
        /// Native access contract.
        access: Access,
        /// Inline carrier instead of a pointer.
        by_value: bool,
    },
    /// A shared slice of direct record mirrors in the original allocation.
    RecordSlice {
        /// Direct element declaration.
        record: std::rc::Rc<CRecord>,
    },
    /// A tagged union stored inline or passed through its caller-owned slot.
    Tagged {
        /// Prepared converted carrier.
        value: std::rc::Rc<crate::CTagged>,
        /// Inline value, otherwise a mutable pointer to the carrier.
        by_value: bool,
    },
    /// A retained C function pointer, context and optional context destructor.
    Callback {
        /// Prepared argument and return conversions.
        callback: std::rc::Rc<CCallback>,
    },
    /// One pointer/length carrier of generated ABI rows. Its element layout lives
    /// in the enclosing sequence chain; empty rows may use a null pointer.
    Rows,
    /// One inline owning value or a pointer borrowing/taking that value.
    Owned {
        /// Original Rust value and its opaque storage.
        owner: std::rc::Rc<COwned>,
        /// Ownership or borrow of the Rust value.
        access: Access,
        /// A by-value carrier; false uses a pointer to caller storage.
        by_value: bool,
    },
    /// Non-owning byte/text view. No allocation is transferred.
    View,
    /// Shared numeric slice in its original source storage. No owner is transferred.
    SliceView {
        /// Element with identical Rust and C scalar representation.
        element: Primitive,
    },
    /// Exclusive numeric slice in its original source storage. No owner is transferred.
    SliceViewMut {
        /// Element with identical Rust and C scalar representation.
        element: Primitive,
        /// Required element count of an active fixed-array input.
        input_extent: Option<u64>,
    },
    /// Exclusive non-owning byte view. The caller preserves the source lifetime
    /// and exclusive access; no allocation is transferred.
    MutableView,
    /// A fieldless Rust enum represented by caller-validated `int32_t` values.
    Enum {
        /// Unprefixed C typedef name.
        name: String,
        /// Valid source variants and their integer representations.
        mapping: std::rc::Rc<prebindgen_declarations::EnumMapping>,
        /// Next unused integer representation, or `None` when unavailable.
        next_integer_niche: Option<i32>,
    },
    /// Pointer to caller storage for a directly compatible scalar.
    UninitScalar {
        /// Scalar whose native layout matches its C type.
        primitive: Primitive,
    },
    /// A primitive in its C scalar type.
    Scalar {
        /// Source primitive that determines the Rust/C conversion.
        primitive: Primitive,
        /// Next excluded integer representation, or `None` when unavailable.
        next_integer_niche: Option<i64>,
    },
    /// Text or bytes as one pointer/length structure.
    /// A null pointer with zero length is a valid empty value, so no null niche
    /// is available for this representation.
    Buffer,
    /// A typed opaque pointer with independent move/shared/exclusive access.
    /// Only move outputs transfer allocation ownership.
    Pointer {
        /// Pointee type and mutability.
        pointer: Box<CPointer>,
        /// Whether null is still available to an enclosing option.
        null_niche_available: bool,
    },
}
impl CWire {
    /// Initialize a scalar's niche availability from its primitive domain.
    pub fn scalar(primitive: Primitive) -> Self {
        Self::Scalar {
            primitive,
            next_integer_niche: matches!(primitive, Primitive::Char).then_some(0x110000),
        }
    }
    /// Describe an enum with its first unused negative value available.
    pub fn enumeration(
        name: impl Into<String>,
        mapping: impl Into<std::rc::Rc<prebindgen_declarations::EnumMapping>>,
    ) -> Self {
        let mapping = mapping.into();
        Self::Enum {
            name: name.into(),
            next_integer_niche: mapping.initial_niche(),
            mapping,
        }
    }
    /// Describe a typed pointer with its null niche initially available.
    pub fn pointer(pointer: CPointer) -> Self {
        Self::Pointer {
            pointer: Box::new(pointer),
            null_niche_available: true,
        }
    }
    /// Unused representation still available to an enclosing option.
    /// This reads stored state rather than recomputing the initial niche.
    pub fn available_niche(&self) -> Option<CNiche> {
        match self {
            Self::Scalar {
                next_integer_niche, ..
            } => next_integer_niche.map(CNiche::Integer),
            Self::Enum {
                next_integer_niche, ..
            } => next_integer_niche.map(|n| CNiche::Integer(n.into())),
            Self::Pointer {
                null_niche_available: true,
                ..
            } => Some(CNiche::Null),
            _ => None,
        }
    }
    /// Update availability, rejecting representations incompatible with this variant.
    /// Invalid updates leave the previous state unchanged. `None` disables niches.
    pub fn set_niche(&mut self, niche: Option<CNiche>) -> Result<()> {
        if let Some(niche) = &niche {
            self.validate_niche(niche)?;
        }
        match (self, niche) {
            (
                Self::Scalar {
                    next_integer_niche, ..
                },
                Some(CNiche::Integer(n)),
            ) => *next_integer_niche = Some(n),
            (
                Self::Enum {
                    next_integer_niche, ..
                },
                Some(CNiche::Integer(n)),
            ) => *next_integer_niche = Some(n as i32),
            (
                Self::Pointer {
                    null_niche_available,
                    ..
                },
                Some(CNiche::Null),
            ) => *null_niche_available = true,
            (wire, None) => wire.clear_niche(),
            _ => unreachable!("niche compatibility was checked above"),
        }
        Ok(())
    }
    /// Disable niche availability, including for conditionally active payloads.
    pub fn clear_niche(&mut self) {
        match self {
            Self::Scalar {
                next_integer_niche, ..
            } => *next_integer_niche = None,
            Self::Enum {
                next_integer_niche, ..
            } => *next_integer_niche = None,
            Self::Pointer {
                null_niche_available,
                ..
            } => *null_niche_available = false,
            Self::Record { .. }
            | Self::RecordSlice { .. }
            | Self::Tagged { .. }
            | Self::Buffer
            | Self::View
            | Self::MutableView
            | Self::Owned { .. }
            | Self::UninitScalar { .. }
            | Self::SliceView { .. }
            | Self::SliceViewMut { .. }
            | Self::Rows
            | Self::Callback { .. } => {}
        }
    }
    // A reserved sentinel remains valid even after availability advances or clears.
    pub(crate) fn validate_niche(&self, niche: &CNiche) -> Result<()> {
        match (self, niche) {
            (
                Self::Scalar {
                    primitive: Primitive::Char,
                    ..
                },
                CNiche::Integer(n),
            ) if u32::try_from(*n).is_ok_and(|n| char::from_u32(n).is_none()) => Ok(()),
            (Self::Enum { mapping, .. }, CNiche::Integer(n)) if mapping.is_niche(*n) => Ok(()),
            (Self::Pointer { .. }, CNiche::Null) => Ok(()),
            _ => Err("niche is incompatible with the C wire variant or primitive domain".into()),
        }
    }
    pub(crate) fn validate(&self) -> Result<()> {
        if let Self::Enum { mapping, .. } = self {
            mapping.validate()?;
        }
        if let Self::UninitScalar { primitive } = self {
            if !crate::borrowed::compatible(*primitive) {
                return Err(
                    "C MaybeUninit storage requires an identical scalar representation".into(),
                );
            }
        }
        if let Self::SliceView { element } | Self::SliceViewMut { element, .. } = self {
            if !crate::borrowed::compatible(*element) {
                return Err("C slice views require an identical numeric representation".into());
            }
        }
        match self.available_niche() {
            Some(niche) => self.validate_niche(&niche),
            None => Ok(()),
        }
    }
    pub(crate) fn remaining_niche(&self, niche: &CNiche) -> Option<CNiche> {
        self.validate_niche(niche).ok()?;
        match (self, niche) {
            (Self::Enum { mapping, .. }, CNiche::Integer(n)) => (*n as i32)
                .checked_sub(1)
                .and_then(|n| mapping.unused_at_or_below(n))
                .map(|n| CNiche::Integer(n.into())),
            (
                Self::Scalar {
                    primitive: Primitive::Char,
                    ..
                },
                CNiche::Integer(n),
            ) => {
                let next = CNiche::Integer(n + 1);
                self.validate_niche(&next).ok().map(|()| next)
            }
            _ => None,
        }
    }
}

impl WireKind for CWire {
    fn rust_type(&self) -> syn::Type {
        match self {
            CWire::Record {
                record,
                access,
                by_value,
            } => {
                let ty = record.ident();
                if *by_value {
                    syn::parse_quote!(#ty)
                } else if *access == Access::Shared {
                    syn::parse_quote!(*const #ty)
                } else {
                    syn::parse_quote!(*mut #ty)
                }
            }
            CWire::RecordSlice { record } => {
                let ty = record.slice_ident();
                syn::parse_quote!(#ty)
            }
            CWire::Tagged { value, by_value } => {
                let n = &value.rust;
                if *by_value {
                    syn::parse_quote!(#n)
                } else {
                    syn::parse_quote!(*mut #n)
                }
            }
            CWire::SliceView { element } | CWire::SliceViewMut { element, .. } => {
                let ident =
                    crate::borrowed::ident(*element, matches!(self, Self::SliceViewMut { .. }));
                syn::parse_quote!(#ident)
            }
            CWire::Callback { callback } => {
                let name = format_ident!("{}", callback.name);
                syn::parse_quote!(#name)
            }
            CWire::Enum { .. } => syn::parse_quote!(i32),
            CWire::UninitScalar { primitive } => {
                let ty = crate::borrowed::native_element_type(*primitive);
                syn::parse_quote!(*mut #ty)
            }
            CWire::Scalar { primitive: p, .. } => match p {
                Primitive::Bool => syn::parse_quote!(u8),
                Primitive::Char => syn::parse_quote!(u32),
                Primitive::I128 | Primitive::U128 => syn::parse_quote!(__Pb128),
                p => p.rust_type(),
            },
            CWire::Pointer { pointer: p, .. } => {
                let ty = &p.ty;
                if p.access == Access::Shared {
                    syn::parse_quote!(*const #ty)
                } else {
                    syn::parse_quote!(*mut #ty)
                }
            }
            CWire::View | CWire::Buffer => syn::parse_quote!(__PbBuffer),
            CWire::MutableView => syn::parse_quote!(__PbBufferMut),
            CWire::Owned {
                owner,
                access,
                by_value,
            } => {
                let ty = owner.ident();
                if *by_value {
                    syn::parse_quote!(#ty)
                } else if *access == Access::Shared {
                    syn::parse_quote!(*const #ty)
                } else {
                    syn::parse_quote!(*mut #ty)
                }
            }
            CWire::Rows => syn::parse_quote!(__PbRows),
        }
    }
}

// Inactive values shared by optional encoding and native error delivery.
pub(crate) fn absent_output_value(wire: &CWire, niche: Option<&CNiche>) -> Result<TokenStream> {
    if let Some(niche) = niche {
        wire.validate_niche(niche)?;
    }
    let buffer_type = prebindgen_conversions::template_parameter("buffer_type");
    let wide = prebindgen_conversions::template_parameter("wide_integer_type");
    Ok(match wire {
        CWire::Record {
            record,
            by_value: true,
            ..
        } => {
            let ty = record.ident();
            quote!(#ty::empty())
        }
        CWire::Record {
            access: Access::Shared,
            ..
        } => quote!(::core::ptr::null()),
        CWire::Record { .. } => quote!(::core::ptr::null_mut()),
        CWire::RecordSlice { record } => {
            let ty = record.slice_ident();
            quote!(#ty {data: ::core::ptr::null(),len:0})
        }
        CWire::Tagged {
            value,
            by_value: true,
        } => {
            let n = &value.rust;
            quote!(#n::empty())
        }
        CWire::Tagged { .. } => quote!(::core::ptr::null_mut()),
        CWire::Callback { callback } => callback.absent_value(),
        CWire::Pointer { pointer, .. } if pointer.access == Access::Shared => {
            quote!(std::ptr::null())
        }
        CWire::Pointer { .. } | CWire::UninitScalar { .. } => quote!(std::ptr::null_mut()),
        CWire::View | CWire::Buffer => {
            quote!(#buffer_type {data:std::ptr::null(),len:0})
        }
        CWire::SliceView { element } | CWire::SliceViewMut { element, .. } => {
            let mutable = matches!(wire, CWire::SliceViewMut { .. });
            let ty = borrowed::ident(*element, mutable);
            let null = if mutable {
                quote!(::core::ptr::null_mut())
            } else {
                quote!(::core::ptr::null())
            };
            quote!(#ty {data: #null, len: 0})
        }
        CWire::MutableView => quote!(__PbBufferMut {
            data: std::ptr::null_mut(),
            len: 0
        }),
        CWire::Owned {
            owner,
            by_value: true,
            ..
        } => {
            let t = owner.ident();
            quote!(#t::empty())
        }
        CWire::Owned {
            access: Access::Shared,
            ..
        } => quote!(::core::ptr::null()),
        CWire::Owned { .. } => quote!(::core::ptr::null_mut()),
        CWire::Rows => quote!(__PbRows {
            data: std::ptr::null(),
            len: 0
        }),
        CWire::Scalar {
            primitive: Primitive::I128 | Primitive::U128,
            ..
        } => quote!(#wide {hi:0,lo:0}),
        CWire::Scalar {
            primitive: Primitive::F32 | Primitive::F64,
            ..
        } => quote!(0.0),
        CWire::Scalar { .. } | CWire::Enum { .. } => niche
            .map(|n| n.integer_value())
            .unwrap_or_else(|| quote!(0)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pointer(access: Access) -> CWire {
        CWire::pointer(CPointer {
            ty: syn::parse_quote!(Widget),
            access,
        })
    }
    fn enumeration() -> CWire {
        CWire::enumeration(
            "code",
            prebindgen_declarations::EnumMapping {
                ty: syn::parse_quote!(Code),
                variants: vec![
                    (syn::parse_quote!(A), -1),
                    (syn::parse_quote!(B), 0),
                    (syn::parse_quote!(C), 2),
                ],
            },
        )
    }
    #[test]
    fn constructors_initialize_only_supported_niches() {
        assert_eq!(
            CWire::scalar(Primitive::Char).available_niche(),
            Some(CNiche::Integer(0x110000))
        );
        for primitive in [
            Primitive::Bool,
            Primitive::I8,
            Primitive::I16,
            Primitive::I32,
            Primitive::I64,
            Primitive::I128,
            Primitive::Isize,
            Primitive::U8,
            Primitive::U16,
            Primitive::U32,
            Primitive::U64,
            Primitive::U128,
            Primitive::Usize,
            Primitive::F32,
            Primitive::F64,
        ] {
            let mut wire = CWire::scalar(primitive);
            assert_eq!(wire.available_niche(), None);
            for niche in [CNiche::Null, CNiche::Integer(-1)] {
                assert!(wire.set_niche(Some(niche)).is_err());
                assert_eq!(wire.available_niche(), None);
            }
            wire.validate().unwrap();
        }
        let mut buffer = CWire::Buffer;
        for niche in [CNiche::Null, CNiche::Integer(-1)] {
            assert!(buffer.set_niche(Some(niche)).is_err());
        }
        buffer.set_niche(None).unwrap();
        assert_eq!(buffer.available_niche(), None);
        assert_eq!(
            pointer(Access::Shared).available_niche(),
            Some(CNiche::Null)
        );
        assert_eq!(enumeration().available_niche(), Some(CNiche::Integer(-2)));
    }
    #[test]
    fn character_domain_updates_are_checked_atomically_and_exhaust_at_boundaries() {
        let mut wire = CWire::scalar(Primitive::Char);
        for bad in [
            CNiche::Null,
            CNiche::Integer(-1),
            CNiche::Integer(0),
            CNiche::Integer(0xd7ff),
            CNiche::Integer(0xe000),
            CNiche::Integer(0x10ffff),
            CNiche::Integer(u32::MAX as i64 + 1),
            CNiche::Integer(i64::MAX),
        ] {
            assert!(wire.set_niche(Some(bad)).is_err());
            assert_eq!(wire.available_niche(), Some(CNiche::Integer(0x110000)));
        }
        for (value, next) in [
            (0xd800, Some(0xd801)),
            (0xdfff, None),
            (0x110000, Some(0x110001)),
            (u32::MAX as i64, None),
        ] {
            let niche = CNiche::Integer(value);
            wire.set_niche(Some(niche.clone())).unwrap();
            assert_eq!(wire.remaining_niche(&niche), next.map(CNiche::Integer));
            wire.clear_niche();
            assert_eq!(wire.available_niche(), None);
            wire.validate_niche(&niche).unwrap();
        }
        assert!(wire.remaining_niche(&CNiche::Integer(-1)).is_none());
    }
    #[test]
    fn enums_skip_valid_tags_and_preserve_suppressed_availability() {
        let mut wire = enumeration();
        for bad in [
            CNiche::Null,
            CNiche::Integer(-1),
            CNiche::Integer(0),
            CNiche::Integer(2),
            CNiche::Integer(i32::MIN as i64 - 1),
            CNiche::Integer(i32::MAX as i64 + 1),
        ] {
            assert!(wire.set_niche(Some(bad)).is_err());
            assert_eq!(wire.available_niche(), Some(CNiche::Integer(-2)));
        }
        wire.set_niche(Some(CNiche::Integer(1))).unwrap();
        assert_eq!(
            wire.remaining_niche(&CNiche::Integer(1)),
            Some(CNiche::Integer(-2))
        );
        wire.set_niche(Some(CNiche::Integer(i32::MIN as i64)))
            .unwrap();
        assert_eq!(
            wire.remaining_niche(&CNiche::Integer(i32::MIN as i64)),
            None
        );
        wire.set_niche(None).unwrap();
        wire.validate_niche(&CNiche::Integer(1)).unwrap();
        assert_eq!(wire.available_niche(), None);
        let CWire::Enum { mapping, name, .. } = &wire else {
            panic!()
        };
        assert_eq!(name, "code");
        assert_eq!(mapping.variants.len(), 3);
    }
    #[test]
    fn pointers_keep_their_abi_after_consuming_null() {
        for access in [Access::Shared, Access::Exclusive, Access::Move] {
            let mut wire = pointer(access);
            let before = wire.rust_type();
            assert!(wire.set_niche(Some(CNiche::Integer(0))).is_err());
            assert_eq!(wire.available_niche(), Some(CNiche::Null));
            assert_eq!(wire.remaining_niche(&CNiche::Null), None);
            wire.clear_niche();
            wire.set_niche(None).unwrap();
            assert_eq!(wire.available_niche(), None);
            wire.validate_niche(&CNiche::Null).unwrap();
            assert!(prebindgen_flat::same_type(&before, &wire.rust_type()));
            let CWire::Pointer { pointer, .. } = &wire else {
                panic!()
            };
            assert_eq!(pointer.access, access);
            assert!(prebindgen_flat::same_type(
                &pointer.ty,
                &syn::parse_quote!(Widget)
            ));
        }
    }
}
