/**# Safety
Only generated Kotlin ownership release paths may call this entry point. The pointer must be a live allocation of the declared type with no outstanding native access; an opted-in Cleaner may release an unreachable wrapper without its monitor.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_drop_1LabelledPayloadHandler_1e8dc1950fce1ddc1(
    env: ::prebindgen_jni_runtime::jni::JNIEnv<'_>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'_>,
    id: i64,
) {
    unsafe {
        ::prebindgen_jni_runtime::drop_handle::<
            perftest_flat::LabelledPayloadHandler,
        >(env, id)
    }
}
/**# Safety
Only generated Kotlin ownership release paths may call this entry point. The pointer must be a live allocation of the declared type with no outstanding native access; an opted-in Cleaner may release an unreachable wrapper without its monitor.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_drop_1LabelledPayloadVecHandler_168a8fdbbd22d5995(
    env: ::prebindgen_jni_runtime::jni::JNIEnv<'_>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'_>,
    id: i64,
) {
    unsafe {
        ::prebindgen_jni_runtime::drop_handle::<
            perftest_flat::LabelledPayloadVecHandler,
        >(env, id)
    }
}
/**# Safety
Only generated Kotlin ownership release paths may call this entry point. The pointer must be a live allocation of the declared type with no outstanding native access; an opted-in Cleaner may release an unreachable wrapper without its monitor.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_drop_1LabelledStorage_13ad31ad267509dc5(
    env: ::prebindgen_jni_runtime::jni::JNIEnv<'_>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'_>,
    id: i64,
) {
    unsafe {
        ::prebindgen_jni_runtime::drop_handle::<perftest_flat::LabelledStorage>(env, id)
    }
}
/**# Safety
Only generated Kotlin ownership release paths may call this entry point. The pointer must be a live allocation of the declared type with no outstanding native access; an opted-in Cleaner may release an unreachable wrapper without its monitor.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_drop_1PayloadHandler_18f188783a3c63cb5(
    env: ::prebindgen_jni_runtime::jni::JNIEnv<'_>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'_>,
    id: i64,
) {
    unsafe {
        ::prebindgen_jni_runtime::drop_handle::<perftest_flat::PayloadHandler>(env, id)
    }
}
/**# Safety
Only generated Kotlin ownership release paths may call this entry point. The pointer must be a live allocation of the declared type with no outstanding native access; an opted-in Cleaner may release an unreachable wrapper without its monitor.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_drop_1PayloadVecHandler_1f1e2cc74851fd7f9(
    env: ::prebindgen_jni_runtime::jni::JNIEnv<'_>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'_>,
    id: i64,
) {
    unsafe {
        ::prebindgen_jni_runtime::drop_handle::<
            perftest_flat::PayloadVecHandler,
        >(env, id)
    }
}
/**# Safety
Only generated Kotlin ownership release paths may call this entry point. The pointer must be a live allocation of the declared type with no outstanding native access; an opted-in Cleaner may release an unreachable wrapper without its monitor.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_drop_1Storage_19651261943550368(
    env: ::prebindgen_jni_runtime::jni::JNIEnv<'_>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'_>,
    id: i64,
) {
    unsafe { ::prebindgen_jni_runtime::drop_handle::<perftest_flat::Storage>(env, id) }
}
#[allow(non_camel_case_types, dead_code)]
#[repr(C)]
pub struct __PbBulk_Range_112cc4c6f3f785e3 {
    pub v0: ::prebindgen_jni_runtime::bulk::Range,
}
#[allow(non_camel_case_types, dead_code)]
#[repr(C)]
pub struct __PbBulk_Range_5368cecd8a9ce035 {
    pub v0: ::prebindgen_jni_runtime::bulk::Range,
}
#[allow(non_camel_case_types, dead_code)]
#[repr(C)]
pub struct __PbBulk_i64_i32_6d8fe0e27c2ccf61 {
    pub v0: i64,
    pub v1: i32,
    pub v2: f64,
    pub v3: u8,
    pub v4: i32,
    pub v5: ::prebindgen_jni_runtime::bulk::Range,
}
#[allow(non_camel_case_types, dead_code)]
#[repr(C)]
pub struct __PbBulk_Range_79427dd643a1b061 {
    pub v0: ::prebindgen_jni_runtime::bulk::Range,
}
#[allow(non_camel_case_types, dead_code)]
#[repr(C)]
pub struct __PbBulk_i64_i32_7bf5c71332a16abd {
    pub v0: i64,
    pub v1: i32,
    pub v2: f64,
    pub v3: u8,
}
#[allow(non_camel_case_types, dead_code)]
#[repr(C)]
pub struct __PbBulk_Range_963ae3ba49e0cb2b {
    pub v0: ::prebindgen_jni_runtime::bulk::Range,
}
#[no_mangle]
pub extern "system" fn Java_io_prebindgen_perftest_JNINative_bulkLayouts(
    mut env: ::prebindgen_jni_runtime::jni::JNIEnv,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass,
) -> ::prebindgen_jni_runtime::jni::sys::jlongArray {
    let result = (|| -> Result<_, String> {
        let mut data = vec![
            1i64, 4326803968065826683i64, if cfg!(target_endian = "big") { 1 } else { 0
            }, ::core::mem::size_of:: < usize > () as i64
        ];
        data.extend(
            ([
                ::core::mem::size_of::<__PbBulk_Range_112cc4c6f3f785e3>(),
                ::core::mem::align_of::<__PbBulk_Range_112cc4c6f3f785e3>(),
                ::core::mem::offset_of!(__PbBulk_Range_112cc4c6f3f785e3, v0),
            ])
                .into_iter()
                .map(|v| v as i64),
        );
        data.extend(
            ([
                ::core::mem::size_of::<__PbBulk_Range_5368cecd8a9ce035>(),
                ::core::mem::align_of::<__PbBulk_Range_5368cecd8a9ce035>(),
                ::core::mem::offset_of!(__PbBulk_Range_5368cecd8a9ce035, v0),
            ])
                .into_iter()
                .map(|v| v as i64),
        );
        data.extend(
            ([
                ::core::mem::size_of::<__PbBulk_i64_i32_6d8fe0e27c2ccf61>(),
                ::core::mem::align_of::<__PbBulk_i64_i32_6d8fe0e27c2ccf61>(),
                ::core::mem::offset_of!(__PbBulk_i64_i32_6d8fe0e27c2ccf61, v0),
                ::core::mem::offset_of!(__PbBulk_i64_i32_6d8fe0e27c2ccf61, v1),
                ::core::mem::offset_of!(__PbBulk_i64_i32_6d8fe0e27c2ccf61, v2),
                ::core::mem::offset_of!(__PbBulk_i64_i32_6d8fe0e27c2ccf61, v3),
                ::core::mem::offset_of!(__PbBulk_i64_i32_6d8fe0e27c2ccf61, v4),
                ::core::mem::offset_of!(__PbBulk_i64_i32_6d8fe0e27c2ccf61, v5),
            ])
                .into_iter()
                .map(|v| v as i64),
        );
        data.extend(
            ([
                ::core::mem::size_of::<__PbBulk_Range_79427dd643a1b061>(),
                ::core::mem::align_of::<__PbBulk_Range_79427dd643a1b061>(),
                ::core::mem::offset_of!(__PbBulk_Range_79427dd643a1b061, v0),
            ])
                .into_iter()
                .map(|v| v as i64),
        );
        data.extend(
            ([
                ::core::mem::size_of::<__PbBulk_i64_i32_7bf5c71332a16abd>(),
                ::core::mem::align_of::<__PbBulk_i64_i32_7bf5c71332a16abd>(),
                ::core::mem::offset_of!(__PbBulk_i64_i32_7bf5c71332a16abd, v0),
                ::core::mem::offset_of!(__PbBulk_i64_i32_7bf5c71332a16abd, v1),
                ::core::mem::offset_of!(__PbBulk_i64_i32_7bf5c71332a16abd, v2),
                ::core::mem::offset_of!(__PbBulk_i64_i32_7bf5c71332a16abd, v3),
            ])
                .into_iter()
                .map(|v| v as i64),
        );
        data.extend(
            ([
                ::core::mem::size_of::<__PbBulk_Range_963ae3ba49e0cb2b>(),
                ::core::mem::align_of::<__PbBulk_Range_963ae3ba49e0cb2b>(),
                ::core::mem::offset_of!(__PbBulk_Range_963ae3ba49e0cb2b, v0),
            ])
                .into_iter()
                .map(|v| v as i64),
        );
        let array = env.new_long_array(data.len() as i32).map_err(|e| e.to_string())?;
        env.set_long_array_region(&array, 0, &data).map_err(|e| e.to_string())?;
        Ok(array.into_raw())
    })();
    match result {
        Ok(array) => array,
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalStateException", message);
            std::ptr::null_mut()
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1labelled_1payload_1label_1len_1833a8ddd6778f33d<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_w2_f0: i64,
    p0_w2_f1: i32,
    p0_w2_f2: f64,
    p0_w2_f3: u8,
    p0_w2_f4_some: ::prebindgen_jni_runtime::jni::objects::JString<'local>,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            #[allow(unused_mut, unused_assignments)]
            let mut p0_w4: Option<perftest_flat::LabelledPayload> = None;
            {
                let p0_w1_f0: i64 = ::core::convert::Into::into(p0_w2_f0);
                let p0_w1_field_0 = p0_w1_f0;
                let p0_w1_f1: i32 = ::core::convert::Into::into(p0_w2_f1);
                let p0_w1_field_1 = p0_w1_f1;
                let p0_w1_f2: f64 = ::core::convert::Into::into(p0_w2_f2);
                let p0_w1_field_2 = p0_w1_f2;
                let p0_w1_f3: bool = ::core::convert::Into::into(p0_w2_f3 != 0);
                let p0_w1_field_3 = p0_w1_f3;
                let p0_w2_f4_present: i32 = i32::from(!p0_w2_f4_some.is_null());
                let p0_w1_f4 = if p0_w2_f4_present == 1i32 {
                    {
                        let p0_w1_f4_some: String = ::core::convert::Into::into(
                            ::prebindgen_jni_runtime::text(
                                &mut jni_environment,
                                &p0_w2_f4_some,
                            )?,
                        );
                        let p0_w3 = p0_w1_f4_some;
                        let p0_w1_f4_payload = ::std::boxed::Box::new(p0_w3);
                        Some(p0_w1_f4_payload)
                    }
                } else {
                    None
                };
                let p0_w1_field_4 = p0_w1_f4;
                let p0_w1: perftest_flat::LabelledPayload = perftest_flat::LabelledPayload {
                    id: p0_w1_field_0,
                    seq: p0_w1_field_1,
                    value: p0_w1_field_2,
                    flag: p0_w1_field_3,
                    label: p0_w1_field_4,
                };
                let p0_w4_owned = p0_w1;
                p0_w4 = Some(p0_w4_owned);
            };
            let __prebindgen_argument_0 = p0_w4.as_ref().expect("active temporary");
            let source_value = perftest_flat::labelled_payload_label_len(
                __prebindgen_argument_0,
            );
            let (ret_w0, (ret_w0_value0,), ret_w0_commit) = if let Some(ret_w1) = source_value {
                let ret_w2 = ret_w1;
                let ret_w0_values = (ret_w2,);
                (1i32, ret_w0_values, Some(move || {}))
            } else {
                (0i32, (0,), None)
            };
            static __PB_RETURN_METHOD_0: ::prebindgen_jni_runtime::ReturnCallback = ::prebindgen_jni_runtime::ReturnCallback::new();
            unsafe {
                __PB_RETURN_METHOD_0
                    .invoke(
                        &mut jni_environment,
                        &__pb_return,
                        "success0",
                        "(IJ)V",
                        &[
                            ::prebindgen_jni_runtime::jni::sys::jvalue {
                                i: ret_w0,
                            },
                            ::prebindgen_jni_runtime::jni::sys::jvalue {
                                j: ret_w0_value0,
                            },
                        ],
                    )
            }?;
            let _: () = {
                if let Some(ret_w0_action) = ret_w0_commit {
                    ret_w0_action();
                }
                success_transferred = true;
            };
            Ok(())
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1labelled_1storage_1new_1c52c85b24869dc43<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) -> i64 {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let mut direct_output: i64 = Default::default();
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let source_value = perftest_flat::labelled_storage_new();
            let mut ret_w0 = Box::new(::prebindgen_jni_runtime::Allocation {
                value: source_value,
            });
            let __pb_direct_result = unsafe {
                (::prebindgen_jni_runtime::jni::sys::jvalue {
                    j: ((&mut *ret_w0)
                        as *mut ::prebindgen_jni_runtime::Allocation<
                            perftest_flat::LabelledStorage,
                        >) as i64,
                })
                    .j
            };
            let _: () = {
                let _ = Box::into_raw(ret_w0).expose_provenance();
                direct_output = __pb_direct_result;
                success_transferred = true;
            };
            Ok(__pb_direct_result)
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
            direct_output
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1labelled_1storage_1put_1by_1take_16addd7c6a396ddbb<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_w1: i64,
    p1_w1_f0: i64,
    p1_w1_f1: i32,
    p1_w1_f2: f64,
    p1_w1_f3: u8,
    p1_w1_f4_some: ::prebindgen_jni_runtime::jni::objects::JString<'local>,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1
                as *mut ::prebindgen_jni_runtime::Allocation<
                    perftest_flat::LabelledStorage,
                >;
            ::prebindgen_runtime::validate_pointer(p0_w1_pointer)?;
            let p0_w0: &mut perftest_flat::LabelledStorage = unsafe {
                &mut (*p0_w1_pointer).value
            };
            let __prebindgen_argument_0 = p0_w0;
            let p1_w0_f0: i64 = ::core::convert::Into::into(p1_w1_f0);
            let p1_w0_field_0 = p1_w0_f0;
            let p1_w0_f1: i32 = ::core::convert::Into::into(p1_w1_f1);
            let p1_w0_field_1 = p1_w0_f1;
            let p1_w0_f2: f64 = ::core::convert::Into::into(p1_w1_f2);
            let p1_w0_field_2 = p1_w0_f2;
            let p1_w0_f3: bool = ::core::convert::Into::into(p1_w1_f3 != 0);
            let p1_w0_field_3 = p1_w0_f3;
            let p1_w1_f4_present: i32 = i32::from(!p1_w1_f4_some.is_null());
            let p1_w0_f4 = if p1_w1_f4_present == 1i32 {
                {
                    let p1_w0_f4_some: String = ::core::convert::Into::into(
                        ::prebindgen_jni_runtime::text(
                            &mut jni_environment,
                            &p1_w1_f4_some,
                        )?,
                    );
                    let p1_w2 = p1_w0_f4_some;
                    let p1_w0_f4_payload = ::std::boxed::Box::new(p1_w2);
                    Some(p1_w0_f4_payload)
                }
            } else {
                None
            };
            let p1_w0_field_4 = p1_w0_f4;
            let p1_w0: perftest_flat::LabelledPayload = perftest_flat::LabelledPayload {
                id: p1_w0_field_0,
                seq: p1_w0_field_1,
                value: p1_w0_field_2,
                flag: p1_w0_field_3,
                label: p1_w0_field_4,
            };
            let __prebindgen_argument_1 = p1_w0;
            let source_value = perftest_flat::labelled_storage_put_by_take(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let _: () = {
                success_transferred = true;
            };
            Ok(())
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1labelled_1storage_1put_1by_1read_1081e4f43a32d306f<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_w1: i64,
    p1_w2_f0: i64,
    p1_w2_f1: i32,
    p1_w2_f2: f64,
    p1_w2_f3: u8,
    p1_w2_f4_some: ::prebindgen_jni_runtime::jni::objects::JString<'local>,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1
                as *mut ::prebindgen_jni_runtime::Allocation<
                    perftest_flat::LabelledStorage,
                >;
            ::prebindgen_runtime::validate_pointer(p0_w1_pointer)?;
            let p0_w0: &mut perftest_flat::LabelledStorage = unsafe {
                &mut (*p0_w1_pointer).value
            };
            let __prebindgen_argument_0 = p0_w0;
            #[allow(unused_mut, unused_assignments)]
            let mut p1_w4: Option<perftest_flat::LabelledPayload> = None;
            {
                let p1_w1_f0: i64 = ::core::convert::Into::into(p1_w2_f0);
                let p1_w1_field_0 = p1_w1_f0;
                let p1_w1_f1: i32 = ::core::convert::Into::into(p1_w2_f1);
                let p1_w1_field_1 = p1_w1_f1;
                let p1_w1_f2: f64 = ::core::convert::Into::into(p1_w2_f2);
                let p1_w1_field_2 = p1_w1_f2;
                let p1_w1_f3: bool = ::core::convert::Into::into(p1_w2_f3 != 0);
                let p1_w1_field_3 = p1_w1_f3;
                let p1_w2_f4_present: i32 = i32::from(!p1_w2_f4_some.is_null());
                let p1_w1_f4 = if p1_w2_f4_present == 1i32 {
                    {
                        let p1_w1_f4_some: String = ::core::convert::Into::into(
                            ::prebindgen_jni_runtime::text(
                                &mut jni_environment,
                                &p1_w2_f4_some,
                            )?,
                        );
                        let p1_w3 = p1_w1_f4_some;
                        let p1_w1_f4_payload = ::std::boxed::Box::new(p1_w3);
                        Some(p1_w1_f4_payload)
                    }
                } else {
                    None
                };
                let p1_w1_field_4 = p1_w1_f4;
                let p1_w1: perftest_flat::LabelledPayload = perftest_flat::LabelledPayload {
                    id: p1_w1_field_0,
                    seq: p1_w1_field_1,
                    value: p1_w1_field_2,
                    flag: p1_w1_field_3,
                    label: p1_w1_field_4,
                };
                let p1_w4_owned = p1_w1;
                p1_w4 = Some(p1_w4_owned);
            };
            let __prebindgen_argument_1 = p1_w4.as_ref().expect("active temporary");
            let source_value = perftest_flat::labelled_storage_put_by_read(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let _: () = {
                success_transferred = true;
            };
            Ok(())
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1labelled_1storage_1put_1slice_180045d16fb6b2c09<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_w1: i64,
    p1_w1: ::prebindgen_jni_runtime::jni::objects::JByteArray<'local>,
    p1_w1_length: i32,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1
                as *mut ::prebindgen_jni_runtime::Allocation<
                    perftest_flat::LabelledStorage,
                >;
            ::prebindgen_runtime::validate_pointer(p0_w1_pointer)?;
            let p0_w0: &mut perftest_flat::LabelledStorage = unsafe {
                &mut (*p0_w1_pointer).value
            };
            let __prebindgen_argument_0 = p0_w0;
            let mut p1_w1_frame = ::prebindgen_jni_runtime::bulk::InputFrame::default();
            #[allow(clippy::needless_late_init)]
            let p1_w1_bytes;
            let mut p1_w2_buffer = ::prebindgen_runtime::InputBuffer::default();
            let mut p1_w2_spill = Vec::new();
            #[allow(clippy::needless_late_init)]
            let p1_w2;
            #[allow(clippy::redundant_closure_call)]
            let bulk_value = (::prebindgen_jni_runtime::bulk::InputFrame::read)(
                &mut p1_w1_frame,
                &mut jni_environment,
                &p1_w1,
                p1_w1_length,
            )?;
            p1_w1_bytes = bulk_value;
            let p1_w1_bytes = &p1_w1_bytes;
            let p1_w1_reader = &::prebindgen_jni_runtime::bulk::Reader::new(p1_w1_bytes);
            if p1_w1_bytes.len()
                < ::core::mem::size_of::<__PbBulk_Range_5368cecd8a9ce035>()
            {
                return Err("truncated bulk root record".into());
            }
            let p1_w3 = if true {
                p1_w1_reader
                    .range(::core::mem::offset_of!(__PbBulk_Range_5368cecd8a9ce035, v0))?
            } else {
                None
            };
            let (p1_w3_start, p1_w4) = p1_w1_reader
                .rows(
                    p1_w3,
                    ::core::mem::size_of::<__PbBulk_i64_i32_6d8fe0e27c2ccf61>(),
                )?;
            let mut p1_w2_rows = p1_w2_buffer.rows(&mut p1_w2_spill, p1_w4);
            for p1_w5 in 0..p1_w4 {
                let p1_w3_fields = p1_w1_reader
                    .row(
                        p1_w3_start
                            + p1_w5
                                * ::core::mem::size_of::<
                                    __PbBulk_i64_i32_6d8fe0e27c2ccf61,
                                >(),
                        ::core::mem::size_of::<__PbBulk_i64_i32_6d8fe0e27c2ccf61>(),
                    )?;
                let p1_w7_f0 = p1_w3_fields
                    .read::<
                        i64,
                    >(::core::mem::offset_of!(__PbBulk_i64_i32_6d8fe0e27c2ccf61, v0))?;
                let p1_w7_f1 = p1_w3_fields
                    .read::<
                        i32,
                    >(::core::mem::offset_of!(__PbBulk_i64_i32_6d8fe0e27c2ccf61, v1))?;
                let p1_w7_f2 = p1_w3_fields
                    .read::<
                        f64,
                    >(::core::mem::offset_of!(__PbBulk_i64_i32_6d8fe0e27c2ccf61, v2))?;
                let p1_w7_f3 = p1_w3_fields
                    .read::<
                        u8,
                    >(::core::mem::offset_of!(__PbBulk_i64_i32_6d8fe0e27c2ccf61, v3))?;
                let p1_w7_f4_present = p1_w3_fields
                    .read::<
                        i32,
                    >(::core::mem::offset_of!(__PbBulk_i64_i32_6d8fe0e27c2ccf61, v4))?;
                let p1_w7_f4_some = if (p1_w7_f4_present) == 1 {
                    p1_w3_fields
                        .range(
                            ::core::mem::offset_of!(
                                __PbBulk_i64_i32_6d8fe0e27c2ccf61, v5
                            ),
                        )?
                } else {
                    None
                };
                #[allow(clippy::redundant_closure_call)]
                let p1_w3_element_built = (|| -> ::core::result::Result<
                    perftest_flat::LabelledPayload,
                    String,
                > {
                    {
                        let p1_w6_f0: i64 = ::core::convert::Into::into(p1_w7_f0);
                        let p1_w6_field_0 = p1_w6_f0;
                        let p1_w6_f1: i32 = ::core::convert::Into::into(p1_w7_f1);
                        let p1_w6_field_1 = p1_w6_f1;
                        let p1_w6_f2: f64 = ::core::convert::Into::into(p1_w7_f2);
                        let p1_w6_field_2 = p1_w6_f2;
                        let p1_w6_f3: bool = ::core::convert::Into::into(
                            (p1_w7_f3) != 0,
                        );
                        let p1_w6_field_3 = p1_w6_f3;
                        if (p1_w7_f4_present) != 0 && (p1_w7_f4_present) != 1 {
                            return Err("invalid option presence".into());
                        }
                        let p1_w6_f4 = if (p1_w7_f4_present) == 1i32 {
                            {
                                let p1_w6_f4_some: String = ::core::convert::Into::into(
                                    ::core::str::from_utf8(
                                            p1_w1_reader
                                                .buffer_range(p1_w7_f4_some)?
                                                .ok_or("null bulk text")?,
                                        )
                                        .map_err(|_| "invalid UTF-8 in bulk text")?,
                                );
                                let p1_w8 = p1_w6_f4_some;
                                let p1_w6_f4_payload = ::std::boxed::Box::new(p1_w8);
                                Some(p1_w6_f4_payload)
                            }
                        } else {
                            None
                        };
                        let p1_w6_field_4 = p1_w6_f4;
                        let p1_w6: perftest_flat::LabelledPayload = perftest_flat::LabelledPayload {
                            id: p1_w6_field_0,
                            seq: p1_w6_field_1,
                            value: p1_w6_field_2,
                            flag: p1_w6_field_3,
                            label: p1_w6_field_4,
                        };
                        let p1_w3_row_value = p1_w6;
                        Ok(p1_w3_row_value)
                    }
                })();
                p1_w2_rows.push(p1_w3_element_built?);
            }
            p1_w2 = p1_w2_rows;
            let __prebindgen_argument_1 = p1_w2.as_slice();
            let source_value = perftest_flat::labelled_storage_put_slice(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let _: () = {
                success_transferred = true;
            };
            Ok(())
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1labelled_1storage_1get_184d96ed809ad33ab<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_w1: i64,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1
                as *mut ::prebindgen_jni_runtime::Allocation<
                    perftest_flat::LabelledStorage,
                >;
            ::prebindgen_runtime::validate_pointer(p0_w1_pointer)?;
            let p0_w0: &perftest_flat::LabelledStorage = unsafe {
                &(*p0_w1_pointer).value
            };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = perftest_flat::labelled_storage_get(
                __prebindgen_argument_0,
            );
            let (
                ret_w0,
                (
                    ret_w0_value0,
                    ret_w0_value1,
                    ret_w0_value2,
                    ret_w0_value3,
                    ret_w0_value4,
                ),
                ret_w0_commit,
            ) = if let Some(ret_w1) = source_value {
                let ret_w2_record = ret_w1;
                let ret_w2_f0 = ret_w2_record.id;
                let ret_w2_f1 = ret_w2_record.seq;
                let ret_w2_f2 = ret_w2_record.value;
                let ret_w2_f3 = u8::from(ret_w2_record.flag);
                let (_, (ret_w2_f4_present_value0,), ret_w2_f4_present_commit) = if let Some(
                    ret_w2_f4_payload,
                ) = ret_w2_record.label
                {
                    let ret_w2_f4_some: ::prebindgen_jni_runtime::jni::objects::JObject<
                        '_,
                    > = {
                        let ret_w2_f4_some = *(ret_w2_f4_payload);
                        ::prebindgen_jni_runtime::text_object(
                            &mut jni_environment,
                            ::core::convert::AsRef::<str>::as_ref(&ret_w2_f4_some),
                        )?
                    };
                    let ret_w2_f4_present_values = (ret_w2_f4_some,);
                    (1i32, ret_w2_f4_present_values, Some(move || {}))
                } else {
                    (0i32, (Default::default(),), None)
                };
                let ret_w0_values = (
                    ret_w2_f0,
                    ret_w2_f1,
                    ret_w2_f2,
                    ret_w2_f3,
                    ret_w2_f4_present_value0,
                );
                (
                    1i32,
                    ret_w0_values,
                    Some(move || {
                        if let Some(ret_w2_f4_present_action) = ret_w2_f4_present_commit {
                            ret_w2_f4_present_action();
                        }
                    }),
                )
            } else {
                (0i32, (0, 0, 0.0, 0, Default::default()), None)
            };
            let __pb_return_argument_5 = ret_w0_value4;
            static __PB_RETURN_METHOD_0: ::prebindgen_jni_runtime::ReturnCallback = ::prebindgen_jni_runtime::ReturnCallback::new();
            unsafe {
                __PB_RETURN_METHOD_0
                    .invoke(
                        &mut jni_environment,
                        &__pb_return,
                        "success0",
                        "(IJIDZLjava/lang/String;)V",
                        &[
                            ::prebindgen_jni_runtime::jni::sys::jvalue {
                                i: ret_w0,
                            },
                            ::prebindgen_jni_runtime::jni::sys::jvalue {
                                j: ret_w0_value0,
                            },
                            ::prebindgen_jni_runtime::jni::sys::jvalue {
                                i: ret_w0_value1,
                            },
                            ::prebindgen_jni_runtime::jni::sys::jvalue {
                                d: ret_w0_value2,
                            },
                            ::prebindgen_jni_runtime::jni::sys::jvalue {
                                z: ret_w0_value3,
                            },
                            ::prebindgen_jni_runtime::jni::sys::jvalue {
                                l: __pb_return_argument_5.as_raw(),
                            },
                        ],
                    )
            }?;
            let _: () = {
                if let Some(ret_w0_action) = ret_w0_commit {
                    ret_w0_action();
                }
                success_transferred = true;
            };
            Ok(())
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1labelled_1storage_1get_1vec_130f2c7af991c197f<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_w1: i64,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) -> ::prebindgen_jni_runtime::jni::sys::jobject {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let mut direct_output: ::prebindgen_jni_runtime::jni::sys::jobject = std::ptr::null_mut();
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1
                as *mut ::prebindgen_jni_runtime::Allocation<
                    perftest_flat::LabelledStorage,
                >;
            ::prebindgen_runtime::validate_pointer(p0_w1_pointer)?;
            let p0_w0: &perftest_flat::LabelledStorage = unsafe {
                &(*p0_w1_pointer).value
            };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = perftest_flat::labelled_storage_get_vec(
                __prebindgen_argument_0,
            );
            let (_, (ret_w0_value0,), ret_w0_commit) = if let Some(ret_w1) = source_value {
                let mut ret_w2_writer = ::prebindgen_jni_runtime::bulk::Writer::new(
                    ::core::mem::size_of::<__PbBulk_Range_5368cecd8a9ce035>(),
                );
                let ret_w3_source: ::std::vec::Vec<perftest_flat::LabelledPayload> = ret_w1;
                let ret_w5 = ::std::vec::Vec::len(&ret_w3_source);
                let ret_w3 = ret_w2_writer
                    .rows(
                        ret_w5,
                        ::core::mem::size_of::<__PbBulk_i64_i32_6d8fe0e27c2ccf61>(),
                        ::core::mem::align_of::<__PbBulk_i64_i32_6d8fe0e27c2ccf61>(),
                    )?;
                for (ret_w6, ret_w4) in ::core::iter::Iterator::enumerate(
                    ::core::iter::IntoIterator::into_iter(ret_w3_source),
                ) {
                    let ret_w7_record = ret_w4;
                    let ret_w7_f0 = ret_w7_record.id;
                    let ret_w7_f1 = ret_w7_record.seq;
                    let ret_w7_f2 = ret_w7_record.value;
                    let ret_w7_f3 = u8::from(ret_w7_record.flag);
                    let (
                        ret_w7_f4_present,
                        (ret_w7_f4_present_value0,),
                        ret_w7_f4_present_commit,
                    ) = if let Some(ret_w7_f4_payload) = ret_w7_record.label {
                        let ret_w7_f4_some_source = *(ret_w7_f4_payload);
                        let ret_w7_f4_some = Some(
                            ret_w2_writer
                                .append_buffer(ret_w7_f4_some_source.as_bytes())?,
                        );
                        let ret_w7_f4_present_values = (ret_w7_f4_some,);
                        (1i32, ret_w7_f4_present_values, Some(move || {}))
                    } else {
                        (0i32, (None,), None)
                    };
                    ret_w2_writer
                        .write(
                            (ret_w3.offset as usize
                                + ret_w6
                                    * ::core::mem::size_of::<
                                        __PbBulk_i64_i32_6d8fe0e27c2ccf61,
                                    >())
                                + ::core::mem::offset_of!(
                                    __PbBulk_i64_i32_6d8fe0e27c2ccf61, v0
                                ),
                            ret_w7_f0,
                        )?;
                    ret_w2_writer
                        .write(
                            (ret_w3.offset as usize
                                + ret_w6
                                    * ::core::mem::size_of::<
                                        __PbBulk_i64_i32_6d8fe0e27c2ccf61,
                                    >())
                                + ::core::mem::offset_of!(
                                    __PbBulk_i64_i32_6d8fe0e27c2ccf61, v1
                                ),
                            ret_w7_f1,
                        )?;
                    ret_w2_writer
                        .write(
                            (ret_w3.offset as usize
                                + ret_w6
                                    * ::core::mem::size_of::<
                                        __PbBulk_i64_i32_6d8fe0e27c2ccf61,
                                    >())
                                + ::core::mem::offset_of!(
                                    __PbBulk_i64_i32_6d8fe0e27c2ccf61, v2
                                ),
                            ret_w7_f2,
                        )?;
                    ret_w2_writer
                        .write(
                            (ret_w3.offset as usize
                                + ret_w6
                                    * ::core::mem::size_of::<
                                        __PbBulk_i64_i32_6d8fe0e27c2ccf61,
                                    >())
                                + ::core::mem::offset_of!(
                                    __PbBulk_i64_i32_6d8fe0e27c2ccf61, v3
                                ),
                            ret_w7_f3,
                        )?;
                    ret_w2_writer
                        .write(
                            (ret_w3.offset as usize
                                + ret_w6
                                    * ::core::mem::size_of::<
                                        __PbBulk_i64_i32_6d8fe0e27c2ccf61,
                                    >())
                                + ::core::mem::offset_of!(
                                    __PbBulk_i64_i32_6d8fe0e27c2ccf61, v4
                                ),
                            ret_w7_f4_present,
                        )?;
                    if (ret_w7_f4_present) == 1 {
                        ret_w2_writer
                            .range(
                                (ret_w3.offset as usize
                                    + ret_w6
                                        * ::core::mem::size_of::<
                                            __PbBulk_i64_i32_6d8fe0e27c2ccf61,
                                        >())
                                    + ::core::mem::offset_of!(
                                        __PbBulk_i64_i32_6d8fe0e27c2ccf61, v5
                                    ),
                                ret_w7_f4_present_value0,
                            )?;
                    }
                    #[allow(
                        clippy::redundant_closure_call,
                        clippy::let_unit_value,
                        clippy::unused_unit
                    )]
                    let _: () = (|| -> () {
                        if let Some(ret_w7_f4_present_action) = ret_w7_f4_present_commit {
                            ret_w7_f4_present_action();
                        }
                    })();
                }
                let ret_w3 = Some(ret_w3);
                ret_w2_writer
                    .range(
                        ::core::mem::offset_of!(__PbBulk_Range_5368cecd8a9ce035, v0),
                        ret_w3,
                    )?;
                let ret_w2 = ::prebindgen_jni_runtime::jni::objects::JObject::from(
                    jni_environment
                        .byte_array_from_slice(ret_w2_writer.bytes())
                        .map_err(|e| e.to_string())?,
                );
                let ret_w0_values = (ret_w2,);
                (
                    1i32,
                    ret_w0_values,
                    Some(move || {
                        ret_w2_writer.commit();
                    }),
                )
            } else {
                (0i32, (::prebindgen_jni_runtime::jni::objects::JObject::null(),), None)
            };
            let __pb_direct_object = ret_w0_value0;
            let __pb_direct_result = unsafe {
                (::prebindgen_jni_runtime::jni::sys::jvalue {
                    l: __pb_direct_object.as_raw(),
                })
                    .l
            };
            let _: () = {
                if let Some(ret_w0_action) = ret_w0_commit {
                    ret_w0_action();
                }
                direct_output = __pb_direct_result;
                success_transferred = true;
            };
            Ok(__pb_direct_result)
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
            direct_output
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1labelled_1storage_1labels_14428e6bfa4f3b950<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_w1: i64,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) -> ::prebindgen_jni_runtime::jni::sys::jobject {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let mut direct_output: ::prebindgen_jni_runtime::jni::sys::jobject = std::ptr::null_mut();
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1
                as *mut ::prebindgen_jni_runtime::Allocation<
                    perftest_flat::LabelledStorage,
                >;
            ::prebindgen_runtime::validate_pointer(p0_w1_pointer)?;
            let p0_w0: &perftest_flat::LabelledStorage = unsafe {
                &(*p0_w1_pointer).value
            };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = perftest_flat::labelled_storage_labels(
                __prebindgen_argument_0,
            );
            let mut ret_w0_writer = ::prebindgen_jni_runtime::bulk::Writer::new(
                ::core::mem::size_of::<__PbBulk_Range_79427dd643a1b061>(),
            );
            let ret_w1_source: ::std::vec::Vec<String> = source_value;
            let ret_w3 = ::std::vec::Vec::len(&ret_w1_source);
            let ret_w1 = ret_w0_writer
                .rows(
                    ret_w3,
                    ::core::mem::size_of::<__PbBulk_Range_963ae3ba49e0cb2b>(),
                    ::core::mem::align_of::<__PbBulk_Range_963ae3ba49e0cb2b>(),
                )?;
            for (ret_w4, ret_w2) in ::core::iter::Iterator::enumerate(
                ::core::iter::IntoIterator::into_iter(ret_w1_source),
            ) {
                let ret_w5_source = ret_w2;
                let ret_w5 = Some(
                    ret_w0_writer.append_buffer(ret_w5_source.as_bytes())?,
                );
                ret_w0_writer
                    .range(
                        (ret_w1.offset as usize
                            + ret_w4
                                * ::core::mem::size_of::<__PbBulk_Range_963ae3ba49e0cb2b>())
                            + ::core::mem::offset_of!(
                                __PbBulk_Range_963ae3ba49e0cb2b, v0
                            ),
                        ret_w5,
                    )?;
                #[allow(
                    clippy::redundant_closure_call,
                    clippy::let_unit_value,
                    clippy::unused_unit
                )]
                let _: () = (|| -> () {})();
            }
            let ret_w1 = Some(ret_w1);
            ret_w0_writer
                .range(
                    ::core::mem::offset_of!(__PbBulk_Range_79427dd643a1b061, v0),
                    ret_w1,
                )?;
            let ret_w0 = ::prebindgen_jni_runtime::jni::objects::JObject::from(
                jni_environment
                    .byte_array_from_slice(ret_w0_writer.bytes())
                    .map_err(|e| e.to_string())?,
            );
            let __pb_direct_object = ret_w0;
            let __pb_direct_result = unsafe {
                (::prebindgen_jni_runtime::jni::sys::jvalue {
                    l: __pb_direct_object.as_raw(),
                })
                    .l
            };
            let _: () = {
                ret_w0_writer.commit();
                direct_output = __pb_direct_result;
                success_transferred = true;
            };
            Ok(__pb_direct_result)
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
            direct_output
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1labelled_1storage_1put_1opt_1edf8f581428e2ccb<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_w1: i64,
    p1_w1: i32,
    p1_w3_f0: i64,
    p1_w3_f1: i32,
    p1_w3_f2: f64,
    p1_w3_f3: u8,
    p1_w3_f4_some: ::prebindgen_jni_runtime::jni::objects::JString<'local>,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) -> u8 {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let mut direct_output: u8 = Default::default();
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1
                as *mut ::prebindgen_jni_runtime::Allocation<
                    perftest_flat::LabelledStorage,
                >;
            ::prebindgen_runtime::validate_pointer(p0_w1_pointer)?;
            let p0_w0: &mut perftest_flat::LabelledStorage = unsafe {
                &mut (*p0_w1_pointer).value
            };
            let __prebindgen_argument_0 = p0_w0;
            if p1_w1 != 0 && p1_w1 != 1 {
                return Err("invalid option presence".into());
            }
            let p1_w0 = if p1_w1 == 1i32 {
                {
                    let p1_w2_f0: i64 = ::core::convert::Into::into(p1_w3_f0);
                    let p1_w2_field_0 = p1_w2_f0;
                    let p1_w2_f1: i32 = ::core::convert::Into::into(p1_w3_f1);
                    let p1_w2_field_1 = p1_w2_f1;
                    let p1_w2_f2: f64 = ::core::convert::Into::into(p1_w3_f2);
                    let p1_w2_field_2 = p1_w2_f2;
                    let p1_w2_f3: bool = ::core::convert::Into::into(p1_w3_f3 != 0);
                    let p1_w2_field_3 = p1_w2_f3;
                    let p1_w3_f4_present: i32 = i32::from(!p1_w3_f4_some.is_null());
                    let p1_w2_f4 = if (p1_w1 == 1i32) && (p1_w3_f4_present == 1i32) {
                        {
                            let p1_w2_f4_some: String = ::core::convert::Into::into(
                                ::prebindgen_jni_runtime::text(
                                    &mut jni_environment,
                                    &p1_w3_f4_some,
                                )?,
                            );
                            let p1_w4 = p1_w2_f4_some;
                            let p1_w2_f4_payload = ::std::boxed::Box::new(p1_w4);
                            Some(p1_w2_f4_payload)
                        }
                    } else {
                        None
                    };
                    let p1_w2_field_4 = p1_w2_f4;
                    let p1_w2: perftest_flat::LabelledPayload = perftest_flat::LabelledPayload {
                        id: p1_w2_field_0,
                        seq: p1_w2_field_1,
                        value: p1_w2_field_2,
                        flag: p1_w2_field_3,
                        label: p1_w2_field_4,
                    };
                    let p1_w0_payload = p1_w2;
                    Some(p1_w0_payload)
                }
            } else {
                None
            };
            let __prebindgen_argument_1 = p1_w0;
            let source_value = perftest_flat::labelled_storage_put_opt(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let ret_w0 = u8::from(source_value);
            let __pb_direct_result = unsafe {
                (::prebindgen_jni_runtime::jni::sys::jvalue {
                    z: ret_w0,
                })
                    .z
            };
            let _: () = {
                direct_output = __pb_direct_result;
                success_transferred = true;
            };
            Ok(__pb_direct_result)
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
            direct_output
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1labelled_1payload_1handler_1new_1c1aa82311837331b<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_callback: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) -> i64 {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let mut direct_output: i64 = Default::default();
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_callback_retained = ::prebindgen_jni_runtime::Callback::new_named(
                &mut jni_environment,
                &p0_callback,
                "(JIDZLjava/lang/String;)V",
                "io.prebindgen.perftest.labelled.LabelledPayloadCallback",
            )?;
            #[allow(unused_mut, clippy::collapsible_if)]
            let p0_callback_value = move |
                callback_source_0: &perftest_flat::LabelledPayload|
            {
                p0_callback_retained
                    .with_text_arg(|callback_environment| {
                        let mut callback_environment = callback_environment;
                        let callback_text = ::prebindgen_jni_runtime::CallbackText::new;
                        let callback_value_0 = callback_source_0;
                        {
                            let callback_arg_0_w0_record = &(callback_value_0);
                            let callback_arg_0_w0_f0: &i64 = &callback_arg_0_w0_record
                                .id;
                            let callback_arg_0_w0_f0 = *callback_arg_0_w0_f0;
                            let callback_arg_0_w0_f1: &i32 = &callback_arg_0_w0_record
                                .seq;
                            let callback_arg_0_w0_f1 = *callback_arg_0_w0_f1;
                            let callback_arg_0_w0_f2: &f64 = &callback_arg_0_w0_record
                                .value;
                            let callback_arg_0_w0_f2 = *callback_arg_0_w0_f2;
                            let callback_arg_0_w0_f3: &bool = &callback_arg_0_w0_record
                                .flag;
                            let callback_arg_0_w0_f3 = u8::from(*callback_arg_0_w0_f3);
                            let (
                                _,
                                (callback_arg_0_w0_f4_present_value0,),
                                callback_arg_0_w0_f4_present_commit,
                            ) = if let Some(callback_arg_0_w0_f4_payload) = (&callback_arg_0_w0_record
                                .label)
                                .as_ref()
                            {
                                let callback_arg_0_w0_f4_some = {
                                    let callback_arg_0_w0_f4_some = ::core::ops::Deref::deref(
                                        callback_arg_0_w0_f4_payload,
                                    );
                                    callback_text(
                                        &mut callback_environment,
                                        ::core::convert::AsRef::<
                                            str,
                                        >::as_ref(&callback_arg_0_w0_f4_some),
                                    )?
                                };
                                let callback_arg_0_w0_f4_present_values = (
                                    callback_arg_0_w0_f4_some,
                                );
                                (
                                    1i32,
                                    callback_arg_0_w0_f4_present_values,
                                    Some(move || {}),
                                )
                            } else {
                                (0i32, (Default::default(),), None)
                            };
                            let callback_java_0_4 = callback_arg_0_w0_f4_present_value0;
                            let arguments = [
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    j: callback_arg_0_w0_f0,
                                },
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    i: callback_arg_0_w0_f1,
                                },
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    d: callback_arg_0_w0_f2,
                                },
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    z: callback_arg_0_w0_f3,
                                },
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    l: callback_java_0_4.as_raw(),
                                },
                            ];
                            {
                                if let Some(callback_arg_0_w0_f4_present_action) = callback_arg_0_w0_f4_present_commit {
                                    callback_arg_0_w0_f4_present_action();
                                }
                            }
                            unsafe {
                                p0_callback_retained
                                    .invoke(callback_environment, &arguments)
                            }
                        }
                    });
            };
            let __prebindgen_argument_0 = p0_callback_value;
            let source_value = perftest_flat::labelled_payload_handler_new(
                __prebindgen_argument_0,
            );
            let mut ret_w0 = Box::new(::prebindgen_jni_runtime::Allocation {
                value: source_value,
            });
            let __pb_direct_result = unsafe {
                (::prebindgen_jni_runtime::jni::sys::jvalue {
                    j: ((&mut *ret_w0)
                        as *mut ::prebindgen_jni_runtime::Allocation<
                            perftest_flat::LabelledPayloadHandler,
                        >) as i64,
                })
                    .j
            };
            let _: () = {
                let _ = Box::into_raw(ret_w0).expose_provenance();
                direct_output = __pb_direct_result;
                success_transferred = true;
            };
            Ok(__pb_direct_result)
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
            direct_output
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1labelled_1storage_1callback_1d06e0b81f5e3e10a<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_w1: i64,
    p1_w1: i64,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1
                as *mut ::prebindgen_jni_runtime::Allocation<
                    perftest_flat::LabelledStorage,
                >;
            ::prebindgen_runtime::validate_pointer(p0_w1_pointer)?;
            let p0_w0: &perftest_flat::LabelledStorage = unsafe {
                &(*p0_w1_pointer).value
            };
            let __prebindgen_argument_0 = p0_w0;
            let p1_w1_pointer = p1_w1
                as *mut ::prebindgen_jni_runtime::Allocation<
                    perftest_flat::LabelledPayloadHandler,
                >;
            ::prebindgen_runtime::validate_pointer(p1_w1_pointer)?;
            let p1_w0: &perftest_flat::LabelledPayloadHandler = unsafe {
                &(*p1_w1_pointer).value
            };
            let __prebindgen_argument_1 = p1_w0;
            let source_value = perftest_flat::labelled_storage_callback(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let _: () = {
                success_transferred = true;
            };
            Ok(())
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1labelled_1payload_1vec_1handler_1new_1c2268a9ac5cac9be<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_callback: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) -> i64 {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let mut direct_output: i64 = Default::default();
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_callback_retained = ::prebindgen_jni_runtime::Callback::new_named(
                &mut jni_environment,
                &p0_callback,
                "([B)V",
                "io.prebindgen.perftest.LabelledPayloadListCallback",
            )?;
            #[allow(unused_mut, clippy::collapsible_if)]
            let p0_callback_value = move |
                callback_source_0: &[perftest_flat::LabelledPayload]|
            {
                p0_callback_retained
                    .with_env(
                        17i32,
                        |callback_environment| {
                            let mut callback_environment = callback_environment;
                            let callback_value_0 = callback_source_0;
                            {
                                let mut callback_arg_0_w0_writer = ::prebindgen_jni_runtime::bulk::Writer::new(
                                    ::core::mem::size_of::<__PbBulk_Range_5368cecd8a9ce035>(),
                                );
                                let callback_arg_0_w1_source = &(callback_value_0);
                                let callback_arg_0_w3 = <[perftest_flat::LabelledPayload]>::len(
                                    ::core::convert::AsRef::<
                                        [perftest_flat::LabelledPayload],
                                    >::as_ref(callback_arg_0_w1_source),
                                );
                                let callback_arg_0_w1 = callback_arg_0_w0_writer
                                    .rows(
                                        callback_arg_0_w3,
                                        ::core::mem::size_of::<__PbBulk_i64_i32_6d8fe0e27c2ccf61>(),
                                        ::core::mem::align_of::<__PbBulk_i64_i32_6d8fe0e27c2ccf61>(),
                                    )?;
                                for (callback_arg_0_w4, callback_arg_0_w2) in ::core::iter::Iterator::enumerate(
                                    <[perftest_flat::LabelledPayload]>::iter(
                                        ::core::convert::AsRef::<
                                            [perftest_flat::LabelledPayload],
                                        >::as_ref(callback_arg_0_w1_source),
                                    ),
                                ) {
                                    let callback_arg_0_w5_record = &(callback_arg_0_w2);
                                    let callback_arg_0_w5_f0: &i64 = &callback_arg_0_w5_record
                                        .id;
                                    let callback_arg_0_w5_f0 = *callback_arg_0_w5_f0;
                                    let callback_arg_0_w5_f1: &i32 = &callback_arg_0_w5_record
                                        .seq;
                                    let callback_arg_0_w5_f1 = *callback_arg_0_w5_f1;
                                    let callback_arg_0_w5_f2: &f64 = &callback_arg_0_w5_record
                                        .value;
                                    let callback_arg_0_w5_f2 = *callback_arg_0_w5_f2;
                                    let callback_arg_0_w5_f3: &bool = &callback_arg_0_w5_record
                                        .flag;
                                    let callback_arg_0_w5_f3 = u8::from(*callback_arg_0_w5_f3);
                                    let (
                                        callback_arg_0_w5_f4_present,
                                        (callback_arg_0_w5_f4_present_value0,),
                                        callback_arg_0_w5_f4_present_commit,
                                    ) = if let Some(callback_arg_0_w5_f4_payload) = (&callback_arg_0_w5_record
                                        .label)
                                        .as_ref()
                                    {
                                        let callback_arg_0_w5_f4_some_source = ::core::ops::Deref::deref(
                                            callback_arg_0_w5_f4_payload,
                                        );
                                        let callback_arg_0_w5_f4_some = Some(
                                            callback_arg_0_w0_writer
                                                .append_buffer(callback_arg_0_w5_f4_some_source.as_bytes())?,
                                        );
                                        let callback_arg_0_w5_f4_present_values = (
                                            callback_arg_0_w5_f4_some,
                                        );
                                        (
                                            1i32,
                                            callback_arg_0_w5_f4_present_values,
                                            Some(move || {}),
                                        )
                                    } else {
                                        (0i32, (None,), None)
                                    };
                                    callback_arg_0_w0_writer
                                        .write(
                                            (callback_arg_0_w1.offset as usize
                                                + callback_arg_0_w4
                                                    * ::core::mem::size_of::<
                                                        __PbBulk_i64_i32_6d8fe0e27c2ccf61,
                                                    >())
                                                + ::core::mem::offset_of!(
                                                    __PbBulk_i64_i32_6d8fe0e27c2ccf61, v0
                                                ),
                                            callback_arg_0_w5_f0,
                                        )?;
                                    callback_arg_0_w0_writer
                                        .write(
                                            (callback_arg_0_w1.offset as usize
                                                + callback_arg_0_w4
                                                    * ::core::mem::size_of::<
                                                        __PbBulk_i64_i32_6d8fe0e27c2ccf61,
                                                    >())
                                                + ::core::mem::offset_of!(
                                                    __PbBulk_i64_i32_6d8fe0e27c2ccf61, v1
                                                ),
                                            callback_arg_0_w5_f1,
                                        )?;
                                    callback_arg_0_w0_writer
                                        .write(
                                            (callback_arg_0_w1.offset as usize
                                                + callback_arg_0_w4
                                                    * ::core::mem::size_of::<
                                                        __PbBulk_i64_i32_6d8fe0e27c2ccf61,
                                                    >())
                                                + ::core::mem::offset_of!(
                                                    __PbBulk_i64_i32_6d8fe0e27c2ccf61, v2
                                                ),
                                            callback_arg_0_w5_f2,
                                        )?;
                                    callback_arg_0_w0_writer
                                        .write(
                                            (callback_arg_0_w1.offset as usize
                                                + callback_arg_0_w4
                                                    * ::core::mem::size_of::<
                                                        __PbBulk_i64_i32_6d8fe0e27c2ccf61,
                                                    >())
                                                + ::core::mem::offset_of!(
                                                    __PbBulk_i64_i32_6d8fe0e27c2ccf61, v3
                                                ),
                                            callback_arg_0_w5_f3,
                                        )?;
                                    callback_arg_0_w0_writer
                                        .write(
                                            (callback_arg_0_w1.offset as usize
                                                + callback_arg_0_w4
                                                    * ::core::mem::size_of::<
                                                        __PbBulk_i64_i32_6d8fe0e27c2ccf61,
                                                    >())
                                                + ::core::mem::offset_of!(
                                                    __PbBulk_i64_i32_6d8fe0e27c2ccf61, v4
                                                ),
                                            callback_arg_0_w5_f4_present,
                                        )?;
                                    if (callback_arg_0_w5_f4_present) == 1 {
                                        callback_arg_0_w0_writer
                                            .range(
                                                (callback_arg_0_w1.offset as usize
                                                    + callback_arg_0_w4
                                                        * ::core::mem::size_of::<
                                                            __PbBulk_i64_i32_6d8fe0e27c2ccf61,
                                                        >())
                                                    + ::core::mem::offset_of!(
                                                        __PbBulk_i64_i32_6d8fe0e27c2ccf61, v5
                                                    ),
                                                callback_arg_0_w5_f4_present_value0,
                                            )?;
                                    }
                                    #[allow(
                                        clippy::redundant_closure_call,
                                        clippy::let_unit_value,
                                        clippy::unused_unit
                                    )]
                                    let _: () = (|| -> () {
                                        if let Some(callback_arg_0_w5_f4_present_action) = callback_arg_0_w5_f4_present_commit {
                                            callback_arg_0_w5_f4_present_action();
                                        }
                                    })();
                                }
                                let callback_arg_0_w1 = Some(callback_arg_0_w1);
                                callback_arg_0_w0_writer
                                    .range(
                                        ::core::mem::offset_of!(
                                            __PbBulk_Range_5368cecd8a9ce035, v0
                                        ),
                                        callback_arg_0_w1,
                                    )?;
                                let callback_arg_0_w0 = ::prebindgen_jni_runtime::jni::objects::JObject::from(
                                    callback_environment
                                        .byte_array_from_slice(callback_arg_0_w0_writer.bytes())
                                        .map_err(|e| e.to_string())?,
                                );
                                let callback_java_0_0 = callback_arg_0_w0;
                                let arguments = [
                                    ::prebindgen_jni_runtime::jni::sys::jvalue {
                                        l: callback_java_0_0.as_raw(),
                                    },
                                ];
                                {
                                    callback_arg_0_w0_writer.commit();
                                }
                                unsafe {
                                    p0_callback_retained
                                        .invoke(callback_environment, &arguments)
                                }
                            }
                        },
                    );
            };
            let __prebindgen_argument_0 = p0_callback_value;
            let source_value = perftest_flat::labelled_payload_vec_handler_new(
                __prebindgen_argument_0,
            );
            let mut ret_w0 = Box::new(::prebindgen_jni_runtime::Allocation {
                value: source_value,
            });
            let __pb_direct_result = unsafe {
                (::prebindgen_jni_runtime::jni::sys::jvalue {
                    j: ((&mut *ret_w0)
                        as *mut ::prebindgen_jni_runtime::Allocation<
                            perftest_flat::LabelledPayloadVecHandler,
                        >) as i64,
                })
                    .j
            };
            let _: () = {
                let _ = Box::into_raw(ret_w0).expose_provenance();
                direct_output = __pb_direct_result;
                success_transferred = true;
            };
            Ok(__pb_direct_result)
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
            direct_output
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1labelled_1storage_1callback_1vec_10dea659162c6fb9c<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_w1: i64,
    p1_w1: i64,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1
                as *mut ::prebindgen_jni_runtime::Allocation<
                    perftest_flat::LabelledStorage,
                >;
            ::prebindgen_runtime::validate_pointer(p0_w1_pointer)?;
            let p0_w0: &perftest_flat::LabelledStorage = unsafe {
                &(*p0_w1_pointer).value
            };
            let __prebindgen_argument_0 = p0_w0;
            let p1_w1_pointer = p1_w1
                as *mut ::prebindgen_jni_runtime::Allocation<
                    perftest_flat::LabelledPayloadVecHandler,
                >;
            ::prebindgen_runtime::validate_pointer(p1_w1_pointer)?;
            let p1_w0: &perftest_flat::LabelledPayloadVecHandler = unsafe {
                &(*p1_w1_pointer).value
            };
            let __prebindgen_argument_1 = p1_w0;
            let source_value = perftest_flat::labelled_storage_callback_vec(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let _: () = {
                success_transferred = true;
            };
            Ok(())
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1storage_1new_1a15b46920214a065<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) -> i64 {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let mut direct_output: i64 = Default::default();
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let source_value = perftest_flat::storage_new();
            let mut ret_w0 = Box::new(::prebindgen_jni_runtime::Allocation {
                value: source_value,
            });
            let __pb_direct_result = unsafe {
                (::prebindgen_jni_runtime::jni::sys::jvalue {
                    j: ((&mut *ret_w0)
                        as *mut ::prebindgen_jni_runtime::Allocation<
                            perftest_flat::Storage,
                        >) as i64,
                })
                    .j
            };
            let _: () = {
                let _ = Box::into_raw(ret_w0).expose_provenance();
                direct_output = __pb_direct_result;
                success_transferred = true;
            };
            Ok(__pb_direct_result)
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
            direct_output
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1storage_1get_1b38090762950a015<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_w1: i64,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1
                as *mut ::prebindgen_jni_runtime::Allocation<perftest_flat::Storage>;
            ::prebindgen_runtime::validate_pointer(p0_w1_pointer)?;
            let p0_w0: &perftest_flat::Storage = unsafe { &(*p0_w1_pointer).value };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = perftest_flat::storage_get(__prebindgen_argument_0);
            let (
                ret_w0,
                (ret_w0_value0, ret_w0_value1, ret_w0_value2, ret_w0_value3),
                ret_w0_commit,
            ) = if let Some(ret_w1) = source_value {
                let ret_w2 = perftest_flat::payload_to_struct(&ret_w1);
                let ret_w3 = &(ret_w2);
                let ret_w4: &i64 = &ret_w3.id;
                let ret_w4 = *ret_w4;
                let ret_w5: &i32 = &ret_w3.seq;
                let ret_w5 = *ret_w5;
                let ret_w6: &f64 = &ret_w3.value;
                let ret_w6 = *ret_w6;
                let ret_w7: &bool = &ret_w3.flag;
                let ret_w7 = u8::from(*ret_w7);
                let ret_w0_values = (ret_w4, ret_w5, ret_w6, ret_w7);
                (1i32, ret_w0_values, Some(move || {}))
            } else {
                (0i32, (0, 0, 0.0, 0), None)
            };
            static __PB_RETURN_METHOD_0: ::prebindgen_jni_runtime::ReturnCallback = ::prebindgen_jni_runtime::ReturnCallback::new();
            unsafe {
                __PB_RETURN_METHOD_0
                    .invoke(
                        &mut jni_environment,
                        &__pb_return,
                        "success0",
                        "(IJIDZ)V",
                        &[
                            ::prebindgen_jni_runtime::jni::sys::jvalue {
                                i: ret_w0,
                            },
                            ::prebindgen_jni_runtime::jni::sys::jvalue {
                                j: ret_w0_value0,
                            },
                            ::prebindgen_jni_runtime::jni::sys::jvalue {
                                i: ret_w0_value1,
                            },
                            ::prebindgen_jni_runtime::jni::sys::jvalue {
                                d: ret_w0_value2,
                            },
                            ::prebindgen_jni_runtime::jni::sys::jvalue {
                                z: ret_w0_value3,
                            },
                        ],
                    )
            }?;
            let _: () = {
                if let Some(ret_w0_action) = ret_w0_commit {
                    ret_w0_action();
                }
                success_transferred = true;
            };
            Ok(())
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1payload_1handler_1new_18f0187f8ce08f8e1<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_callback: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) -> i64 {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let mut direct_output: i64 = Default::default();
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_callback_retained = ::prebindgen_jni_runtime::Callback::new_named(
                &mut jni_environment,
                &p0_callback,
                "(JIDZ)V",
                "io.prebindgen.perftest.PayloadCallback",
            )?;
            #[allow(unused_mut, clippy::collapsible_if)]
            let p0_callback_value = move |callback_source_0: &perftest_flat::Payload| {
                p0_callback_retained
                    .with_primitive_args(|callback_environment| {
                        let mut callback_environment = callback_environment;
                        let callback_value_0 = callback_source_0;
                        {
                            let callback_arg_0_w0 = perftest_flat::payload_to_struct(
                                callback_value_0,
                            );
                            let callback_arg_0_w1 = &(callback_arg_0_w0);
                            let callback_arg_0_w2: &i64 = &callback_arg_0_w1.id;
                            let callback_arg_0_w2 = *callback_arg_0_w2;
                            let callback_arg_0_w3: &i32 = &callback_arg_0_w1.seq;
                            let callback_arg_0_w3 = *callback_arg_0_w3;
                            let callback_arg_0_w4: &f64 = &callback_arg_0_w1.value;
                            let callback_arg_0_w4 = *callback_arg_0_w4;
                            let callback_arg_0_w5: &bool = &callback_arg_0_w1.flag;
                            let callback_arg_0_w5 = u8::from(*callback_arg_0_w5);
                            let arguments = [
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    j: callback_arg_0_w2,
                                },
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    i: callback_arg_0_w3,
                                },
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    d: callback_arg_0_w4,
                                },
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    z: callback_arg_0_w5,
                                },
                            ];
                            {}
                            unsafe {
                                p0_callback_retained
                                    .invoke(callback_environment, &arguments)
                            }
                        }
                    });
            };
            let __prebindgen_argument_0 = p0_callback_value;
            let source_value = perftest_flat::payload_handler_new(
                __prebindgen_argument_0,
            );
            let mut ret_w0 = Box::new(::prebindgen_jni_runtime::Allocation {
                value: source_value,
            });
            let __pb_direct_result = unsafe {
                (::prebindgen_jni_runtime::jni::sys::jvalue {
                    j: ((&mut *ret_w0)
                        as *mut ::prebindgen_jni_runtime::Allocation<
                            perftest_flat::PayloadHandler,
                        >) as i64,
                })
                    .j
            };
            let _: () = {
                let _ = Box::into_raw(ret_w0).expose_provenance();
                direct_output = __pb_direct_result;
                success_transferred = true;
            };
            Ok(__pb_direct_result)
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
            direct_output
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1storage_1callback_143051aaafb4e1514<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_w1: i64,
    p1_w1: i64,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1
                as *mut ::prebindgen_jni_runtime::Allocation<perftest_flat::Storage>;
            ::prebindgen_runtime::validate_pointer(p0_w1_pointer)?;
            let p0_w0: &perftest_flat::Storage = unsafe { &(*p0_w1_pointer).value };
            let __prebindgen_argument_0 = p0_w0;
            let p1_w1_pointer = p1_w1
                as *mut ::prebindgen_jni_runtime::Allocation<
                    perftest_flat::PayloadHandler,
                >;
            ::prebindgen_runtime::validate_pointer(p1_w1_pointer)?;
            let p1_w0: &perftest_flat::PayloadHandler = unsafe {
                &(*p1_w1_pointer).value
            };
            let __prebindgen_argument_1 = p1_w0;
            let source_value = perftest_flat::storage_callback(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let _: () = {
                success_transferred = true;
            };
            Ok(())
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1payload_1vec_1handler_1new_1f56caadbd369b5e0<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_callback: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) -> i64 {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let mut direct_output: i64 = Default::default();
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_callback_retained = ::prebindgen_jni_runtime::Callback::new_named(
                &mut jni_environment,
                &p0_callback,
                "([B)V",
                "io.prebindgen.perftest.PayloadListCallback",
            )?;
            #[allow(unused_mut, clippy::collapsible_if)]
            let p0_callback_value = move |callback_source_0: &[perftest_flat::Payload]| {
                p0_callback_retained
                    .with_env(
                        17i32,
                        |callback_environment| {
                            let mut callback_environment = callback_environment;
                            let callback_value_0 = callback_source_0;
                            {
                                let mut callback_arg_0_w0_writer = ::prebindgen_jni_runtime::bulk::Writer::new(
                                    ::core::mem::size_of::<__PbBulk_Range_112cc4c6f3f785e3>(),
                                );
                                let callback_arg_0_w1_source = &(callback_value_0);
                                let callback_arg_0_w3 = <[perftest_flat::Payload]>::len(
                                    ::core::convert::AsRef::<
                                        [perftest_flat::Payload],
                                    >::as_ref(callback_arg_0_w1_source),
                                );
                                let callback_arg_0_w1 = callback_arg_0_w0_writer
                                    .rows(
                                        callback_arg_0_w3,
                                        ::core::mem::size_of::<__PbBulk_i64_i32_7bf5c71332a16abd>(),
                                        ::core::mem::align_of::<__PbBulk_i64_i32_7bf5c71332a16abd>(),
                                    )?;
                                for (callback_arg_0_w4, callback_arg_0_w2) in ::core::iter::Iterator::enumerate(
                                    <[perftest_flat::Payload]>::iter(
                                        ::core::convert::AsRef::<
                                            [perftest_flat::Payload],
                                        >::as_ref(callback_arg_0_w1_source),
                                    ),
                                ) {
                                    let callback_arg_0_w5_record = &(callback_arg_0_w2);
                                    let callback_arg_0_w5_f0: &i64 = &callback_arg_0_w5_record
                                        .id;
                                    let callback_arg_0_w5_f0 = *callback_arg_0_w5_f0;
                                    let callback_arg_0_w5_f1: &i32 = &callback_arg_0_w5_record
                                        .seq;
                                    let callback_arg_0_w5_f1 = *callback_arg_0_w5_f1;
                                    let callback_arg_0_w5_f2: &f64 = &callback_arg_0_w5_record
                                        .value;
                                    let callback_arg_0_w5_f2 = *callback_arg_0_w5_f2;
                                    let callback_arg_0_w5_f3: &bool = &callback_arg_0_w5_record
                                        .flag;
                                    let callback_arg_0_w5_f3 = u8::from(*callback_arg_0_w5_f3);
                                    callback_arg_0_w0_writer
                                        .write(
                                            (callback_arg_0_w1.offset as usize
                                                + callback_arg_0_w4
                                                    * ::core::mem::size_of::<
                                                        __PbBulk_i64_i32_7bf5c71332a16abd,
                                                    >())
                                                + ::core::mem::offset_of!(
                                                    __PbBulk_i64_i32_7bf5c71332a16abd, v0
                                                ),
                                            callback_arg_0_w5_f0,
                                        )?;
                                    callback_arg_0_w0_writer
                                        .write(
                                            (callback_arg_0_w1.offset as usize
                                                + callback_arg_0_w4
                                                    * ::core::mem::size_of::<
                                                        __PbBulk_i64_i32_7bf5c71332a16abd,
                                                    >())
                                                + ::core::mem::offset_of!(
                                                    __PbBulk_i64_i32_7bf5c71332a16abd, v1
                                                ),
                                            callback_arg_0_w5_f1,
                                        )?;
                                    callback_arg_0_w0_writer
                                        .write(
                                            (callback_arg_0_w1.offset as usize
                                                + callback_arg_0_w4
                                                    * ::core::mem::size_of::<
                                                        __PbBulk_i64_i32_7bf5c71332a16abd,
                                                    >())
                                                + ::core::mem::offset_of!(
                                                    __PbBulk_i64_i32_7bf5c71332a16abd, v2
                                                ),
                                            callback_arg_0_w5_f2,
                                        )?;
                                    callback_arg_0_w0_writer
                                        .write(
                                            (callback_arg_0_w1.offset as usize
                                                + callback_arg_0_w4
                                                    * ::core::mem::size_of::<
                                                        __PbBulk_i64_i32_7bf5c71332a16abd,
                                                    >())
                                                + ::core::mem::offset_of!(
                                                    __PbBulk_i64_i32_7bf5c71332a16abd, v3
                                                ),
                                            callback_arg_0_w5_f3,
                                        )?;
                                    #[allow(
                                        clippy::redundant_closure_call,
                                        clippy::let_unit_value,
                                        clippy::unused_unit
                                    )]
                                    let _: () = (|| -> () {})();
                                }
                                let callback_arg_0_w1 = Some(callback_arg_0_w1);
                                callback_arg_0_w0_writer
                                    .range(
                                        ::core::mem::offset_of!(
                                            __PbBulk_Range_112cc4c6f3f785e3, v0
                                        ),
                                        callback_arg_0_w1,
                                    )?;
                                let callback_arg_0_w0 = ::prebindgen_jni_runtime::jni::objects::JObject::from(
                                    callback_environment
                                        .byte_array_from_slice(callback_arg_0_w0_writer.bytes())
                                        .map_err(|e| e.to_string())?,
                                );
                                let callback_java_0_0 = callback_arg_0_w0;
                                let arguments = [
                                    ::prebindgen_jni_runtime::jni::sys::jvalue {
                                        l: callback_java_0_0.as_raw(),
                                    },
                                ];
                                {
                                    callback_arg_0_w0_writer.commit();
                                }
                                unsafe {
                                    p0_callback_retained
                                        .invoke(callback_environment, &arguments)
                                }
                            }
                        },
                    );
            };
            let __prebindgen_argument_0 = p0_callback_value;
            let source_value = perftest_flat::payload_vec_handler_new(
                __prebindgen_argument_0,
            );
            let mut ret_w0 = Box::new(::prebindgen_jni_runtime::Allocation {
                value: source_value,
            });
            let __pb_direct_result = unsafe {
                (::prebindgen_jni_runtime::jni::sys::jvalue {
                    j: ((&mut *ret_w0)
                        as *mut ::prebindgen_jni_runtime::Allocation<
                            perftest_flat::PayloadVecHandler,
                        >) as i64,
                })
                    .j
            };
            let _: () = {
                let _ = Box::into_raw(ret_w0).expose_provenance();
                direct_output = __pb_direct_result;
                success_transferred = true;
            };
            Ok(__pb_direct_result)
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
            direct_output
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1storage_1callback_1vec_1e53133937e7b5b7f<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_w1: i64,
    p1_w1: i64,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1
                as *mut ::prebindgen_jni_runtime::Allocation<perftest_flat::Storage>;
            ::prebindgen_runtime::validate_pointer(p0_w1_pointer)?;
            let p0_w0: &perftest_flat::Storage = unsafe { &(*p0_w1_pointer).value };
            let __prebindgen_argument_0 = p0_w0;
            let p1_w1_pointer = p1_w1
                as *mut ::prebindgen_jni_runtime::Allocation<
                    perftest_flat::PayloadVecHandler,
                >;
            ::prebindgen_runtime::validate_pointer(p1_w1_pointer)?;
            let p1_w0: &perftest_flat::PayloadVecHandler = unsafe {
                &(*p1_w1_pointer).value
            };
            let __prebindgen_argument_1 = p1_w0;
            let source_value = perftest_flat::storage_callback_vec(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let _: () = {
                success_transferred = true;
            };
            Ok(())
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1storage_1put_1by_1take_1b2b6012205db749f<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_w1: i64,
    p1_w1_f0: i64,
    p1_w1_f1: i32,
    p1_w1_f2: f64,
    p1_w1_f3: u8,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1
                as *mut ::prebindgen_jni_runtime::Allocation<perftest_flat::Storage>;
            ::prebindgen_runtime::validate_pointer(p0_w1_pointer)?;
            let p0_w0: &mut perftest_flat::Storage = unsafe {
                &mut (*p0_w1_pointer).value
            };
            let __prebindgen_argument_0 = p0_w0;
            let p1_w0_f0: i64 = ::core::convert::Into::into(p1_w1_f0);
            let p1_w0_field_0 = p1_w0_f0;
            let p1_w0_f1: i32 = ::core::convert::Into::into(p1_w1_f1);
            let p1_w0_field_1 = p1_w0_f1;
            let p1_w0_f2: f64 = ::core::convert::Into::into(p1_w1_f2);
            let p1_w0_field_2 = p1_w0_f2;
            let p1_w0_f3: bool = ::core::convert::Into::into(p1_w1_f3 != 0);
            let p1_w0_field_3 = p1_w0_f3;
            let p1_w0: perftest_flat::Payload = perftest_flat::Payload {
                id: p1_w0_field_0,
                seq: p1_w0_field_1,
                value: p1_w0_field_2,
                flag: p1_w0_field_3,
            };
            let __prebindgen_argument_1 = p1_w0;
            let source_value = perftest_flat::storage_put_by_take(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let _: () = {
                success_transferred = true;
            };
            Ok(())
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1storage_1put_1by_1read_1715ed235aa18b099<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_w1: i64,
    p1_w2_f0: i64,
    p1_w2_f1: i32,
    p1_w2_f2: f64,
    p1_w2_f3: u8,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1
                as *mut ::prebindgen_jni_runtime::Allocation<perftest_flat::Storage>;
            ::prebindgen_runtime::validate_pointer(p0_w1_pointer)?;
            let p0_w0: &mut perftest_flat::Storage = unsafe {
                &mut (*p0_w1_pointer).value
            };
            let __prebindgen_argument_0 = p0_w0;
            #[allow(unused_mut, unused_assignments)]
            let mut p1_w3: Option<perftest_flat::Payload> = None;
            {
                let p1_w1_f0: i64 = ::core::convert::Into::into(p1_w2_f0);
                let p1_w1_field_0 = p1_w1_f0;
                let p1_w1_f1: i32 = ::core::convert::Into::into(p1_w2_f1);
                let p1_w1_field_1 = p1_w1_f1;
                let p1_w1_f2: f64 = ::core::convert::Into::into(p1_w2_f2);
                let p1_w1_field_2 = p1_w1_f2;
                let p1_w1_f3: bool = ::core::convert::Into::into(p1_w2_f3 != 0);
                let p1_w1_field_3 = p1_w1_f3;
                let p1_w1: perftest_flat::Payload = perftest_flat::Payload {
                    id: p1_w1_field_0,
                    seq: p1_w1_field_1,
                    value: p1_w1_field_2,
                    flag: p1_w1_field_3,
                };
                let p1_w3_owned = p1_w1;
                p1_w3 = Some(p1_w3_owned);
            };
            let __prebindgen_argument_1 = p1_w3.as_ref().expect("active temporary");
            let source_value = perftest_flat::storage_put_by_read(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let _: () = {
                success_transferred = true;
            };
            Ok(())
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1storage_1put_1slice_12321b992f47ae6b3<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_w1: i64,
    p1_w1: ::prebindgen_jni_runtime::jni::objects::JByteArray<'local>,
    p1_w1_length: i32,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1
                as *mut ::prebindgen_jni_runtime::Allocation<perftest_flat::Storage>;
            ::prebindgen_runtime::validate_pointer(p0_w1_pointer)?;
            let p0_w0: &mut perftest_flat::Storage = unsafe {
                &mut (*p0_w1_pointer).value
            };
            let __prebindgen_argument_0 = p0_w0;
            let mut p1_w1_frame = ::prebindgen_jni_runtime::bulk::InputFrame::default();
            #[allow(clippy::needless_late_init)]
            let p1_w1_bytes;
            let mut p1_w2_buffer = ::prebindgen_runtime::InputBuffer::default();
            let mut p1_w2_spill = Vec::new();
            #[allow(clippy::needless_late_init)]
            let p1_w2;
            #[allow(clippy::redundant_closure_call)]
            let bulk_value = (::prebindgen_jni_runtime::bulk::InputFrame::read)(
                &mut p1_w1_frame,
                &mut jni_environment,
                &p1_w1,
                p1_w1_length,
            )?;
            p1_w1_bytes = bulk_value;
            let p1_w1_bytes = &p1_w1_bytes;
            let p1_w1_reader = &::prebindgen_jni_runtime::bulk::Reader::new(p1_w1_bytes);
            if p1_w1_bytes.len()
                < ::core::mem::size_of::<__PbBulk_Range_112cc4c6f3f785e3>()
            {
                return Err("truncated bulk root record".into());
            }
            let p1_w3 = if true {
                p1_w1_reader
                    .range(::core::mem::offset_of!(__PbBulk_Range_112cc4c6f3f785e3, v0))?
            } else {
                None
            };
            let (p1_w3_start, p1_w4) = p1_w1_reader
                .rows(
                    p1_w3,
                    ::core::mem::size_of::<__PbBulk_i64_i32_7bf5c71332a16abd>(),
                )?;
            let mut p1_w2_rows = p1_w2_buffer.rows(&mut p1_w2_spill, p1_w4);
            for p1_w5 in 0..p1_w4 {
                let p1_w3_fields = p1_w1_reader
                    .row(
                        p1_w3_start
                            + p1_w5
                                * ::core::mem::size_of::<
                                    __PbBulk_i64_i32_7bf5c71332a16abd,
                                >(),
                        ::core::mem::size_of::<__PbBulk_i64_i32_7bf5c71332a16abd>(),
                    )?;
                let p1_w7_f0 = p1_w3_fields
                    .read::<
                        i64,
                    >(::core::mem::offset_of!(__PbBulk_i64_i32_7bf5c71332a16abd, v0))?;
                let p1_w7_f1 = p1_w3_fields
                    .read::<
                        i32,
                    >(::core::mem::offset_of!(__PbBulk_i64_i32_7bf5c71332a16abd, v1))?;
                let p1_w7_f2 = p1_w3_fields
                    .read::<
                        f64,
                    >(::core::mem::offset_of!(__PbBulk_i64_i32_7bf5c71332a16abd, v2))?;
                let p1_w7_f3 = p1_w3_fields
                    .read::<
                        u8,
                    >(::core::mem::offset_of!(__PbBulk_i64_i32_7bf5c71332a16abd, v3))?;
                #[allow(clippy::redundant_closure_call)]
                let p1_w3_element_built = (|| -> ::core::result::Result<
                    perftest_flat::Payload,
                    String,
                > {
                    {
                        let p1_w6_f0: i64 = ::core::convert::Into::into(p1_w7_f0);
                        let p1_w6_field_0 = p1_w6_f0;
                        let p1_w6_f1: i32 = ::core::convert::Into::into(p1_w7_f1);
                        let p1_w6_field_1 = p1_w6_f1;
                        let p1_w6_f2: f64 = ::core::convert::Into::into(p1_w7_f2);
                        let p1_w6_field_2 = p1_w6_f2;
                        let p1_w6_f3: bool = ::core::convert::Into::into(
                            (p1_w7_f3) != 0,
                        );
                        let p1_w6_field_3 = p1_w6_f3;
                        let p1_w6: perftest_flat::Payload = perftest_flat::Payload {
                            id: p1_w6_field_0,
                            seq: p1_w6_field_1,
                            value: p1_w6_field_2,
                            flag: p1_w6_field_3,
                        };
                        let p1_w3_row_value = p1_w6;
                        Ok(p1_w3_row_value)
                    }
                })();
                p1_w2_rows.push(p1_w3_element_built?);
            }
            p1_w2 = p1_w2_rows;
            let __prebindgen_argument_1 = p1_w2.as_slice();
            let source_value = perftest_flat::storage_put_slice(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let _: () = {
                success_transferred = true;
            };
            Ok(())
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1storage_1get_1vec_141fb29ce4d0d84db<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_w1: i64,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) -> ::prebindgen_jni_runtime::jni::sys::jobject {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let mut direct_output: ::prebindgen_jni_runtime::jni::sys::jobject = std::ptr::null_mut();
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1
                as *mut ::prebindgen_jni_runtime::Allocation<perftest_flat::Storage>;
            ::prebindgen_runtime::validate_pointer(p0_w1_pointer)?;
            let p0_w0: &perftest_flat::Storage = unsafe { &(*p0_w1_pointer).value };
            let __prebindgen_argument_0 = p0_w0;
            let source_value = perftest_flat::storage_get_vec(__prebindgen_argument_0);
            let (_, (ret_w0_value0,), ret_w0_commit) = if let Some(ret_w1) = source_value {
                let mut ret_w2_writer = ::prebindgen_jni_runtime::bulk::Writer::new(
                    ::core::mem::size_of::<__PbBulk_Range_112cc4c6f3f785e3>(),
                );
                let ret_w3_source: ::std::vec::Vec<perftest_flat::Payload> = ret_w1;
                let ret_w5 = ::std::vec::Vec::len(&ret_w3_source);
                let ret_w3 = ret_w2_writer
                    .rows(
                        ret_w5,
                        ::core::mem::size_of::<__PbBulk_i64_i32_7bf5c71332a16abd>(),
                        ::core::mem::align_of::<__PbBulk_i64_i32_7bf5c71332a16abd>(),
                    )?;
                for (ret_w6, ret_w4) in ::core::iter::Iterator::enumerate(
                    ::core::iter::IntoIterator::into_iter(ret_w3_source),
                ) {
                    let ret_w7_record = ret_w4;
                    let ret_w7_f0 = ret_w7_record.id;
                    let ret_w7_f1 = ret_w7_record.seq;
                    let ret_w7_f2 = ret_w7_record.value;
                    let ret_w7_f3 = u8::from(ret_w7_record.flag);
                    ret_w2_writer
                        .write(
                            (ret_w3.offset as usize
                                + ret_w6
                                    * ::core::mem::size_of::<
                                        __PbBulk_i64_i32_7bf5c71332a16abd,
                                    >())
                                + ::core::mem::offset_of!(
                                    __PbBulk_i64_i32_7bf5c71332a16abd, v0
                                ),
                            ret_w7_f0,
                        )?;
                    ret_w2_writer
                        .write(
                            (ret_w3.offset as usize
                                + ret_w6
                                    * ::core::mem::size_of::<
                                        __PbBulk_i64_i32_7bf5c71332a16abd,
                                    >())
                                + ::core::mem::offset_of!(
                                    __PbBulk_i64_i32_7bf5c71332a16abd, v1
                                ),
                            ret_w7_f1,
                        )?;
                    ret_w2_writer
                        .write(
                            (ret_w3.offset as usize
                                + ret_w6
                                    * ::core::mem::size_of::<
                                        __PbBulk_i64_i32_7bf5c71332a16abd,
                                    >())
                                + ::core::mem::offset_of!(
                                    __PbBulk_i64_i32_7bf5c71332a16abd, v2
                                ),
                            ret_w7_f2,
                        )?;
                    ret_w2_writer
                        .write(
                            (ret_w3.offset as usize
                                + ret_w6
                                    * ::core::mem::size_of::<
                                        __PbBulk_i64_i32_7bf5c71332a16abd,
                                    >())
                                + ::core::mem::offset_of!(
                                    __PbBulk_i64_i32_7bf5c71332a16abd, v3
                                ),
                            ret_w7_f3,
                        )?;
                    #[allow(
                        clippy::redundant_closure_call,
                        clippy::let_unit_value,
                        clippy::unused_unit
                    )]
                    let _: () = (|| -> () {})();
                }
                let ret_w3 = Some(ret_w3);
                ret_w2_writer
                    .range(
                        ::core::mem::offset_of!(__PbBulk_Range_112cc4c6f3f785e3, v0),
                        ret_w3,
                    )?;
                let ret_w2 = ::prebindgen_jni_runtime::jni::objects::JObject::from(
                    jni_environment
                        .byte_array_from_slice(ret_w2_writer.bytes())
                        .map_err(|e| e.to_string())?,
                );
                let ret_w0_values = (ret_w2,);
                (
                    1i32,
                    ret_w0_values,
                    Some(move || {
                        ret_w2_writer.commit();
                    }),
                )
            } else {
                (0i32, (::prebindgen_jni_runtime::jni::objects::JObject::null(),), None)
            };
            let __pb_direct_object = ret_w0_value0;
            let __pb_direct_result = unsafe {
                (::prebindgen_jni_runtime::jni::sys::jvalue {
                    l: __pb_direct_object.as_raw(),
                })
                    .l
            };
            let _: () = {
                if let Some(ret_w0_action) = ret_w0_commit {
                    ret_w0_action();
                }
                direct_output = __pb_direct_result;
                success_transferred = true;
            };
            Ok(__pb_direct_result)
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
            direct_output
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1payload_1new_14db541865be00283<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_w1: i64,
    p1_w1: i32,
    p2_w1: f64,
    p3_w1: u8,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w0: i64 = ::core::convert::Into::into(p0_w1);
            let __prebindgen_argument_0 = p0_w0;
            let p1_w0: i32 = ::core::convert::Into::into(p1_w1);
            let __prebindgen_argument_1 = p1_w0;
            let p2_w0: f64 = ::core::convert::Into::into(p2_w1);
            let __prebindgen_argument_2 = p2_w0;
            let p3_w0: bool = ::core::convert::Into::into(p3_w1 != 0);
            let __prebindgen_argument_3 = p3_w0;
            let source_value = perftest_flat::payload_new(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
                __prebindgen_argument_2,
                __prebindgen_argument_3,
            );
            let ret_w0 = perftest_flat::payload_to_struct(&source_value);
            let ret_w1 = &(ret_w0);
            let ret_w2: &i64 = &ret_w1.id;
            let ret_w2 = *ret_w2;
            let ret_w3: &i32 = &ret_w1.seq;
            let ret_w3 = *ret_w3;
            let ret_w4: &f64 = &ret_w1.value;
            let ret_w4 = *ret_w4;
            let ret_w5: &bool = &ret_w1.flag;
            let ret_w5 = u8::from(*ret_w5);
            static __PB_RETURN_METHOD_0: ::prebindgen_jni_runtime::ReturnCallback = ::prebindgen_jni_runtime::ReturnCallback::new();
            unsafe {
                __PB_RETURN_METHOD_0
                    .invoke(
                        &mut jni_environment,
                        &__pb_return,
                        "success0",
                        "(JIDZ)V",
                        &[
                            ::prebindgen_jni_runtime::jni::sys::jvalue {
                                j: ret_w2,
                            },
                            ::prebindgen_jni_runtime::jni::sys::jvalue {
                                i: ret_w3,
                            },
                            ::prebindgen_jni_runtime::jni::sys::jvalue {
                                d: ret_w4,
                            },
                            ::prebindgen_jni_runtime::jni::sys::jvalue {
                                z: ret_w5,
                            },
                        ],
                    )
            }?;
            let _: () = {
                success_transferred = true;
            };
            Ok(())
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1storage_1with_1payload_1b44f150bf309e573<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_w2: i64,
    p0_w4: i32,
    p0_w6: f64,
    p0_w8: u8,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) -> i64 {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let mut direct_output: i64 = Default::default();
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1: i64 = ::core::convert::Into::into(p0_w2);
            let p0_w0_argument_0 = p0_w1;
            let p0_w3: i32 = ::core::convert::Into::into(p0_w4);
            let p0_w0_argument_1 = p0_w3;
            let p0_w5: f64 = ::core::convert::Into::into(p0_w6);
            let p0_w0_argument_2 = p0_w5;
            let p0_w7: bool = ::core::convert::Into::into(p0_w8 != 0);
            let p0_w0_argument_3 = p0_w7;
            let p0_w0: perftest_flat::Payload = perftest_flat::payload_new(
                p0_w0_argument_0,
                p0_w0_argument_1,
                p0_w0_argument_2,
                p0_w0_argument_3,
            );
            let __prebindgen_argument_0 = p0_w0;
            let source_value = perftest_flat::storage_with_payload(
                __prebindgen_argument_0,
            );
            let mut ret_w0 = Box::new(::prebindgen_jni_runtime::Allocation {
                value: source_value,
            });
            let __pb_direct_result = unsafe {
                (::prebindgen_jni_runtime::jni::sys::jvalue {
                    j: ((&mut *ret_w0)
                        as *mut ::prebindgen_jni_runtime::Allocation<
                            perftest_flat::Storage,
                        >) as i64,
                })
                    .j
            };
            let _: () = {
                let _ = Box::into_raw(ret_w0).expose_provenance();
                direct_output = __pb_direct_result;
                success_transferred = true;
            };
            Ok(__pb_direct_result)
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
            direct_output
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1storage_1put_1opt_1179bf292b0cec6bb<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_w1: i64,
    p1_w1: i32,
    p1_w4: i64,
    p1_w6: i32,
    p1_w8: f64,
    p1_w10: u8,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) -> u8 {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let mut direct_output: u8 = Default::default();
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_w1_pointer = p0_w1
                as *mut ::prebindgen_jni_runtime::Allocation<perftest_flat::Storage>;
            ::prebindgen_runtime::validate_pointer(p0_w1_pointer)?;
            let p0_w0: &mut perftest_flat::Storage = unsafe {
                &mut (*p0_w1_pointer).value
            };
            let __prebindgen_argument_0 = p0_w0;
            if p1_w1 != 0 && p1_w1 != 1 {
                return Err("invalid option presence".into());
            }
            let p1_w0 = if p1_w1 == 1i32 {
                {
                    let p1_w3: i64 = ::core::convert::Into::into(p1_w4);
                    let p1_w2_argument_0 = p1_w3;
                    let p1_w5: i32 = ::core::convert::Into::into(p1_w6);
                    let p1_w2_argument_1 = p1_w5;
                    let p1_w7: f64 = ::core::convert::Into::into(p1_w8);
                    let p1_w2_argument_2 = p1_w7;
                    let p1_w9: bool = ::core::convert::Into::into(p1_w10 != 0);
                    let p1_w2_argument_3 = p1_w9;
                    let p1_w2: perftest_flat::Payload = perftest_flat::payload_new(
                        p1_w2_argument_0,
                        p1_w2_argument_1,
                        p1_w2_argument_2,
                        p1_w2_argument_3,
                    );
                    let p1_w0_payload = p1_w2;
                    Some(p1_w0_payload)
                }
            } else {
                None
            };
            let __prebindgen_argument_1 = p1_w0;
            let source_value = perftest_flat::storage_put_opt(
                __prebindgen_argument_0,
                __prebindgen_argument_1,
            );
            let ret_w0 = u8::from(source_value);
            let __pb_direct_result = unsafe {
                (::prebindgen_jni_runtime::jni::sys::jvalue {
                    z: ret_w0,
                })
                    .z
            };
            let _: () = {
                direct_output = __pb_direct_result;
                success_transferred = true;
            };
            Ok(__pb_direct_result)
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
            direct_output
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1encoding_1factory_1calls_16c220d6089e26a75<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) -> i32 {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let mut direct_output: i32 = Default::default();
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let source_value = perftest_flat::encoding_factory_calls();
            let ret_w0 = source_value;
            let __pb_direct_result = unsafe {
                (::prebindgen_jni_runtime::jni::sys::jvalue {
                    i: ret_w0,
                })
                    .i
            };
            let _: () = {
                direct_output = __pb_direct_result;
                success_transferred = true;
            };
            Ok(__pb_direct_result)
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
            direct_output
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1_1_1pb_1constant_1encoding_1demo_1bytes_180d67db036acbda9_1d00d4b640d9f5ca1<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) -> ::prebindgen_jni_runtime::jni::sys::jobject {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let mut direct_output: ::prebindgen_jni_runtime::jni::sys::jobject = std::ptr::null_mut();
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let source_value = __pb_constant_encoding_demo_bytes_80d67db036acbda9();
            let ret_w0: ::prebindgen_jni_runtime::jni::objects::JObject<'_> = {
                let ret_w0 = source_value;
                ::prebindgen_jni_runtime::text_object(
                    &mut jni_environment,
                    ::core::convert::AsRef::<str>::as_ref(&ret_w0),
                )?
            };
            let __pb_direct_object = ret_w0;
            let __pb_direct_result = unsafe {
                (::prebindgen_jni_runtime::jni::sys::jvalue {
                    l: __pb_direct_object.as_raw(),
                })
                    .l
            };
            let _: () = {
                direct_output = __pb_direct_result;
                success_transferred = true;
            };
            Ok(__pb_direct_result)
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
            direct_output
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1_1_1pb_1constant_1encoding_1demo_1bytes_1id_1d6c26eca5a38cd5e_16b781cef6bb72298<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) -> i32 {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let mut direct_output: i32 = Default::default();
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let source_value = __pb_constant_encoding_demo_bytes_id_d6c26eca5a38cd5e();
            let ret_w0 = (source_value) as i32;
            let __pb_direct_result = unsafe {
                (::prebindgen_jni_runtime::jni::sys::jvalue {
                    i: ret_w0,
                })
                    .i
            };
            let _: () = {
                direct_output = __pb_direct_result;
                success_transferred = true;
            };
            Ok(__pb_direct_result)
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
            direct_output
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1_1_1pb_1constant_1encoding_1demo_1text_19d3247ca37aea480_1d3f498e9c76d838d<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) -> ::prebindgen_jni_runtime::jni::sys::jobject {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let mut direct_output: ::prebindgen_jni_runtime::jni::sys::jobject = std::ptr::null_mut();
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let source_value = __pb_constant_encoding_demo_text_9d3247ca37aea480();
            let ret_w0: ::prebindgen_jni_runtime::jni::objects::JObject<'_> = {
                let ret_w0 = source_value;
                ::prebindgen_jni_runtime::text_object(
                    &mut jni_environment,
                    ::core::convert::AsRef::<str>::as_ref(&ret_w0),
                )?
            };
            let __pb_direct_object = ret_w0;
            let __pb_direct_result = unsafe {
                (::prebindgen_jni_runtime::jni::sys::jvalue {
                    l: __pb_direct_object.as_raw(),
                })
                    .l
            };
            let _: () = {
                direct_output = __pb_direct_result;
                success_transferred = true;
            };
            Ok(__pb_direct_result)
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
            direct_output
        }
    }
}
#[allow(
    clippy::let_and_return,
    clippy::needless_borrow,
    clippy::borrow_deref_ref,
    clippy::let_unit_value,
    clippy::unnecessary_cast,
    clippy::useless_conversion
)]
/**# Safety
The caller must uphold the generated wrapper's locking, preparation and ownership protocol, with live pointers of the declared types. Complete Kotlin handle preflight before this entry point; native decoding does not check input aliases.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_call_1_1_1pb_1constant_1encoding_1demo_1text_1id_134f7dae9b7e0a10d_135f3849f8a6378fb<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) -> i32 {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let mut direct_output: i32 = Default::default();
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let source_value = __pb_constant_encoding_demo_text_id_34f7dae9b7e0a10d();
            let ret_w0 = (source_value) as i32;
            let __pb_direct_result = unsafe {
                (::prebindgen_jni_runtime::jni::sys::jvalue {
                    i: ret_w0,
                })
                    .i
            };
            let _: () = {
                direct_output = __pb_direct_result;
                success_transferred = true;
            };
            Ok(__pb_direct_result)
        }
    });
    match outcome {
        Ok(result) => result,
        Err(e) => {
            if domain_output.is_none() {
                unsafe {
                    ::prebindgen_jni_runtime::report_binding_error(
                        &mut jni_environment,
                        &__pb_return,
                        e,
                        success_transferred,
                    )
                }
            }
            direct_output
        }
    }
}
fn __pb_constant_encoding_demo_bytes_80d67db036acbda9() -> String {
    {
        #[allow(unused_imports)]
        use perftest_flat::*;
        encoding_to_string(encoding_const_demo_bytes())
    }
}
fn __pb_constant_encoding_demo_bytes_id_d6c26eca5a38cd5e() -> u16 {
    {
        #[allow(unused_imports)]
        use perftest_flat::*;
        encoding_get_id(encoding_const_demo_bytes())
    }
}
fn __pb_constant_encoding_demo_text_9d3247ca37aea480() -> String {
    {
        #[allow(unused_imports)]
        use perftest_flat::*;
        encoding_to_string(encoding_const_demo_text())
    }
}
fn __pb_constant_encoding_demo_text_id_34f7dae9b7e0a10d() -> u16 {
    {
        #[allow(unused_imports)]
        use perftest_flat::*;
        encoding_get_id(encoding_const_demo_text())
    }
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
const _: () = assert!(
    ::core::mem::size_of:: < perftest_flat::Payload > () != 0,
    "flat object `Payload` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < perftest_flat::PayloadHandler > () != 0,
    "flat object `PayloadHandler` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < perftest_flat::PayloadVecHandler > () != 0,
    "flat object `PayloadVecHandler` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < perftest_flat::Storage > () != 0,
    "flat object `Storage` must have nonzero size"
);
