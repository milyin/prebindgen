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
                "([BLjava/lang/String;)V",
                "io.prebindgen.emitcheck.ZSampleCallback",
            )?;
            #[allow(unused_mut, clippy::collapsible_if)]
            let p0_callback_value = move |callback_source_0: myflat::ZSample| {
                p0_callback_retained
                    .with_env(
                        18i32,
                        |callback_environment| {
                            let mut callback_environment = callback_environment;
                            let callback_value_0 = callback_source_0;
                            {
                                let callback_arg_0_w0 = myflat::z_sample_to_struct(
                                    &callback_value_0,
                                );
                                let callback_arg_0_w1 = &(callback_arg_0_w0);
                                let callback_arg_0_w2: ::prebindgen_jni_runtime::jni::objects::JObject<
                                    '_,
                                > = {
                                    let callback_arg_0_w2 = &callback_arg_0_w1.seq_plain;
                                    ::prebindgen_jni_runtime::bytes_object(
                                        &mut callback_environment,
                                        ::core::convert::AsRef::<[u8]>::as_ref(&callback_arg_0_w2),
                                    )?
                                };
                                let callback_arg_0_w3: ::prebindgen_jni_runtime::jni::objects::JObject<
                                    '_,
                                > = {
                                    let callback_arg_0_w3 = &callback_arg_0_w1.text_plain;
                                    ::prebindgen_jni_runtime::text_object(
                                        &mut callback_environment,
                                        ::core::convert::AsRef::<str>::as_ref(&callback_arg_0_w3),
                                    )?
                                };
                                let callback_java_0_0 = callback_arg_0_w2;
                                let callback_java_0_1 = callback_arg_0_w3;
                                let arguments = [
                                    ::prebindgen_jni_runtime::jni::sys::jvalue {
                                        l: callback_java_0_0.as_raw(),
                                    },
                                    ::prebindgen_jni_runtime::jni::sys::jvalue {
                                        l: callback_java_0_1.as_raw(),
                                    },
                                ];
                                {}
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
const _: () = assert!(
    ::core::mem::size_of:: < myflat::ZSample > () != 0,
    "flat object `ZSample` must have nonzero size"
);
const _: () = assert!(
    ::core::mem::size_of:: < myflat::ZSampleStruct > () != 0,
    "flat object `ZSampleStruct` must have nonzero size"
);
