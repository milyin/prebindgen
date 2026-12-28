#[allow(dead_code, clippy::ptr_arg)]
fn __pb_owned_batch_len(value: &Vec<perftest_flat::LabelledPayload>) -> usize {
    value.len()
}
#[allow(dead_code, clippy::ptr_arg)]
fn __pb_owned_batch_view(
    value: &Vec<perftest_flat::LabelledPayload>,
) -> &[perftest_flat::LabelledPayload] {
    value.as_slice()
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
pub unsafe extern "C" fn labelled_free_error(error: *mut std::ffi::c_char) {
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
pub unsafe extern "C" fn labelled_free_buffer(b: __PbBuffer) {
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
pub unsafe extern "C" fn labelled_drop_string(ptr: *mut String) {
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
pub unsafe extern "C" fn labelled_drop_storage(
    ptr: *mut perftest_flat::LabelledStorage,
) {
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
pub unsafe extern "C" fn labelled_drop_item_handler(
    ptr: *mut perftest_flat::LabelledPayloadHandler,
) {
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
pub unsafe extern "C" fn labelled_drop_batch_handler(
    ptr: *mut perftest_flat::LabelledPayloadVecHandler,
) {
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        if !ptr.is_null() {
            drop(Box::from_raw(ptr));
        }
        Ok(())
    }) {
        panic!("C destructor failed: {}", error);
    }
}
#[allow(non_camel_case_types)]
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct __PbOwned_batch {
    storage: ::core::mem::MaybeUninit<[u8; 24usize]>,
}
const _: () = {
    assert!(
        ::core::mem::size_of:: < __PbOwned_batch > () == ::core::mem::size_of:: < Vec <
        perftest_flat::LabelledPayload > > (),
        "opaque owner size differs from its Rust type"
    );
    assert!(
        ::core::mem::align_of:: < __PbOwned_batch > () == ::core::mem::align_of:: < Vec <
        perftest_flat::LabelledPayload > > (),
        "opaque owner alignment differs from its Rust type"
    );
};
#[allow(non_camel_case_types)]
struct __PbOwnedGuard_batch(__PbOwned_batch);
impl Drop for __PbOwnedGuard_batch {
    fn drop(&mut self) {
        unsafe {
            ::core::ptr::drop_in_place(
                &mut self.0 as *mut __PbOwned_batch
                    as *mut Vec<perftest_flat::LabelledPayload>,
            );
        }
    }
}
#[allow(dead_code)]
impl __PbOwned_batch {
    fn from_rust(value: Vec<perftest_flat::LabelledPayload>) -> Self {
        let mut storage = ::core::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::core::ptr::write(
                storage.as_mut_ptr().cast::<Vec<perftest_flat::LabelledPayload>>(),
                value,
            );
            storage.assume_init()
        }
    }
    fn guard(value: Vec<perftest_flat::LabelledPayload>) -> __PbOwnedGuard_batch {
        __PbOwnedGuard_batch(Self::from_rust(value))
    }
    unsafe fn as_rust(&self) -> &Vec<perftest_flat::LabelledPayload> {
        &*(self as *const Self as *const Vec<perftest_flat::LabelledPayload>)
    }
    unsafe fn as_rust_mut(&mut self) -> &mut Vec<perftest_flat::LabelledPayload> {
        &mut *(self as *mut Self as *mut Vec<perftest_flat::LabelledPayload>)
    }
    unsafe fn into_rust(self) -> Vec<perftest_flat::LabelledPayload> {
        ::core::ptr::read(
            &self as *const Self as *const Vec<perftest_flat::LabelledPayload>,
        )
    }
    fn empty() -> Self {
        Self::from_rust(
            <Vec<perftest_flat::LabelledPayload> as ::core::default::Default>::default(),
        )
    }
}
/**# Safety
The pointer must be null or point to one live owner of this exact type. The owner is replaced by its empty value; previous views become invalid.*/
#[no_mangle]
pub unsafe extern "C" fn labelled_drop_batch(value: *mut __PbOwned_batch) {
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        if !value.is_null() {
            let _previous = ::core::ptr::replace(
                value as *mut Vec<perftest_flat::LabelledPayload>,
                <Vec<
                    perftest_flat::LabelledPayload,
                > as ::core::default::Default>::default(),
            );
        }
        Ok(())
    }) {
        panic!("C destructor failed: {}", error);
    }
}
#[allow(non_camel_case_types)]
#[derive(Clone, Copy)]
#[repr(C)]
pub struct __PbRecord_payload {
    pub id: i64,
    pub seq: i32,
    pub value: f64,
    pub flag: u8,
    pub label: *mut String,
}
const _: () = {
    let layout = [
        ::core::mem::size_of::<__PbRecord_payload>(),
        ::core::mem::align_of::<__PbRecord_payload>(),
        ::core::mem::offset_of!(__PbRecord_payload, id),
        ::core::mem::offset_of!(__PbRecord_payload, seq),
        ::core::mem::offset_of!(__PbRecord_payload, value),
        ::core::mem::offset_of!(__PbRecord_payload, flag),
        ::core::mem::offset_of!(__PbRecord_payload, label),
    ];
    assert!(layout[0] == ::core::mem::size_of:: < perftest_flat::LabelledPayload > ());
    assert!(layout[1] == ::core::mem::align_of:: < perftest_flat::LabelledPayload > ());
    assert!(
        layout[2usize] == ::core::mem::offset_of!(perftest_flat::LabelledPayload, id)
    );
    assert!(::core::mem::size_of:: < i64 > () == ::core::mem::size_of:: < i64 > ());
    assert!(::core::mem::align_of:: < i64 > () == ::core::mem::align_of:: < i64 > ());
    assert!(
        layout[3usize] == ::core::mem::offset_of!(perftest_flat::LabelledPayload, seq)
    );
    assert!(::core::mem::size_of:: < i32 > () == ::core::mem::size_of:: < i32 > ());
    assert!(::core::mem::align_of:: < i32 > () == ::core::mem::align_of:: < i32 > ());
    assert!(
        layout[4usize] == ::core::mem::offset_of!(perftest_flat::LabelledPayload, value)
    );
    assert!(::core::mem::size_of:: < f64 > () == ::core::mem::size_of:: < f64 > ());
    assert!(::core::mem::align_of:: < f64 > () == ::core::mem::align_of:: < f64 > ());
    assert!(
        layout[5usize] == ::core::mem::offset_of!(perftest_flat::LabelledPayload, flag)
    );
    assert!(::core::mem::size_of:: < bool > () == ::core::mem::size_of:: < u8 > ());
    assert!(::core::mem::align_of:: < bool > () == ::core::mem::align_of:: < u8 > ());
    assert!(
        layout[6usize] == ::core::mem::offset_of!(perftest_flat::LabelledPayload, label)
    );
    assert!(
        ::core::mem::size_of:: < Option < ::std::boxed::Box < String > > > () ==
        ::core::mem::size_of:: < * mut String > ()
    );
    assert!(
        ::core::mem::align_of:: < Option < ::std::boxed::Box < String > > > () ==
        ::core::mem::align_of:: < * mut String > ()
    );
    #[allow(dead_code)]
    fn check_fields(value: perftest_flat::LabelledPayload) {
        let perftest_flat::LabelledPayload {
            id: field_0,
            seq: field_1,
            value: field_2,
            flag: field_3,
            label: field_4,
        } = value;
        let _: i64 = field_0;
        let _: i32 = field_1;
        let _: f64 = field_2;
        let _: bool = field_3;
        let _: Option<::std::boxed::Box<String>> = field_4;
    }
};
#[allow(non_camel_case_types)]
struct __PbRecordGuard_payload(__PbRecord_payload);
impl Drop for __PbRecordGuard_payload {
    #[allow(unused_unsafe)]
    fn drop(&mut self) {
        unsafe {
            if !(self.0.label).is_null() {
                let _ = ::prebindgen_runtime::boundary(|| {
                    drop(Box::from_raw(self.0.label));
                    Ok(())
                });
            }
        }
    }
}
#[allow(
    dead_code,
    clippy::let_and_return,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    clippy::needless_borrow
)]
impl __PbRecord_payload {
    fn empty() -> Self {
        Self {
            id: 0,
            seq: 0,
            value: 0.0,
            flag: 0,
            label: std::ptr::null_mut(),
        }
    }
    fn from_rust(
        source: perftest_flat::LabelledPayload,
    ) -> ::prebindgen_runtime::Result<__PbRecordGuard_payload> {
        let source = ::core::mem::ManuallyDrop::new(source);
        Ok(
            __PbRecordGuard_payload(unsafe {
                ::core::ptr::read(::core::ptr::addr_of!(* source).cast::<Self>())
            }),
        )
    }
    unsafe fn into_rust(
        self,
    ) -> ::prebindgen_runtime::Result<perftest_flat::LabelledPayload> {
        Ok(
            ::core::ptr::read(
                ::core::ptr::addr_of!(self).cast::<perftest_flat::LabelledPayload>(),
            ),
        )
    }
}
/**# Safety
Pass a live or emptied record of this type, or null.*/
#[no_mangle]
pub unsafe extern "C" fn labelled_drop_payload(value: *mut __PbRecord_payload) {
    if !value.is_null() {
        drop(
            __PbRecordGuard_payload(
                ::core::ptr::replace(value, __PbRecord_payload::empty()),
            ),
        );
    }
}
/**# Safety
Pass exclusive storage of one live owning record.*/
#[no_mangle]
pub unsafe extern "C" fn labelled_take_payload(
    value: *mut __PbRecord_payload,
) -> __PbRecord_payload {
    ::core::ptr::replace(value, __PbRecord_payload::empty())
}
#[repr(C)]
#[derive(Clone, Copy)]
#[allow(non_camel_case_types)]
pub struct __PbRecordSlice_payload {
    pub data: *const __PbRecord_payload,
    pub len: usize,
}
/**# Safety
The owner must be live, aligned, and of this exact type.*/
#[no_mangle]
pub unsafe extern "C" fn labelled_batch_len(value: *const __PbOwned_batch) -> usize {
    (*value).as_rust().len()
}
/**# Safety
Keep the owner and all elements live and immutable while the view is in use.*/
#[no_mangle]
pub unsafe extern "C" fn labelled_batch_view(
    value: *const __PbOwned_batch,
) -> __PbRecordSlice_payload {
    let values = (*value).as_rust();
    __PbRecordSlice_payload {
        data: values.as_ptr().cast(),
        len: values.len(),
    }
}
/**# Safety
The owner must remain live and unmodified while an element pointer is used. The index must be smaller than the owner length.*/
#[no_mangle]
pub unsafe extern "C" fn labelled_batch_get(
    value: *const __PbOwned_batch,
    index: usize,
) -> *const perftest_flat::LabelledPayload {
    (*value).as_rust().get_unchecked(index) as *const perftest_flat::LabelledPayload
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
pub struct labelled_callback_2014f03cc1d56af2 {
    pub run: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *const __PbRecord_payload) -> (),
    >,
    pub context: *mut ::core::ffi::c_void,
    pub drop: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void)>,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct labelled_callback_7a241820d8292662 {
    pub run: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, __PbRecordSlice_payload) -> (),
    >,
    pub context: *mut ::core::ffi::c_void,
    pub drop: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void)>,
}
#[repr(C)]
pub struct labelled_item_handler_new_result {
    pub v0: *mut perftest_flat::LabelledPayloadHandler,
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
pub unsafe extern "C" fn labelled_item_handler_new(
    p0_callback: labelled_callback_2014f03cc1d56af2,
) -> *mut perftest_flat::LabelledPayloadHandler {
    let mut storage = std::mem::MaybeUninit::<
        labelled_item_handler_new_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_callback_run = if true {
                Some(unsafe { p0_callback.run.unwrap_unchecked() })
            } else {
                None
            };
            let p0_callback_owner = if true {
                let owner = __PbCallbackOwner::new(
                    p0_callback.context,
                    p0_callback.drop,
                );
                {}
                Some(owner)
            } else {
                None
            };
            let p0_callback_run = p0_callback_run.expect("active callback");
            let p0_callback_owner = p0_callback_owner.expect("active callback");
            let p0_callback_value = move |
                callback_source_0: &perftest_flat::LabelledPayload|
            {
                let result = ::prebindgen_runtime::boundary(|| {
                    let callback_arg_0_w0 = (callback_source_0
                        as *const perftest_flat::LabelledPayload)
                        .cast::<__PbRecord_payload>();
                    let callback_argument_0 = callback_arg_0_w0;
                    {}
                    let raw_result = unsafe {
                        p0_callback_run(p0_callback_owner.context(), callback_argument_0)
                    };
                    Ok(())
                });
                if let Err(error) = result {
                    ::prebindgen_runtime::report_callback_error(
                        "labelled_callback_2014f03cc1d56af2",
                        "(& perftest_flat :: LabelledPayload)->()",
                        &error,
                    );
                }
            };
            let __prebindgen_argument_0 = p0_callback_value;
            let source_value = perftest_flat::labelled_payload_handler_new(
                __prebindgen_argument_0,
            );
            let ret_w0: *mut perftest_flat::LabelledPayloadHandler = Box::into_raw(
                Box::new(source_value),
            );
            let ret_w0_owner = __PbOutputOwner(ret_w0);
            let result = labelled_item_handler_new_result {
                v0: ret_w0,
            };
            std::ptr::write(output, result);
            let _: () = {
                ::core::mem::forget(ret_w0_owner);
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
pub struct labelled_batch_handler_new_result {
    pub v0: *mut perftest_flat::LabelledPayloadVecHandler,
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
pub unsafe extern "C" fn labelled_batch_handler_new(
    p0_callback: labelled_callback_7a241820d8292662,
) -> *mut perftest_flat::LabelledPayloadVecHandler {
    let mut storage = std::mem::MaybeUninit::<
        labelled_batch_handler_new_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_callback_run = if true {
                Some(unsafe { p0_callback.run.unwrap_unchecked() })
            } else {
                None
            };
            let p0_callback_owner = if true {
                let owner = __PbCallbackOwner::new(
                    p0_callback.context,
                    p0_callback.drop,
                );
                {}
                Some(owner)
            } else {
                None
            };
            let p0_callback_run = p0_callback_run.expect("active callback");
            let p0_callback_owner = p0_callback_owner.expect("active callback");
            let p0_callback_value = move |
                callback_source_0: &[perftest_flat::LabelledPayload]|
            {
                let result = ::prebindgen_runtime::boundary(|| {
                    let callback_arg_0_w0: &[perftest_flat::LabelledPayload] = callback_source_0;
                    let callback_arg_0_w0 = __PbRecordSlice_payload {
                        data: callback_arg_0_w0.as_ptr().cast(),
                        len: callback_arg_0_w0.len(),
                    };
                    let callback_argument_0 = callback_arg_0_w0;
                    {}
                    let raw_result = unsafe {
                        p0_callback_run(p0_callback_owner.context(), callback_argument_0)
                    };
                    Ok(())
                });
                if let Err(error) = result {
                    ::prebindgen_runtime::report_callback_error(
                        "labelled_callback_7a241820d8292662",
                        "(& [perftest_flat :: LabelledPayload])->()",
                        &error,
                    );
                }
            };
            let __prebindgen_argument_0 = p0_callback_value;
            let source_value = perftest_flat::labelled_payload_vec_handler_new(
                __prebindgen_argument_0,
            );
            let ret_w0: *mut perftest_flat::LabelledPayloadVecHandler = Box::into_raw(
                Box::new(source_value),
            );
            let ret_w0_owner = __PbOutputOwner(ret_w0);
            let result = labelled_batch_handler_new_result {
                v0: ret_w0,
            };
            std::ptr::write(output, result);
            let _: () = {
                ::core::mem::forget(ret_w0_owner);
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
pub struct labelled_storage_callback_result {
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
pub unsafe extern "C" fn labelled_storage_callback(
    p0_w1: *const perftest_flat::LabelledStorage,
    p1_w1: *const perftest_flat::LabelledPayloadHandler,
) {
    let mut storage = std::mem::MaybeUninit::<
        labelled_storage_callback_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut perftest_flat::LabelledStorage;
            let p0_w0: &perftest_flat::LabelledStorage = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let p1_w1_pointer = p1_w1 as *mut perftest_flat::LabelledPayloadHandler;
            let p1_w0: &perftest_flat::LabelledPayloadHandler = unsafe {
                &(*p1_w1_pointer)
            };
            let __prebindgen_argument_1 = p1_w0;
            let source_value = perftest_flat::labelled_storage_callback(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let result = labelled_storage_callback_result {
                unused: 0,
            };
            std::ptr::write(output, result);
            let _: () = {};
            Ok(())
        }
    }) {
        panic!("C binding failed: {}", error);
    }
}
#[repr(C)]
pub struct labelled_storage_callback_vec_result {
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
pub unsafe extern "C" fn labelled_storage_callback_vec(
    p0_w1: *const perftest_flat::LabelledStorage,
    p1_w1: *const perftest_flat::LabelledPayloadVecHandler,
) {
    let mut storage = std::mem::MaybeUninit::<
        labelled_storage_callback_vec_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut perftest_flat::LabelledStorage;
            let p0_w0: &perftest_flat::LabelledStorage = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let p1_w1_pointer = p1_w1 as *mut perftest_flat::LabelledPayloadVecHandler;
            let p1_w0: &perftest_flat::LabelledPayloadVecHandler = unsafe {
                &(*p1_w1_pointer)
            };
            let __prebindgen_argument_1 = p1_w0;
            let source_value = perftest_flat::labelled_storage_callback_vec(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let result = labelled_storage_callback_vec_result {
                unused: 0,
            };
            std::ptr::write(output, result);
            let _: () = {};
            Ok(())
        }
    }) {
        panic!("C binding failed: {}", error);
    }
}
#[repr(C)]
pub struct labelled_storage_get_result {
    pub v0: i32,
    pub v1: __PbRecord_payload,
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
pub unsafe extern "C" fn labelled_storage_get(
    p0_w1: *const perftest_flat::LabelledStorage,
    out1: *mut __PbRecord_payload,
) -> i32 {
    let mut storage = std::mem::MaybeUninit::<labelled_storage_get_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut perftest_flat::LabelledStorage;
            let p0_w0: &perftest_flat::LabelledStorage = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = perftest_flat::labelled_storage_get(
                __prebindgen_argument_0,
            );
            let (ret_w0, (ret_w0_value0,), ret_w0_commit) = if let Some(ret_w1) = source_value {
                let ret_w2 = __PbRecord_payload::from_rust(ret_w1)?;
                let ret_w0_values = (ret_w2.0,);
                (
                    1i32,
                    ret_w0_values,
                    Some(move || {
                        ::core::mem::forget(ret_w2);
                    }),
                )
            } else {
                (0i32, (__PbRecord_payload::empty(),), None)
            };
            let result = labelled_storage_get_result {
                v0: ret_w0,
                v1: ret_w0_value0,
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
    std::ptr::write(out1, value.v1);
    value.v0
}
#[repr(C)]
pub struct labelled_storage_get_into_init_result {
    pub v0: u8,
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
pub unsafe extern "C" fn labelled_storage_get_into_init(
    p0_w1: *const perftest_flat::LabelledStorage,
    p1_w1: *mut __PbRecord_payload,
) -> u8 {
    let mut storage = std::mem::MaybeUninit::<
        labelled_storage_get_into_init_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut perftest_flat::LabelledStorage;
            let p0_w0: &perftest_flat::LabelledStorage = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let p1_w0: &mut perftest_flat::LabelledPayload = unsafe {
                &mut *p1_w1.cast::<perftest_flat::LabelledPayload>()
            };
            let __prebindgen_argument_1 = p1_w0;
            let source_value = perftest_flat::labelled_storage_get_into_init(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let ret_w0 = u8::from(source_value);
            let result = labelled_storage_get_into_init_result {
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
pub struct labelled_storage_get_into_uninit_result {
    pub v0: u8,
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
pub unsafe extern "C" fn labelled_storage_get_into_uninit(
    p0_w1: *const perftest_flat::LabelledStorage,
    p1_w1: *mut __PbRecord_payload,
) -> u8 {
    let mut storage = std::mem::MaybeUninit::<
        labelled_storage_get_into_uninit_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut perftest_flat::LabelledStorage;
            let p0_w0: &perftest_flat::LabelledStorage = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let p1_w0: &mut ::core::mem::MaybeUninit<perftest_flat::LabelledPayload> = unsafe {
                &mut *p1_w1.cast()
            };
            let __prebindgen_argument_1 = p1_w0;
            let source_value = perftest_flat::labelled_storage_get_into_uninit(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let ret_w0 = u8::from(source_value);
            let result = labelled_storage_get_into_uninit_result {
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
pub struct labelled_storage_get_vec_result {
    pub v0: i32,
    pub v1: __PbOwned_batch,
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
pub unsafe extern "C" fn labelled_storage_get_vec(
    p0_w1: *const perftest_flat::LabelledStorage,
    out1: *mut __PbOwned_batch,
) -> i32 {
    let mut storage = std::mem::MaybeUninit::<labelled_storage_get_vec_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut perftest_flat::LabelledStorage;
            let p0_w0: &perftest_flat::LabelledStorage = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = perftest_flat::labelled_storage_get_vec(
                __prebindgen_argument_0,
            );
            let (ret_w0, (ret_w0_value0,), ret_w0_commit) = if let Some(ret_w1) = source_value {
                let ret_w2 = __PbOwned_batch::guard(ret_w1);
                let ret_w0_values = (ret_w2.0,);
                (
                    1i32,
                    ret_w0_values,
                    Some(move || {
                        ::core::mem::forget(ret_w2);
                    }),
                )
            } else {
                (0i32, (__PbOwned_batch::empty(),), None)
            };
            let result = labelled_storage_get_vec_result {
                v0: ret_w0,
                v1: ret_w0_value0,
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
    std::ptr::write(out1, value.v1);
    value.v0
}
#[repr(C)]
pub struct labelled_storage_new_result {
    pub v0: *mut perftest_flat::LabelledStorage,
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
pub unsafe extern "C" fn labelled_storage_new() -> *mut perftest_flat::LabelledStorage {
    let mut storage = std::mem::MaybeUninit::<labelled_storage_new_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let source_value = perftest_flat::labelled_storage_new();
            let ret_w0: *mut perftest_flat::LabelledStorage = Box::into_raw(
                Box::new(source_value),
            );
            let ret_w0_owner = __PbOutputOwner(ret_w0);
            let result = labelled_storage_new_result {
                v0: ret_w0,
            };
            std::ptr::write(output, result);
            let _: () = {
                ::core::mem::forget(ret_w0_owner);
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
pub struct labelled_storage_put_by_read_result {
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
pub unsafe extern "C" fn labelled_storage_put_by_read(
    p0_w1: *mut perftest_flat::LabelledStorage,
    p1_w1: *const __PbRecord_payload,
) {
    let mut storage = std::mem::MaybeUninit::<
        labelled_storage_put_by_read_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut perftest_flat::LabelledStorage;
            let p0_w0: &mut perftest_flat::LabelledStorage = unsafe {
                &mut (*p0_w1_pointer)
            };
            let __prebindgen_argument_0 = p0_w0;
            let p1_w0: &perftest_flat::LabelledPayload = unsafe {
                &*p1_w1.cast::<perftest_flat::LabelledPayload>()
            };
            let __prebindgen_argument_1 = p1_w0;
            let source_value = perftest_flat::labelled_storage_put_by_read(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let result = labelled_storage_put_by_read_result {
                unused: 0,
            };
            std::ptr::write(output, result);
            let _: () = {};
            Ok(())
        }
    }) {
        panic!("C binding failed: {}", error);
    }
}
#[repr(C)]
pub struct labelled_storage_put_by_read_and_update_result {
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
pub unsafe extern "C" fn labelled_storage_put_by_read_and_update(
    p0_w1: *mut perftest_flat::LabelledStorage,
    p1_w1: *mut __PbRecord_payload,
) {
    let mut storage = std::mem::MaybeUninit::<
        labelled_storage_put_by_read_and_update_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut perftest_flat::LabelledStorage;
            let p0_w0: &mut perftest_flat::LabelledStorage = unsafe {
                &mut (*p0_w1_pointer)
            };
            let __prebindgen_argument_0 = p0_w0;
            let p1_w0: &mut perftest_flat::LabelledPayload = unsafe {
                &mut *p1_w1.cast::<perftest_flat::LabelledPayload>()
            };
            let __prebindgen_argument_1 = p1_w0;
            let source_value = perftest_flat::labelled_storage_put_by_read_and_update(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let result = labelled_storage_put_by_read_and_update_result {
                unused: 0,
            };
            std::ptr::write(output, result);
            let _: () = {};
            Ok(())
        }
    }) {
        panic!("C binding failed: {}", error);
    }
}
#[repr(C)]
pub struct labelled_storage_put_by_take_result {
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
pub unsafe extern "C" fn labelled_storage_put_by_take(
    p0_w1: *mut perftest_flat::LabelledStorage,
    p1_w1: *mut __PbRecord_payload,
) {
    let mut storage = std::mem::MaybeUninit::<
        labelled_storage_put_by_take_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut perftest_flat::LabelledStorage;
            let p0_w0: &mut perftest_flat::LabelledStorage = unsafe {
                &mut (*p0_w1_pointer)
            };
            let __prebindgen_argument_0 = p0_w0;
            let p1_w0 = unsafe {
                ::core::ptr::replace(p1_w1, __PbRecord_payload::empty())
            };
            {}
            let p1_w0 = unsafe { p1_w0.into_rust() }?;
            let __prebindgen_argument_1 = p1_w0;
            let source_value = perftest_flat::labelled_storage_put_by_take(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let result = labelled_storage_put_by_take_result {
                unused: 0,
            };
            std::ptr::write(output, result);
            let _: () = {};
            Ok(())
        }
    }) {
        panic!("C binding failed: {}", error);
    }
}
#[repr(C)]
pub struct labelled_storage_put_slice_result {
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
pub unsafe extern "C" fn labelled_storage_put_slice(
    p0_w1: *mut perftest_flat::LabelledStorage,
    p1_w1: __PbRecordSlice_payload,
) {
    let mut storage = std::mem::MaybeUninit::<
        labelled_storage_put_slice_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut perftest_flat::LabelledStorage;
            let p0_w0: &mut perftest_flat::LabelledStorage = unsafe {
                &mut (*p0_w1_pointer)
            };
            let __prebindgen_argument_0 = p0_w0;
            let p1_w0 = if true {
                let ptr = if p1_w1.len == 0 && p1_w1.data.is_null() {
                    ::core::ptr::NonNull::<perftest_flat::LabelledPayload>::dangling()
                        .as_ptr() as *const perftest_flat::LabelledPayload
                } else {
                    p1_w1.data.cast()
                };
                Some(unsafe { ::core::slice::from_raw_parts(ptr, p1_w1.len) })
            } else {
                None
            };
            let __prebindgen_argument_1 = p1_w0.expect("active record slice");
            let source_value = perftest_flat::labelled_storage_put_slice(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let result = labelled_storage_put_slice_result {
                unused: 0,
            };
            std::ptr::write(output, result);
            let _: () = {};
            Ok(())
        }
    }) {
        panic!("C binding failed: {}", error);
    }
}
#[repr(C)]
pub struct labelled_string_len_result {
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
pub unsafe extern "C" fn labelled_string_len(p0_w1: *const String) -> usize {
    let mut storage = std::mem::MaybeUninit::<labelled_string_len_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut String;
            let p0_w0: &String = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = perftest_flat::string_len(__prebindgen_argument_0);
            let ret_w0 = source_value;
            let result = labelled_string_len_result {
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
pub struct labelled_string_new_result {
    pub v0: *mut String,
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
pub unsafe extern "C" fn labelled_string_new(p0_w1: __PbBuffer) -> *mut String {
    let mut storage = std::mem::MaybeUninit::<labelled_string_new_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            #[allow(unused_mut, unused_assignments)]
            let mut p0_w0 = None;
            p0_w0 = Some(unsafe { std::str::from_utf8_unchecked(__pb_read(p0_w1)) });
            let __prebindgen_argument_0 = ::core::convert::AsRef::<
                str,
            >::as_ref(p0_w0.as_ref().expect("active value"));
            let source_value = perftest_flat::string_new(__prebindgen_argument_0);
            let ret_w0: *mut String = Box::into_raw(Box::new(source_value));
            let ret_w0_owner = __PbOutputOwner(ret_w0);
            let result = labelled_string_new_result {
                v0: ret_w0,
            };
            std::ptr::write(output, result);
            let _: () = {
                ::core::mem::forget(ret_w0_owner);
            };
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
    ::core::mem::size_of:: < perftest_flat::LabelledPayload > () != 0,
    "flat object `LabelledPayload` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < perftest_flat::LabelledPayloadHandler > () != 0,
    "flat object `LabelledPayloadHandler` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < perftest_flat::LabelledPayloadVecHandler > () != 0,
    "flat object `LabelledPayloadVecHandler` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < perftest_flat::LabelledStorage > () != 0,
    "flat object `LabelledStorage` must have nonzero size"
);
