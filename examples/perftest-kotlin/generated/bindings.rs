/**# Safety
Only generated Kotlin ownership release paths may call this entry point. The pointer must be a live allocation of the declared type with no outstanding native access; an opted-in Cleaner may release an unreachable wrapper without its monitor.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_drop_1PayloadHandler_18f188783a3c63cb5(
    mut env: ::prebindgen_jni_runtime::jni::JNIEnv<'_>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'_>,
    id: i64,
) {
    if let Err(e) = ::prebindgen_runtime::boundary(|| unsafe {
        ::prebindgen_jni_runtime::drop_pointer::<perftest_flat::PayloadHandler>(id)
    }) {
        ::prebindgen_jni_runtime::fail(&mut env, &e);
    }
}
/**# Safety
Only generated Kotlin ownership release paths may call this entry point. The pointer must be a live allocation of the declared type with no outstanding native access; an opted-in Cleaner may release an unreachable wrapper without its monitor.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_drop_1PayloadVecHandler_1f1e2cc74851fd7f9(
    mut env: ::prebindgen_jni_runtime::jni::JNIEnv<'_>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'_>,
    id: i64,
) {
    if let Err(e) = ::prebindgen_runtime::boundary(|| unsafe {
        ::prebindgen_jni_runtime::drop_pointer::<perftest_flat::PayloadVecHandler>(id)
    }) {
        ::prebindgen_jni_runtime::fail(&mut env, &e);
    }
}
/**# Safety
Only generated Kotlin ownership release paths may call this entry point. The pointer must be a live allocation of the declared type with no outstanding native access; an opted-in Cleaner may release an unreachable wrapper without its monitor.*/
#[no_mangle]
pub unsafe extern "system" fn Java_io_prebindgen_perftest_JNINative_drop_1Storage_19651261943550368(
    mut env: ::prebindgen_jni_runtime::jni::JNIEnv<'_>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'_>,
    id: i64,
) {
    if let Err(e) = ::prebindgen_runtime::boundary(|| unsafe {
        ::prebindgen_jni_runtime::drop_pointer::<perftest_flat::Storage>(id)
    }) {
        ::prebindgen_jni_runtime::fail(&mut env, &e);
    }
}
#[allow(non_camel_case_types, dead_code)]
#[repr(C)]
pub struct __PbBulk_Range_112cc4c6f3f785e3 {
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
#[no_mangle]
pub extern "system" fn Java_io_prebindgen_perftest_JNINative_bulkLayouts(
    mut env: ::prebindgen_jni_runtime::jni::JNIEnv,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass,
) -> ::prebindgen_jni_runtime::jni::sys::jlongArray {
    let result = (|| -> Result<_, String> {
        let mut data = vec![
            1i64, - 3531193483709708267i64, if cfg!(target_endian = "big") { 1 } else { 0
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
            if domain_output.is_none()
                && matches!(jni_environment.exception_check(), Ok(false))
            {
                let reported = ::prebindgen_runtime::boundary(|| {
                    let message = ::prebindgen_jni_runtime::text_object(
                        &mut jni_environment,
                        &e,
                    )?;
                    unsafe {
                        ::prebindgen_jni_runtime::invoke_error_callback(
                            &mut jni_environment,
                            &__pb_return,
                            "bindingError",
                            "(Ljava/lang/String;Z)V",
                            &[
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    l: message.as_raw(),
                                },
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    z: u8::from(success_transferred),
                                },
                            ],
                        )
                    }
                });
                if let Err(message) = reported {
                    ::prebindgen_jni_runtime::fail(&mut jni_environment, &message);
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
            if domain_output.is_none()
                && matches!(jni_environment.exception_check(), Ok(false))
            {
                let reported = ::prebindgen_runtime::boundary(|| {
                    let message = ::prebindgen_jni_runtime::text_object(
                        &mut jni_environment,
                        &e,
                    )?;
                    unsafe {
                        ::prebindgen_jni_runtime::invoke_error_callback(
                            &mut jni_environment,
                            &__pb_return,
                            "bindingError",
                            "(Ljava/lang/String;Z)V",
                            &[
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    l: message.as_raw(),
                                },
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    z: u8::from(success_transferred),
                                },
                            ],
                        )
                    }
                });
                if let Err(message) = reported {
                    ::prebindgen_jni_runtime::fail(&mut jni_environment, &message);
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
            if domain_output.is_none()
                && matches!(jni_environment.exception_check(), Ok(false))
            {
                let reported = ::prebindgen_runtime::boundary(|| {
                    let message = ::prebindgen_jni_runtime::text_object(
                        &mut jni_environment,
                        &e,
                    )?;
                    unsafe {
                        ::prebindgen_jni_runtime::invoke_error_callback(
                            &mut jni_environment,
                            &__pb_return,
                            "bindingError",
                            "(Ljava/lang/String;Z)V",
                            &[
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    l: message.as_raw(),
                                },
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    z: u8::from(success_transferred),
                                },
                            ],
                        )
                    }
                });
                if let Err(message) = reported {
                    ::prebindgen_jni_runtime::fail(&mut jni_environment, &message);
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
            if domain_output.is_none()
                && matches!(jni_environment.exception_check(), Ok(false))
            {
                let reported = ::prebindgen_runtime::boundary(|| {
                    let message = ::prebindgen_jni_runtime::text_object(
                        &mut jni_environment,
                        &e,
                    )?;
                    unsafe {
                        ::prebindgen_jni_runtime::invoke_error_callback(
                            &mut jni_environment,
                            &__pb_return,
                            "bindingError",
                            "(Ljava/lang/String;Z)V",
                            &[
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    l: message.as_raw(),
                                },
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    z: u8::from(success_transferred),
                                },
                            ],
                        )
                    }
                });
                if let Err(message) = reported {
                    ::prebindgen_jni_runtime::fail(&mut jni_environment, &message);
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
            if domain_output.is_none()
                && matches!(jni_environment.exception_check(), Ok(false))
            {
                let reported = ::prebindgen_runtime::boundary(|| {
                    let message = ::prebindgen_jni_runtime::text_object(
                        &mut jni_environment,
                        &e,
                    )?;
                    unsafe {
                        ::prebindgen_jni_runtime::invoke_error_callback(
                            &mut jni_environment,
                            &__pb_return,
                            "bindingError",
                            "(Ljava/lang/String;Z)V",
                            &[
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    l: message.as_raw(),
                                },
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    z: u8::from(success_transferred),
                                },
                            ],
                        )
                    }
                });
                if let Err(message) = reported {
                    ::prebindgen_jni_runtime::fail(&mut jni_environment, &message);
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
            if domain_output.is_none()
                && matches!(jni_environment.exception_check(), Ok(false))
            {
                let reported = ::prebindgen_runtime::boundary(|| {
                    let message = ::prebindgen_jni_runtime::text_object(
                        &mut jni_environment,
                        &e,
                    )?;
                    unsafe {
                        ::prebindgen_jni_runtime::invoke_error_callback(
                            &mut jni_environment,
                            &__pb_return,
                            "bindingError",
                            "(Ljava/lang/String;Z)V",
                            &[
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    l: message.as_raw(),
                                },
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    z: u8::from(success_transferred),
                                },
                            ],
                        )
                    }
                });
                if let Err(message) = reported {
                    ::prebindgen_jni_runtime::fail(&mut jni_environment, &message);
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
            if domain_output.is_none()
                && matches!(jni_environment.exception_check(), Ok(false))
            {
                let reported = ::prebindgen_runtime::boundary(|| {
                    let message = ::prebindgen_jni_runtime::text_object(
                        &mut jni_environment,
                        &e,
                    )?;
                    unsafe {
                        ::prebindgen_jni_runtime::invoke_error_callback(
                            &mut jni_environment,
                            &__pb_return,
                            "bindingError",
                            "(Ljava/lang/String;Z)V",
                            &[
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    l: message.as_raw(),
                                },
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    z: u8::from(success_transferred),
                                },
                            ],
                        )
                    }
                });
                if let Err(message) = reported {
                    ::prebindgen_jni_runtime::fail(&mut jni_environment, &message);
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
            if domain_output.is_none()
                && matches!(jni_environment.exception_check(), Ok(false))
            {
                let reported = ::prebindgen_runtime::boundary(|| {
                    let message = ::prebindgen_jni_runtime::text_object(
                        &mut jni_environment,
                        &e,
                    )?;
                    unsafe {
                        ::prebindgen_jni_runtime::invoke_error_callback(
                            &mut jni_environment,
                            &__pb_return,
                            "bindingError",
                            "(Ljava/lang/String;Z)V",
                            &[
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    l: message.as_raw(),
                                },
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    z: u8::from(success_transferred),
                                },
                            ],
                        )
                    }
                });
                if let Err(message) = reported {
                    ::prebindgen_jni_runtime::fail(&mut jni_environment, &message);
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
            #[allow(clippy::needless_late_init)]
            let p1_w1_bytes;
            let mut p1_w2: Vec<perftest_flat::Payload> = Vec::new();
            #[allow(clippy::redundant_closure_call)]
            let bulk_value = (::prebindgen_jni_runtime::bulk::input)(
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
            if true {
                let (p1_w3_start, p1_w4) = p1_w1_reader
                    .rows(
                        p1_w3,
                        ::core::mem::size_of::<__PbBulk_i64_i32_7bf5c71332a16abd>(),
                    )?;
                p1_w2.reserve_exact(p1_w4);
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
                        >(
                            ::core::mem::offset_of!(
                                __PbBulk_i64_i32_7bf5c71332a16abd, v0
                            ),
                        )?;
                    let p1_w7_f1 = p1_w3_fields
                        .read::<
                            i32,
                        >(
                            ::core::mem::offset_of!(
                                __PbBulk_i64_i32_7bf5c71332a16abd, v1
                            ),
                        )?;
                    let p1_w7_f2 = p1_w3_fields
                        .read::<
                            f64,
                        >(
                            ::core::mem::offset_of!(
                                __PbBulk_i64_i32_7bf5c71332a16abd, v2
                            ),
                        )?;
                    let p1_w7_f3 = p1_w3_fields
                        .read::<
                            u8,
                        >(
                            ::core::mem::offset_of!(
                                __PbBulk_i64_i32_7bf5c71332a16abd, v3
                            ),
                        )?;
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
                    let element = p1_w3_element_built?;
                    #[allow(clippy::zst_offset)]
                    unsafe {
                        let initialized = p1_w2.len();
                        p1_w2.as_mut_ptr().add(initialized).write(element);
                        p1_w2.set_len(initialized + 1);
                    }
                }
            }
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
            if domain_output.is_none()
                && matches!(jni_environment.exception_check(), Ok(false))
            {
                let reported = ::prebindgen_runtime::boundary(|| {
                    let message = ::prebindgen_jni_runtime::text_object(
                        &mut jni_environment,
                        &e,
                    )?;
                    unsafe {
                        ::prebindgen_jni_runtime::invoke_error_callback(
                            &mut jni_environment,
                            &__pb_return,
                            "bindingError",
                            "(Ljava/lang/String;Z)V",
                            &[
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    l: message.as_raw(),
                                },
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    z: u8::from(success_transferred),
                                },
                            ],
                        )
                    }
                });
                if let Err(message) = reported {
                    ::prebindgen_jni_runtime::fail(&mut jni_environment, &message);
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
            if domain_output.is_none()
                && matches!(jni_environment.exception_check(), Ok(false))
            {
                let reported = ::prebindgen_runtime::boundary(|| {
                    let message = ::prebindgen_jni_runtime::text_object(
                        &mut jni_environment,
                        &e,
                    )?;
                    unsafe {
                        ::prebindgen_jni_runtime::invoke_error_callback(
                            &mut jni_environment,
                            &__pb_return,
                            "bindingError",
                            "(Ljava/lang/String;Z)V",
                            &[
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    l: message.as_raw(),
                                },
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    z: u8::from(success_transferred),
                                },
                            ],
                        )
                    }
                });
                if let Err(message) = reported {
                    ::prebindgen_jni_runtime::fail(&mut jni_environment, &message);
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
            if domain_output.is_none()
                && matches!(jni_environment.exception_check(), Ok(false))
            {
                let reported = ::prebindgen_runtime::boundary(|| {
                    let message = ::prebindgen_jni_runtime::text_object(
                        &mut jni_environment,
                        &e,
                    )?;
                    unsafe {
                        ::prebindgen_jni_runtime::invoke_error_callback(
                            &mut jni_environment,
                            &__pb_return,
                            "bindingError",
                            "(Ljava/lang/String;Z)V",
                            &[
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    l: message.as_raw(),
                                },
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    z: u8::from(success_transferred),
                                },
                            ],
                        )
                    }
                });
                if let Err(message) = reported {
                    ::prebindgen_jni_runtime::fail(&mut jni_environment, &message);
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
            if domain_output.is_none()
                && matches!(jni_environment.exception_check(), Ok(false))
            {
                let reported = ::prebindgen_runtime::boundary(|| {
                    let message = ::prebindgen_jni_runtime::text_object(
                        &mut jni_environment,
                        &e,
                    )?;
                    unsafe {
                        ::prebindgen_jni_runtime::invoke_error_callback(
                            &mut jni_environment,
                            &__pb_return,
                            "bindingError",
                            "(Ljava/lang/String;Z)V",
                            &[
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    l: message.as_raw(),
                                },
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    z: u8::from(success_transferred),
                                },
                            ],
                        )
                    }
                });
                if let Err(message) = reported {
                    ::prebindgen_jni_runtime::fail(&mut jni_environment, &message);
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
            if domain_output.is_none()
                && matches!(jni_environment.exception_check(), Ok(false))
            {
                let reported = ::prebindgen_runtime::boundary(|| {
                    let message = ::prebindgen_jni_runtime::text_object(
                        &mut jni_environment,
                        &e,
                    )?;
                    unsafe {
                        ::prebindgen_jni_runtime::invoke_error_callback(
                            &mut jni_environment,
                            &__pb_return,
                            "bindingError",
                            "(Ljava/lang/String;Z)V",
                            &[
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    l: message.as_raw(),
                                },
                                ::prebindgen_jni_runtime::jni::sys::jvalue {
                                    z: u8::from(success_transferred),
                                },
                            ],
                        )
                    }
                });
                if let Err(message) = reported {
                    ::prebindgen_jni_runtime::fail(&mut jni_environment, &message);
                }
            }
            direct_output
        }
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
