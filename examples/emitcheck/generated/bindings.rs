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
pub unsafe extern "system" fn Java_io_prebindgen_emitcheck_JNINative_call_1z_1sample_1sub_100d7bc2f0a6e3e98<
    'local,
>(
    mut jni_environment: ::prebindgen_jni_runtime::jni::JNIEnv<'local>,
    _class: ::prebindgen_jni_runtime::jni::objects::JClass<'local>,
    p0_callback: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
    __pb_return: ::prebindgen_jni_runtime::jni::objects::JObject<'local>,
) {
    #[allow(unused_mut)]
    let mut domain_output: Option<::prebindgen_jni_runtime::jni::sys::jobjectArray> = None;
    let mut success_transferred = false;
    let __pb_receipt_valid = ::core::cell::Cell::new(false);
    let outcome = ::prebindgen_runtime::boundary(|| {
        {
            let p0_callback_retained = ::prebindgen_jni_runtime::Callback::new_named(
                &mut jni_environment,
                &p0_callback,
                "(Ljava/lang/String;Ljava/lang/String;[B[BLjava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
                "io.prebindgen.emitcheck.ZSampleCallback",
            )?;
            #[allow(unused_mut, clippy::collapsible_if)]
            let p0_callback_value = move |callback_source_0: myflat::ZSample| {
                p0_callback_retained
                    .with_env(
                        23i32,
                        |callback_environment| {
                            let mut callback_environment = callback_environment;
                            let mut callback_locals = ::prebindgen_jni_runtime::CallbackLocals::framed();
                            let callback_value_0 = callback_source_0;
                            {
                                let callback_arg_0_w0 = myflat::z_sample_to_struct(
                                    &callback_value_0,
                                );
                                let callback_arg_0_w1 = &(callback_arg_0_w0);
                                let (
                                    _,
                                    (callback_arg_0_w2_value0,),
                                    callback_arg_0_w2_commit,
                                ) = if let Some(callback_arg_0_w3) = (&callback_arg_0_w1
                                    .opt_plain)
                                    .as_ref()
                                {
                                    let callback_arg_0_w4 = myflat::z_keyexpr_as_str(
                                        callback_arg_0_w3,
                                    );
                                    let callback_arg_0_w5: ::prebindgen_jni_runtime::jni::objects::JObject<
                                        '_,
                                    > = {
                                        let callback_arg_0_w5 = callback_arg_0_w4;
                                        unsafe {
                                            callback_locals
                                                .text(
                                                    &mut callback_environment,
                                                    ::core::convert::AsRef::<str>::as_ref(&callback_arg_0_w5),
                                                )
                                        }?
                                    };
                                    let callback_arg_0_w2_values = (callback_arg_0_w5,);
                                    (1i32, callback_arg_0_w2_values, Some(move || {}))
                                } else {
                                    (
                                        0i32,
                                        (::prebindgen_jni_runtime::jni::objects::JObject::null(),),
                                        None,
                                    )
                                };
                                let (
                                    _,
                                    (callback_arg_0_w6_value0,),
                                    callback_arg_0_w6_commit,
                                ) = if let Some(callback_arg_0_w7) = (::core::ops::Deref::deref(
                                    &callback_arg_0_w1.opt_boxed,
                                ))
                                    .as_ref()
                                {
                                    let callback_arg_0_w8 = myflat::z_keyexpr_as_str(
                                        callback_arg_0_w7,
                                    );
                                    let callback_arg_0_w9: ::prebindgen_jni_runtime::jni::objects::JObject<
                                        '_,
                                    > = {
                                        let callback_arg_0_w9 = callback_arg_0_w8;
                                        unsafe {
                                            callback_locals
                                                .text(
                                                    &mut callback_environment,
                                                    ::core::convert::AsRef::<str>::as_ref(&callback_arg_0_w9),
                                                )
                                        }?
                                    };
                                    let callback_arg_0_w6_values = (callback_arg_0_w9,);
                                    (1i32, callback_arg_0_w6_values, Some(move || {}))
                                } else {
                                    (
                                        0i32,
                                        (::prebindgen_jni_runtime::jni::objects::JObject::null(),),
                                        None,
                                    )
                                };
                                let callback_arg_0_w10: ::prebindgen_jni_runtime::jni::objects::JObject<
                                    '_,
                                > = {
                                    let callback_arg_0_w10 = &callback_arg_0_w1.seq_plain;
                                    ::prebindgen_jni_runtime::bytes_object(
                                        &mut callback_environment,
                                        ::core::convert::AsRef::<[u8]>::as_ref(&callback_arg_0_w10),
                                    )?
                                };
                                let callback_arg_0_w11: ::prebindgen_jni_runtime::jni::objects::JObject<
                                    '_,
                                > = {
                                    let callback_arg_0_w11 = &callback_arg_0_w1.seq_cow;
                                    ::prebindgen_jni_runtime::bytes_object(
                                        &mut callback_environment,
                                        ::core::convert::AsRef::<[u8]>::as_ref(&callback_arg_0_w11),
                                    )?
                                };
                                let callback_arg_0_w12: ::prebindgen_jni_runtime::jni::objects::JObject<
                                    '_,
                                > = {
                                    let callback_arg_0_w12 = &callback_arg_0_w1.text_plain;
                                    unsafe {
                                        callback_locals
                                            .text(
                                                &mut callback_environment,
                                                ::core::convert::AsRef::<str>::as_ref(&callback_arg_0_w12),
                                            )
                                    }?
                                };
                                let callback_arg_0_w13: ::prebindgen_jni_runtime::jni::objects::JObject<
                                    '_,
                                > = {
                                    let callback_arg_0_w13 = ::core::ops::Deref::deref(
                                        &callback_arg_0_w1.text_boxed,
                                    );
                                    unsafe {
                                        callback_locals
                                            .text(
                                                &mut callback_environment,
                                                ::core::convert::AsRef::<str>::as_ref(&callback_arg_0_w13),
                                            )
                                    }?
                                };
                                let callback_arg_0_w14: ::prebindgen_jni_runtime::jni::objects::JObject<
                                    '_,
                                > = {
                                    let callback_arg_0_w14 = ::core::ops::Deref::deref(
                                        &callback_arg_0_w1.text_cow,
                                    );
                                    unsafe {
                                        callback_locals
                                            .text(
                                                &mut callback_environment,
                                                ::core::convert::AsRef::<str>::as_ref(&callback_arg_0_w14),
                                            )
                                    }?
                                };
                                let callback_java_0_0 = callback_arg_0_w2_value0;
                                let callback_java_0_1 = callback_arg_0_w6_value0;
                                let callback_java_0_2 = callback_arg_0_w10;
                                let callback_java_0_3 = callback_arg_0_w11;
                                let callback_java_0_4 = callback_arg_0_w12;
                                let callback_java_0_5 = callback_arg_0_w13;
                                let callback_java_0_6 = callback_arg_0_w14;
                                let arguments = [
                                    ::prebindgen_jni_runtime::jni::sys::jvalue {
                                        l: callback_java_0_0.as_raw(),
                                    },
                                    ::prebindgen_jni_runtime::jni::sys::jvalue {
                                        l: callback_java_0_1.as_raw(),
                                    },
                                    ::prebindgen_jni_runtime::jni::sys::jvalue {
                                        l: callback_java_0_2.as_raw(),
                                    },
                                    ::prebindgen_jni_runtime::jni::sys::jvalue {
                                        l: callback_java_0_3.as_raw(),
                                    },
                                    ::prebindgen_jni_runtime::jni::sys::jvalue {
                                        l: callback_java_0_4.as_raw(),
                                    },
                                    ::prebindgen_jni_runtime::jni::sys::jvalue {
                                        l: callback_java_0_5.as_raw(),
                                    },
                                    ::prebindgen_jni_runtime::jni::sys::jvalue {
                                        l: callback_java_0_6.as_raw(),
                                    },
                                ];
                                {
                                    if let Some(callback_arg_0_w2_action) = callback_arg_0_w2_commit {
                                        callback_arg_0_w2_action();
                                    }
                                    if let Some(callback_arg_0_w6_action) = callback_arg_0_w6_commit {
                                        callback_arg_0_w6_action();
                                    }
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
            let source_value = myflat::z_sample_sub(__prebindgen_argument_0);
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
const _: () = assert!(
    ::core::mem::size_of:: < myflat::ZKeyExpr > () != 0,
    "flat object `ZKeyExpr` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < myflat::ZSample > () != 0,
    "flat object `ZSample` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < myflat::ZSampleStruct > () != 0,
    "flat object `ZSampleStruct` must have nonzero size"
);
