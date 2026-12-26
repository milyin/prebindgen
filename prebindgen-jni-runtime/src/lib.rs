//! Values, allocations and retained callbacks used by generated JNI bindings.
//!
//! Functions that take `env` use it for the JNI calls they make; generated code
//! passes the environment of the native call it is running in. Objects they
//! return are local references in that environment.
#![warn(missing_docs)]
pub use jni;
pub mod bulk;
use jni::{
    objects::{JByteArray, JObject, JObjectArray, JString, JValue},
    JNIEnv,
};
use prebindgen_runtime::Result;

mod return_callback;
pub use return_callback::{invoke_error_callback, report_binding_error, ReturnCallback};

mod output_row;
pub use output_row::{OutputRowConstructor, OutputRowType};
mod sequence;
pub use sequence::*;
mod callback;
pub use callback::{Callback, CallbackText};

/// Copy the Java string `value` into an owned Rust string. JNI failures become messages.
pub fn text(env: &mut JNIEnv<'_>, value: &JString<'_>) -> Result<String> {
    let chars = if sequence::is_string(env, value)? {
        // SAFETY: checked against the cached java.lang.String class above.
        unsafe { env.get_string_unchecked(value) }
    } else {
        // Preserve jni-rs diagnostics for null or mistyped references.
        env.get_string(value)
    };
    chars.map(|s| s.into()).map_err(|e| e.to_string())
}
/// Copy the Java byte array `value` into an owned byte vector, preserving all eight bits.
///
/// Returns a message on JNI failure.
pub fn bytes(env: &mut JNIEnv<'_>, value: &JByteArray<'_>) -> Result<Vec<u8>> {
    env.convert_byte_array(value).map_err(|e| e.to_string())
}
/// Check the Java byte array's width before allocating and copying its bytes.
pub fn fixed_bytes(env: &mut JNIEnv<'_>, value: &JByteArray<'_>, width: usize) -> Result<Vec<u8>> {
    let length = env.get_array_length(value).map_err(|e| e.to_string())?;
    if length as usize != width {
        return Err("wrong fixed array length".into());
    }
    bytes(env, value)
}
/// Box address bits as a Java `Long` and return a local JNI reference.
///
/// `value` is the address of the allocation being delivered to Kotlin.
///
/// This does not validate the address or transfer ownership. The caller must
/// commit any transfer after all fallible delivery operations have succeeded.
pub fn handle_object<'a>(env: &mut JNIEnv<'a>, value: u64) -> Result<JObject<'a>> {
    env.call_static_method(
        "java/lang/Long",
        "valueOf",
        "(J)Ljava/lang/Long;",
        &[JValue::Long(value as i64)],
    )
    .and_then(|v| v.l())
    .map_err(|e| e.to_string())
}
/// Copy the UTF-8 text `value` into a Java string, returning a local JNI
/// reference or a JNI error.
pub fn text_object<'a>(env: &mut JNIEnv<'a>, value: &str) -> Result<JObject<'a>> {
    env.new_string(value)
        .map(Into::into)
        .map_err(|e| e.to_string())
}
/// Copy the bytes in `value` into a Java byte array, returning a local JNI
/// reference or a JNI error.
pub fn bytes_object<'a>(env: &mut JNIEnv<'a>, value: &[u8]) -> Result<JObject<'a>> {
    env.byte_array_from_slice(value)
        .map(Into::into)
        .map_err(|e| e.to_string())
}
/// Allocate a null-filled Java `Object[]` of `len` elements as a local JNI reference.
///
/// Returns an error when `len` exceeds `i32::MAX` or JNI allocation fails.
pub fn array<'a>(env: &mut JNIEnv<'a>, len: usize) -> Result<JObjectArray<'a>> {
    let len = i32::try_from(len).map_err(|_| "too many results")?;
    env.new_object_array(len, "java/lang/Object", JObject::null())
        .map_err(|e| e.to_string())
}
/// Mark a converted output array as a typed domain error before ownership commit.
/// Slot zero is reserved for the channel: null means success, Boolean.TRUE
/// means domain error, and a String means binding failure. Success needs no
/// extra allocation or tag boxing; every payload starts at slot one.
pub fn mark_domain_packet(env: &mut JNIEnv<'_>, packet: &JObjectArray<'_>) -> Result<()> {
    let tag = env
        .get_static_field("java/lang/Boolean", "TRUE", "Ljava/lang/Boolean;")
        .and_then(|v| v.l())
        .map_err(|e| e.to_string())?;
    env.set_object_array_element(packet, 0, &tag)
        .map_err(|e| e.to_string())?;
    env.delete_local_ref(tag).map_err(|e| e.to_string())?;
    Ok(())
}
/// Deliver a binding failure as data, preserving any already pending JVM exception.
pub fn binding_packet<'a>(env: &mut JNIEnv<'a>, message: &str) -> Result<JObjectArray<'a>> {
    if env.exception_check().map_err(|e| e.to_string())? {
        return Err(message.to_owned());
    }
    let packet = array(env, 1)?;
    let text = text_object(env, message)?;
    env.set_object_array_element(&packet, 0, &text)
        .map_err(|e| e.to_string())?;
    env.delete_local_ref(text).map_err(|e| e.to_string())?;
    Ok(packet)
}
/// Raise `IllegalArgumentException` with `message` unless a JVM exception is
/// already pending.
///
/// Existing exceptions, including allocation failures, are preserved. Errors
/// while checking or raising the exception are ignored.
pub fn fail(env: &mut JNIEnv<'_>, message: &str) {
    // Preserve an existing JVM exception (including allocation failures).
    if matches!(env.exception_check(), Ok(false)) {
        let _ = env.throw_new("java/lang/IllegalArgumentException", message);
    }
}

/// Decode `value`, the bytes of `BigInteger.toByteArray()` (big-endian two's
/// complement), into an `i128` without narrowing.
pub fn signed128(env: &mut JNIEnv<'_>, value: &JByteArray<'_>) -> Result<i128> {
    parse_signed128(&bytes(env, value)?)
}
fn parse_signed128(mut bytes: &[u8]) -> Result<i128> {
    if bytes.is_empty() {
        return Err("empty integer representation".into());
    }
    while bytes.len() > 16
        && ((bytes[0] == 0 && bytes[1] < 128) || (bytes[0] == 255 && bytes[1] >= 128))
    {
        bytes = &bytes[1..];
    }
    if bytes.len() > 16 {
        return Err("i128 input out of range".into());
    }
    let mut result = [if bytes[0] >= 128 { 255 } else { 0 }; 16];
    result[16 - bytes.len()..].copy_from_slice(bytes);
    Ok(i128::from_be_bytes(result))
}
/// Decode `value`, the bytes of `BigInteger.toByteArray()`, into a `u128`.
///
/// Unsigned input still uses BigInteger's signed encoding; negatives are rejected.
pub fn unsigned128(env: &mut JNIEnv<'_>, value: &JByteArray<'_>) -> Result<u128> {
    parse_unsigned128(&bytes(env, value)?)
}
fn parse_unsigned128(mut bytes: &[u8]) -> Result<u128> {
    if bytes.is_empty() || bytes[0] >= 128 {
        return Err("invalid unsigned integer".into());
    }
    while bytes.len() > 16 && bytes[0] == 0 {
        bytes = &bytes[1..];
    }
    if bytes.len() > 16 {
        return Err("u128 input out of range".into());
    }
    let mut result = [0; 16];
    result[16 - bytes.len()..].copy_from_slice(bytes);
    Ok(u128::from_be_bytes(result))
}

/// JNI storage alignment reserves the low pointer bit for Kotlin's consumed
/// state. The flat model requires `T` to have nonzero size.
#[repr(C, align(2))]
pub struct Allocation<T> {
    /// The source value owned by this JNI allocation.
    pub value: T,
}

/// Reclaim one JNI allocation and drop its source value.
///
/// Null or misaligned addresses return an error. The `Send` bound supports
/// destruction from whichever JVM thread closes the generated handle.
///
/// # Safety
/// `raw` must be the untagged address returned by `Box::into_raw` for a live
/// `Box<Allocation<T>>`, with the exact matching `T`. The caller must hold
/// exclusive access: no borrows or other frees may overlap this call. The
/// allocation must never be used again after success. Encoding validation does
/// not detect stale pointers or mismatched types.
///
/// ```
/// use prebindgen_jni_runtime::{Allocation, drop_pointer};
/// let raw = Box::into_raw(Box::new(Allocation { value: 7u64 }));
/// // SAFETY: this is the exact allocation type and its sole owner; it is freed once.
/// unsafe { drop_pointer::<u64>(raw as i64)?; }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub unsafe fn drop_pointer<T: Send>(raw: i64) -> Result<()> {
    drop(unsafe { take_allocation::<T>(raw) }?);
    Ok(())
}

// The caller must uphold drop_pointer's exclusive ownership contract.
unsafe fn take_allocation<T: Send>(
    raw: i64,
) -> std::result::Result<Box<Allocation<T>>, &'static str> {
    let pointer = raw as *mut Allocation<T>;
    prebindgen_runtime::check_pointer(pointer)?;
    Ok(unsafe { Box::from_raw(pointer) })
}

/// Drop an explicitly released or abandoned JNI owner.
///
/// # Safety
/// The same requirements as [drop_pointer] apply.
#[doc(hidden)]
#[inline]
pub unsafe fn drop_handle<T: Send>(mut env: JNIEnv<'_>, raw: i64) {
    // Report encoding errors directly. Only destruction needs panic containment.
    let owner = match unsafe { take_allocation::<T>(raw) } {
        Ok(owner) => owner,
        Err(message) => return fail(&mut env, message),
    };
    if let Err(message) = prebindgen_runtime::boundary(|| {
        drop(owner);
        Ok(())
    }) {
        fail(&mut env, &message);
    }
}

/// Write input ownership accounting, preserving an existing Java exception on failure.
pub fn write_input_receipt(
    env: &mut JNIEnv<'_>,
    receipt: &jni::objects::JLongArray<'_>,
    value: i64,
    failed: bool,
) {
    // Successful generated boundaries have no pending exception: retained
    // callback trampolines clear theirs, and other JNI errors return Err.
    // Avoid adding an exception probe to every successful packet call.
    let pending = if failed {
        env.exception_occurred().ok().filter(|e| !e.is_null())
    } else {
        None
    };
    if pending.is_some() {
        let _ = env.exception_clear();
    }
    let written = env.set_long_array_region(receipt, 0, &[value]);
    // Length and object type were validated before consumption. SetLongArrayRegion
    // does not allocate; failing to publish this receipt cannot be recovered safely.
    if written.is_err() {
        std::process::abort();
    }
    if let Some(exception) = pending {
        let _ = env.throw(exception);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn byte_objects_leave_the_tag_bit_free_without_an_anchor() {
        assert_eq!(
            std::mem::size_of::<Allocation<u64>>(),
            std::mem::size_of::<u64>()
        );
        assert!(std::mem::align_of::<Allocation<u8>>() >= 2);
        let allocation = Box::new(Allocation { value: 42u8 });
        let pointer = Box::into_raw(allocation);
        assert_eq!(pointer.addr() & 1, 0);
        unsafe {
            assert!(drop_pointer::<u8>(pointer as i64 | 1).is_err());
            assert!(drop_pointer::<u8>(pointer as i64).is_ok());
        }
    }
    #[test]
    fn typed_drop_rejects_bad_encodings_before_taking_ownership() {
        assert!(std::mem::align_of::<Allocation<u64>>() > 2);
        let raw = Box::into_raw(Box::new(Allocation { value: 42u64 })) as i64;
        unsafe {
            for invalid in [0, raw | 1, raw | 2] {
                assert_eq!(
                    drop_pointer::<u64>(invalid).unwrap_err(),
                    "null or misaligned allocation pointer"
                );
            }
            drop_pointer::<u64>(raw).unwrap();
        }
    }
    #[test]
    fn unpublished_and_transferred_objects_drop_once() {
        use std::sync::{
            atomic::{AtomicUsize, Ordering},
            Arc,
        };
        struct Tracked(Arc<AtomicUsize>);
        impl Drop for Tracked {
            fn drop(&mut self) {
                self.0.fetch_add(1, Ordering::SeqCst);
            }
        }
        let count = Arc::new(AtomicUsize::new(0));
        drop(Box::new(Allocation {
            value: Tracked(count.clone()),
        }));
        assert_eq!(count.load(Ordering::SeqCst), 1);
        let raw = Box::into_raw(Box::new(Allocation {
            value: Tracked(count.clone()),
        }));
        unsafe {
            drop_pointer::<Tracked>(raw as i64).unwrap();
        }
        assert_eq!(count.load(Ordering::SeqCst), 2);
        let raw = Box::into_raw(Box::new(Allocation {
            value: Tracked(count.clone()),
        }));
        let moved = unsafe { Box::from_raw(raw) }.value;
        assert_eq!(count.load(Ordering::SeqCst), 2);
        drop(moved);
        assert_eq!(count.load(Ordering::SeqCst), 3);
    }
    #[test]
    fn wide_integer_sign_extension_and_range_checks() {
        for value in [i128::MIN, i128::MAX, -1, 0, 1, 128] {
            assert_eq!(parse_signed128(&value.to_be_bytes()).unwrap(), value);
        }
        assert_eq!(parse_signed128(&[255]).unwrap(), -1);
        assert_eq!(parse_signed128(&[0, 128]).unwrap(), 128);
        let mut max_unsigned = vec![0];
        max_unsigned.extend([255; 16]);
        assert_eq!(parse_unsigned128(&max_unsigned).unwrap(), u128::MAX);
        assert!(parse_signed128(&max_unsigned).is_err());
        assert!(parse_unsigned128(&[255]).is_err());
        assert!(parse_signed128(&[0, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).is_err());
        assert!(parse_unsigned128(&[1; 17]).is_err());
        assert!(parse_signed128(&[]).is_err());
        assert!(parse_unsigned128(&[]).is_err());
    }
}
