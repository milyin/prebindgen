//! Exercise the generated row cache and retained callbacks from an isolated JVM loader.
use crate::{
    __pb_row_type_SequenceRow_Long_String_Long_3_b4558cb7b740d7c6 as ROW, row_metadata::Hook,
};
use prebindgen_jni_runtime::{
    jni::{
        errors::{Error, JniError},
        objects::{JClass, JObject},
        sys::jvalue,
        JNIEnv,
    },
    Callback,
};
use prebindgen_runtime::{boundary, Result};

#[no_mangle]
pub extern "system" fn Java_io_prebindgen_covertest_IsolatedWorkerProbe_register(
    mut env: JNIEnv<'_>,
    _: JClass<'_>,
    class: JClass<'_>,
) {
    let result = boundary(|| {
        let cold = ROW.get().is_err();
        let trace = unsafe { Hook::new(&mut env, 0) }?;
        let result = ROW.initialize(&mut env, &class, &["J", "Ljava/lang/String;", "J"]);
        let counts = trace.metadata_counts();
        drop(trace);
        let pending = env.exception_check().map_err(|e| e.to_string())?;
        let valid = if cold && result.is_err() {
            // The constructor and first field resolved, then c1 failed. Leave
            // the JVM exception intact for the Java caller, as generated init does.
            counts == [0, 0, 1, 2, 0] && pending && ROW.get().is_err()
        } else {
            let expected = if cold { [0, 0, 1, 3, 1] } else { [0; 5] };
            counts == expected && !pending
        };
        if !valid {
            env.exception_clear().map_err(|e| e.to_string())?;
            return Err(format!(
                "unexpected registration trace {counts:?}, pending={pending}"
            ));
        }
        result
    });
    if let Err(message) = result {
        prebindgen_jni_runtime::fail(&mut env, &message);
    }
}

fn deliver(env: &mut JNIEnv<'_>, receiver: &JObject<'_>) -> Result<()> {
    let trace = unsafe { Hook::new(env, 0) }?;
    let descriptor = "(Ljava/lang/Object;)V";
    let callback = Callback::new_named(env, receiver, descriptor, "isolated worker row probe");
    assert_eq!(trace.metadata_counts(), [0, 1, 1, 0, 1]);
    drop(trace);
    let callback = callback?;
    let vm = env.get_java_vm().map_err(|e| e.to_string())?;
    std::thread::spawn(move || {
        assert!(matches!(
            vm.get_env(),
            Err(Error::JniCall(JniError::ThreadDetached))
        ));
        let mut env = vm
            .attach_current_thread_as_daemon()
            .map_err(|e| e.to_string())?;
        let trace = unsafe { Hook::new(&mut env, 0) }?;
        let resolution_counts = || {
            // Checked JNI and Throwable handling can inspect object classes.
            // Count class-by-name and member-ID lookups and class/receiver pins.
            let [find, _, method, field, global] = trace.metadata_counts();
            [find, method, field, global]
        };
        for number in [41, 42] {
            let before = resolution_counts();
            let mut after_invoke = None;
            callback.with_env(16, |env| {
                let text = prebindgen_jni_runtime::text_object(env, "héllo\0世界")?;
                let row = unsafe {
                    ROW.get()?.construct(
                        env,
                        &[
                            jvalue { j: number },
                            jvalue { l: text.as_raw() },
                            jvalue { j: -number },
                        ],
                    )
                }?;
                let result = unsafe { callback.invoke(env, &[jvalue { l: row.as_raw() }]) };
                // The JVM can do its own JNI work in ExceptionDescribe after
                // this closure returns. Measure row construction and dispatch.
                after_invoke = Some(resolution_counts());
                result
            });
            assert!(!env.exception_check().map_err(|e| e.to_string())?);
            assert_eq!(after_invoke, Some(before));
        }
        Ok(())
    })
    .join()
    .map_err(|_| "isolated callback worker panicked".to_string())?
}

#[no_mangle]
pub extern "system" fn Java_io_prebindgen_covertest_IsolatedWorkerProbe_deliver(
    mut env: JNIEnv<'_>,
    _: JClass<'_>,
    receiver: JObject<'_>,
) {
    if let Err(message) = boundary(|| deliver(&mut env, &receiver)) {
        prebindgen_jni_runtime::fail(&mut env, &message);
    }
}
