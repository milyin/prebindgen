#[allow(dead_code, clippy::ptr_arg)]
fn __pb_owned_owned_vec_u8_672e72343c1b4cb4_len(value: &Vec<u8>) -> usize {
    value.len()
}
#[allow(dead_code, clippy::ptr_arg)]
fn __pb_owned_owned_vec_u8_672e72343c1b4cb4_view(value: &Vec<u8>) -> &[u8] {
    value.as_slice()
}
#[allow(dead_code, clippy::ptr_arg)]
fn __pb_owned_owned_vec_u8_672e72343c1b4cb4_view_mut(value: &mut Vec<u8>) -> &mut [u8] {
    value.as_mut_slice()
}
#[allow(dead_code)]
struct __PbOutputOwner<T: ?Sized>(*mut T);
impl<T: ?Sized> Drop for __PbOutputOwner<T> {
    fn drop(&mut self) {
        unsafe {
            drop(Box::from_raw(self.0));
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Pb128 {
    pub hi: u64,
    pub lo: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __PbRows {
    pub data: *const ::core::ffi::c_void,
    pub len: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __PbBuffer {
    pub data: *const u8,
    pub len: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __PbBufferMut {
    pub data: *mut u8,
    pub len: usize,
}
unsafe fn __pb_report_message(message: String, error: *mut *mut std::ffi::c_char) {
    if !error.is_null() {
        std::ptr::write(
            error,
            std::ffi::CString::new(message.replace('\0', "?")).unwrap().into_raw(),
        );
    }
}
/**# Safety
The pointer must be null or an unfreed error string returned by this library.*/
#[no_mangle]
pub unsafe extern "C" fn z_free_error(error: *mut std::ffi::c_char) {
    if !error.is_null() {
        drop(std::ffi::CString::from_raw(error));
    }
}
unsafe fn __pb_read<'a>(b: __PbBuffer) -> &'a [u8] {
    if b.len == 0 { &[] } else { std::slice::from_raw_parts(b.data, b.len) }
}
/**# Safety
    The buffer must have been returned by this library and not already freed.*/
#[no_mangle]
pub unsafe extern "C" fn z_free_buffer(b: __PbBuffer) {
    if !b.data.is_null() {
        drop(
            Box::from_raw(std::ptr::slice_from_raw_parts_mut(b.data as *mut u8, b.len)),
        );
    }
}
const _: () = {
    assert!(
        cfg!(all(target_arch = "x86_64", target_vendor = "unknown", target_os = "linux",
        target_env = "gnu")) && usize::BITS == 64u32,
        "C binding target differs from the Rust compilation target"
    );
};
/**# Safety
The pointer must be null or a live allocation of the declared type returned by this library. It must not be used again after this call.*/
#[no_mangle]
pub unsafe extern "C" fn z_drop_query(ptr: *mut perftest_flat::Query) {
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        if !ptr.is_null() {
            drop(Box::from_raw(ptr));
        }
        Ok(())
    }) {
        panic!("C destructor failed: {}", error);
    }
}
/**# Safety
The pointer must be null or a live allocation of the declared type returned by this library. It must not be used again after this call.*/
#[no_mangle]
pub unsafe extern "C" fn z_drop_keyexpr(ptr: *mut perftest_flat::KeyExpr) {
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        if !ptr.is_null() {
            drop(Box::from_raw(ptr));
        }
        Ok(())
    }) {
        panic!("C destructor failed: {}", error);
    }
}
/**# Safety
The pointer must be null or a live allocation of the declared type returned by this library. It must not be used again after this call.*/
#[no_mangle]
pub unsafe extern "C" fn z_drop_encoding(ptr: *mut perftest_flat::Encoding) {
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        if !ptr.is_null() {
            drop(Box::from_raw(ptr));
        }
        Ok(())
    }) {
        panic!("C destructor failed: {}", error);
    }
}
/**# Safety
The pointer must be null or a live allocation of the declared type returned by this library. It must not be used again after this call.*/
#[no_mangle]
pub unsafe extern "C" fn z_drop_zbytes(ptr: *mut perftest_flat::ZBytes) {
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        if !ptr.is_null() {
            drop(Box::from_raw(ptr));
        }
        Ok(())
    }) {
        panic!("C destructor failed: {}", error);
    }
}
struct __PbCallbackOwner {
    context: *mut ::core::ffi::c_void,
    drop: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void)>,
}
unsafe impl Send for __PbCallbackOwner {}
unsafe impl Sync for __PbCallbackOwner {}
impl __PbCallbackOwner {
    fn new(
        context: *mut ::core::ffi::c_void,
        drop: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void)>,
    ) -> Self {
        Self { context, drop }
    }
    fn context(&self) -> *mut ::core::ffi::c_void {
        self.context
    }
}
impl Drop for __PbCallbackOwner {
    fn drop(&mut self) {
        if let Some(drop) = self.drop {
            unsafe { drop(self.context) }
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct z_callback_1a0b2bc8105494ad {
    pub run: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut perftest_flat::Query) -> (),
    >,
    pub context: *mut ::core::ffi::c_void,
    pub drop: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void)>,
}
#[repr(C)]
pub struct z_encoding_get_id_result {
    pub v0: u16,
}
/**# Safety
Additional output pointers must be writable and disjoint from live inputs. Input buffers must be readable for their lengths. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations. Opaque pointers must be live allocations of the declared type. Owned inputs transfer to Rust; borrowed inputs obey Rust aliasing rules. Binding errors and Rust panics abort this non-Result call.*/
#[allow(
    clippy::let_and_return,
    clippy::needless_range_loop,
    clippy::needless_borrow,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
#[no_mangle]
pub unsafe extern "C" fn z_encoding_get_id(
    p0_w1: *const perftest_flat::Encoding,
) -> u16 {
    let mut storage = std::mem::MaybeUninit::<z_encoding_get_id_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut perftest_flat::Encoding;
            let p0_w0: &perftest_flat::Encoding = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = perftest_flat::encoding_get_id(__prebindgen_argument_0);
            let ret_w0 = source_value;
            let result = z_encoding_get_id_result {
                v0: ret_w0,
            };
            std::ptr::write(output, result);
            let _: () = {};
            Ok(())
        }
    }) {
        panic!("C binding failed: {}", error);
    }
    let value = storage.assume_init();
    value.v0
}
#[repr(C)]
pub struct z_keyexpr_as_str_result {
    pub v0: __PbBuffer,
}
/**# Safety
Additional output pointers must be writable and disjoint from live inputs. Input buffers must be readable for their lengths. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations. Opaque pointers must be live allocations of the declared type. Owned inputs transfer to Rust; borrowed inputs obey Rust aliasing rules. Binding errors and Rust panics abort this non-Result call.*/
#[allow(
    clippy::let_and_return,
    clippy::needless_range_loop,
    clippy::needless_borrow,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
#[no_mangle]
pub unsafe extern "C" fn z_keyexpr_as_str(
    p0_w1: *const perftest_flat::KeyExpr,
) -> __PbBuffer {
    let mut storage = std::mem::MaybeUninit::<z_keyexpr_as_str_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut perftest_flat::KeyExpr;
            let p0_w0: &perftest_flat::KeyExpr = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = perftest_flat::keyexpr_as_str(__prebindgen_argument_0);
            let ret_w0 = source_value;
            let ret_w0 = __PbBuffer {
                data: ret_w0.as_ptr().cast::<u8>(),
                len: ret_w0.len(),
            };
            let result = z_keyexpr_as_str_result {
                v0: ret_w0,
            };
            std::ptr::write(output, result);
            let _: () = {};
            Ok(())
        }
    }) {
        panic!("C binding failed: {}", error);
    }
    let value = storage.assume_init();
    value.v0
}
#[repr(C)]
pub struct z_projection_clones_result {
    pub v0: usize,
}
/**# Safety
Additional output pointers must be writable and disjoint from live inputs. Input buffers must be readable for their lengths. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations. Opaque pointers must be live allocations of the declared type. Owned inputs transfer to Rust; borrowed inputs obey Rust aliasing rules. Binding errors and Rust panics abort this non-Result call.*/
#[allow(
    clippy::let_and_return,
    clippy::needless_range_loop,
    clippy::needless_borrow,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
#[no_mangle]
pub unsafe extern "C" fn z_projection_clones() -> usize {
    let mut storage = std::mem::MaybeUninit::<z_projection_clones_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let source_value = perftest_flat::projection_clones();
            let ret_w0 = source_value;
            let result = z_projection_clones_result {
                v0: ret_w0,
            };
            std::ptr::write(output, result);
            let _: () = {};
            Ok(())
        }
    }) {
        panic!("C binding failed: {}", error);
    }
    let value = storage.assume_init();
    value.v0
}
#[repr(C)]
pub struct z_projection_drops_result {
    pub v0: usize,
}
/**# Safety
Additional output pointers must be writable and disjoint from live inputs. Input buffers must be readable for their lengths. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations. Opaque pointers must be live allocations of the declared type. Owned inputs transfer to Rust; borrowed inputs obey Rust aliasing rules. Binding errors and Rust panics abort this non-Result call.*/
#[allow(
    clippy::let_and_return,
    clippy::needless_range_loop,
    clippy::needless_borrow,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
#[no_mangle]
pub unsafe extern "C" fn z_projection_drops() -> usize {
    let mut storage = std::mem::MaybeUninit::<z_projection_drops_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let source_value = perftest_flat::projection_drops();
            let ret_w0 = source_value;
            let result = z_projection_drops_result {
                v0: ret_w0,
            };
            std::ptr::write(output, result);
            let _: () = {};
            Ok(())
        }
    }) {
        panic!("C binding failed: {}", error);
    }
    let value = storage.assume_init();
    value.v0
}
#[repr(C)]
pub struct z_query_drops_result {
    pub v0: usize,
}
/**# Safety
Additional output pointers must be writable and disjoint from live inputs. Input buffers must be readable for their lengths. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations. Opaque pointers must be live allocations of the declared type. Owned inputs transfer to Rust; borrowed inputs obey Rust aliasing rules. Binding errors and Rust panics abort this non-Result call.*/
#[allow(
    clippy::let_and_return,
    clippy::needless_range_loop,
    clippy::needless_borrow,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
#[no_mangle]
pub unsafe extern "C" fn z_query_drops() -> usize {
    let mut storage = std::mem::MaybeUninit::<z_query_drops_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let source_value = perftest_flat::query_drops();
            let ret_w0 = source_value;
            let result = z_query_drops_result { v0: ret_w0 };
            std::ptr::write(output, result);
            let _: () = {};
            Ok(())
        }
    }) {
        panic!("C binding failed: {}", error);
    }
    let value = storage.assume_init();
    value.v0
}
#[repr(C)]
pub struct z_query_emit_result {
    pub unused: u8,
}
/**# Safety
Additional output pointers must be writable and disjoint from live inputs. Input buffers must be readable for their lengths. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations. Opaque pointers must be live allocations of the declared type. Owned inputs transfer to Rust; borrowed inputs obey Rust aliasing rules. Binding errors and Rust panics abort this non-Result call.*/
#[allow(
    clippy::let_and_return,
    clippy::needless_range_loop,
    clippy::needless_borrow,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
#[no_mangle]
pub unsafe extern "C" fn z_query_emit(
    p0_w1: u8,
    p1_w1: u8,
    p2_w1: i32,
    p2_w3: u16,
    p3_w1: i32,
    p3_w3: __PbBuffer,
    p4_w1: i32,
    p5_callback: z_callback_1a0b2bc8105494ad,
) {
    let mut storage = std::mem::MaybeUninit::<z_query_emit_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w0: bool = ::core::convert::Into::into(p0_w1 != 0);
            let __prebindgen_argument_0 = p0_w0;
            let p1_w0: bool = ::core::convert::Into::into(p1_w1 != 0);
            let __prebindgen_argument_1 = p1_w0;
            let p2_w0 = if p2_w1 == 1i32 {
                {
                    let p2_w2: u16 = ::core::convert::Into::into(p2_w3);
                    let p2_w0_payload = p2_w2;
                    Some(p2_w0_payload)
                }
            } else {
                None
            };
            let __prebindgen_argument_2 = p2_w0;
            let p3_w0 = if p3_w1 == 1i32 {
                {
                    let p3_w2: Vec<u8> = ::core::convert::Into::into(unsafe {
                        __pb_read(p3_w3)
                    });
                    let p3_w0_payload = p3_w2;
                    Some(p3_w0_payload)
                }
            } else {
                None
            };
            let __prebindgen_argument_3 = p3_w0;
            let p4_w0 = match p4_w1 {
                0i32 => perftest_flat::ReplyKeyExpr::Any,
                1i32 => perftest_flat::ReplyKeyExpr::MatchingQuery,
                _ => unsafe { ::core::hint::unreachable_unchecked() }
            };
            let __prebindgen_argument_4 = p4_w0;
            let p5_callback_run = if true {
                Some(unsafe { p5_callback.run.unwrap_unchecked() })
            } else {
                None
            };
            let p5_callback_owner = if true {
                let owner = __PbCallbackOwner::new(
                    p5_callback.context,
                    p5_callback.drop,
                );
                {}
                Some(owner)
            } else {
                None
            };
            let p5_callback_run = p5_callback_run.expect("active callback");
            let p5_callback_owner = p5_callback_owner.expect("active callback");
            let p5_callback_value = move |callback_source_0: perftest_flat::Query| {
                let result = ::prebindgen_runtime::boundary(|| {
                    let callback_arg_0_w0: *mut perftest_flat::Query = Box::into_raw(
                        Box::new(callback_source_0),
                    );
                    let callback_arg_0_w0_owner = __PbOutputOwner(callback_arg_0_w0);
                    let callback_argument_0 = callback_arg_0_w0;
                    {
                        ::core::mem::forget(callback_arg_0_w0_owner);
                    }
                    let raw_result = unsafe {
                        p5_callback_run(p5_callback_owner.context(), callback_argument_0)
                    };
                    Ok(())
                });
                if let Err(error) = result {
                    ::prebindgen_runtime::report_callback_error(
                        "z_callback_1a0b2bc8105494ad",
                        "(perftest_flat :: Query)->()",
                        &error,
                    );
                }
            };
            let __prebindgen_argument_5 = p5_callback_value;
            let source_value = perftest_flat::query_emit(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
                __prebindgen_argument_2,
                __prebindgen_argument_3,
                __prebindgen_argument_4,
                __prebindgen_argument_5,
            );
            let result = z_query_emit_result { unused: 0 };
            std::ptr::write(output, result);
            let _: () = {};
            Ok(())
        }
    }) {
        panic!("C binding failed: {}", error);
    }
}
#[repr(C)]
pub struct z_query_encoding_clones_result {
    pub v0: usize,
}
/**# Safety
Additional output pointers must be writable and disjoint from live inputs. Input buffers must be readable for their lengths. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations. Opaque pointers must be live allocations of the declared type. Owned inputs transfer to Rust; borrowed inputs obey Rust aliasing rules. Binding errors and Rust panics abort this non-Result call.*/
#[allow(
    clippy::let_and_return,
    clippy::needless_range_loop,
    clippy::needless_borrow,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
#[no_mangle]
pub unsafe extern "C" fn z_query_encoding_clones() -> usize {
    let mut storage = std::mem::MaybeUninit::<z_query_encoding_clones_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let source_value = perftest_flat::query_encoding_clones();
            let ret_w0 = source_value;
            let result = z_query_encoding_clones_result {
                v0: ret_w0,
            };
            std::ptr::write(output, result);
            let _: () = {};
            Ok(())
        }
    }) {
        panic!("C binding failed: {}", error);
    }
    let value = storage.assume_init();
    value.v0
}
#[repr(C)]
pub struct z_query_encoding_drops_result {
    pub v0: usize,
}
/**# Safety
Additional output pointers must be writable and disjoint from live inputs. Input buffers must be readable for their lengths. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations. Opaque pointers must be live allocations of the declared type. Owned inputs transfer to Rust; borrowed inputs obey Rust aliasing rules. Binding errors and Rust panics abort this non-Result call.*/
#[allow(
    clippy::let_and_return,
    clippy::needless_range_loop,
    clippy::needless_borrow,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
#[no_mangle]
pub unsafe extern "C" fn z_query_encoding_drops() -> usize {
    let mut storage = std::mem::MaybeUninit::<z_query_encoding_drops_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let source_value = perftest_flat::query_encoding_drops();
            let ret_w0 = source_value;
            let result = z_query_encoding_drops_result {
                v0: ret_w0,
            };
            std::ptr::write(output, result);
            let _: () = {};
            Ok(())
        }
    }) {
        panic!("C binding failed: {}", error);
    }
    let value = storage.assume_init();
    value.v0
}
#[repr(C)]
pub struct z_query_get_accepts_replies_result {
    pub v0: i32,
}
/**# Safety
Additional output pointers must be writable and disjoint from live inputs. Input buffers must be readable for their lengths. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations. Opaque pointers must be live allocations of the declared type. Owned inputs transfer to Rust; borrowed inputs obey Rust aliasing rules. Binding errors and Rust panics abort this non-Result call.*/
#[allow(
    clippy::let_and_return,
    clippy::needless_range_loop,
    clippy::needless_borrow,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
#[no_mangle]
pub unsafe extern "C" fn z_query_get_accepts_replies(
    p0_w1: *const perftest_flat::Query,
) -> i32 {
    let mut storage = std::mem::MaybeUninit::<
        z_query_get_accepts_replies_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut perftest_flat::Query;
            let p0_w0: &perftest_flat::Query = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = perftest_flat::query_get_accepts_replies(
                __prebindgen_argument_0,
            );
            let ret_w0: i32 = match &(source_value) {
                perftest_flat::ReplyKeyExpr::Any => 0i32,
                perftest_flat::ReplyKeyExpr::MatchingQuery => 1i32,
            };
            let result = z_query_get_accepts_replies_result {
                v0: ret_w0,
            };
            std::ptr::write(output, result);
            let _: () = {};
            Ok(())
        }
    }) {
        panic!("C binding failed: {}", error);
    }
    let value = storage.assume_init();
    value.v0
}
#[repr(C)]
pub struct z_query_get_attachment_result {
    pub v0: *const perftest_flat::ZBytes,
}
/**# Safety
Additional output pointers must be writable and disjoint from live inputs. Input buffers must be readable for their lengths. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations. Opaque pointers must be live allocations of the declared type. Owned inputs transfer to Rust; borrowed inputs obey Rust aliasing rules. Binding errors and Rust panics abort this non-Result call.*/
#[allow(
    clippy::let_and_return,
    clippy::needless_range_loop,
    clippy::needless_borrow,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
#[no_mangle]
pub unsafe extern "C" fn z_query_get_attachment(
    p0_w1: *const perftest_flat::Query,
) -> *const perftest_flat::ZBytes {
    let mut storage = std::mem::MaybeUninit::<z_query_get_attachment_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut perftest_flat::Query;
            let p0_w0: &perftest_flat::Query = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = perftest_flat::query_get_attachment(
                __prebindgen_argument_0,
            );
            let (_, (ret_w0_value0,), ret_w0_commit) = if let Some(ret_w1) = source_value {
                let ret_w2: *const perftest_flat::ZBytes = ret_w1
                    as *const perftest_flat::ZBytes;
                let ret_w0_values = (ret_w2,);
                (1i32, ret_w0_values, Some(move || {}))
            } else {
                (0i32, (std::ptr::null(),), None)
            };
            let result = z_query_get_attachment_result {
                v0: ret_w0_value0,
            };
            std::ptr::write(output, result);
            let _: () = {
                if let Some(ret_w0_action) = ret_w0_commit {
                    ret_w0_action();
                }
            };
            Ok(())
        }
    }) {
        panic!("C binding failed: {}", error);
    }
    let value = storage.assume_init();
    value.v0
}
#[repr(C)]
pub struct z_query_get_encoding_result {
    pub v0: *const perftest_flat::Encoding,
}
/**# Safety
Additional output pointers must be writable and disjoint from live inputs. Input buffers must be readable for their lengths. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations. Opaque pointers must be live allocations of the declared type. Owned inputs transfer to Rust; borrowed inputs obey Rust aliasing rules. Binding errors and Rust panics abort this non-Result call.*/
#[allow(
    clippy::let_and_return,
    clippy::needless_range_loop,
    clippy::needless_borrow,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
#[no_mangle]
pub unsafe extern "C" fn z_query_get_encoding(
    p0_w1: *const perftest_flat::Query,
) -> *const perftest_flat::Encoding {
    let mut storage = std::mem::MaybeUninit::<z_query_get_encoding_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut perftest_flat::Query;
            let p0_w0: &perftest_flat::Query = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = perftest_flat::query_get_encoding(
                __prebindgen_argument_0,
            );
            let (_, (ret_w0_value0,), ret_w0_commit) = if let Some(ret_w1) = source_value {
                let ret_w2: *const perftest_flat::Encoding = ret_w1
                    as *const perftest_flat::Encoding;
                let ret_w0_values = (ret_w2,);
                (1i32, ret_w0_values, Some(move || {}))
            } else {
                (0i32, (std::ptr::null(),), None)
            };
            let result = z_query_get_encoding_result {
                v0: ret_w0_value0,
            };
            std::ptr::write(output, result);
            let _: () = {
                if let Some(ret_w0_action) = ret_w0_commit {
                    ret_w0_action();
                }
            };
            Ok(())
        }
    }) {
        panic!("C binding failed: {}", error);
    }
    let value = storage.assume_init();
    value.v0
}
#[repr(C)]
pub struct z_query_get_key_expr_result {
    pub v0: *const perftest_flat::KeyExpr,
}
/**# Safety
Additional output pointers must be writable and disjoint from live inputs. Input buffers must be readable for their lengths. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations. Opaque pointers must be live allocations of the declared type. Owned inputs transfer to Rust; borrowed inputs obey Rust aliasing rules. Binding errors and Rust panics abort this non-Result call.*/
#[allow(
    clippy::let_and_return,
    clippy::needless_range_loop,
    clippy::needless_borrow,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
#[no_mangle]
pub unsafe extern "C" fn z_query_get_key_expr(
    p0_w1: *const perftest_flat::Query,
) -> *const perftest_flat::KeyExpr {
    let mut storage = std::mem::MaybeUninit::<z_query_get_key_expr_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut perftest_flat::Query;
            let p0_w0: &perftest_flat::Query = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = perftest_flat::query_get_key_expr(
                __prebindgen_argument_0,
            );
            let ret_w0: *const perftest_flat::KeyExpr = source_value
                as *const perftest_flat::KeyExpr;
            let result = z_query_get_key_expr_result {
                v0: ret_w0,
            };
            std::ptr::write(output, result);
            let _: () = {};
            Ok(())
        }
    }) {
        panic!("C binding failed: {}", error);
    }
    let value = storage.assume_init();
    value.v0
}
#[repr(C)]
pub struct z_query_get_payload_result {
    pub v0: *const perftest_flat::ZBytes,
}
/**# Safety
Additional output pointers must be writable and disjoint from live inputs. Input buffers must be readable for their lengths. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations. Opaque pointers must be live allocations of the declared type. Owned inputs transfer to Rust; borrowed inputs obey Rust aliasing rules. Binding errors and Rust panics abort this non-Result call.*/
#[allow(
    clippy::let_and_return,
    clippy::needless_range_loop,
    clippy::needless_borrow,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
#[no_mangle]
pub unsafe extern "C" fn z_query_get_payload(
    p0_w1: *const perftest_flat::Query,
) -> *const perftest_flat::ZBytes {
    let mut storage = std::mem::MaybeUninit::<z_query_get_payload_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut perftest_flat::Query;
            let p0_w0: &perftest_flat::Query = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = perftest_flat::query_get_payload(__prebindgen_argument_0);
            let (_, (ret_w0_value0,), ret_w0_commit) = if let Some(ret_w1) = source_value {
                let ret_w2: *const perftest_flat::ZBytes = ret_w1
                    as *const perftest_flat::ZBytes;
                let ret_w0_values = (ret_w2,);
                (1i32, ret_w0_values, Some(move || {}))
            } else {
                (0i32, (std::ptr::null(),), None)
            };
            let result = z_query_get_payload_result {
                v0: ret_w0_value0,
            };
            std::ptr::write(output, result);
            let _: () = {
                if let Some(ret_w0_action) = ret_w0_commit {
                    ret_w0_action();
                }
            };
            Ok(())
        }
    }) {
        panic!("C binding failed: {}", error);
    }
    let value = storage.assume_init();
    value.v0
}
#[repr(C)]
pub struct z_query_key_clones_result {
    pub v0: usize,
}
/**# Safety
Additional output pointers must be writable and disjoint from live inputs. Input buffers must be readable for their lengths. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations. Opaque pointers must be live allocations of the declared type. Owned inputs transfer to Rust; borrowed inputs obey Rust aliasing rules. Binding errors and Rust panics abort this non-Result call.*/
#[allow(
    clippy::let_and_return,
    clippy::needless_range_loop,
    clippy::needless_borrow,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
#[no_mangle]
pub unsafe extern "C" fn z_query_key_clones() -> usize {
    let mut storage = std::mem::MaybeUninit::<z_query_key_clones_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let source_value = perftest_flat::query_key_clones();
            let ret_w0 = source_value;
            let result = z_query_key_clones_result {
                v0: ret_w0,
            };
            std::ptr::write(output, result);
            let _: () = {};
            Ok(())
        }
    }) {
        panic!("C binding failed: {}", error);
    }
    let value = storage.assume_init();
    value.v0
}
#[repr(C)]
pub struct z_query_key_drops_result {
    pub v0: usize,
}
/**# Safety
Additional output pointers must be writable and disjoint from live inputs. Input buffers must be readable for their lengths. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations. Opaque pointers must be live allocations of the declared type. Owned inputs transfer to Rust; borrowed inputs obey Rust aliasing rules. Binding errors and Rust panics abort this non-Result call.*/
#[allow(
    clippy::let_and_return,
    clippy::needless_range_loop,
    clippy::needless_borrow,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
#[no_mangle]
pub unsafe extern "C" fn z_query_key_drops() -> usize {
    let mut storage = std::mem::MaybeUninit::<z_query_key_drops_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let source_value = perftest_flat::query_key_drops();
            let ret_w0 = source_value;
            let result = z_query_key_drops_result {
                v0: ret_w0,
            };
            std::ptr::write(output, result);
            let _: () = {};
            Ok(())
        }
    }) {
        panic!("C binding failed: {}", error);
    }
    let value = storage.assume_init();
    value.v0
}
#[repr(C)]
pub struct z_z_bytes_id_result {
    pub v0: i64,
}
/**# Safety
Additional output pointers must be writable and disjoint from live inputs. Input buffers must be readable for their lengths. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations. Opaque pointers must be live allocations of the declared type. Owned inputs transfer to Rust; borrowed inputs obey Rust aliasing rules. Binding errors and Rust panics abort this non-Result call.*/
#[allow(
    clippy::let_and_return,
    clippy::needless_range_loop,
    clippy::needless_borrow,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
#[no_mangle]
pub unsafe extern "C" fn z_z_bytes_id(p0_w1: *const perftest_flat::ZBytes) -> i64 {
    let mut storage = std::mem::MaybeUninit::<z_z_bytes_id_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut perftest_flat::ZBytes;
            let p0_w0: &perftest_flat::ZBytes = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = perftest_flat::z_bytes_id(__prebindgen_argument_0);
            let ret_w0 = source_value;
            let result = z_z_bytes_id_result { v0: ret_w0 };
            std::ptr::write(output, result);
            let _: () = {};
            Ok(())
        }
    }) {
        panic!("C binding failed: {}", error);
    }
    let value = storage.assume_init();
    value.v0
}
const _: () = {
    konst::assertc_eq!(
        perftest_flat::FEATURES, "",
        "prebindgen: features mismatch between source crate and prebindgen generated file.\n\
                        This usually happens if source crate is compiled with different feature set\n\
                        for build dependencies and for library usage. You may need to explicitly set\n\
                        the necessary features."
    );
};
const _: () = assert!(
    ::core::mem::size_of:: < perftest_flat::Encoding > () != 0,
    "flat object `Encoding` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < perftest_flat::KeyExpr > () != 0,
    "flat object `KeyExpr` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < perftest_flat::Query > () != 0,
    "flat object `Query` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < perftest_flat::ReplyKeyExpr > () != 0,
    "flat object `ReplyKeyExpr` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < perftest_flat::ZBytes > () != 0,
    "flat object `ZBytes` must have nonzero size"
);
const _: () = assert!(
    perftest_flat::ReplyKeyExpr::Any as i128 == 0i32 as i128,
    "enum discriminant differs from captured source"
);
const _: () = assert!(
    perftest_flat::ReplyKeyExpr::MatchingQuery as i128 == 1i32 as i128,
    "enum discriminant differs from captured source"
);
