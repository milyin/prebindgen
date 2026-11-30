//! Prepared single-value representations, independently of declaration syntax.
use prebindgen_flat::{Primitive, Result};
use std::ops::RangeInclusive;
use syn::Type;

/// Inclusive domain of a fixed-width integer representation up to 64 bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScalarRange {
    min: i128,
    max: i128,
}
impl ScalarRange {
    /// Capture the bounds without losing unsigned 64-bit values.
    pub fn new<T: Into<i128>>(range: RangeInclusive<T>) -> Self {
        let (min, max) = range.into_inner();
        Self {
            min: min.into(),
            max: max.into(),
        }
    }

    /// Bounds in the Rust representation, before encoding into an adapter wire.
    pub fn bounds(self) -> RangeInclusive<i128> {
        self.min..=self.max
    }

    /// Full domain of the supported representation primitive.
    pub fn primitive_bounds(primitive: Primitive) -> Option<RangeInclusive<i128>> {
        use Primitive::*;
        Some(match primitive {
            I8 => i8::MIN.into()..=i8::MAX.into(),
            I16 => i16::MIN.into()..=i16::MAX.into(),
            I32 => i32::MIN.into()..=i32::MAX.into(),
            I64 => i64::MIN.into()..=i64::MAX.into(),
            U8 => 0..=u8::MAX.into(),
            U16 => 0..=u16::MAX.into(),
            U32 => 0..=u32::MAX.into(),
            U64 => 0..=u64::MAX.into(),
            _ => return None,
        })
    }

    /// Reject empty ranges, unsupported representations and out-of-width bounds.
    pub fn validate(self, ty: &Type) -> Result<()> {
        let bounds = Primitive::from_type(ty)
            .and_then(Self::primitive_bounds)
            .ok_or(
                "valid_range requires a fixed-width integer representation of at most 64 bits",
            )?;
        if self.min > self.max || !bounds.contains(&self.min) || !bounds.contains(&self.max) {
            return Err(
                "valid_range is empty or outside the representation's integer domain".into(),
            );
        }
        Ok(())
    }
}

/// A Rust operation converting one value to or from its foreign representation.
#[derive(Clone, Debug, PartialEq)]
pub enum ValueSource {
    /// Captured helper function, identified in the same Flat function table.
    Function(String),
    /// Binding-local helper with a resolved signature, independently of capture.
    LocalFunction(Box<LocalValueFunction>),
    /// Fully qualified `Into`, or `TryInto` when fallible, for the stated types.
    Into {
        /// Whether the operation returns `Result` and can fail conversion.
        fallible: bool,
    },
}
/// The types and Rust path needed to generate a direct call to a local helper.
#[derive(Clone, Debug, PartialEq)]
pub struct LocalValueFunction {
    /// Path relative to the generated Rust's crate or scope.
    pub path: syn::Path,
    /// Type of the helper's single argument.
    pub param: Type,
    /// Full return type, including any conversion error.
    pub ret: Type,
}

/// One prepared direction of a source type's single-value representation.
#[derive(Clone, Debug, PartialEq)]
pub struct ValueConversion {
    /// The Rust type representing the source value on the foreign side.
    pub representation: Type,
    /// Operation constructing the source value or producing its representation.
    pub source: ValueSource,
    /// Declared inclusive domain of the representation, when bounded.
    pub valid_range: Option<ScalarRange>,
}
/// Independent input/output representations shared by occurrences of a type.
///
/// These are binding decisions, not extra source declarations or runtime state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ValueConversions {
    /// Foreign representation into an owned source value.
    pub input: Option<ValueConversion>,
    /// Owned or borrowed source value into its foreign representation.
    pub output: Option<ValueConversion>,
}
