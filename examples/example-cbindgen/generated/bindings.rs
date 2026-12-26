#[allow(dead_code, clippy::ptr_arg)]
fn __pb_owned_owned_vec_f64_eff40c4f4e4b6d03_len(value: &Vec<f64>) -> usize {
    value.len()
}
#[allow(dead_code, clippy::ptr_arg)]
fn __pb_owned_owned_vec_f64_eff40c4f4e4b6d03_view(value: &Vec<f64>) -> &[f64] {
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
pub unsafe extern "C" fn example_free_error(error: *mut std::ffi::c_char) {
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
pub unsafe extern "C" fn example_free_buffer(b: __PbBuffer) {
    if !b.data.is_null() {
        drop(
            Box::from_raw(std::ptr::slice_from_raw_parts_mut(b.data as *mut u8, b.len)),
        );
    }
}
#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __PbSliceView_f64 {
    pub data: *const ::core::primitive::f64,
    pub len: usize,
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
pub unsafe extern "C" fn example_drop_calculator(ptr: *mut example_flat::Calculator) {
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
pub unsafe extern "C" fn example_drop_string(ptr: *mut String) {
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
pub unsafe extern "C" fn example_drop_local_counter(
    ptr: *mut example_flat::LocalCounter,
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
pub struct __PbOwned_owned_vec_f64_eff40c4f4e4b6d03 {
    storage: ::core::mem::MaybeUninit<[u8; 24usize]>,
}
const _: () = {
    assert!(
        ::core::mem::size_of:: < __PbOwned_owned_vec_f64_eff40c4f4e4b6d03 > () ==
        ::core::mem::size_of:: < Vec < f64 > > (),
        "opaque owner size differs from its Rust type"
    );
    assert!(
        ::core::mem::align_of:: < __PbOwned_owned_vec_f64_eff40c4f4e4b6d03 > () ==
        ::core::mem::align_of:: < Vec < f64 > > (),
        "opaque owner alignment differs from its Rust type"
    );
};
#[allow(non_camel_case_types)]
struct __PbOwnedGuard_owned_vec_f64_eff40c4f4e4b6d03(
    __PbOwned_owned_vec_f64_eff40c4f4e4b6d03,
);
impl Drop for __PbOwnedGuard_owned_vec_f64_eff40c4f4e4b6d03 {
    fn drop(&mut self) {
        unsafe {
            ::core::ptr::drop_in_place(
                &mut self.0 as *mut __PbOwned_owned_vec_f64_eff40c4f4e4b6d03
                    as *mut Vec<f64>,
            );
        }
    }
}
#[allow(dead_code)]
impl __PbOwned_owned_vec_f64_eff40c4f4e4b6d03 {
    fn from_rust(value: Vec<f64>) -> Self {
        let mut storage = ::core::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::core::ptr::write(storage.as_mut_ptr().cast::<Vec<f64>>(), value);
            storage.assume_init()
        }
    }
    fn guard(value: Vec<f64>) -> __PbOwnedGuard_owned_vec_f64_eff40c4f4e4b6d03 {
        __PbOwnedGuard_owned_vec_f64_eff40c4f4e4b6d03(Self::from_rust(value))
    }
    unsafe fn as_rust(&self) -> &Vec<f64> {
        &*(self as *const Self as *const Vec<f64>)
    }
    unsafe fn as_rust_mut(&mut self) -> &mut Vec<f64> {
        &mut *(self as *mut Self as *mut Vec<f64>)
    }
    unsafe fn into_rust(self) -> Vec<f64> {
        ::core::ptr::read(&self as *const Self as *const Vec<f64>)
    }
    fn empty() -> Self {
        Self::from_rust(<Vec<f64> as ::core::default::Default>::default())
    }
}
/**# Safety
The pointer must be null or point to one live owner of this exact type. The owner is replaced by its empty value; previous views become invalid.*/
#[no_mangle]
pub unsafe extern "C" fn example_drop_owned_vec_f64_eff40c4f4e4b6d03(
    value: *mut __PbOwned_owned_vec_f64_eff40c4f4e4b6d03,
) {
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        if !value.is_null() {
            let _previous = ::core::ptr::replace(
                value as *mut Vec<f64>,
                <Vec<f64> as ::core::default::Default>::default(),
            );
        }
        Ok(())
    }) {
        panic!("C destructor failed: {}", error);
    }
}
/**# Safety
The owner must be live, aligned, and of this exact type.*/
#[no_mangle]
pub unsafe extern "C" fn example_owned_vec_f64_eff40c4f4e4b6d03_len(
    value: *const __PbOwned_owned_vec_f64_eff40c4f4e4b6d03,
) -> usize {
    (*value).as_rust().len()
}
/**# Safety
Keep the owner alive; do not mutate it, obtain overlapping exclusive/mutable access, consume or destroy it until the returned view's last use.*/
#[no_mangle]
pub unsafe extern "C" fn example_owned_vec_f64_eff40c4f4e4b6d03_view(
    value: *const __PbOwned_owned_vec_f64_eff40c4f4e4b6d03,
) -> __PbSliceView_f64 {
    let values = __pb_owned_owned_vec_f64_eff40c4f4e4b6d03_view((*value).as_rust());
    __PbSliceView_f64 {
        data: values.as_ptr(),
        len: values.len(),
    }
}
/**# Safety
The owner must remain live and unmodified while an element pointer is used. The index must be smaller than the owner length.*/
#[no_mangle]
pub unsafe extern "C" fn example_owned_vec_f64_eff40c4f4e4b6d03_get(
    value: *const __PbOwned_owned_vec_f64_eff40c4f4e4b6d03,
    index: usize,
) -> *const f64 {
    (*value).as_rust().get_unchecked(index) as *const f64
}
#[allow(non_camel_case_types)]
#[derive(Clone, Copy)]
#[repr(C)]
pub struct __PbRecord_caption {
    pub id: u64,
    pub text: *mut String,
    pub emphatic: u8,
}
#[allow(non_camel_case_types)]
struct __PbRecordGuard_caption(__PbRecord_caption);
impl Drop for __PbRecordGuard_caption {
    #[allow(unused_unsafe)]
    fn drop(&mut self) {
        unsafe {
            if !(self.0.text).is_null() {
                let _ = ::prebindgen_runtime::boundary(|| {
                    drop(Box::from_raw(self.0.text));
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
impl __PbRecord_caption {
    fn empty() -> Self {
        Self {
            id: 0,
            text: std::ptr::null_mut(),
            emphatic: 0,
        }
    }
    fn from_rust(
        source: example_flat::Caption,
    ) -> ::prebindgen_runtime::Result<__PbRecordGuard_caption> {
        let member_w2 = source.id;
        let member_w5: *mut String = Box::into_raw(Box::new(source.text));
        let member_w5_owner = __PbOutputOwner(member_w5);
        let member_w8 = u8::from(source.emphatic);
        let value = Self {
            id: member_w2,
            text: member_w5,
            emphatic: member_w8,
        };
        ::core::mem::forget(member_w5_owner);
        Ok(__PbRecordGuard_caption(value))
    }
    unsafe fn into_rust(self) -> ::prebindgen_runtime::Result<example_flat::Caption> {
        #[allow(unused_mut)]
        let mut remaining = __PbRecordGuard_caption(self);
        Ok(example_flat::Caption {
            id: {
                let member_w1 = remaining.0.id;
                {
                    let member_w0: u64 = ::core::convert::Into::into(member_w1);
                    let decoded = member_w0;
                    decoded
                }
            },
            text: {
                let member_w4_enum_slot = ::core::ptr::addr_of_mut!(remaining.0. text);
                let member_w4 = remaining.0.text;
                {
                    let member_w4_pointer = member_w4 as *mut String;
                    let member_w3: String = {
                        let member_w3 = unsafe { Box::from_raw(member_w4_pointer) };
                        unsafe {
                            ::core::ptr::write(
                                member_w4_enum_slot,
                                ::core::ptr::null_mut(),
                            );
                        }
                        {}
                        *member_w3
                    };
                    let decoded = member_w3;
                    decoded
                }
            },
            emphatic: {
                let member_w7 = remaining.0.emphatic;
                {
                    let member_w6: bool = ::core::convert::Into::into(member_w7 != 0);
                    let decoded = member_w6;
                    decoded
                }
            },
        })
    }
}
/**# Safety
Pass a live or emptied record of this type, or null.*/
#[no_mangle]
pub unsafe extern "C" fn example_drop_caption(value: *mut __PbRecord_caption) {
    if !value.is_null() {
        drop(
            __PbRecordGuard_caption(
                ::core::ptr::replace(value, __PbRecord_caption::empty()),
            ),
        );
    }
}
/**# Safety
Pass exclusive storage of one live owning record.*/
#[no_mangle]
pub unsafe extern "C" fn example_take_caption(
    value: *mut __PbRecord_caption,
) -> __PbRecord_caption {
    ::core::ptr::replace(value, __PbRecord_caption::empty())
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __PbEnum_example_shape_a1 {
    pub v0: f64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __PbEnum_example_shape_a2 {
    pub width: f64,
    pub height: f64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __PbEnum_example_shape_a3 {
    pub v0: *mut String,
    pub v1: i32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub union __PbEnum_example_shape_payload {
    pub __empty: [u8; 0],
    pub a1: ::core::mem::ManuallyDrop<__PbEnum_example_shape_a1>,
    pub a2: ::core::mem::ManuallyDrop<__PbEnum_example_shape_a2>,
    pub a3: ::core::mem::ManuallyDrop<__PbEnum_example_shape_a3>,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __PbEnum_example_shape {
    pub tag: i32,
    pub payload: __PbEnum_example_shape_payload,
}
#[allow(dead_code)]
impl __PbEnum_example_shape {
    fn empty() -> Self {
        Self {
            tag: -1,
            payload: __PbEnum_example_shape_payload {
                __empty: [],
            },
        }
    }
}
/**# Safety
Value must point to a live carrier of this exact type, or be null.*/
#[no_mangle]
pub unsafe extern "C" fn example_drop_shape(value: *mut __PbEnum_example_shape) {
    if value.is_null() {
        return;
    }
    let tag = (*value).tag;
    (*value).tag = -1;
    match tag {
        -1 => {}
        0i32 => {}
        1i32 => {}
        2i32 => {}
        3i32 => {
            if !(::core::ptr::read(
                (value)
                    .cast::<u8>()
                    .wrapping_add(
                        ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                            + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v0),
                    )
                    .cast::<*mut String>(),
            ))
                .is_null()
            {
                drop(
                    Box::from_raw(
                        ::core::ptr::read(
                            (value)
                                .cast::<u8>()
                                .wrapping_add(
                                    ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                        + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v0),
                                )
                                .cast::<*mut String>(),
                        ),
                    ),
                );
            }
        }
        _ => ::core::hint::unreachable_unchecked(),
    }
}
/**# Safety
Value must point to a live carrier of this exact type.*/
#[no_mangle]
pub unsafe extern "C" fn example_take_shape(
    value: *mut __PbEnum_example_shape,
) -> __PbEnum_example_shape {
    ::core::ptr::replace(value, __PbEnum_example_shape::empty())
}
#[allow(non_camel_case_types)]
#[derive(Clone, Copy)]
#[repr(C)]
pub struct __PbRecord_drawing {
    pub id: u64,
    pub shape: __PbEnum_example_shape,
}
#[allow(non_camel_case_types)]
struct __PbRecordGuard_drawing(__PbRecord_drawing);
impl Drop for __PbRecordGuard_drawing {
    #[allow(unused_unsafe)]
    fn drop(&mut self) {
        unsafe {
            {
                let mut carrier = self.0.shape;
                example_drop_shape(::core::ptr::addr_of_mut!(carrier));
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
impl __PbRecord_drawing {
    fn empty() -> Self {
        Self {
            id: 0,
            shape: __PbEnum_example_shape::empty(),
        }
    }
    fn from_rust(
        source: example_flat::Drawing,
    ) -> ::prebindgen_runtime::Result<__PbRecordGuard_drawing> {
        let member_w2 = source.id;
        #[allow(non_camel_case_types)]
        enum __PbEnumCommit_member_w7<F0, F1, F2, F3> {
            A0(F0),
            A1(F1),
            A2(F2),
            A3(F3),
        }
        let (
            member_w7_tag,
            (
                __member_w7_a1_value0,
                __member_w7_a2_value0,
                __member_w7_a2_value1,
                __member_w7_a3_value0,
                __member_w7_a3_value1,
            ),
            __member_w7_commit,
        ) = match source.shape {
            example_flat::Shape::Empty => {
                let values = (0.0, 0.0, 0.0, std::ptr::null_mut(), 0);
                (0i32, values, __PbEnumCommit_member_w7::A0(move || {}))
            }
            example_flat::Shape::Circle(__member_w7_a1_b0) => {
                let member_w7_a1_f0 = __member_w7_a1_b0;
                let values = (member_w7_a1_f0, 0.0, 0.0, std::ptr::null_mut(), 0);
                (1i32, values, __PbEnumCommit_member_w7::A1(move || {}))
            }
            example_flat::Shape::Rect {
                width: __member_w7_a2_b0,
                height: __member_w7_a2_b1,
            } => {
                let member_w7_a2_f0 = __member_w7_a2_b0;
                let member_w7_a2_f1 = __member_w7_a2_b1;
                let values = (
                    0.0,
                    member_w7_a2_f0,
                    member_w7_a2_f1,
                    std::ptr::null_mut(),
                    0,
                );
                (2i32, values, __PbEnumCommit_member_w7::A2(move || {}))
            }
            example_flat::Shape::Labeled(__member_w7_a3_b0, __member_w7_a3_b1) => {
                let member_w7_a3_f0: *mut String = Box::into_raw(
                    Box::new(__member_w7_a3_b0),
                );
                let member_w7_a3_f0_owner = __PbOutputOwner(member_w7_a3_f0);
                let member_w7_a3_f1: i32 = match &(__member_w7_a3_b1) {
                    example_flat::Operation::Add => 0i32,
                    example_flat::Operation::Sub => 1i32,
                    example_flat::Operation::Mul => 2i32,
                    example_flat::Operation::Div => 3i32,
                };
                let values = (0.0, 0.0, 0.0, member_w7_a3_f0, member_w7_a3_f1);
                (
                    3i32,
                    values,
                    __PbEnumCommit_member_w7::A3(move || {
                        ::core::mem::forget(member_w7_a3_f0_owner);
                    }),
                )
            }
        };
        let member_w7_carrier_value = match member_w7_tag {
            0i32 => {
                __PbEnum_example_shape {
                    tag: 0i32,
                    payload: __PbEnum_example_shape_payload {
                        __empty: [],
                    },
                }
            }
            1i32 => {
                __PbEnum_example_shape {
                    tag: 1i32,
                    payload: __PbEnum_example_shape_payload {
                        a1: ::core::mem::ManuallyDrop::new(__PbEnum_example_shape_a1 {
                            v0: __member_w7_a1_value0,
                        }),
                    },
                }
            }
            2i32 => {
                __PbEnum_example_shape {
                    tag: 2i32,
                    payload: __PbEnum_example_shape_payload {
                        a2: ::core::mem::ManuallyDrop::new(__PbEnum_example_shape_a2 {
                            width: __member_w7_a2_value0,
                            height: __member_w7_a2_value1,
                        }),
                    },
                }
            }
            3i32 => {
                __PbEnum_example_shape {
                    tag: 3i32,
                    payload: __PbEnum_example_shape_payload {
                        a3: ::core::mem::ManuallyDrop::new(__PbEnum_example_shape_a3 {
                            v0: __member_w7_a3_value0,
                            v1: __member_w7_a3_value1,
                        }),
                    },
                }
            }
            _ => unsafe { ::core::hint::unreachable_unchecked() }
        };
        let value = Self {
            id: member_w2,
            shape: member_w7_carrier_value,
        };
        match __member_w7_commit {
            __PbEnumCommit_member_w7::A0(action) => action(),
            __PbEnumCommit_member_w7::A1(action) => action(),
            __PbEnumCommit_member_w7::A2(action) => action(),
            __PbEnumCommit_member_w7::A3(action) => action(),
        }
        Ok(__PbRecordGuard_drawing(value))
    }
    unsafe fn into_rust(self) -> ::prebindgen_runtime::Result<example_flat::Drawing> {
        #[allow(unused_mut)]
        let mut remaining = __PbRecordGuard_drawing(self);
        Ok(example_flat::Drawing {
            id: {
                let member_w1 = remaining.0.id;
                {
                    let member_w0: u64 = ::core::convert::Into::into(member_w1);
                    let decoded = member_w0;
                    decoded
                }
            },
            shape: {
                let member_w4 = ::core::ptr::addr_of_mut!(remaining.0. shape);
                {
                    #[allow(unused_parens)]
                    let member_w4_carrier = member_w4;
                    let member_w4_tag = if true {
                        unsafe { (*member_w4_carrier).tag }
                    } else {
                        0
                    };
                    let member_w4_a1_f0 = if (member_w4_tag) == 1i32 {
                        unsafe {
                            ::core::ptr::read(
                                (member_w4_carrier)
                                    .cast::<u8>()
                                    .wrapping_add(
                                        ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                            + ::core::mem::offset_of!(__PbEnum_example_shape_a1, v0),
                                    )
                                    .cast::<f64>(),
                            )
                        }
                    } else {
                        0.0
                    };
                    let member_w4_a2_f0 = if (member_w4_tag) == 2i32 {
                        unsafe {
                            ::core::ptr::read(
                                (member_w4_carrier)
                                    .cast::<u8>()
                                    .wrapping_add(
                                        ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                            + ::core::mem::offset_of!(__PbEnum_example_shape_a2, width),
                                    )
                                    .cast::<f64>(),
                            )
                        }
                    } else {
                        0.0
                    };
                    let member_w4_a2_f1 = if (member_w4_tag) == 2i32 {
                        unsafe {
                            ::core::ptr::read(
                                (member_w4_carrier)
                                    .cast::<u8>()
                                    .wrapping_add(
                                        ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                            + ::core::mem::offset_of!(__PbEnum_example_shape_a2, height),
                                    )
                                    .cast::<f64>(),
                            )
                        }
                    } else {
                        0.0
                    };
                    let member_w4_a3_f0_enum_slot = if (member_w4_tag) == 3i32 {
                        (member_w4_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v0),
                            )
                            .cast::<*mut String>()
                    } else {
                        ::core::ptr::null_mut()
                    };
                    let member_w4_a3_f0 = if (member_w4_tag) == 3i32 {
                        unsafe {
                            ::core::ptr::read(
                                (member_w4_carrier)
                                    .cast::<u8>()
                                    .wrapping_add(
                                        ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                            + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v0),
                                    )
                                    .cast::<*mut String>(),
                            )
                        }
                    } else {
                        std::ptr::null_mut()
                    };
                    let member_w4_a3_f1 = if (member_w4_tag) == 3i32 {
                        unsafe {
                            ::core::ptr::read(
                                (member_w4_carrier)
                                    .cast::<u8>()
                                    .wrapping_add(
                                        ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                            + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v1),
                                    )
                                    .cast::<i32>(),
                            )
                        }
                    } else {
                        0
                    };
                    let member_w4_remaining = if true {
                        unsafe {
                            (*member_w4_carrier).tag = -1;
                        }
                        {}
                        Some(
                            ::prebindgen_runtime::CallbackReturnCleanup::new(move || {
                                unsafe {
                                    #[allow(clippy::collapsible_if)]
                                    if (member_w4_tag) == 3i32 {
                                        if !(::core::ptr::read(
                                            (member_w4_carrier)
                                                .cast::<u8>()
                                                .wrapping_add(
                                                    ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                                        + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v0),
                                                )
                                                .cast::<*mut String>(),
                                        ))
                                            .is_null()
                                        {
                                            let _ = ::prebindgen_runtime::boundary(|| {
                                                drop(
                                                    Box::from_raw(
                                                        ::core::ptr::read(
                                                            (member_w4_carrier)
                                                                .cast::<u8>()
                                                                .wrapping_add(
                                                                    ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                                                        + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v0),
                                                                )
                                                                .cast::<*mut String>(),
                                                        ),
                                                    ),
                                                );
                                                Ok(())
                                            });
                                        }
                                    }
                                }
                                Ok(())
                            }),
                        )
                    } else {
                        None
                    };
                    let member_w5: example_flat::Shape = match member_w4_tag {
                        0i32 => example_flat::Shape::Empty,
                        1i32 => {
                            let member_w5_a1_f0_value: f64 = ::core::convert::Into::into(
                                member_w4_a1_f0,
                            );
                            let member_w5_a1_f0 = member_w5_a1_f0_value;
                            example_flat::Shape::Circle(member_w5_a1_f0)
                        }
                        2i32 => {
                            let member_w5_a2_f0_value: f64 = ::core::convert::Into::into(
                                member_w4_a2_f0,
                            );
                            let member_w5_a2_f0 = member_w5_a2_f0_value;
                            let member_w5_a2_f1_value: f64 = ::core::convert::Into::into(
                                member_w4_a2_f1,
                            );
                            let member_w5_a2_f1 = member_w5_a2_f1_value;
                            example_flat::Shape::Rect {
                                width: member_w5_a2_f0,
                                height: member_w5_a2_f1,
                            }
                        }
                        3i32 => {
                            let member_w4_a3_f0_pointer = member_w4_a3_f0 as *mut String;
                            let member_w5_a3_f0_value: String = {
                                let member_w5_a3_f0_value = unsafe {
                                    Box::from_raw(member_w4_a3_f0_pointer)
                                };
                                unsafe {
                                    ::core::ptr::write(
                                        member_w4_a3_f0_enum_slot,
                                        ::core::ptr::null_mut(),
                                    );
                                }
                                *member_w5_a3_f0_value
                            };
                            let member_w5_a3_f0 = member_w5_a3_f0_value;
                            let member_w5_a3_f1_value = match member_w4_a3_f1 {
                                0i32 => example_flat::Operation::Add,
                                1i32 => example_flat::Operation::Sub,
                                2i32 => example_flat::Operation::Mul,
                                3i32 => example_flat::Operation::Div,
                                _ => unsafe { ::core::hint::unreachable_unchecked() }
                            };
                            let member_w5_a3_f1 = member_w5_a3_f1_value;
                            example_flat::Shape::Labeled(
                                member_w5_a3_f0,
                                member_w5_a3_f1,
                            )
                        }
                        _ => unsafe { ::core::hint::unreachable_unchecked() }
                    };
                    let decoded = member_w5;
                    decoded
                }
            },
        })
    }
}
/**# Safety
Pass a live or emptied record of this type, or null.*/
#[no_mangle]
pub unsafe extern "C" fn example_drop_drawing(value: *mut __PbRecord_drawing) {
    if !value.is_null() {
        drop(
            __PbRecordGuard_drawing(
                ::core::ptr::replace(value, __PbRecord_drawing::empty()),
            ),
        );
    }
}
/**# Safety
Pass exclusive storage of one live owning record.*/
#[no_mangle]
pub unsafe extern "C" fn example_take_drawing(
    value: *mut __PbRecord_drawing,
) -> __PbRecord_drawing {
    ::core::ptr::replace(value, __PbRecord_drawing::empty())
}
#[allow(non_camel_case_types)]
#[derive(Clone, Copy)]
#[repr(C)]
pub struct __PbRecord_foo {
    pub id: u64,
    pub x86_64_field: u64,
    pub stable_field: u64,
}
const _: () = {
    let layout = [
        ::core::mem::size_of::<__PbRecord_foo>(),
        ::core::mem::align_of::<__PbRecord_foo>(),
        ::core::mem::offset_of!(__PbRecord_foo, id),
        ::core::mem::offset_of!(__PbRecord_foo, x86_64_field),
        ::core::mem::offset_of!(__PbRecord_foo, stable_field),
    ];
    assert!(layout[0] == ::core::mem::size_of:: < example_flat::Foo > ());
    assert!(layout[1] == ::core::mem::align_of:: < example_flat::Foo > ());
    assert!(layout[2usize] == ::core::mem::offset_of!(example_flat::Foo, id));
    assert!(::core::mem::size_of:: < u64 > () == ::core::mem::size_of:: < u64 > ());
    assert!(::core::mem::align_of:: < u64 > () == ::core::mem::align_of:: < u64 > ());
    assert!(layout[3usize] == ::core::mem::offset_of!(example_flat::Foo, x86_64_field));
    assert!(::core::mem::size_of:: < u64 > () == ::core::mem::size_of:: < u64 > ());
    assert!(::core::mem::align_of:: < u64 > () == ::core::mem::align_of:: < u64 > ());
    assert!(layout[4usize] == ::core::mem::offset_of!(example_flat::Foo, stable_field));
    assert!(::core::mem::size_of:: < u64 > () == ::core::mem::size_of:: < u64 > ());
    assert!(::core::mem::align_of:: < u64 > () == ::core::mem::align_of:: < u64 > ());
    assert!(! ::core::mem::needs_drop:: < example_flat::Foo > ());
    #[allow(dead_code)]
    fn check_fields(value: example_flat::Foo) {
        let example_flat::Foo {
            id: field_0,
            x86_64_field: field_1,
            stable_field: field_2,
        } = value;
        let _: u64 = field_0;
        let _: u64 = field_1;
        let _: u64 = field_2;
    }
};
#[allow(non_camel_case_types)]
struct __PbRecordGuard_foo(__PbRecord_foo);
impl Drop for __PbRecordGuard_foo {
    #[allow(unused_unsafe)]
    fn drop(&mut self) {
        unsafe {}
    }
}
#[allow(
    dead_code,
    clippy::let_and_return,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    clippy::needless_borrow
)]
impl __PbRecord_foo {
    fn empty() -> Self {
        Self {
            id: 0,
            x86_64_field: 0,
            stable_field: 0,
        }
    }
    fn from_rust(
        source: example_flat::Foo,
    ) -> ::prebindgen_runtime::Result<__PbRecordGuard_foo> {
        let source = ::core::mem::ManuallyDrop::new(source);
        Ok(
            __PbRecordGuard_foo(unsafe {
                ::core::ptr::read(::core::ptr::addr_of!(* source).cast::<Self>())
            }),
        )
    }
    unsafe fn into_rust(self) -> ::prebindgen_runtime::Result<example_flat::Foo> {
        Ok(::core::ptr::read(::core::ptr::addr_of!(self).cast::<example_flat::Foo>()))
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
#[allow(non_camel_case_types)]
pub struct __PbRecordSlice_foo {
    pub data: *const __PbRecord_foo,
    pub len: usize,
}
#[allow(non_camel_case_types)]
#[derive(Clone, Copy)]
#[repr(C)]
pub struct __PbRecord_labelled {
    pub active: u8,
    pub op: i32,
    pub label: *mut String,
}
const _: () = {
    let layout = [
        ::core::mem::size_of::<__PbRecord_labelled>(),
        ::core::mem::align_of::<__PbRecord_labelled>(),
        ::core::mem::offset_of!(__PbRecord_labelled, active),
        ::core::mem::offset_of!(__PbRecord_labelled, op),
        ::core::mem::offset_of!(__PbRecord_labelled, label),
    ];
    assert!(layout[0] == ::core::mem::size_of:: < example_flat::Labelled > ());
    assert!(layout[1] == ::core::mem::align_of:: < example_flat::Labelled > ());
    assert!(layout[2usize] == ::core::mem::offset_of!(example_flat::Labelled, active));
    assert!(::core::mem::size_of:: < bool > () == ::core::mem::size_of:: < u8 > ());
    assert!(::core::mem::align_of:: < bool > () == ::core::mem::align_of:: < u8 > ());
    assert!(layout[3usize] == ::core::mem::offset_of!(example_flat::Labelled, op));
    assert!(
        ::core::mem::size_of:: < example_flat::Operation > () == ::core::mem::size_of:: <
        i32 > ()
    );
    assert!(
        ::core::mem::align_of:: < example_flat::Operation > () == ::core::mem::align_of::
        < i32 > ()
    );
    assert!(layout[4usize] == ::core::mem::offset_of!(example_flat::Labelled, label));
    assert!(
        ::core::mem::size_of:: < Option < ::std::boxed::Box < String > > > () ==
        ::core::mem::size_of:: < * mut String > ()
    );
    assert!(
        ::core::mem::align_of:: < Option < ::std::boxed::Box < String > > > () ==
        ::core::mem::align_of:: < * mut String > ()
    );
    #[allow(dead_code)]
    fn check_fields(value: example_flat::Labelled) {
        let example_flat::Labelled { active: field_0, op: field_1, label: field_2 } = value;
        let _: bool = field_0;
        let _: example_flat::Operation = field_1;
        let _: Option<::std::boxed::Box<String>> = field_2;
    }
};
#[allow(non_camel_case_types)]
struct __PbRecordGuard_labelled(__PbRecord_labelled);
impl Drop for __PbRecordGuard_labelled {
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
impl __PbRecord_labelled {
    fn empty() -> Self {
        Self {
            active: 0,
            op: 0,
            label: std::ptr::null_mut(),
        }
    }
    fn from_rust(
        source: example_flat::Labelled,
    ) -> ::prebindgen_runtime::Result<__PbRecordGuard_labelled> {
        let source = ::core::mem::ManuallyDrop::new(source);
        Ok(
            __PbRecordGuard_labelled(unsafe {
                ::core::ptr::read(::core::ptr::addr_of!(* source).cast::<Self>())
            }),
        )
    }
    unsafe fn into_rust(self) -> ::prebindgen_runtime::Result<example_flat::Labelled> {
        Ok(
            ::core::ptr::read(
                ::core::ptr::addr_of!(self).cast::<example_flat::Labelled>(),
            ),
        )
    }
}
/**# Safety
Pass a live or emptied record of this type, or null.*/
#[no_mangle]
pub unsafe extern "C" fn example_drop_labelled(value: *mut __PbRecord_labelled) {
    if !value.is_null() {
        drop(
            __PbRecordGuard_labelled(
                ::core::ptr::replace(value, __PbRecord_labelled::empty()),
            ),
        );
    }
}
/**# Safety
Pass exclusive storage of one live owning record.*/
#[no_mangle]
pub unsafe extern "C" fn example_take_labelled(
    value: *mut __PbRecord_labelled,
) -> __PbRecord_labelled {
    ::core::ptr::replace(value, __PbRecord_labelled::empty())
}
#[repr(C)]
#[derive(Clone, Copy)]
#[allow(non_camel_case_types)]
pub struct __PbRecordSlice_labelled {
    pub data: *const __PbRecord_labelled,
    pub len: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __PbEnum_example_note_a1 {
    pub v0: __PbRecord_caption,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __PbEnum_example_note_a2 {
    pub v0: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __PbEnum_example_note_a3 {
    pub v0: u8,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __PbEnum_example_note_a4 {
    pub v0: __PbRecord_drawing,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub union __PbEnum_example_note_payload {
    pub __empty: [u8; 0],
    pub a1: ::core::mem::ManuallyDrop<__PbEnum_example_note_a1>,
    pub a2: ::core::mem::ManuallyDrop<__PbEnum_example_note_a2>,
    pub a3: ::core::mem::ManuallyDrop<__PbEnum_example_note_a3>,
    pub a4: ::core::mem::ManuallyDrop<__PbEnum_example_note_a4>,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __PbEnum_example_note {
    pub tag: i32,
    pub payload: __PbEnum_example_note_payload,
}
#[allow(dead_code)]
impl __PbEnum_example_note {
    fn empty() -> Self {
        Self {
            tag: -1,
            payload: __PbEnum_example_note_payload {
                __empty: [],
            },
        }
    }
}
/**# Safety
Value must point to a live carrier of this exact type, or be null.*/
#[no_mangle]
pub unsafe extern "C" fn example_drop_note(value: *mut __PbEnum_example_note) {
    if value.is_null() {
        return;
    }
    let tag = (*value).tag;
    (*value).tag = -1;
    match tag {
        -1 => {}
        0i32 => {}
        1i32 => {
            drop(
                __PbRecordGuard_caption(
                    ::core::ptr::read(
                        (value)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_note, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_note_a1, v0),
                            )
                            .cast::<__PbRecord_caption>(),
                    ),
                ),
            );
        }
        2i32 => {}
        3i32 => {}
        4i32 => {
            drop(
                __PbRecordGuard_drawing(
                    ::core::ptr::read(
                        (value)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_note, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_note_a4, v0),
                            )
                            .cast::<__PbRecord_drawing>(),
                    ),
                ),
            );
        }
        _ => ::core::hint::unreachable_unchecked(),
    }
}
/**# Safety
Value must point to a live carrier of this exact type.*/
#[no_mangle]
pub unsafe extern "C" fn example_take_note(
    value: *mut __PbEnum_example_note,
) -> __PbEnum_example_note {
    ::core::ptr::replace(value, __PbEnum_example_note::empty())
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
pub struct example_callback_d682f575f31aa1b1 {
    pub run: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, f64) -> ()>,
    pub context: *mut ::core::ffi::c_void,
    pub drop: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void)>,
}
#[repr(C)]
pub struct example_calculator_absorb_result {
    pub v0: f64,
}
/**# Safety
Success, ownership and nonnull error outputs must be writable and pairwise disjoint, with no unreleased prior error. Input allocations must satisfy their declared provenance, aliasing and ownership contract. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations.*/
#[allow(
    clippy::let_and_return,
    clippy::needless_range_loop,
    clippy::needless_borrow,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
#[no_mangle]
pub unsafe extern "C" fn example_calculator_absorb(
    p0_w1: *mut example_flat::Calculator,
    p1_w1: *const example_flat::Calculator,
    out0: *mut f64,
    ownership: *mut usize,
    error: *mut *mut std::ffi::c_char,
) -> bool {
    let ownership_accepted = ::core::cell::Cell::new(0usize);
    #[allow(unused_mut)]
    let mut error_reported = false;
    let mut success_committed = false;
    let mut storage = std::mem::MaybeUninit::<
        example_calculator_absorb_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut example_flat::Calculator;
            let p0_w0: example_flat::Calculator = {
                let p0_w0 = unsafe { Box::from_raw(p0_w1_pointer) };
                {
                    ownership_accepted.set(ownership_accepted.get() + (1usize));
                }
                *p0_w0
            };
            let __prebindgen_argument_0 = p0_w0;
            let p1_w1_pointer = p1_w1 as *mut example_flat::Calculator;
            let p1_w0: &example_flat::Calculator = unsafe { &(*p1_w1_pointer) };
            let __prebindgen_argument_1 = p1_w0;
            let source_value = example_flat::calculator_absorb(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let ret_w0 = match source_value {
                ::core::result::Result::Ok(value) => value,
                ::core::result::Result::Err(ret_w1) => {
                    return Err({
                        if !error.is_null() {
                            unsafe {
                                __pb_report_message(
                                    example_flat::error_get_message(&ret_w1),
                                    error,
                                )
                            };
                        }
                        error_reported = true;
                        String::new()
                    });
                }
            };
            let ret_w2 = ret_w0;
            let result = example_calculator_absorb_result {
                v0: ret_w2,
            };
            std::ptr::write(output, result);
            let _: () = {
                success_committed = true;
            };
            Ok(())
        }
    });
    std::ptr::write(ownership, ownership_accepted.get());
    match outcome {
        Ok(()) => {
            let value = storage.assume_init();
            std::ptr::write(out0, value.v0);
            true
        }
        Err(message) => {
            if success_committed {
                let value = storage.assume_init();
            }
            if !error_reported && !error.is_null() {
                unsafe { __pb_report_message(message, error) };
            }
            false
        }
    }
}
#[repr(C)]
pub struct example_calculator_apply_result {
    pub v0: f64,
}
/**# Safety
Success, ownership and nonnull error outputs must be writable and pairwise disjoint, with no unreleased prior error. Input allocations must satisfy their declared provenance, aliasing and ownership contract. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations.*/
#[allow(
    clippy::let_and_return,
    clippy::needless_range_loop,
    clippy::needless_borrow,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
#[no_mangle]
pub unsafe extern "C" fn example_calculator_apply(
    p0_w1: *mut example_flat::Calculator,
    p1_w1: i32,
    p2_w1: f64,
    out0: *mut f64,
    error: *mut *mut std::ffi::c_char,
) -> bool {
    #[allow(unused_mut)]
    let mut error_reported = false;
    let mut success_committed = false;
    let mut storage = std::mem::MaybeUninit::<example_calculator_apply_result>::uninit();
    let output = storage.as_mut_ptr();
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut example_flat::Calculator;
            let p0_w0: &mut example_flat::Calculator = unsafe { &mut (*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let p1_w0 = match p1_w1 {
                0i32 => example_flat::Operation::Add,
                1i32 => example_flat::Operation::Sub,
                2i32 => example_flat::Operation::Mul,
                3i32 => example_flat::Operation::Div,
                _ => unsafe { ::core::hint::unreachable_unchecked() }
            };
            let __prebindgen_argument_1 = p1_w0;
            let p2_w0: f64 = ::core::convert::Into::into(p2_w1);
            let __prebindgen_argument_2 = p2_w0;
            let source_value = example_flat::calculator_apply(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
                __prebindgen_argument_2,
            );
            let ret_w0 = match source_value {
                ::core::result::Result::Ok(value) => value,
                ::core::result::Result::Err(ret_w1) => {
                    return Err({
                        if !error.is_null() {
                            unsafe {
                                __pb_report_message(
                                    example_flat::error_get_message(&ret_w1),
                                    error,
                                )
                            };
                        }
                        error_reported = true;
                        String::new()
                    });
                }
            };
            let ret_w2 = ret_w0;
            let result = example_calculator_apply_result {
                v0: ret_w2,
            };
            std::ptr::write(output, result);
            let _: () = {
                success_committed = true;
            };
            Ok(())
        }
    });
    match outcome {
        Ok(()) => {
            let value = storage.assume_init();
            std::ptr::write(out0, value.v0);
            true
        }
        Err(message) => {
            if success_committed {
                let value = storage.assume_init();
            }
            if !error_reported && !error.is_null() {
                unsafe { __pb_report_message(message, error) };
            }
            false
        }
    }
}
#[repr(C)]
pub struct example_calculator_for_each_result {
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
pub unsafe extern "C" fn example_calculator_for_each(
    p0_w1: *const example_flat::Calculator,
    p1_callback: example_callback_d682f575f31aa1b1,
) {
    let mut storage = std::mem::MaybeUninit::<
        example_calculator_for_each_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut example_flat::Calculator;
            let p0_w0: &example_flat::Calculator = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let p1_callback_run = if true {
                Some(unsafe { p1_callback.run.unwrap_unchecked() })
            } else {
                None
            };
            let p1_callback_owner = if true {
                let owner = __PbCallbackOwner::new(
                    p1_callback.context,
                    p1_callback.drop,
                );
                {}
                Some(owner)
            } else {
                None
            };
            let p1_callback_run = p1_callback_run.expect("active callback");
            let p1_callback_owner = p1_callback_owner.expect("active callback");
            let p1_callback_value = move |callback_source_0: f64| {
                let result = ::prebindgen_runtime::boundary(|| {
                    let callback_arg_0_w0 = callback_source_0;
                    let callback_argument_0 = callback_arg_0_w0;
                    {}
                    let raw_result = unsafe {
                        p1_callback_run(p1_callback_owner.context(), callback_argument_0)
                    };
                    Ok(())
                });
                if let Err(error) = result {
                    ::prebindgen_runtime::report_callback_error(
                        "example_callback_d682f575f31aa1b1",
                        "(f64)->()",
                        &error,
                    );
                }
            };
            let __prebindgen_argument_1 = p1_callback_value;
            let source_value = example_flat::calculator_for_each(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let result = example_calculator_for_each_result {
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
pub struct example_calculator_get_count_result {
    pub v0: u64,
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
pub unsafe extern "C" fn example_calculator_get_count(
    p0_w1: *const example_flat::Calculator,
) -> u64 {
    let mut storage = std::mem::MaybeUninit::<
        example_calculator_get_count_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut example_flat::Calculator;
            let p0_w0: &example_flat::Calculator = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = example_flat::calculator_get_count(
                __prebindgen_argument_0,
            );
            let ret_w0 = source_value;
            let result = example_calculator_get_count_result {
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
pub struct example_calculator_get_history_result {
    pub v0: __PbOwned_owned_vec_f64_eff40c4f4e4b6d03,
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
pub unsafe extern "C" fn example_calculator_get_history(
    p0_w1: *const example_flat::Calculator,
) -> __PbOwned_owned_vec_f64_eff40c4f4e4b6d03 {
    let mut storage = std::mem::MaybeUninit::<
        example_calculator_get_history_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut example_flat::Calculator;
            let p0_w0: &example_flat::Calculator = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = example_flat::calculator_get_history(
                __prebindgen_argument_0,
            );
            let ret_w0 = __PbOwned_owned_vec_f64_eff40c4f4e4b6d03::guard(source_value);
            let result = example_calculator_get_history_result {
                v0: ret_w0.0,
            };
            std::ptr::write(output, result);
            let _: () = {
                ::core::mem::forget(ret_w0);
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
pub struct example_calculator_get_value_result {
    pub v0: f64,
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
pub unsafe extern "C" fn example_calculator_get_value(
    p0_w1: *const example_flat::Calculator,
) -> f64 {
    let mut storage = std::mem::MaybeUninit::<
        example_calculator_get_value_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut example_flat::Calculator;
            let p0_w0: &example_flat::Calculator = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = example_flat::calculator_get_value(
                __prebindgen_argument_0,
            );
            let ret_w0 = source_value;
            let result = example_calculator_get_value_result {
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
pub struct example_calculator_is_result {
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
pub unsafe extern "C" fn example_calculator_is(
    p0_w1: *const example_flat::Calculator,
    p1_w1: f64,
) -> u8 {
    let mut storage = std::mem::MaybeUninit::<example_calculator_is_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut example_flat::Calculator;
            let p0_w0: &example_flat::Calculator = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let p1_w0: f64 = ::core::convert::Into::into(p1_w1);
            let __prebindgen_argument_1 = p1_w0;
            let source_value = example_flat::calculator_is(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let ret_w0 = u8::from(source_value);
            let result = example_calculator_is_result {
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
pub struct example_calculator_merge_result {
    pub v0: *mut example_flat::Calculator,
}
/**# Safety
Success, ownership and nonnull error outputs must be writable and pairwise disjoint, with no unreleased prior error. Input allocations must satisfy their declared provenance, aliasing and ownership contract. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations.*/
#[allow(
    clippy::let_and_return,
    clippy::needless_range_loop,
    clippy::needless_borrow,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
#[no_mangle]
pub unsafe extern "C" fn example_calculator_merge(
    p0_w1: *mut example_flat::Calculator,
    p1_w1: *mut example_flat::Calculator,
    ownership: *mut usize,
    error: *mut *mut std::ffi::c_char,
) -> *mut example_flat::Calculator {
    let ownership_accepted = ::core::cell::Cell::new(0usize);
    #[allow(unused_mut)]
    let mut error_reported = false;
    let mut success_committed = false;
    let mut storage = std::mem::MaybeUninit::<example_calculator_merge_result>::uninit();
    let output = storage.as_mut_ptr();
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut example_flat::Calculator;
            let p0_w0: example_flat::Calculator = {
                let p0_w0 = unsafe { Box::from_raw(p0_w1_pointer) };
                {
                    ownership_accepted.set(ownership_accepted.get() + (1usize));
                }
                *p0_w0
            };
            let __prebindgen_argument_0 = p0_w0;
            let p1_w1_pointer = p1_w1 as *mut example_flat::Calculator;
            let p1_w0: example_flat::Calculator = {
                let p1_w0 = unsafe { Box::from_raw(p1_w1_pointer) };
                {
                    ownership_accepted.set(ownership_accepted.get() + (1usize));
                }
                *p1_w0
            };
            let __prebindgen_argument_1 = p1_w0;
            let source_value = example_flat::calculator_merge(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let ret_w0 = match source_value {
                ::core::result::Result::Ok(value) => value,
                ::core::result::Result::Err(ret_w1) => {
                    return Err({
                        if !error.is_null() {
                            unsafe {
                                __pb_report_message(
                                    example_flat::error_get_message(&ret_w1),
                                    error,
                                )
                            };
                        }
                        error_reported = true;
                        String::new()
                    });
                }
            };
            let ret_w2: *mut example_flat::Calculator = Box::into_raw(Box::new(ret_w0));
            let ret_w2_owner = __PbOutputOwner(ret_w2);
            let result = example_calculator_merge_result {
                v0: ret_w2,
            };
            std::ptr::write(output, result);
            let _: () = {
                ::core::mem::forget(ret_w2_owner);
                success_committed = true;
            };
            Ok(())
        }
    });
    std::ptr::write(ownership, ownership_accepted.get());
    match outcome {
        Ok(()) => {
            let value = storage.assume_init();
            value.v0
        }
        Err(message) => {
            if success_committed {
                let value = storage.assume_init();
                if !(value.v0).is_null() {
                    let _ = ::prebindgen_runtime::boundary(|| {
                        drop(Box::from_raw(value.v0));
                        Ok(())
                    });
                }
            }
            if !error_reported && !error.is_null() {
                unsafe { __pb_report_message(message, error) };
            }
            std::ptr::null_mut()
        }
    }
}
#[repr(C)]
pub struct example_calculator_new_result {
    pub v0: *mut example_flat::Calculator,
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
pub unsafe extern "C" fn example_calculator_new() -> *mut example_flat::Calculator {
    let mut storage = std::mem::MaybeUninit::<example_calculator_new_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let source_value = example_flat::calculator_new();
            let ret_w0: *mut example_flat::Calculator = Box::into_raw(
                Box::new(source_value),
            );
            let ret_w0_owner = __PbOutputOwner(ret_w0);
            let result = example_calculator_new_result {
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
pub struct example_calculator_new_clone_result {
    pub v0: *mut example_flat::Calculator,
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
pub unsafe extern "C" fn example_calculator_new_clone(
    p0_w1: *const example_flat::Calculator,
) -> *mut example_flat::Calculator {
    let mut storage = std::mem::MaybeUninit::<
        example_calculator_new_clone_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut example_flat::Calculator;
            let p0_w0: &example_flat::Calculator = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = example_flat::calculator_new_clone(
                __prebindgen_argument_0,
            );
            let ret_w0: *mut example_flat::Calculator = Box::into_raw(
                Box::new(source_value),
            );
            let ret_w0_owner = __PbOutputOwner(ret_w0);
            let result = example_calculator_new_clone_result {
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
pub struct example_calculator_new_from_str_result {
    pub v0: *mut example_flat::Calculator,
}
/**# Safety
Success, ownership and nonnull error outputs must be writable and pairwise disjoint, with no unreleased prior error. Input allocations must satisfy their declared provenance, aliasing and ownership contract. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations.*/
#[allow(
    clippy::let_and_return,
    clippy::needless_range_loop,
    clippy::needless_borrow,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
#[no_mangle]
pub unsafe extern "C" fn example_calculator_new_from_str(
    p0_w1: __PbBuffer,
    error: *mut *mut std::ffi::c_char,
) -> *mut example_flat::Calculator {
    #[allow(unused_mut)]
    let mut error_reported = false;
    let mut success_committed = false;
    let mut storage = std::mem::MaybeUninit::<
        example_calculator_new_from_str_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            #[allow(unused_mut, unused_assignments)]
            let mut p0_w0 = None;
            p0_w0 = Some(unsafe { std::str::from_utf8_unchecked(__pb_read(p0_w1)) });
            let __prebindgen_argument_0 = ::core::convert::AsRef::<
                str,
            >::as_ref(p0_w0.as_ref().expect("active value"));
            let source_value = example_flat::calculator_new_from_str(
                __prebindgen_argument_0,
            );
            let ret_w0 = match source_value {
                ::core::result::Result::Ok(value) => value,
                ::core::result::Result::Err(ret_w1) => {
                    return Err({
                        if !error.is_null() {
                            unsafe {
                                __pb_report_message(
                                    example_flat::error_get_message(&ret_w1),
                                    error,
                                )
                            };
                        }
                        error_reported = true;
                        String::new()
                    });
                }
            };
            let ret_w2: *mut example_flat::Calculator = Box::into_raw(Box::new(ret_w0));
            let ret_w2_owner = __PbOutputOwner(ret_w2);
            let result = example_calculator_new_from_str_result {
                v0: ret_w2,
            };
            std::ptr::write(output, result);
            let _: () = {
                ::core::mem::forget(ret_w2_owner);
                success_committed = true;
            };
            Ok(())
        }
    });
    match outcome {
        Ok(()) => {
            let value = storage.assume_init();
            value.v0
        }
        Err(message) => {
            if success_committed {
                let value = storage.assume_init();
                if !(value.v0).is_null() {
                    let _ = ::prebindgen_runtime::boundary(|| {
                        drop(Box::from_raw(value.v0));
                        Ok(())
                    });
                }
            }
            if !error_reported && !error.is_null() {
                unsafe { __pb_report_message(message, error) };
            }
            std::ptr::null_mut()
        }
    }
}
#[repr(C)]
pub struct example_calculator_to_string_result {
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
pub unsafe extern "C" fn example_calculator_to_string(
    p0_w1: *const example_flat::Calculator,
) -> *mut String {
    let mut storage = std::mem::MaybeUninit::<
        example_calculator_to_string_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut example_flat::Calculator;
            let p0_w0: &example_flat::Calculator = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = example_flat::calculator_to_string(
                __prebindgen_argument_0,
            );
            let ret_w0: *mut String = Box::into_raw(Box::new(source_value));
            let ret_w0_owner = __PbOutputOwner(ret_w0);
            let result = example_calculator_to_string_result {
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
pub struct example_caption_new_result {
    pub v0: __PbRecord_caption,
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
pub unsafe extern "C" fn example_caption_new(
    p0_w1: u64,
    p1_w1: __PbBuffer,
    p2_w1: u8,
) -> __PbRecord_caption {
    let mut storage = std::mem::MaybeUninit::<example_caption_new_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w0: u64 = ::core::convert::Into::into(p0_w1);
            let __prebindgen_argument_0 = p0_w0;
            #[allow(unused_mut, unused_assignments)]
            let mut p1_w0 = None;
            p1_w0 = Some(unsafe { std::str::from_utf8_unchecked(__pb_read(p1_w1)) });
            let __prebindgen_argument_1 = ::core::convert::AsRef::<
                str,
            >::as_ref(p1_w0.as_ref().expect("active value"));
            let p2_w0: bool = ::core::convert::Into::into(p2_w1 != 0);
            let __prebindgen_argument_2 = p2_w0;
            let source_value = example_flat::caption_new(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
                __prebindgen_argument_2,
            );
            let ret_w0 = __PbRecord_caption::from_rust(source_value)?;
            let result = example_caption_new_result {
                v0: ret_w0.0,
            };
            std::ptr::write(output, result);
            let _: () = {
                ::core::mem::forget(ret_w0);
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
pub struct example_drawing_get_shape_result {
    pub v0: __PbEnum_example_shape,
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
pub unsafe extern "C" fn example_drawing_get_shape(
    p0_w1: *mut __PbRecord_drawing,
) -> __PbEnum_example_shape {
    let mut storage = std::mem::MaybeUninit::<
        example_drawing_get_shape_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w0 = unsafe {
                ::core::ptr::replace(p0_w1, __PbRecord_drawing::empty())
            };
            {}
            let p0_w0 = unsafe { p0_w0.into_rust() }?;
            let __prebindgen_argument_0 = p0_w0;
            let source_value = example_flat::drawing_get_shape(__prebindgen_argument_0);
            #[allow(non_camel_case_types)]
            enum __PbEnumCommit_ret_w1<F0, F1, F2, F3> {
                A0(F0),
                A1(F1),
                A2(F2),
                A3(F3),
            }
            let (
                ret_w1_tag,
                (
                    __ret_w1_a1_value0,
                    __ret_w1_a2_value0,
                    __ret_w1_a2_value1,
                    __ret_w1_a3_value0,
                    __ret_w1_a3_value1,
                ),
                __ret_w1_commit,
            ) = match source_value {
                example_flat::Shape::Empty => {
                    let values = (0.0, 0.0, 0.0, std::ptr::null_mut(), 0);
                    (0i32, values, __PbEnumCommit_ret_w1::A0(move || {}))
                }
                example_flat::Shape::Circle(__ret_w1_a1_b0) => {
                    let ret_w1_a1_f0 = __ret_w1_a1_b0;
                    let values = (ret_w1_a1_f0, 0.0, 0.0, std::ptr::null_mut(), 0);
                    (1i32, values, __PbEnumCommit_ret_w1::A1(move || {}))
                }
                example_flat::Shape::Rect {
                    width: __ret_w1_a2_b0,
                    height: __ret_w1_a2_b1,
                } => {
                    let ret_w1_a2_f0 = __ret_w1_a2_b0;
                    let ret_w1_a2_f1 = __ret_w1_a2_b1;
                    let values = (
                        0.0,
                        ret_w1_a2_f0,
                        ret_w1_a2_f1,
                        std::ptr::null_mut(),
                        0,
                    );
                    (2i32, values, __PbEnumCommit_ret_w1::A2(move || {}))
                }
                example_flat::Shape::Labeled(__ret_w1_a3_b0, __ret_w1_a3_b1) => {
                    let ret_w1_a3_f0: *mut String = Box::into_raw(
                        Box::new(__ret_w1_a3_b0),
                    );
                    let ret_w1_a3_f0_owner = __PbOutputOwner(ret_w1_a3_f0);
                    let ret_w1_a3_f1: i32 = match &(__ret_w1_a3_b1) {
                        example_flat::Operation::Add => 0i32,
                        example_flat::Operation::Sub => 1i32,
                        example_flat::Operation::Mul => 2i32,
                        example_flat::Operation::Div => 3i32,
                    };
                    let values = (0.0, 0.0, 0.0, ret_w1_a3_f0, ret_w1_a3_f1);
                    (
                        3i32,
                        values,
                        __PbEnumCommit_ret_w1::A3(move || {
                            ::core::mem::forget(ret_w1_a3_f0_owner);
                        }),
                    )
                }
            };
            let ret_w1_carrier_value = match ret_w1_tag {
                0i32 => {
                    __PbEnum_example_shape {
                        tag: 0i32,
                        payload: __PbEnum_example_shape_payload {
                            __empty: [],
                        },
                    }
                }
                1i32 => {
                    __PbEnum_example_shape {
                        tag: 1i32,
                        payload: __PbEnum_example_shape_payload {
                            a1: ::core::mem::ManuallyDrop::new(__PbEnum_example_shape_a1 {
                                v0: __ret_w1_a1_value0,
                            }),
                        },
                    }
                }
                2i32 => {
                    __PbEnum_example_shape {
                        tag: 2i32,
                        payload: __PbEnum_example_shape_payload {
                            a2: ::core::mem::ManuallyDrop::new(__PbEnum_example_shape_a2 {
                                width: __ret_w1_a2_value0,
                                height: __ret_w1_a2_value1,
                            }),
                        },
                    }
                }
                3i32 => {
                    __PbEnum_example_shape {
                        tag: 3i32,
                        payload: __PbEnum_example_shape_payload {
                            a3: ::core::mem::ManuallyDrop::new(__PbEnum_example_shape_a3 {
                                v0: __ret_w1_a3_value0,
                                v1: __ret_w1_a3_value1,
                            }),
                        },
                    }
                }
                _ => unsafe { ::core::hint::unreachable_unchecked() }
            };
            let result = example_drawing_get_shape_result {
                v0: ret_w1_carrier_value,
            };
            std::ptr::write(output, result);
            let _: () = {
                match __ret_w1_commit {
                    __PbEnumCommit_ret_w1::A0(action) => action(),
                    __PbEnumCommit_ret_w1::A1(action) => action(),
                    __PbEnumCommit_ret_w1::A2(action) => action(),
                    __PbEnumCommit_ret_w1::A3(action) => action(),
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
pub struct example_drawing_new_result {
    pub v0: __PbRecord_drawing,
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
pub unsafe extern "C" fn example_drawing_new(
    p0_w1: u64,
    p1_w1: *mut __PbEnum_example_shape,
) -> __PbRecord_drawing {
    let mut storage = std::mem::MaybeUninit::<example_drawing_new_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w0: u64 = ::core::convert::Into::into(p0_w1);
            let __prebindgen_argument_0 = p0_w0;
            #[allow(unused_parens)]
            let p1_w1_carrier = p1_w1;
            let p1_w1_tag = if true { unsafe { (*p1_w1_carrier).tag } } else { 0 };
            let p1_w1_a1_f0 = if (p1_w1_tag) == 1i32 {
                unsafe {
                    ::core::ptr::read(
                        (p1_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_shape_a1, v0),
                            )
                            .cast::<f64>(),
                    )
                }
            } else {
                0.0
            };
            let p1_w1_a2_f0 = if (p1_w1_tag) == 2i32 {
                unsafe {
                    ::core::ptr::read(
                        (p1_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_shape_a2, width),
                            )
                            .cast::<f64>(),
                    )
                }
            } else {
                0.0
            };
            let p1_w1_a2_f1 = if (p1_w1_tag) == 2i32 {
                unsafe {
                    ::core::ptr::read(
                        (p1_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_shape_a2, height),
                            )
                            .cast::<f64>(),
                    )
                }
            } else {
                0.0
            };
            let p1_w1_a3_f0_enum_slot = if (p1_w1_tag) == 3i32 {
                (p1_w1_carrier)
                    .cast::<u8>()
                    .wrapping_add(
                        ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                            + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v0),
                    )
                    .cast::<*mut String>()
            } else {
                ::core::ptr::null_mut()
            };
            let p1_w1_a3_f0 = if (p1_w1_tag) == 3i32 {
                unsafe {
                    ::core::ptr::read(
                        (p1_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v0),
                            )
                            .cast::<*mut String>(),
                    )
                }
            } else {
                std::ptr::null_mut()
            };
            let p1_w1_a3_f1 = if (p1_w1_tag) == 3i32 {
                unsafe {
                    ::core::ptr::read(
                        (p1_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v1),
                            )
                            .cast::<i32>(),
                    )
                }
            } else {
                0
            };
            let p1_w1_remaining = if true {
                unsafe {
                    (*p1_w1_carrier).tag = -1;
                }
                {}
                Some(
                    ::prebindgen_runtime::CallbackReturnCleanup::new(move || {
                        unsafe {
                            #[allow(clippy::collapsible_if)]
                            if (p1_w1_tag) == 3i32 {
                                if !(::core::ptr::read(
                                    (p1_w1_carrier)
                                        .cast::<u8>()
                                        .wrapping_add(
                                            ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                                + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v0),
                                        )
                                        .cast::<*mut String>(),
                                ))
                                    .is_null()
                                {
                                    let _ = ::prebindgen_runtime::boundary(|| {
                                        drop(
                                            Box::from_raw(
                                                ::core::ptr::read(
                                                    (p1_w1_carrier)
                                                        .cast::<u8>()
                                                        .wrapping_add(
                                                            ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                                                + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v0),
                                                        )
                                                        .cast::<*mut String>(),
                                                ),
                                            ),
                                        );
                                        Ok(())
                                    });
                                }
                            }
                        }
                        Ok(())
                    }),
                )
            } else {
                None
            };
            let p1_w2: example_flat::Shape = match p1_w1_tag {
                0i32 => example_flat::Shape::Empty,
                1i32 => {
                    let p1_w2_a1_f0_value: f64 = ::core::convert::Into::into(
                        p1_w1_a1_f0,
                    );
                    let p1_w2_a1_f0 = p1_w2_a1_f0_value;
                    example_flat::Shape::Circle(p1_w2_a1_f0)
                }
                2i32 => {
                    let p1_w2_a2_f0_value: f64 = ::core::convert::Into::into(
                        p1_w1_a2_f0,
                    );
                    let p1_w2_a2_f0 = p1_w2_a2_f0_value;
                    let p1_w2_a2_f1_value: f64 = ::core::convert::Into::into(
                        p1_w1_a2_f1,
                    );
                    let p1_w2_a2_f1 = p1_w2_a2_f1_value;
                    example_flat::Shape::Rect {
                        width: p1_w2_a2_f0,
                        height: p1_w2_a2_f1,
                    }
                }
                3i32 => {
                    let p1_w1_a3_f0_pointer = p1_w1_a3_f0 as *mut String;
                    let p1_w2_a3_f0_value: String = {
                        let p1_w2_a3_f0_value = unsafe {
                            Box::from_raw(p1_w1_a3_f0_pointer)
                        };
                        unsafe {
                            ::core::ptr::write(
                                p1_w1_a3_f0_enum_slot,
                                ::core::ptr::null_mut(),
                            );
                        }
                        *p1_w2_a3_f0_value
                    };
                    let p1_w2_a3_f0 = p1_w2_a3_f0_value;
                    let p1_w2_a3_f1_value = match p1_w1_a3_f1 {
                        0i32 => example_flat::Operation::Add,
                        1i32 => example_flat::Operation::Sub,
                        2i32 => example_flat::Operation::Mul,
                        3i32 => example_flat::Operation::Div,
                        _ => unsafe { ::core::hint::unreachable_unchecked() }
                    };
                    let p1_w2_a3_f1 = p1_w2_a3_f1_value;
                    example_flat::Shape::Labeled(p1_w2_a3_f0, p1_w2_a3_f1)
                }
                _ => unsafe { ::core::hint::unreachable_unchecked() }
            };
            let __prebindgen_argument_1 = p1_w2;
            let source_value = example_flat::drawing_new(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let ret_w0 = __PbRecord_drawing::from_rust(source_value)?;
            let result = example_drawing_new_result {
                v0: ret_w0.0,
            };
            std::ptr::write(output, result);
            let _: () = {
                ::core::mem::forget(ret_w0);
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
pub struct example_foo_get_id_result {
    pub v0: u64,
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
pub unsafe extern "C" fn example_foo_get_id(p0_w1: __PbRecord_foo) -> u64 {
    let mut storage = std::mem::MaybeUninit::<example_foo_get_id_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w0 = p0_w1;
            let p0_w0 = unsafe { p0_w0.into_rust() }?;
            let __prebindgen_argument_0 = p0_w0;
            let source_value = example_flat::foo_get_id(__prebindgen_argument_0);
            let ret_w0 = source_value;
            let result = example_foo_get_id_result {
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
pub struct example_foo_new_result {
    pub v0: __PbRecord_foo,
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
pub unsafe extern "C" fn example_foo_new(p0_w1: u64) -> __PbRecord_foo {
    let mut storage = std::mem::MaybeUninit::<example_foo_new_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w0: u64 = ::core::convert::Into::into(p0_w1);
            let __prebindgen_argument_0 = p0_w0;
            let source_value = example_flat::foo_new(__prebindgen_argument_0);
            let ret_w0 = __PbRecord_foo::from_rust(source_value)?;
            let result = example_foo_new_result {
                v0: ret_w0.0,
            };
            std::ptr::write(output, result);
            let _: () = {
                ::core::mem::forget(ret_w0);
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
pub struct example_inside_foo_default_result {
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
pub unsafe extern "C" fn example_inside_foo_default() -> i32 {
    let mut storage = std::mem::MaybeUninit::<
        example_inside_foo_default_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let source_value = example_flat::inside_foo_default();
            let ret_w0: i32 = match &(source_value) {
                example_flat::InsideFoo::DouddleDee => 42i32,
                example_flat::InsideFoo::DouddleDum => 24i32,
            };
            let result = example_inside_foo_default_result {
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
pub struct example_inside_foo_value_result {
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
pub unsafe extern "C" fn example_inside_foo_value(p0_w1: i32) -> i32 {
    let mut storage = std::mem::MaybeUninit::<example_inside_foo_value_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w0 = match p0_w1 {
                42i32 => example_flat::InsideFoo::DouddleDee,
                24i32 => example_flat::InsideFoo::DouddleDum,
                _ => unsafe { ::core::hint::unreachable_unchecked() }
            };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = example_flat::inside_foo_value(__prebindgen_argument_0);
            let ret_w0 = source_value;
            let result = example_inside_foo_value_result {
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
pub struct example_labelled_echo_result {
    pub v0: __PbRecord_labelled,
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
pub unsafe extern "C" fn example_labelled_echo(
    p0_w1: *mut __PbRecord_labelled,
) -> __PbRecord_labelled {
    let mut storage = std::mem::MaybeUninit::<example_labelled_echo_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w0 = unsafe {
                ::core::ptr::replace(p0_w1, __PbRecord_labelled::empty())
            };
            {}
            let p0_w0 = unsafe { p0_w0.into_rust() }?;
            let __prebindgen_argument_0 = p0_w0;
            let source_value = example_flat::labelled_echo(__prebindgen_argument_0);
            let ret_w0 = __PbRecord_labelled::from_rust(source_value)?;
            let result = example_labelled_echo_result {
                v0: ret_w0.0,
            };
            std::ptr::write(output, result);
            let _: () = {
                ::core::mem::forget(ret_w0);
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
pub struct example_labelled_flip_result {
    pub v0: *mut __PbRecord_labelled,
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
pub unsafe extern "C" fn example_labelled_flip(
    p0_w1: *mut __PbRecord_labelled,
) -> *mut __PbRecord_labelled {
    let mut storage = std::mem::MaybeUninit::<example_labelled_flip_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w0: &mut example_flat::Labelled = unsafe {
                &mut *p0_w1.cast::<example_flat::Labelled>()
            };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = example_flat::labelled_flip(__prebindgen_argument_0);
            let ret_w0 = (source_value as *mut example_flat::Labelled)
                .cast::<__PbRecord_labelled>();
            let result = example_labelled_flip_result {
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
pub struct example_labelled_new_result {
    pub v0: __PbRecord_labelled,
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
pub unsafe extern "C" fn example_labelled_new(p0_w1: __PbBuffer) -> __PbRecord_labelled {
    let mut storage = std::mem::MaybeUninit::<example_labelled_new_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            #[allow(unused_mut, unused_assignments)]
            let mut p0_w0 = None;
            p0_w0 = Some(unsafe { std::str::from_utf8_unchecked(__pb_read(p0_w1)) });
            let __prebindgen_argument_0 = ::core::convert::AsRef::<
                str,
            >::as_ref(p0_w0.as_ref().expect("active value"));
            let source_value = example_flat::labelled_new(__prebindgen_argument_0);
            let ret_w0 = __PbRecord_labelled::from_rust(source_value)?;
            let result = example_labelled_new_result {
                v0: ret_w0.0,
            };
            std::ptr::write(output, result);
            let _: () = {
                ::core::mem::forget(ret_w0);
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
pub struct example_labelled_read_result {
    pub v0: *const __PbRecord_labelled,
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
pub unsafe extern "C" fn example_labelled_read(
    p0_w1: *const __PbRecord_labelled,
) -> *const __PbRecord_labelled {
    let mut storage = std::mem::MaybeUninit::<example_labelled_read_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w0: &example_flat::Labelled = unsafe {
                &*p0_w1.cast::<example_flat::Labelled>()
            };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = example_flat::labelled_read(__prebindgen_argument_0);
            let ret_w0 = (source_value as *const example_flat::Labelled)
                .cast::<__PbRecord_labelled>();
            let result = example_labelled_read_result {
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
pub struct example_labelled_rows_result {
    pub v0: __PbRecordSlice_labelled,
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
pub unsafe extern "C" fn example_labelled_rows(
    p0_w1: __PbRecordSlice_labelled,
) -> __PbRecordSlice_labelled {
    let mut storage = std::mem::MaybeUninit::<example_labelled_rows_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w0 = if true {
                let ptr = if p0_w1.len == 0 && p0_w1.data.is_null() {
                    ::core::ptr::NonNull::<example_flat::Labelled>::dangling().as_ptr()
                        as *const example_flat::Labelled
                } else {
                    p0_w1.data.cast()
                };
                Some(unsafe { ::core::slice::from_raw_parts(ptr, p0_w1.len) })
            } else {
                None
            };
            let __prebindgen_argument_0 = p0_w0.expect("active record slice");
            let source_value = example_flat::labelled_rows(__prebindgen_argument_0);
            let ret_w0: &[example_flat::Labelled] = source_value;
            let ret_w0 = __PbRecordSlice_labelled {
                data: ret_w0.as_ptr().cast(),
                len: ret_w0.len(),
            };
            let result = example_labelled_rows_result {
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
pub struct example_labelled_text_result {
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
pub unsafe extern "C" fn example_labelled_text(p0_w1: *const String) -> __PbBuffer {
    let mut storage = std::mem::MaybeUninit::<example_labelled_text_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut String;
            let p0_w0: &String = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = example_flat::labelled_text(__prebindgen_argument_0);
            let ret_w0 = source_value;
            let ret_w0 = __PbBuffer {
                data: ret_w0.as_ptr().cast::<u8>(),
                len: ret_w0.len(),
            };
            let result = example_labelled_text_result {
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
pub struct example_local_counter_label_result {
    pub v0: *mut example_flat::LocalCounter,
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
pub unsafe extern "C" fn example_local_counter_label(
    p0_w1: *mut example_flat::LocalCounter,
    p1_w1: __PbBuffer,
) -> *mut example_flat::LocalCounter {
    let mut storage = std::mem::MaybeUninit::<
        example_local_counter_label_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut example_flat::LocalCounter;
            let p0_w0: example_flat::LocalCounter = {
                let p0_w0 = unsafe { Box::from_raw(p0_w1_pointer) };
                {}
                *p0_w0
            };
            let __prebindgen_argument_0 = p0_w0;
            #[allow(unused_mut, unused_assignments)]
            let mut p1_w0 = None;
            p1_w0 = Some(unsafe { std::str::from_utf8_unchecked(__pb_read(p1_w1)) });
            let __prebindgen_argument_1 = ::core::convert::AsRef::<
                str,
            >::as_ref(p1_w0.as_ref().expect("active value"));
            let source_value = example_flat::local_counter_label(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let ret_w0: *mut example_flat::LocalCounter = Box::into_raw(
                Box::new(source_value),
            );
            let ret_w0_owner = __PbOutputOwner(ret_w0);
            let result = example_local_counter_label_result {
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
pub struct example_local_counter_new_result {
    pub v0: *mut example_flat::LocalCounter,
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
pub unsafe extern "C" fn example_local_counter_new(
    p0_w1: u64,
) -> *mut example_flat::LocalCounter {
    let mut storage = std::mem::MaybeUninit::<
        example_local_counter_new_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w0: u64 = ::core::convert::Into::into(p0_w1);
            let __prebindgen_argument_0 = p0_w0;
            let source_value = example_flat::local_counter_new(__prebindgen_argument_0);
            let ret_w0: *mut example_flat::LocalCounter = Box::into_raw(
                Box::new(source_value),
            );
            let ret_w0_owner = __PbOutputOwner(ret_w0);
            let result = example_local_counter_new_result {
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
pub struct example_local_counter_value_result {
    pub v0: u64,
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
pub unsafe extern "C" fn example_local_counter_value(
    p0_w1: *const example_flat::LocalCounter,
) -> u64 {
    let mut storage = std::mem::MaybeUninit::<
        example_local_counter_value_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1 as *mut example_flat::LocalCounter;
            let p0_w0: &example_flat::LocalCounter = unsafe { &(*p0_w1_pointer) };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = example_flat::local_counter_value(
                __prebindgen_argument_0,
            );
            let ret_w0 = source_value;
            let result = example_local_counter_value_result {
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
pub struct example_note_emphatic_result {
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
pub unsafe extern "C" fn example_note_emphatic(p0_w1: *mut __PbEnum_example_note) -> u8 {
    let mut storage = std::mem::MaybeUninit::<example_note_emphatic_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            #[allow(unused_parens)]
            let p0_w1_carrier = p0_w1;
            let p0_w1_tag = if true { unsafe { (*p0_w1_carrier).tag } } else { 0 };
            let p0_w1_a1_f0 = if (p0_w1_tag) == 1i32 {
                (p0_w1_carrier)
                    .cast::<u8>()
                    .wrapping_add(
                        ::core::mem::offset_of!(__PbEnum_example_note, payload)
                            + ::core::mem::offset_of!(__PbEnum_example_note_a1, v0),
                    )
                    .cast::<__PbRecord_caption>()
            } else {
                ::core::ptr::null_mut()
            };
            let p0_w1_a2_f0 = if (p0_w1_tag) == 2i32 {
                unsafe {
                    ::core::ptr::read(
                        (p0_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_note, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_note_a2, v0),
                            )
                            .cast::<u64>(),
                    )
                }
            } else {
                0
            };
            let p0_w1_a3_f0 = if (p0_w1_tag) == 3i32 {
                unsafe {
                    ::core::ptr::read(
                        (p0_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_note, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_note_a3, v0),
                            )
                            .cast::<u8>(),
                    )
                }
            } else {
                0
            };
            let p0_w1_a4_f0 = if (p0_w1_tag) == 4i32 {
                (p0_w1_carrier)
                    .cast::<u8>()
                    .wrapping_add(
                        ::core::mem::offset_of!(__PbEnum_example_note, payload)
                            + ::core::mem::offset_of!(__PbEnum_example_note_a4, v0),
                    )
                    .cast::<__PbRecord_drawing>()
            } else {
                ::core::ptr::null_mut()
            };
            let p0_w1_remaining = if true {
                unsafe {
                    (*p0_w1_carrier).tag = -1;
                }
                {}
                Some(
                    ::prebindgen_runtime::CallbackReturnCleanup::new(move || {
                        unsafe {
                            #[allow(clippy::collapsible_if)]
                            if (p0_w1_tag) == 1i32 {
                                drop(
                                    __PbRecordGuard_caption(
                                        ::core::ptr::read(
                                            (p0_w1_carrier)
                                                .cast::<u8>()
                                                .wrapping_add(
                                                    ::core::mem::offset_of!(__PbEnum_example_note, payload)
                                                        + ::core::mem::offset_of!(__PbEnum_example_note_a1, v0),
                                                )
                                                .cast::<__PbRecord_caption>(),
                                        ),
                                    ),
                                );
                            }
                            #[allow(clippy::collapsible_if)]
                            if (p0_w1_tag) == 4i32 {
                                drop(
                                    __PbRecordGuard_drawing(
                                        ::core::ptr::read(
                                            (p0_w1_carrier)
                                                .cast::<u8>()
                                                .wrapping_add(
                                                    ::core::mem::offset_of!(__PbEnum_example_note, payload)
                                                        + ::core::mem::offset_of!(__PbEnum_example_note_a4, v0),
                                                )
                                                .cast::<__PbRecord_drawing>(),
                                        ),
                                    ),
                                );
                            }
                        }
                        Ok(())
                    }),
                )
            } else {
                None
            };
            let p0_w2: example_flat::Note = match p0_w1_tag {
                0i32 => example_flat::Note::Silent,
                1i32 => {
                    let p0_w2_a1_f0_value = unsafe {
                        ::core::ptr::replace(p0_w1_a1_f0, __PbRecord_caption::empty())
                    };
                    let p0_w2_a1_f0_value = unsafe { p0_w2_a1_f0_value.into_rust() }?;
                    let p0_w2_a1_f0 = p0_w2_a1_f0_value;
                    example_flat::Note::Titled(p0_w2_a1_f0)
                }
                2i32 => {
                    let p0_w2_a2_f0_value_repr_decoded: u64 = ::core::convert::Into::into(
                        p0_w1_a2_f0,
                    );
                    let p0_w2_a2_f0_value_repr = p0_w2_a2_f0_value_repr_decoded;
                    let p0_w2_a2_f0_value: example_flat::Millis = example_flat::millis_from_raw(
                        p0_w2_a2_f0_value_repr,
                    );
                    let p0_w2_a2_f0 = p0_w2_a2_f0_value;
                    example_flat::Note::After(p0_w2_a2_f0)
                }
                3i32 => {
                    let p0_w2_a3_f0_value: bool = ::core::convert::Into::into(
                        p0_w1_a3_f0 != 0,
                    );
                    let p0_w2_a3_f0 = p0_w2_a3_f0_value;
                    example_flat::Note::Flagged(p0_w2_a3_f0)
                }
                4i32 => {
                    let p0_w2_a4_f0_value = unsafe {
                        ::core::ptr::replace(p0_w1_a4_f0, __PbRecord_drawing::empty())
                    };
                    let p0_w2_a4_f0_value = unsafe { p0_w2_a4_f0_value.into_rust() }?;
                    let p0_w2_a4_f0 = p0_w2_a4_f0_value;
                    example_flat::Note::Sketched(p0_w2_a4_f0)
                }
                _ => unsafe { ::core::hint::unreachable_unchecked() }
            };
            let __prebindgen_argument_0 = p0_w2;
            let source_value = example_flat::note_emphatic(__prebindgen_argument_0);
            let ret_w0 = u8::from(source_value);
            let result = example_note_emphatic_result {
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
pub struct example_note_new_after_result {
    pub v0: __PbEnum_example_note,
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
pub unsafe extern "C" fn example_note_new_after(p0_w1: u64) -> __PbEnum_example_note {
    let mut storage = std::mem::MaybeUninit::<example_note_new_after_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w0: u64 = ::core::convert::Into::into(p0_w1);
            let __prebindgen_argument_0 = p0_w0;
            let source_value = example_flat::note_new_after(__prebindgen_argument_0);
            #[allow(non_camel_case_types)]
            enum __PbEnumCommit_ret_w1<F0, F1, F2, F3, F4> {
                A0(F0),
                A1(F1),
                A2(F2),
                A3(F3),
                A4(F4),
            }
            let (
                ret_w1_tag,
                (
                    __ret_w1_a1_value0,
                    __ret_w1_a2_value0,
                    __ret_w1_a3_value0,
                    __ret_w1_a4_value0,
                ),
                __ret_w1_commit,
            ) = match source_value {
                example_flat::Note::Silent => {
                    let values = (
                        __PbRecord_caption::empty(),
                        0,
                        0,
                        __PbRecord_drawing::empty(),
                    );
                    (0i32, values, __PbEnumCommit_ret_w1::A0(move || {}))
                }
                example_flat::Note::Titled(__ret_w1_a1_b0) => {
                    let ret_w1_a1_f0 = __PbRecord_caption::from_rust(__ret_w1_a1_b0)?;
                    let values = (ret_w1_a1_f0.0, 0, 0, __PbRecord_drawing::empty());
                    (
                        1i32,
                        values,
                        __PbEnumCommit_ret_w1::A1(move || {
                            ::core::mem::forget(ret_w1_a1_f0);
                        }),
                    )
                }
                example_flat::Note::After(__ret_w1_a2_b0) => {
                    let ret_w2 = __ret_w1_a2_b0;
                    let ret_w3 = example_flat::millis_to_raw(&ret_w2);
                    let ret_w4 = ret_w3;
                    let values = (
                        __PbRecord_caption::empty(),
                        ret_w4,
                        0,
                        __PbRecord_drawing::empty(),
                    );
                    (2i32, values, __PbEnumCommit_ret_w1::A2(move || {}))
                }
                example_flat::Note::Flagged(__ret_w1_a3_b0) => {
                    let ret_w1_a3_f0 = u8::from(__ret_w1_a3_b0);
                    let values = (
                        __PbRecord_caption::empty(),
                        0,
                        ret_w1_a3_f0,
                        __PbRecord_drawing::empty(),
                    );
                    (3i32, values, __PbEnumCommit_ret_w1::A3(move || {}))
                }
                example_flat::Note::Sketched(__ret_w1_a4_b0) => {
                    let ret_w1_a4_f0 = __PbRecord_drawing::from_rust(__ret_w1_a4_b0)?;
                    let values = (__PbRecord_caption::empty(), 0, 0, ret_w1_a4_f0.0);
                    (
                        4i32,
                        values,
                        __PbEnumCommit_ret_w1::A4(move || {
                            ::core::mem::forget(ret_w1_a4_f0);
                        }),
                    )
                }
            };
            let ret_w1_carrier_value = match ret_w1_tag {
                0i32 => {
                    __PbEnum_example_note {
                        tag: 0i32,
                        payload: __PbEnum_example_note_payload {
                            __empty: [],
                        },
                    }
                }
                1i32 => {
                    __PbEnum_example_note {
                        tag: 1i32,
                        payload: __PbEnum_example_note_payload {
                            a1: ::core::mem::ManuallyDrop::new(__PbEnum_example_note_a1 {
                                v0: __ret_w1_a1_value0,
                            }),
                        },
                    }
                }
                2i32 => {
                    __PbEnum_example_note {
                        tag: 2i32,
                        payload: __PbEnum_example_note_payload {
                            a2: ::core::mem::ManuallyDrop::new(__PbEnum_example_note_a2 {
                                v0: __ret_w1_a2_value0,
                            }),
                        },
                    }
                }
                3i32 => {
                    __PbEnum_example_note {
                        tag: 3i32,
                        payload: __PbEnum_example_note_payload {
                            a3: ::core::mem::ManuallyDrop::new(__PbEnum_example_note_a3 {
                                v0: __ret_w1_a3_value0,
                            }),
                        },
                    }
                }
                4i32 => {
                    __PbEnum_example_note {
                        tag: 4i32,
                        payload: __PbEnum_example_note_payload {
                            a4: ::core::mem::ManuallyDrop::new(__PbEnum_example_note_a4 {
                                v0: __ret_w1_a4_value0,
                            }),
                        },
                    }
                }
                _ => unsafe { ::core::hint::unreachable_unchecked() }
            };
            let result = example_note_new_after_result {
                v0: ret_w1_carrier_value,
            };
            std::ptr::write(output, result);
            let _: () = {
                match __ret_w1_commit {
                    __PbEnumCommit_ret_w1::A0(action) => action(),
                    __PbEnumCommit_ret_w1::A1(action) => action(),
                    __PbEnumCommit_ret_w1::A2(action) => action(),
                    __PbEnumCommit_ret_w1::A3(action) => action(),
                    __PbEnumCommit_ret_w1::A4(action) => action(),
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
pub struct example_note_new_flagged_result {
    pub v0: __PbEnum_example_note,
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
pub unsafe extern "C" fn example_note_new_flagged(p0_w1: u8) -> __PbEnum_example_note {
    let mut storage = std::mem::MaybeUninit::<example_note_new_flagged_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w0: bool = ::core::convert::Into::into(p0_w1 != 0);
            let __prebindgen_argument_0 = p0_w0;
            let source_value = example_flat::note_new_flagged(__prebindgen_argument_0);
            #[allow(non_camel_case_types)]
            enum __PbEnumCommit_ret_w1<F0, F1, F2, F3, F4> {
                A0(F0),
                A1(F1),
                A2(F2),
                A3(F3),
                A4(F4),
            }
            let (
                ret_w1_tag,
                (
                    __ret_w1_a1_value0,
                    __ret_w1_a2_value0,
                    __ret_w1_a3_value0,
                    __ret_w1_a4_value0,
                ),
                __ret_w1_commit,
            ) = match source_value {
                example_flat::Note::Silent => {
                    let values = (
                        __PbRecord_caption::empty(),
                        0,
                        0,
                        __PbRecord_drawing::empty(),
                    );
                    (0i32, values, __PbEnumCommit_ret_w1::A0(move || {}))
                }
                example_flat::Note::Titled(__ret_w1_a1_b0) => {
                    let ret_w1_a1_f0 = __PbRecord_caption::from_rust(__ret_w1_a1_b0)?;
                    let values = (ret_w1_a1_f0.0, 0, 0, __PbRecord_drawing::empty());
                    (
                        1i32,
                        values,
                        __PbEnumCommit_ret_w1::A1(move || {
                            ::core::mem::forget(ret_w1_a1_f0);
                        }),
                    )
                }
                example_flat::Note::After(__ret_w1_a2_b0) => {
                    let ret_w2 = __ret_w1_a2_b0;
                    let ret_w3 = example_flat::millis_to_raw(&ret_w2);
                    let ret_w4 = ret_w3;
                    let values = (
                        __PbRecord_caption::empty(),
                        ret_w4,
                        0,
                        __PbRecord_drawing::empty(),
                    );
                    (2i32, values, __PbEnumCommit_ret_w1::A2(move || {}))
                }
                example_flat::Note::Flagged(__ret_w1_a3_b0) => {
                    let ret_w1_a3_f0 = u8::from(__ret_w1_a3_b0);
                    let values = (
                        __PbRecord_caption::empty(),
                        0,
                        ret_w1_a3_f0,
                        __PbRecord_drawing::empty(),
                    );
                    (3i32, values, __PbEnumCommit_ret_w1::A3(move || {}))
                }
                example_flat::Note::Sketched(__ret_w1_a4_b0) => {
                    let ret_w1_a4_f0 = __PbRecord_drawing::from_rust(__ret_w1_a4_b0)?;
                    let values = (__PbRecord_caption::empty(), 0, 0, ret_w1_a4_f0.0);
                    (
                        4i32,
                        values,
                        __PbEnumCommit_ret_w1::A4(move || {
                            ::core::mem::forget(ret_w1_a4_f0);
                        }),
                    )
                }
            };
            let ret_w1_carrier_value = match ret_w1_tag {
                0i32 => {
                    __PbEnum_example_note {
                        tag: 0i32,
                        payload: __PbEnum_example_note_payload {
                            __empty: [],
                        },
                    }
                }
                1i32 => {
                    __PbEnum_example_note {
                        tag: 1i32,
                        payload: __PbEnum_example_note_payload {
                            a1: ::core::mem::ManuallyDrop::new(__PbEnum_example_note_a1 {
                                v0: __ret_w1_a1_value0,
                            }),
                        },
                    }
                }
                2i32 => {
                    __PbEnum_example_note {
                        tag: 2i32,
                        payload: __PbEnum_example_note_payload {
                            a2: ::core::mem::ManuallyDrop::new(__PbEnum_example_note_a2 {
                                v0: __ret_w1_a2_value0,
                            }),
                        },
                    }
                }
                3i32 => {
                    __PbEnum_example_note {
                        tag: 3i32,
                        payload: __PbEnum_example_note_payload {
                            a3: ::core::mem::ManuallyDrop::new(__PbEnum_example_note_a3 {
                                v0: __ret_w1_a3_value0,
                            }),
                        },
                    }
                }
                4i32 => {
                    __PbEnum_example_note {
                        tag: 4i32,
                        payload: __PbEnum_example_note_payload {
                            a4: ::core::mem::ManuallyDrop::new(__PbEnum_example_note_a4 {
                                v0: __ret_w1_a4_value0,
                            }),
                        },
                    }
                }
                _ => unsafe { ::core::hint::unreachable_unchecked() }
            };
            let result = example_note_new_flagged_result {
                v0: ret_w1_carrier_value,
            };
            std::ptr::write(output, result);
            let _: () = {
                match __ret_w1_commit {
                    __PbEnumCommit_ret_w1::A0(action) => action(),
                    __PbEnumCommit_ret_w1::A1(action) => action(),
                    __PbEnumCommit_ret_w1::A2(action) => action(),
                    __PbEnumCommit_ret_w1::A3(action) => action(),
                    __PbEnumCommit_ret_w1::A4(action) => action(),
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
pub struct example_note_new_silent_result {
    pub v0: __PbEnum_example_note,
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
pub unsafe extern "C" fn example_note_new_silent() -> __PbEnum_example_note {
    let mut storage = std::mem::MaybeUninit::<example_note_new_silent_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let source_value = example_flat::note_new_silent();
            #[allow(non_camel_case_types)]
            enum __PbEnumCommit_ret_w1<F0, F1, F2, F3, F4> {
                A0(F0),
                A1(F1),
                A2(F2),
                A3(F3),
                A4(F4),
            }
            let (
                ret_w1_tag,
                (
                    __ret_w1_a1_value0,
                    __ret_w1_a2_value0,
                    __ret_w1_a3_value0,
                    __ret_w1_a4_value0,
                ),
                __ret_w1_commit,
            ) = match source_value {
                example_flat::Note::Silent => {
                    let values = (
                        __PbRecord_caption::empty(),
                        0,
                        0,
                        __PbRecord_drawing::empty(),
                    );
                    (0i32, values, __PbEnumCommit_ret_w1::A0(move || {}))
                }
                example_flat::Note::Titled(__ret_w1_a1_b0) => {
                    let ret_w1_a1_f0 = __PbRecord_caption::from_rust(__ret_w1_a1_b0)?;
                    let values = (ret_w1_a1_f0.0, 0, 0, __PbRecord_drawing::empty());
                    (
                        1i32,
                        values,
                        __PbEnumCommit_ret_w1::A1(move || {
                            ::core::mem::forget(ret_w1_a1_f0);
                        }),
                    )
                }
                example_flat::Note::After(__ret_w1_a2_b0) => {
                    let ret_w2 = __ret_w1_a2_b0;
                    let ret_w3 = example_flat::millis_to_raw(&ret_w2);
                    let ret_w4 = ret_w3;
                    let values = (
                        __PbRecord_caption::empty(),
                        ret_w4,
                        0,
                        __PbRecord_drawing::empty(),
                    );
                    (2i32, values, __PbEnumCommit_ret_w1::A2(move || {}))
                }
                example_flat::Note::Flagged(__ret_w1_a3_b0) => {
                    let ret_w1_a3_f0 = u8::from(__ret_w1_a3_b0);
                    let values = (
                        __PbRecord_caption::empty(),
                        0,
                        ret_w1_a3_f0,
                        __PbRecord_drawing::empty(),
                    );
                    (3i32, values, __PbEnumCommit_ret_w1::A3(move || {}))
                }
                example_flat::Note::Sketched(__ret_w1_a4_b0) => {
                    let ret_w1_a4_f0 = __PbRecord_drawing::from_rust(__ret_w1_a4_b0)?;
                    let values = (__PbRecord_caption::empty(), 0, 0, ret_w1_a4_f0.0);
                    (
                        4i32,
                        values,
                        __PbEnumCommit_ret_w1::A4(move || {
                            ::core::mem::forget(ret_w1_a4_f0);
                        }),
                    )
                }
            };
            let ret_w1_carrier_value = match ret_w1_tag {
                0i32 => {
                    __PbEnum_example_note {
                        tag: 0i32,
                        payload: __PbEnum_example_note_payload {
                            __empty: [],
                        },
                    }
                }
                1i32 => {
                    __PbEnum_example_note {
                        tag: 1i32,
                        payload: __PbEnum_example_note_payload {
                            a1: ::core::mem::ManuallyDrop::new(__PbEnum_example_note_a1 {
                                v0: __ret_w1_a1_value0,
                            }),
                        },
                    }
                }
                2i32 => {
                    __PbEnum_example_note {
                        tag: 2i32,
                        payload: __PbEnum_example_note_payload {
                            a2: ::core::mem::ManuallyDrop::new(__PbEnum_example_note_a2 {
                                v0: __ret_w1_a2_value0,
                            }),
                        },
                    }
                }
                3i32 => {
                    __PbEnum_example_note {
                        tag: 3i32,
                        payload: __PbEnum_example_note_payload {
                            a3: ::core::mem::ManuallyDrop::new(__PbEnum_example_note_a3 {
                                v0: __ret_w1_a3_value0,
                            }),
                        },
                    }
                }
                4i32 => {
                    __PbEnum_example_note {
                        tag: 4i32,
                        payload: __PbEnum_example_note_payload {
                            a4: ::core::mem::ManuallyDrop::new(__PbEnum_example_note_a4 {
                                v0: __ret_w1_a4_value0,
                            }),
                        },
                    }
                }
                _ => unsafe { ::core::hint::unreachable_unchecked() }
            };
            let result = example_note_new_silent_result {
                v0: ret_w1_carrier_value,
            };
            std::ptr::write(output, result);
            let _: () = {
                match __ret_w1_commit {
                    __PbEnumCommit_ret_w1::A0(action) => action(),
                    __PbEnumCommit_ret_w1::A1(action) => action(),
                    __PbEnumCommit_ret_w1::A2(action) => action(),
                    __PbEnumCommit_ret_w1::A3(action) => action(),
                    __PbEnumCommit_ret_w1::A4(action) => action(),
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
pub struct example_note_new_sketched_result {
    pub v0: __PbEnum_example_note,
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
pub unsafe extern "C" fn example_note_new_sketched(
    p0_w1: u64,
    p1_w1: __PbBuffer,
) -> __PbEnum_example_note {
    let mut storage = std::mem::MaybeUninit::<
        example_note_new_sketched_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w0: u64 = ::core::convert::Into::into(p0_w1);
            let __prebindgen_argument_0 = p0_w0;
            #[allow(unused_mut, unused_assignments)]
            let mut p1_w0 = None;
            p1_w0 = Some(unsafe { std::str::from_utf8_unchecked(__pb_read(p1_w1)) });
            let __prebindgen_argument_1 = ::core::convert::AsRef::<
                str,
            >::as_ref(p1_w0.as_ref().expect("active value"));
            let source_value = example_flat::note_new_sketched(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            #[allow(non_camel_case_types)]
            enum __PbEnumCommit_ret_w1<F0, F1, F2, F3, F4> {
                A0(F0),
                A1(F1),
                A2(F2),
                A3(F3),
                A4(F4),
            }
            let (
                ret_w1_tag,
                (
                    __ret_w1_a1_value0,
                    __ret_w1_a2_value0,
                    __ret_w1_a3_value0,
                    __ret_w1_a4_value0,
                ),
                __ret_w1_commit,
            ) = match source_value {
                example_flat::Note::Silent => {
                    let values = (
                        __PbRecord_caption::empty(),
                        0,
                        0,
                        __PbRecord_drawing::empty(),
                    );
                    (0i32, values, __PbEnumCommit_ret_w1::A0(move || {}))
                }
                example_flat::Note::Titled(__ret_w1_a1_b0) => {
                    let ret_w1_a1_f0 = __PbRecord_caption::from_rust(__ret_w1_a1_b0)?;
                    let values = (ret_w1_a1_f0.0, 0, 0, __PbRecord_drawing::empty());
                    (
                        1i32,
                        values,
                        __PbEnumCommit_ret_w1::A1(move || {
                            ::core::mem::forget(ret_w1_a1_f0);
                        }),
                    )
                }
                example_flat::Note::After(__ret_w1_a2_b0) => {
                    let ret_w2 = __ret_w1_a2_b0;
                    let ret_w3 = example_flat::millis_to_raw(&ret_w2);
                    let ret_w4 = ret_w3;
                    let values = (
                        __PbRecord_caption::empty(),
                        ret_w4,
                        0,
                        __PbRecord_drawing::empty(),
                    );
                    (2i32, values, __PbEnumCommit_ret_w1::A2(move || {}))
                }
                example_flat::Note::Flagged(__ret_w1_a3_b0) => {
                    let ret_w1_a3_f0 = u8::from(__ret_w1_a3_b0);
                    let values = (
                        __PbRecord_caption::empty(),
                        0,
                        ret_w1_a3_f0,
                        __PbRecord_drawing::empty(),
                    );
                    (3i32, values, __PbEnumCommit_ret_w1::A3(move || {}))
                }
                example_flat::Note::Sketched(__ret_w1_a4_b0) => {
                    let ret_w1_a4_f0 = __PbRecord_drawing::from_rust(__ret_w1_a4_b0)?;
                    let values = (__PbRecord_caption::empty(), 0, 0, ret_w1_a4_f0.0);
                    (
                        4i32,
                        values,
                        __PbEnumCommit_ret_w1::A4(move || {
                            ::core::mem::forget(ret_w1_a4_f0);
                        }),
                    )
                }
            };
            let ret_w1_carrier_value = match ret_w1_tag {
                0i32 => {
                    __PbEnum_example_note {
                        tag: 0i32,
                        payload: __PbEnum_example_note_payload {
                            __empty: [],
                        },
                    }
                }
                1i32 => {
                    __PbEnum_example_note {
                        tag: 1i32,
                        payload: __PbEnum_example_note_payload {
                            a1: ::core::mem::ManuallyDrop::new(__PbEnum_example_note_a1 {
                                v0: __ret_w1_a1_value0,
                            }),
                        },
                    }
                }
                2i32 => {
                    __PbEnum_example_note {
                        tag: 2i32,
                        payload: __PbEnum_example_note_payload {
                            a2: ::core::mem::ManuallyDrop::new(__PbEnum_example_note_a2 {
                                v0: __ret_w1_a2_value0,
                            }),
                        },
                    }
                }
                3i32 => {
                    __PbEnum_example_note {
                        tag: 3i32,
                        payload: __PbEnum_example_note_payload {
                            a3: ::core::mem::ManuallyDrop::new(__PbEnum_example_note_a3 {
                                v0: __ret_w1_a3_value0,
                            }),
                        },
                    }
                }
                4i32 => {
                    __PbEnum_example_note {
                        tag: 4i32,
                        payload: __PbEnum_example_note_payload {
                            a4: ::core::mem::ManuallyDrop::new(__PbEnum_example_note_a4 {
                                v0: __ret_w1_a4_value0,
                            }),
                        },
                    }
                }
                _ => unsafe { ::core::hint::unreachable_unchecked() }
            };
            let result = example_note_new_sketched_result {
                v0: ret_w1_carrier_value,
            };
            std::ptr::write(output, result);
            let _: () = {
                match __ret_w1_commit {
                    __PbEnumCommit_ret_w1::A0(action) => action(),
                    __PbEnumCommit_ret_w1::A1(action) => action(),
                    __PbEnumCommit_ret_w1::A2(action) => action(),
                    __PbEnumCommit_ret_w1::A3(action) => action(),
                    __PbEnumCommit_ret_w1::A4(action) => action(),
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
pub struct example_note_new_titled_result {
    pub v0: __PbEnum_example_note,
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
pub unsafe extern "C" fn example_note_new_titled(
    p0_w1: u64,
    p1_w1: __PbBuffer,
    p2_w1: u8,
) -> __PbEnum_example_note {
    let mut storage = std::mem::MaybeUninit::<example_note_new_titled_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w0: u64 = ::core::convert::Into::into(p0_w1);
            let __prebindgen_argument_0 = p0_w0;
            #[allow(unused_mut, unused_assignments)]
            let mut p1_w0 = None;
            p1_w0 = Some(unsafe { std::str::from_utf8_unchecked(__pb_read(p1_w1)) });
            let __prebindgen_argument_1 = ::core::convert::AsRef::<
                str,
            >::as_ref(p1_w0.as_ref().expect("active value"));
            let p2_w0: bool = ::core::convert::Into::into(p2_w1 != 0);
            let __prebindgen_argument_2 = p2_w0;
            let source_value = example_flat::note_new_titled(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
                __prebindgen_argument_2,
            );
            #[allow(non_camel_case_types)]
            enum __PbEnumCommit_ret_w1<F0, F1, F2, F3, F4> {
                A0(F0),
                A1(F1),
                A2(F2),
                A3(F3),
                A4(F4),
            }
            let (
                ret_w1_tag,
                (
                    __ret_w1_a1_value0,
                    __ret_w1_a2_value0,
                    __ret_w1_a3_value0,
                    __ret_w1_a4_value0,
                ),
                __ret_w1_commit,
            ) = match source_value {
                example_flat::Note::Silent => {
                    let values = (
                        __PbRecord_caption::empty(),
                        0,
                        0,
                        __PbRecord_drawing::empty(),
                    );
                    (0i32, values, __PbEnumCommit_ret_w1::A0(move || {}))
                }
                example_flat::Note::Titled(__ret_w1_a1_b0) => {
                    let ret_w1_a1_f0 = __PbRecord_caption::from_rust(__ret_w1_a1_b0)?;
                    let values = (ret_w1_a1_f0.0, 0, 0, __PbRecord_drawing::empty());
                    (
                        1i32,
                        values,
                        __PbEnumCommit_ret_w1::A1(move || {
                            ::core::mem::forget(ret_w1_a1_f0);
                        }),
                    )
                }
                example_flat::Note::After(__ret_w1_a2_b0) => {
                    let ret_w2 = __ret_w1_a2_b0;
                    let ret_w3 = example_flat::millis_to_raw(&ret_w2);
                    let ret_w4 = ret_w3;
                    let values = (
                        __PbRecord_caption::empty(),
                        ret_w4,
                        0,
                        __PbRecord_drawing::empty(),
                    );
                    (2i32, values, __PbEnumCommit_ret_w1::A2(move || {}))
                }
                example_flat::Note::Flagged(__ret_w1_a3_b0) => {
                    let ret_w1_a3_f0 = u8::from(__ret_w1_a3_b0);
                    let values = (
                        __PbRecord_caption::empty(),
                        0,
                        ret_w1_a3_f0,
                        __PbRecord_drawing::empty(),
                    );
                    (3i32, values, __PbEnumCommit_ret_w1::A3(move || {}))
                }
                example_flat::Note::Sketched(__ret_w1_a4_b0) => {
                    let ret_w1_a4_f0 = __PbRecord_drawing::from_rust(__ret_w1_a4_b0)?;
                    let values = (__PbRecord_caption::empty(), 0, 0, ret_w1_a4_f0.0);
                    (
                        4i32,
                        values,
                        __PbEnumCommit_ret_w1::A4(move || {
                            ::core::mem::forget(ret_w1_a4_f0);
                        }),
                    )
                }
            };
            let ret_w1_carrier_value = match ret_w1_tag {
                0i32 => {
                    __PbEnum_example_note {
                        tag: 0i32,
                        payload: __PbEnum_example_note_payload {
                            __empty: [],
                        },
                    }
                }
                1i32 => {
                    __PbEnum_example_note {
                        tag: 1i32,
                        payload: __PbEnum_example_note_payload {
                            a1: ::core::mem::ManuallyDrop::new(__PbEnum_example_note_a1 {
                                v0: __ret_w1_a1_value0,
                            }),
                        },
                    }
                }
                2i32 => {
                    __PbEnum_example_note {
                        tag: 2i32,
                        payload: __PbEnum_example_note_payload {
                            a2: ::core::mem::ManuallyDrop::new(__PbEnum_example_note_a2 {
                                v0: __ret_w1_a2_value0,
                            }),
                        },
                    }
                }
                3i32 => {
                    __PbEnum_example_note {
                        tag: 3i32,
                        payload: __PbEnum_example_note_payload {
                            a3: ::core::mem::ManuallyDrop::new(__PbEnum_example_note_a3 {
                                v0: __ret_w1_a3_value0,
                            }),
                        },
                    }
                }
                4i32 => {
                    __PbEnum_example_note {
                        tag: 4i32,
                        payload: __PbEnum_example_note_payload {
                            a4: ::core::mem::ManuallyDrop::new(__PbEnum_example_note_a4 {
                                v0: __ret_w1_a4_value0,
                            }),
                        },
                    }
                }
                _ => unsafe { ::core::hint::unreachable_unchecked() }
            };
            let result = example_note_new_titled_result {
                v0: ret_w1_carrier_value,
            };
            std::ptr::write(output, result);
            let _: () = {
                match __ret_w1_commit {
                    __PbEnumCommit_ret_w1::A0(action) => action(),
                    __PbEnumCommit_ret_w1::A1(action) => action(),
                    __PbEnumCommit_ret_w1::A2(action) => action(),
                    __PbEnumCommit_ret_w1::A3(action) => action(),
                    __PbEnumCommit_ret_w1::A4(action) => action(),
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
pub struct example_note_value_result {
    pub v0: u64,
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
pub unsafe extern "C" fn example_note_value(p0_w1: *mut __PbEnum_example_note) -> u64 {
    let mut storage = std::mem::MaybeUninit::<example_note_value_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            #[allow(unused_parens)]
            let p0_w1_carrier = p0_w1;
            let p0_w1_tag = if true { unsafe { (*p0_w1_carrier).tag } } else { 0 };
            let p0_w1_a1_f0 = if (p0_w1_tag) == 1i32 {
                (p0_w1_carrier)
                    .cast::<u8>()
                    .wrapping_add(
                        ::core::mem::offset_of!(__PbEnum_example_note, payload)
                            + ::core::mem::offset_of!(__PbEnum_example_note_a1, v0),
                    )
                    .cast::<__PbRecord_caption>()
            } else {
                ::core::ptr::null_mut()
            };
            let p0_w1_a2_f0 = if (p0_w1_tag) == 2i32 {
                unsafe {
                    ::core::ptr::read(
                        (p0_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_note, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_note_a2, v0),
                            )
                            .cast::<u64>(),
                    )
                }
            } else {
                0
            };
            let p0_w1_a3_f0 = if (p0_w1_tag) == 3i32 {
                unsafe {
                    ::core::ptr::read(
                        (p0_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_note, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_note_a3, v0),
                            )
                            .cast::<u8>(),
                    )
                }
            } else {
                0
            };
            let p0_w1_a4_f0 = if (p0_w1_tag) == 4i32 {
                (p0_w1_carrier)
                    .cast::<u8>()
                    .wrapping_add(
                        ::core::mem::offset_of!(__PbEnum_example_note, payload)
                            + ::core::mem::offset_of!(__PbEnum_example_note_a4, v0),
                    )
                    .cast::<__PbRecord_drawing>()
            } else {
                ::core::ptr::null_mut()
            };
            let p0_w1_remaining = if true {
                unsafe {
                    (*p0_w1_carrier).tag = -1;
                }
                {}
                Some(
                    ::prebindgen_runtime::CallbackReturnCleanup::new(move || {
                        unsafe {
                            #[allow(clippy::collapsible_if)]
                            if (p0_w1_tag) == 1i32 {
                                drop(
                                    __PbRecordGuard_caption(
                                        ::core::ptr::read(
                                            (p0_w1_carrier)
                                                .cast::<u8>()
                                                .wrapping_add(
                                                    ::core::mem::offset_of!(__PbEnum_example_note, payload)
                                                        + ::core::mem::offset_of!(__PbEnum_example_note_a1, v0),
                                                )
                                                .cast::<__PbRecord_caption>(),
                                        ),
                                    ),
                                );
                            }
                            #[allow(clippy::collapsible_if)]
                            if (p0_w1_tag) == 4i32 {
                                drop(
                                    __PbRecordGuard_drawing(
                                        ::core::ptr::read(
                                            (p0_w1_carrier)
                                                .cast::<u8>()
                                                .wrapping_add(
                                                    ::core::mem::offset_of!(__PbEnum_example_note, payload)
                                                        + ::core::mem::offset_of!(__PbEnum_example_note_a4, v0),
                                                )
                                                .cast::<__PbRecord_drawing>(),
                                        ),
                                    ),
                                );
                            }
                        }
                        Ok(())
                    }),
                )
            } else {
                None
            };
            let p0_w2: example_flat::Note = match p0_w1_tag {
                0i32 => example_flat::Note::Silent,
                1i32 => {
                    let p0_w2_a1_f0_value = unsafe {
                        ::core::ptr::replace(p0_w1_a1_f0, __PbRecord_caption::empty())
                    };
                    let p0_w2_a1_f0_value = unsafe { p0_w2_a1_f0_value.into_rust() }?;
                    let p0_w2_a1_f0 = p0_w2_a1_f0_value;
                    example_flat::Note::Titled(p0_w2_a1_f0)
                }
                2i32 => {
                    let p0_w2_a2_f0_value_repr_decoded: u64 = ::core::convert::Into::into(
                        p0_w1_a2_f0,
                    );
                    let p0_w2_a2_f0_value_repr = p0_w2_a2_f0_value_repr_decoded;
                    let p0_w2_a2_f0_value: example_flat::Millis = example_flat::millis_from_raw(
                        p0_w2_a2_f0_value_repr,
                    );
                    let p0_w2_a2_f0 = p0_w2_a2_f0_value;
                    example_flat::Note::After(p0_w2_a2_f0)
                }
                3i32 => {
                    let p0_w2_a3_f0_value: bool = ::core::convert::Into::into(
                        p0_w1_a3_f0 != 0,
                    );
                    let p0_w2_a3_f0 = p0_w2_a3_f0_value;
                    example_flat::Note::Flagged(p0_w2_a3_f0)
                }
                4i32 => {
                    let p0_w2_a4_f0_value = unsafe {
                        ::core::ptr::replace(p0_w1_a4_f0, __PbRecord_drawing::empty())
                    };
                    let p0_w2_a4_f0_value = unsafe { p0_w2_a4_f0_value.into_rust() }?;
                    let p0_w2_a4_f0 = p0_w2_a4_f0_value;
                    example_flat::Note::Sketched(p0_w2_a4_f0)
                }
                _ => unsafe { ::core::hint::unreachable_unchecked() }
            };
            let __prebindgen_argument_0 = p0_w2;
            let source_value = example_flat::note_value(__prebindgen_argument_0);
            let ret_w0 = source_value;
            let result = example_note_value_result {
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
pub struct example_shape_area_result {
    pub v0: f64,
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
pub unsafe extern "C" fn example_shape_area(p0_w1: *mut __PbEnum_example_shape) -> f64 {
    let mut storage = std::mem::MaybeUninit::<example_shape_area_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            #[allow(unused_parens)]
            let p0_w1_carrier = p0_w1;
            let p0_w1_tag = if true { unsafe { (*p0_w1_carrier).tag } } else { 0 };
            let p0_w1_a1_f0 = if (p0_w1_tag) == 1i32 {
                unsafe {
                    ::core::ptr::read(
                        (p0_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_shape_a1, v0),
                            )
                            .cast::<f64>(),
                    )
                }
            } else {
                0.0
            };
            let p0_w1_a2_f0 = if (p0_w1_tag) == 2i32 {
                unsafe {
                    ::core::ptr::read(
                        (p0_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_shape_a2, width),
                            )
                            .cast::<f64>(),
                    )
                }
            } else {
                0.0
            };
            let p0_w1_a2_f1 = if (p0_w1_tag) == 2i32 {
                unsafe {
                    ::core::ptr::read(
                        (p0_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_shape_a2, height),
                            )
                            .cast::<f64>(),
                    )
                }
            } else {
                0.0
            };
            let p0_w1_a3_f0_enum_slot = if (p0_w1_tag) == 3i32 {
                (p0_w1_carrier)
                    .cast::<u8>()
                    .wrapping_add(
                        ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                            + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v0),
                    )
                    .cast::<*mut String>()
            } else {
                ::core::ptr::null_mut()
            };
            let p0_w1_a3_f0 = if (p0_w1_tag) == 3i32 {
                unsafe {
                    ::core::ptr::read(
                        (p0_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v0),
                            )
                            .cast::<*mut String>(),
                    )
                }
            } else {
                std::ptr::null_mut()
            };
            let p0_w1_a3_f1 = if (p0_w1_tag) == 3i32 {
                unsafe {
                    ::core::ptr::read(
                        (p0_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v1),
                            )
                            .cast::<i32>(),
                    )
                }
            } else {
                0
            };
            let p0_w1_remaining = if true {
                unsafe {
                    (*p0_w1_carrier).tag = -1;
                }
                {}
                Some(
                    ::prebindgen_runtime::CallbackReturnCleanup::new(move || {
                        unsafe {
                            #[allow(clippy::collapsible_if)]
                            if (p0_w1_tag) == 3i32 {
                                if !(::core::ptr::read(
                                    (p0_w1_carrier)
                                        .cast::<u8>()
                                        .wrapping_add(
                                            ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                                + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v0),
                                        )
                                        .cast::<*mut String>(),
                                ))
                                    .is_null()
                                {
                                    let _ = ::prebindgen_runtime::boundary(|| {
                                        drop(
                                            Box::from_raw(
                                                ::core::ptr::read(
                                                    (p0_w1_carrier)
                                                        .cast::<u8>()
                                                        .wrapping_add(
                                                            ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                                                + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v0),
                                                        )
                                                        .cast::<*mut String>(),
                                                ),
                                            ),
                                        );
                                        Ok(())
                                    });
                                }
                            }
                        }
                        Ok(())
                    }),
                )
            } else {
                None
            };
            let p0_w2: example_flat::Shape = match p0_w1_tag {
                0i32 => example_flat::Shape::Empty,
                1i32 => {
                    let p0_w2_a1_f0_value: f64 = ::core::convert::Into::into(
                        p0_w1_a1_f0,
                    );
                    let p0_w2_a1_f0 = p0_w2_a1_f0_value;
                    example_flat::Shape::Circle(p0_w2_a1_f0)
                }
                2i32 => {
                    let p0_w2_a2_f0_value: f64 = ::core::convert::Into::into(
                        p0_w1_a2_f0,
                    );
                    let p0_w2_a2_f0 = p0_w2_a2_f0_value;
                    let p0_w2_a2_f1_value: f64 = ::core::convert::Into::into(
                        p0_w1_a2_f1,
                    );
                    let p0_w2_a2_f1 = p0_w2_a2_f1_value;
                    example_flat::Shape::Rect {
                        width: p0_w2_a2_f0,
                        height: p0_w2_a2_f1,
                    }
                }
                3i32 => {
                    let p0_w1_a3_f0_pointer = p0_w1_a3_f0 as *mut String;
                    let p0_w2_a3_f0_value: String = {
                        let p0_w2_a3_f0_value = unsafe {
                            Box::from_raw(p0_w1_a3_f0_pointer)
                        };
                        unsafe {
                            ::core::ptr::write(
                                p0_w1_a3_f0_enum_slot,
                                ::core::ptr::null_mut(),
                            );
                        }
                        *p0_w2_a3_f0_value
                    };
                    let p0_w2_a3_f0 = p0_w2_a3_f0_value;
                    let p0_w2_a3_f1_value = match p0_w1_a3_f1 {
                        0i32 => example_flat::Operation::Add,
                        1i32 => example_flat::Operation::Sub,
                        2i32 => example_flat::Operation::Mul,
                        3i32 => example_flat::Operation::Div,
                        _ => unsafe { ::core::hint::unreachable_unchecked() }
                    };
                    let p0_w2_a3_f1 = p0_w2_a3_f1_value;
                    example_flat::Shape::Labeled(p0_w2_a3_f0, p0_w2_a3_f1)
                }
                _ => unsafe { ::core::hint::unreachable_unchecked() }
            };
            let __prebindgen_argument_0 = p0_w2;
            let source_value = example_flat::shape_area(__prebindgen_argument_0);
            let ret_w0 = source_value;
            let result = example_shape_area_result {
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
pub struct example_shape_get_label_result {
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
pub unsafe extern "C" fn example_shape_get_label(
    p0_w1: *mut __PbEnum_example_shape,
) -> *mut String {
    let mut storage = std::mem::MaybeUninit::<example_shape_get_label_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            #[allow(unused_parens)]
            let p0_w1_carrier = p0_w1;
            let p0_w1_tag = if true { unsafe { (*p0_w1_carrier).tag } } else { 0 };
            let p0_w1_a1_f0 = if (p0_w1_tag) == 1i32 {
                unsafe {
                    ::core::ptr::read(
                        (p0_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_shape_a1, v0),
                            )
                            .cast::<f64>(),
                    )
                }
            } else {
                0.0
            };
            let p0_w1_a2_f0 = if (p0_w1_tag) == 2i32 {
                unsafe {
                    ::core::ptr::read(
                        (p0_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_shape_a2, width),
                            )
                            .cast::<f64>(),
                    )
                }
            } else {
                0.0
            };
            let p0_w1_a2_f1 = if (p0_w1_tag) == 2i32 {
                unsafe {
                    ::core::ptr::read(
                        (p0_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_shape_a2, height),
                            )
                            .cast::<f64>(),
                    )
                }
            } else {
                0.0
            };
            let p0_w1_a3_f0_enum_slot = if (p0_w1_tag) == 3i32 {
                (p0_w1_carrier)
                    .cast::<u8>()
                    .wrapping_add(
                        ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                            + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v0),
                    )
                    .cast::<*mut String>()
            } else {
                ::core::ptr::null_mut()
            };
            let p0_w1_a3_f0 = if (p0_w1_tag) == 3i32 {
                unsafe {
                    ::core::ptr::read(
                        (p0_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v0),
                            )
                            .cast::<*mut String>(),
                    )
                }
            } else {
                std::ptr::null_mut()
            };
            let p0_w1_a3_f1 = if (p0_w1_tag) == 3i32 {
                unsafe {
                    ::core::ptr::read(
                        (p0_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v1),
                            )
                            .cast::<i32>(),
                    )
                }
            } else {
                0
            };
            let p0_w1_remaining = if true {
                unsafe {
                    (*p0_w1_carrier).tag = -1;
                }
                {}
                Some(
                    ::prebindgen_runtime::CallbackReturnCleanup::new(move || {
                        unsafe {
                            #[allow(clippy::collapsible_if)]
                            if (p0_w1_tag) == 3i32 {
                                if !(::core::ptr::read(
                                    (p0_w1_carrier)
                                        .cast::<u8>()
                                        .wrapping_add(
                                            ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                                + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v0),
                                        )
                                        .cast::<*mut String>(),
                                ))
                                    .is_null()
                                {
                                    let _ = ::prebindgen_runtime::boundary(|| {
                                        drop(
                                            Box::from_raw(
                                                ::core::ptr::read(
                                                    (p0_w1_carrier)
                                                        .cast::<u8>()
                                                        .wrapping_add(
                                                            ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                                                + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v0),
                                                        )
                                                        .cast::<*mut String>(),
                                                ),
                                            ),
                                        );
                                        Ok(())
                                    });
                                }
                            }
                        }
                        Ok(())
                    }),
                )
            } else {
                None
            };
            let p0_w2: example_flat::Shape = match p0_w1_tag {
                0i32 => example_flat::Shape::Empty,
                1i32 => {
                    let p0_w2_a1_f0_value: f64 = ::core::convert::Into::into(
                        p0_w1_a1_f0,
                    );
                    let p0_w2_a1_f0 = p0_w2_a1_f0_value;
                    example_flat::Shape::Circle(p0_w2_a1_f0)
                }
                2i32 => {
                    let p0_w2_a2_f0_value: f64 = ::core::convert::Into::into(
                        p0_w1_a2_f0,
                    );
                    let p0_w2_a2_f0 = p0_w2_a2_f0_value;
                    let p0_w2_a2_f1_value: f64 = ::core::convert::Into::into(
                        p0_w1_a2_f1,
                    );
                    let p0_w2_a2_f1 = p0_w2_a2_f1_value;
                    example_flat::Shape::Rect {
                        width: p0_w2_a2_f0,
                        height: p0_w2_a2_f1,
                    }
                }
                3i32 => {
                    let p0_w1_a3_f0_pointer = p0_w1_a3_f0 as *mut String;
                    let p0_w2_a3_f0_value: String = {
                        let p0_w2_a3_f0_value = unsafe {
                            Box::from_raw(p0_w1_a3_f0_pointer)
                        };
                        unsafe {
                            ::core::ptr::write(
                                p0_w1_a3_f0_enum_slot,
                                ::core::ptr::null_mut(),
                            );
                        }
                        *p0_w2_a3_f0_value
                    };
                    let p0_w2_a3_f0 = p0_w2_a3_f0_value;
                    let p0_w2_a3_f1_value = match p0_w1_a3_f1 {
                        0i32 => example_flat::Operation::Add,
                        1i32 => example_flat::Operation::Sub,
                        2i32 => example_flat::Operation::Mul,
                        3i32 => example_flat::Operation::Div,
                        _ => unsafe { ::core::hint::unreachable_unchecked() }
                    };
                    let p0_w2_a3_f1 = p0_w2_a3_f1_value;
                    example_flat::Shape::Labeled(p0_w2_a3_f0, p0_w2_a3_f1)
                }
                _ => unsafe { ::core::hint::unreachable_unchecked() }
            };
            let __prebindgen_argument_0 = p0_w2;
            let source_value = example_flat::shape_get_label(__prebindgen_argument_0);
            let ret_w0: *mut String = Box::into_raw(Box::new(source_value));
            let ret_w0_owner = __PbOutputOwner(ret_w0);
            let result = example_shape_get_label_result {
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
pub struct example_shape_new_circle_result {
    pub v0: __PbEnum_example_shape,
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
pub unsafe extern "C" fn example_shape_new_circle(p0_w1: f64) -> __PbEnum_example_shape {
    let mut storage = std::mem::MaybeUninit::<example_shape_new_circle_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w0: f64 = ::core::convert::Into::into(p0_w1);
            let __prebindgen_argument_0 = p0_w0;
            let source_value = example_flat::shape_new_circle(__prebindgen_argument_0);
            #[allow(non_camel_case_types)]
            enum __PbEnumCommit_ret_w1<F0, F1, F2, F3> {
                A0(F0),
                A1(F1),
                A2(F2),
                A3(F3),
            }
            let (
                ret_w1_tag,
                (
                    __ret_w1_a1_value0,
                    __ret_w1_a2_value0,
                    __ret_w1_a2_value1,
                    __ret_w1_a3_value0,
                    __ret_w1_a3_value1,
                ),
                __ret_w1_commit,
            ) = match source_value {
                example_flat::Shape::Empty => {
                    let values = (0.0, 0.0, 0.0, std::ptr::null_mut(), 0);
                    (0i32, values, __PbEnumCommit_ret_w1::A0(move || {}))
                }
                example_flat::Shape::Circle(__ret_w1_a1_b0) => {
                    let ret_w1_a1_f0 = __ret_w1_a1_b0;
                    let values = (ret_w1_a1_f0, 0.0, 0.0, std::ptr::null_mut(), 0);
                    (1i32, values, __PbEnumCommit_ret_w1::A1(move || {}))
                }
                example_flat::Shape::Rect {
                    width: __ret_w1_a2_b0,
                    height: __ret_w1_a2_b1,
                } => {
                    let ret_w1_a2_f0 = __ret_w1_a2_b0;
                    let ret_w1_a2_f1 = __ret_w1_a2_b1;
                    let values = (
                        0.0,
                        ret_w1_a2_f0,
                        ret_w1_a2_f1,
                        std::ptr::null_mut(),
                        0,
                    );
                    (2i32, values, __PbEnumCommit_ret_w1::A2(move || {}))
                }
                example_flat::Shape::Labeled(__ret_w1_a3_b0, __ret_w1_a3_b1) => {
                    let ret_w1_a3_f0: *mut String = Box::into_raw(
                        Box::new(__ret_w1_a3_b0),
                    );
                    let ret_w1_a3_f0_owner = __PbOutputOwner(ret_w1_a3_f0);
                    let ret_w1_a3_f1: i32 = match &(__ret_w1_a3_b1) {
                        example_flat::Operation::Add => 0i32,
                        example_flat::Operation::Sub => 1i32,
                        example_flat::Operation::Mul => 2i32,
                        example_flat::Operation::Div => 3i32,
                    };
                    let values = (0.0, 0.0, 0.0, ret_w1_a3_f0, ret_w1_a3_f1);
                    (
                        3i32,
                        values,
                        __PbEnumCommit_ret_w1::A3(move || {
                            ::core::mem::forget(ret_w1_a3_f0_owner);
                        }),
                    )
                }
            };
            let ret_w1_carrier_value = match ret_w1_tag {
                0i32 => {
                    __PbEnum_example_shape {
                        tag: 0i32,
                        payload: __PbEnum_example_shape_payload {
                            __empty: [],
                        },
                    }
                }
                1i32 => {
                    __PbEnum_example_shape {
                        tag: 1i32,
                        payload: __PbEnum_example_shape_payload {
                            a1: ::core::mem::ManuallyDrop::new(__PbEnum_example_shape_a1 {
                                v0: __ret_w1_a1_value0,
                            }),
                        },
                    }
                }
                2i32 => {
                    __PbEnum_example_shape {
                        tag: 2i32,
                        payload: __PbEnum_example_shape_payload {
                            a2: ::core::mem::ManuallyDrop::new(__PbEnum_example_shape_a2 {
                                width: __ret_w1_a2_value0,
                                height: __ret_w1_a2_value1,
                            }),
                        },
                    }
                }
                3i32 => {
                    __PbEnum_example_shape {
                        tag: 3i32,
                        payload: __PbEnum_example_shape_payload {
                            a3: ::core::mem::ManuallyDrop::new(__PbEnum_example_shape_a3 {
                                v0: __ret_w1_a3_value0,
                                v1: __ret_w1_a3_value1,
                            }),
                        },
                    }
                }
                _ => unsafe { ::core::hint::unreachable_unchecked() }
            };
            let result = example_shape_new_circle_result {
                v0: ret_w1_carrier_value,
            };
            std::ptr::write(output, result);
            let _: () = {
                match __ret_w1_commit {
                    __PbEnumCommit_ret_w1::A0(action) => action(),
                    __PbEnumCommit_ret_w1::A1(action) => action(),
                    __PbEnumCommit_ret_w1::A2(action) => action(),
                    __PbEnumCommit_ret_w1::A3(action) => action(),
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
pub struct example_shape_new_empty_result {
    pub v0: __PbEnum_example_shape,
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
pub unsafe extern "C" fn example_shape_new_empty() -> __PbEnum_example_shape {
    let mut storage = std::mem::MaybeUninit::<example_shape_new_empty_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let source_value = example_flat::shape_new_empty();
            #[allow(non_camel_case_types)]
            enum __PbEnumCommit_ret_w1<F0, F1, F2, F3> {
                A0(F0),
                A1(F1),
                A2(F2),
                A3(F3),
            }
            let (
                ret_w1_tag,
                (
                    __ret_w1_a1_value0,
                    __ret_w1_a2_value0,
                    __ret_w1_a2_value1,
                    __ret_w1_a3_value0,
                    __ret_w1_a3_value1,
                ),
                __ret_w1_commit,
            ) = match source_value {
                example_flat::Shape::Empty => {
                    let values = (0.0, 0.0, 0.0, std::ptr::null_mut(), 0);
                    (0i32, values, __PbEnumCommit_ret_w1::A0(move || {}))
                }
                example_flat::Shape::Circle(__ret_w1_a1_b0) => {
                    let ret_w1_a1_f0 = __ret_w1_a1_b0;
                    let values = (ret_w1_a1_f0, 0.0, 0.0, std::ptr::null_mut(), 0);
                    (1i32, values, __PbEnumCommit_ret_w1::A1(move || {}))
                }
                example_flat::Shape::Rect {
                    width: __ret_w1_a2_b0,
                    height: __ret_w1_a2_b1,
                } => {
                    let ret_w1_a2_f0 = __ret_w1_a2_b0;
                    let ret_w1_a2_f1 = __ret_w1_a2_b1;
                    let values = (
                        0.0,
                        ret_w1_a2_f0,
                        ret_w1_a2_f1,
                        std::ptr::null_mut(),
                        0,
                    );
                    (2i32, values, __PbEnumCommit_ret_w1::A2(move || {}))
                }
                example_flat::Shape::Labeled(__ret_w1_a3_b0, __ret_w1_a3_b1) => {
                    let ret_w1_a3_f0: *mut String = Box::into_raw(
                        Box::new(__ret_w1_a3_b0),
                    );
                    let ret_w1_a3_f0_owner = __PbOutputOwner(ret_w1_a3_f0);
                    let ret_w1_a3_f1: i32 = match &(__ret_w1_a3_b1) {
                        example_flat::Operation::Add => 0i32,
                        example_flat::Operation::Sub => 1i32,
                        example_flat::Operation::Mul => 2i32,
                        example_flat::Operation::Div => 3i32,
                    };
                    let values = (0.0, 0.0, 0.0, ret_w1_a3_f0, ret_w1_a3_f1);
                    (
                        3i32,
                        values,
                        __PbEnumCommit_ret_w1::A3(move || {
                            ::core::mem::forget(ret_w1_a3_f0_owner);
                        }),
                    )
                }
            };
            let ret_w1_carrier_value = match ret_w1_tag {
                0i32 => {
                    __PbEnum_example_shape {
                        tag: 0i32,
                        payload: __PbEnum_example_shape_payload {
                            __empty: [],
                        },
                    }
                }
                1i32 => {
                    __PbEnum_example_shape {
                        tag: 1i32,
                        payload: __PbEnum_example_shape_payload {
                            a1: ::core::mem::ManuallyDrop::new(__PbEnum_example_shape_a1 {
                                v0: __ret_w1_a1_value0,
                            }),
                        },
                    }
                }
                2i32 => {
                    __PbEnum_example_shape {
                        tag: 2i32,
                        payload: __PbEnum_example_shape_payload {
                            a2: ::core::mem::ManuallyDrop::new(__PbEnum_example_shape_a2 {
                                width: __ret_w1_a2_value0,
                                height: __ret_w1_a2_value1,
                            }),
                        },
                    }
                }
                3i32 => {
                    __PbEnum_example_shape {
                        tag: 3i32,
                        payload: __PbEnum_example_shape_payload {
                            a3: ::core::mem::ManuallyDrop::new(__PbEnum_example_shape_a3 {
                                v0: __ret_w1_a3_value0,
                                v1: __ret_w1_a3_value1,
                            }),
                        },
                    }
                }
                _ => unsafe { ::core::hint::unreachable_unchecked() }
            };
            let result = example_shape_new_empty_result {
                v0: ret_w1_carrier_value,
            };
            std::ptr::write(output, result);
            let _: () = {
                match __ret_w1_commit {
                    __PbEnumCommit_ret_w1::A0(action) => action(),
                    __PbEnumCommit_ret_w1::A1(action) => action(),
                    __PbEnumCommit_ret_w1::A2(action) => action(),
                    __PbEnumCommit_ret_w1::A3(action) => action(),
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
pub struct example_shape_new_labeled_result {
    pub v0: __PbEnum_example_shape,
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
pub unsafe extern "C" fn example_shape_new_labeled(
    p0_w1: __PbBuffer,
    p1_w1: i32,
) -> __PbEnum_example_shape {
    let mut storage = std::mem::MaybeUninit::<
        example_shape_new_labeled_result,
    >::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            #[allow(unused_mut, unused_assignments)]
            let mut p0_w0 = None;
            p0_w0 = Some(unsafe { std::str::from_utf8_unchecked(__pb_read(p0_w1)) });
            let __prebindgen_argument_0 = ::core::convert::AsRef::<
                str,
            >::as_ref(p0_w0.as_ref().expect("active value"));
            let p1_w0 = match p1_w1 {
                0i32 => example_flat::Operation::Add,
                1i32 => example_flat::Operation::Sub,
                2i32 => example_flat::Operation::Mul,
                3i32 => example_flat::Operation::Div,
                _ => unsafe { ::core::hint::unreachable_unchecked() }
            };
            let __prebindgen_argument_1 = p1_w0;
            let source_value = example_flat::shape_new_labeled(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            #[allow(non_camel_case_types)]
            enum __PbEnumCommit_ret_w1<F0, F1, F2, F3> {
                A0(F0),
                A1(F1),
                A2(F2),
                A3(F3),
            }
            let (
                ret_w1_tag,
                (
                    __ret_w1_a1_value0,
                    __ret_w1_a2_value0,
                    __ret_w1_a2_value1,
                    __ret_w1_a3_value0,
                    __ret_w1_a3_value1,
                ),
                __ret_w1_commit,
            ) = match source_value {
                example_flat::Shape::Empty => {
                    let values = (0.0, 0.0, 0.0, std::ptr::null_mut(), 0);
                    (0i32, values, __PbEnumCommit_ret_w1::A0(move || {}))
                }
                example_flat::Shape::Circle(__ret_w1_a1_b0) => {
                    let ret_w1_a1_f0 = __ret_w1_a1_b0;
                    let values = (ret_w1_a1_f0, 0.0, 0.0, std::ptr::null_mut(), 0);
                    (1i32, values, __PbEnumCommit_ret_w1::A1(move || {}))
                }
                example_flat::Shape::Rect {
                    width: __ret_w1_a2_b0,
                    height: __ret_w1_a2_b1,
                } => {
                    let ret_w1_a2_f0 = __ret_w1_a2_b0;
                    let ret_w1_a2_f1 = __ret_w1_a2_b1;
                    let values = (
                        0.0,
                        ret_w1_a2_f0,
                        ret_w1_a2_f1,
                        std::ptr::null_mut(),
                        0,
                    );
                    (2i32, values, __PbEnumCommit_ret_w1::A2(move || {}))
                }
                example_flat::Shape::Labeled(__ret_w1_a3_b0, __ret_w1_a3_b1) => {
                    let ret_w1_a3_f0: *mut String = Box::into_raw(
                        Box::new(__ret_w1_a3_b0),
                    );
                    let ret_w1_a3_f0_owner = __PbOutputOwner(ret_w1_a3_f0);
                    let ret_w1_a3_f1: i32 = match &(__ret_w1_a3_b1) {
                        example_flat::Operation::Add => 0i32,
                        example_flat::Operation::Sub => 1i32,
                        example_flat::Operation::Mul => 2i32,
                        example_flat::Operation::Div => 3i32,
                    };
                    let values = (0.0, 0.0, 0.0, ret_w1_a3_f0, ret_w1_a3_f1);
                    (
                        3i32,
                        values,
                        __PbEnumCommit_ret_w1::A3(move || {
                            ::core::mem::forget(ret_w1_a3_f0_owner);
                        }),
                    )
                }
            };
            let ret_w1_carrier_value = match ret_w1_tag {
                0i32 => {
                    __PbEnum_example_shape {
                        tag: 0i32,
                        payload: __PbEnum_example_shape_payload {
                            __empty: [],
                        },
                    }
                }
                1i32 => {
                    __PbEnum_example_shape {
                        tag: 1i32,
                        payload: __PbEnum_example_shape_payload {
                            a1: ::core::mem::ManuallyDrop::new(__PbEnum_example_shape_a1 {
                                v0: __ret_w1_a1_value0,
                            }),
                        },
                    }
                }
                2i32 => {
                    __PbEnum_example_shape {
                        tag: 2i32,
                        payload: __PbEnum_example_shape_payload {
                            a2: ::core::mem::ManuallyDrop::new(__PbEnum_example_shape_a2 {
                                width: __ret_w1_a2_value0,
                                height: __ret_w1_a2_value1,
                            }),
                        },
                    }
                }
                3i32 => {
                    __PbEnum_example_shape {
                        tag: 3i32,
                        payload: __PbEnum_example_shape_payload {
                            a3: ::core::mem::ManuallyDrop::new(__PbEnum_example_shape_a3 {
                                v0: __ret_w1_a3_value0,
                                v1: __ret_w1_a3_value1,
                            }),
                        },
                    }
                }
                _ => unsafe { ::core::hint::unreachable_unchecked() }
            };
            let result = example_shape_new_labeled_result {
                v0: ret_w1_carrier_value,
            };
            std::ptr::write(output, result);
            let _: () = {
                match __ret_w1_commit {
                    __PbEnumCommit_ret_w1::A0(action) => action(),
                    __PbEnumCommit_ret_w1::A1(action) => action(),
                    __PbEnumCommit_ret_w1::A2(action) => action(),
                    __PbEnumCommit_ret_w1::A3(action) => action(),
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
pub struct example_shape_new_rect_result {
    pub v0: __PbEnum_example_shape,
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
pub unsafe extern "C" fn example_shape_new_rect(
    p0_w1: f64,
    p1_w1: f64,
) -> __PbEnum_example_shape {
    let mut storage = std::mem::MaybeUninit::<example_shape_new_rect_result>::uninit();
    let output = storage.as_mut_ptr();
    if let Err(error) = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w0: f64 = ::core::convert::Into::into(p0_w1);
            let __prebindgen_argument_0 = p0_w0;
            let p1_w0: f64 = ::core::convert::Into::into(p1_w1);
            let __prebindgen_argument_1 = p1_w0;
            let source_value = example_flat::shape_new_rect(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            #[allow(non_camel_case_types)]
            enum __PbEnumCommit_ret_w1<F0, F1, F2, F3> {
                A0(F0),
                A1(F1),
                A2(F2),
                A3(F3),
            }
            let (
                ret_w1_tag,
                (
                    __ret_w1_a1_value0,
                    __ret_w1_a2_value0,
                    __ret_w1_a2_value1,
                    __ret_w1_a3_value0,
                    __ret_w1_a3_value1,
                ),
                __ret_w1_commit,
            ) = match source_value {
                example_flat::Shape::Empty => {
                    let values = (0.0, 0.0, 0.0, std::ptr::null_mut(), 0);
                    (0i32, values, __PbEnumCommit_ret_w1::A0(move || {}))
                }
                example_flat::Shape::Circle(__ret_w1_a1_b0) => {
                    let ret_w1_a1_f0 = __ret_w1_a1_b0;
                    let values = (ret_w1_a1_f0, 0.0, 0.0, std::ptr::null_mut(), 0);
                    (1i32, values, __PbEnumCommit_ret_w1::A1(move || {}))
                }
                example_flat::Shape::Rect {
                    width: __ret_w1_a2_b0,
                    height: __ret_w1_a2_b1,
                } => {
                    let ret_w1_a2_f0 = __ret_w1_a2_b0;
                    let ret_w1_a2_f1 = __ret_w1_a2_b1;
                    let values = (
                        0.0,
                        ret_w1_a2_f0,
                        ret_w1_a2_f1,
                        std::ptr::null_mut(),
                        0,
                    );
                    (2i32, values, __PbEnumCommit_ret_w1::A2(move || {}))
                }
                example_flat::Shape::Labeled(__ret_w1_a3_b0, __ret_w1_a3_b1) => {
                    let ret_w1_a3_f0: *mut String = Box::into_raw(
                        Box::new(__ret_w1_a3_b0),
                    );
                    let ret_w1_a3_f0_owner = __PbOutputOwner(ret_w1_a3_f0);
                    let ret_w1_a3_f1: i32 = match &(__ret_w1_a3_b1) {
                        example_flat::Operation::Add => 0i32,
                        example_flat::Operation::Sub => 1i32,
                        example_flat::Operation::Mul => 2i32,
                        example_flat::Operation::Div => 3i32,
                    };
                    let values = (0.0, 0.0, 0.0, ret_w1_a3_f0, ret_w1_a3_f1);
                    (
                        3i32,
                        values,
                        __PbEnumCommit_ret_w1::A3(move || {
                            ::core::mem::forget(ret_w1_a3_f0_owner);
                        }),
                    )
                }
            };
            let ret_w1_carrier_value = match ret_w1_tag {
                0i32 => {
                    __PbEnum_example_shape {
                        tag: 0i32,
                        payload: __PbEnum_example_shape_payload {
                            __empty: [],
                        },
                    }
                }
                1i32 => {
                    __PbEnum_example_shape {
                        tag: 1i32,
                        payload: __PbEnum_example_shape_payload {
                            a1: ::core::mem::ManuallyDrop::new(__PbEnum_example_shape_a1 {
                                v0: __ret_w1_a1_value0,
                            }),
                        },
                    }
                }
                2i32 => {
                    __PbEnum_example_shape {
                        tag: 2i32,
                        payload: __PbEnum_example_shape_payload {
                            a2: ::core::mem::ManuallyDrop::new(__PbEnum_example_shape_a2 {
                                width: __ret_w1_a2_value0,
                                height: __ret_w1_a2_value1,
                            }),
                        },
                    }
                }
                3i32 => {
                    __PbEnum_example_shape {
                        tag: 3i32,
                        payload: __PbEnum_example_shape_payload {
                            a3: ::core::mem::ManuallyDrop::new(__PbEnum_example_shape_a3 {
                                v0: __ret_w1_a3_value0,
                                v1: __ret_w1_a3_value1,
                            }),
                        },
                    }
                }
                _ => unsafe { ::core::hint::unreachable_unchecked() }
            };
            let result = example_shape_new_rect_result {
                v0: ret_w1_carrier_value,
            };
            std::ptr::write(output, result);
            let _: () = {
                match __ret_w1_commit {
                    __PbEnumCommit_ret_w1::A0(action) => action(),
                    __PbEnumCommit_ret_w1::A1(action) => action(),
                    __PbEnumCommit_ret_w1::A2(action) => action(),
                    __PbEnumCommit_ret_w1::A3(action) => action(),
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
pub struct example_shape_try_area_result {
    pub v0: f64,
}
/**# Safety
Success, ownership and nonnull error outputs must be writable and pairwise disjoint, with no unreleased prior error. Input allocations must satisfy their declared provenance, aliasing and ownership contract. Collection rows and descriptors must remain live and unchanged for the whole call, including source constructor invocations.*/
#[allow(
    clippy::let_and_return,
    clippy::needless_range_loop,
    clippy::needless_borrow,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
#[no_mangle]
pub unsafe extern "C" fn example_shape_try_area(
    p0_w1: *mut __PbEnum_example_shape,
    out0: *mut f64,
    ownership: *mut usize,
    error: *mut *mut std::ffi::c_char,
) -> bool {
    let ownership_accepted = ::core::cell::Cell::new(0usize);
    #[allow(unused_mut)]
    let mut error_reported = false;
    let mut success_committed = false;
    let mut storage = std::mem::MaybeUninit::<example_shape_try_area_result>::uninit();
    let output = storage.as_mut_ptr();
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            #[allow(unused_parens)]
            let p0_w1_carrier = p0_w1;
            let p0_w1_tag = if true { unsafe { (*p0_w1_carrier).tag } } else { 0 };
            let p0_w1_a1_f0 = if (p0_w1_tag) == 1i32 {
                unsafe {
                    ::core::ptr::read(
                        (p0_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_shape_a1, v0),
                            )
                            .cast::<f64>(),
                    )
                }
            } else {
                0.0
            };
            let p0_w1_a2_f0 = if (p0_w1_tag) == 2i32 {
                unsafe {
                    ::core::ptr::read(
                        (p0_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_shape_a2, width),
                            )
                            .cast::<f64>(),
                    )
                }
            } else {
                0.0
            };
            let p0_w1_a2_f1 = if (p0_w1_tag) == 2i32 {
                unsafe {
                    ::core::ptr::read(
                        (p0_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_shape_a2, height),
                            )
                            .cast::<f64>(),
                    )
                }
            } else {
                0.0
            };
            let p0_w1_a3_f0_enum_slot = if (p0_w1_tag) == 3i32 {
                (p0_w1_carrier)
                    .cast::<u8>()
                    .wrapping_add(
                        ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                            + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v0),
                    )
                    .cast::<*mut String>()
            } else {
                ::core::ptr::null_mut()
            };
            let p0_w1_a3_f0 = if (p0_w1_tag) == 3i32 {
                unsafe {
                    ::core::ptr::read(
                        (p0_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v0),
                            )
                            .cast::<*mut String>(),
                    )
                }
            } else {
                std::ptr::null_mut()
            };
            let p0_w1_a3_f1 = if (p0_w1_tag) == 3i32 {
                unsafe {
                    ::core::ptr::read(
                        (p0_w1_carrier)
                            .cast::<u8>()
                            .wrapping_add(
                                ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                    + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v1),
                            )
                            .cast::<i32>(),
                    )
                }
            } else {
                0
            };
            let p0_w1_remaining = if true {
                unsafe {
                    (*p0_w1_carrier).tag = -1;
                }
                {
                    ownership_accepted.set(ownership_accepted.get() + (1usize));
                }
                Some(
                    ::prebindgen_runtime::CallbackReturnCleanup::new(move || {
                        unsafe {
                            #[allow(clippy::collapsible_if)]
                            if (p0_w1_tag) == 3i32 {
                                if !(::core::ptr::read(
                                    (p0_w1_carrier)
                                        .cast::<u8>()
                                        .wrapping_add(
                                            ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                                + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v0),
                                        )
                                        .cast::<*mut String>(),
                                ))
                                    .is_null()
                                {
                                    let _ = ::prebindgen_runtime::boundary(|| {
                                        drop(
                                            Box::from_raw(
                                                ::core::ptr::read(
                                                    (p0_w1_carrier)
                                                        .cast::<u8>()
                                                        .wrapping_add(
                                                            ::core::mem::offset_of!(__PbEnum_example_shape, payload)
                                                                + ::core::mem::offset_of!(__PbEnum_example_shape_a3, v0),
                                                        )
                                                        .cast::<*mut String>(),
                                                ),
                                            ),
                                        );
                                        Ok(())
                                    });
                                }
                            }
                        }
                        Ok(())
                    }),
                )
            } else {
                None
            };
            let p0_w2: example_flat::Shape = match p0_w1_tag {
                0i32 => example_flat::Shape::Empty,
                1i32 => {
                    let p0_w2_a1_f0_value: f64 = ::core::convert::Into::into(
                        p0_w1_a1_f0,
                    );
                    let p0_w2_a1_f0 = p0_w2_a1_f0_value;
                    example_flat::Shape::Circle(p0_w2_a1_f0)
                }
                2i32 => {
                    let p0_w2_a2_f0_value: f64 = ::core::convert::Into::into(
                        p0_w1_a2_f0,
                    );
                    let p0_w2_a2_f0 = p0_w2_a2_f0_value;
                    let p0_w2_a2_f1_value: f64 = ::core::convert::Into::into(
                        p0_w1_a2_f1,
                    );
                    let p0_w2_a2_f1 = p0_w2_a2_f1_value;
                    example_flat::Shape::Rect {
                        width: p0_w2_a2_f0,
                        height: p0_w2_a2_f1,
                    }
                }
                3i32 => {
                    let p0_w1_a3_f0_pointer = p0_w1_a3_f0 as *mut String;
                    let p0_w2_a3_f0_value: String = {
                        let p0_w2_a3_f0_value = unsafe {
                            Box::from_raw(p0_w1_a3_f0_pointer)
                        };
                        unsafe {
                            ::core::ptr::write(
                                p0_w1_a3_f0_enum_slot,
                                ::core::ptr::null_mut(),
                            );
                        }
                        *p0_w2_a3_f0_value
                    };
                    let p0_w2_a3_f0 = p0_w2_a3_f0_value;
                    let p0_w2_a3_f1_value = match p0_w1_a3_f1 {
                        0i32 => example_flat::Operation::Add,
                        1i32 => example_flat::Operation::Sub,
                        2i32 => example_flat::Operation::Mul,
                        3i32 => example_flat::Operation::Div,
                        _ => unsafe { ::core::hint::unreachable_unchecked() }
                    };
                    let p0_w2_a3_f1 = p0_w2_a3_f1_value;
                    example_flat::Shape::Labeled(p0_w2_a3_f0, p0_w2_a3_f1)
                }
                _ => unsafe { ::core::hint::unreachable_unchecked() }
            };
            let __prebindgen_argument_0 = p0_w2;
            let source_value = example_flat::shape_try_area(__prebindgen_argument_0);
            let ret_w0 = match source_value {
                ::core::result::Result::Ok(value) => value,
                ::core::result::Result::Err(ret_w1) => {
                    return Err({
                        if !error.is_null() {
                            unsafe {
                                __pb_report_message(
                                    example_flat::error_get_message(&ret_w1),
                                    error,
                                )
                            };
                        }
                        error_reported = true;
                        String::new()
                    });
                }
            };
            let ret_w2 = ret_w0;
            let result = example_shape_try_area_result {
                v0: ret_w2,
            };
            std::ptr::write(output, result);
            let _: () = {
                success_committed = true;
            };
            Ok(())
        }
    });
    std::ptr::write(ownership, ownership_accepted.get());
    match outcome {
        Ok(()) => {
            let value = storage.assume_init();
            std::ptr::write(out0, value.v0);
            true
        }
        Err(message) => {
            if success_committed {
                let value = storage.assume_init();
            }
            if !error_reported && !error.is_null() {
                unsafe { __pb_report_message(message, error) };
            }
            false
        }
    }
}
const _: () = {
    konst::assertc_eq!(
        example_flat::FEATURES, "",
        "prebindgen: features mismatch between source crate and prebindgen generated file.\n\
                        This usually happens if source crate is compiled with different feature set\n\
                        for build dependencies and for library usage. You may need to explicitly set\n\
                        the necessary features."
    );
};
const _: () = assert!(
    ::core::mem::size_of:: < example_flat::Calculator > () != 0,
    "flat object `Calculator` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < example_flat::Caption > () != 0,
    "flat object `Caption` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < example_flat::Drawing > () != 0,
    "flat object `Drawing` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < example_flat::Error > () != 0,
    "flat object `Error` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < example_flat::Foo > () != 0,
    "flat object `Foo` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < example_flat::InsideFoo > () != 0,
    "flat object `InsideFoo` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < example_flat::Labelled > () != 0,
    "flat object `Labelled` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < example_flat::LocalCounter > () != 0,
    "flat object `LocalCounter` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < example_flat::Millis > () != 0,
    "flat object `Millis` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < example_flat::Note > () != 0,
    "flat object `Note` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < example_flat::Operation > () != 0,
    "flat object `Operation` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < example_flat::Shape > () != 0,
    "flat object `Shape` must have nonzero size"
);
const _: () = assert!(
    example_flat::Operation::Add as i128 == 0i32 as i128,
    "enum discriminant differs from captured source"
);
const _: () = assert!(
    example_flat::Operation::Sub as i128 == 1i32 as i128,
    "enum discriminant differs from captured source"
);
const _: () = assert!(
    example_flat::Operation::Mul as i128 == 2i32 as i128,
    "enum discriminant differs from captured source"
);
const _: () = assert!(
    example_flat::Operation::Div as i128 == 3i32 as i128,
    "enum discriminant differs from captured source"
);
const _: () = assert!(
    example_flat::InsideFoo::DouddleDee as i128 == 42i32 as i128,
    "enum discriminant differs from captured source"
);
const _: () = assert!(
    example_flat::InsideFoo::DouddleDum as i128 == 24i32 as i128,
    "enum discriminant differs from captured source"
);
