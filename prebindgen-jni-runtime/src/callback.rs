//! Retained JVM callbacks and argument ownership transfer.
use crate::LocalFrame;
use jni::{
    objects::{GlobalRef, JMethodID, JObject},
    JNIEnv, JavaVM,
};
use prebindgen_runtime::{boundary, Result};

/// Local frame for generated callback arguments. Only the text-only path
/// defers pushing its frame until the first string is actually materialized.
pub struct CallbackLocals<'local> {
    capacity: Option<i32>,
    frame: Option<LocalFrame<'local>>,
}

impl<'local> CallbackLocals<'local> {
    /// Other conversions already require a frame around the whole call.
    pub fn framed() -> Self {
        Self {
            capacity: None,
            frame: None,
        }
    }

    /// Encode a string, keeping the local reference until the upcall completes.
    ///
    /// # Safety
    /// Use only the environment of this invocation. Neither this reference
    /// nor any subsequently created local may outlive the invocation.
    #[inline]
    pub unsafe fn text(
        &mut self,
        env: &mut JNIEnv<'local>,
        value: &str,
    ) -> Result<JObject<'local>> {
        if let Some(capacity) = self.capacity.take() {
            self.frame = Some(LocalFrame::new(env, capacity)?);
        }
        crate::text_object(env, value)
    }
}

/// A JVM callback retained until its owning Rust closure is dropped.
///
/// The object pins its class, so the method resolved at registration remains valid
/// when a native worker thread invokes it later.
pub struct Callback {
    object: GlobalRef,
    vm: JavaVM,
    method: JMethodID,
    name: &'static str,
    signature: Option<&'static str>,
}
impl Callback {
    /// Retain `object` and resolve its generated void `run` method once.
    pub fn new(env: &mut JNIEnv<'_>, object: &JObject<'_>, descriptor: &str) -> Result<Self> {
        if object.is_null() {
            return Err("null callback".into());
        }
        let class = env.get_object_class(object).map_err(|e| e.to_string())?;
        let method = env
            .get_method_id(&class, "run", descriptor)
            .map_err(|e| e.to_string())?;
        env.delete_local_ref(class).map_err(|e| e.to_string())?;
        let object = env.new_global_ref(object).map_err(|e| e.to_string())?;
        let vm = env.get_java_vm().map_err(|e| e.to_string())?;
        Ok(Self {
            object,
            vm,
            method,
            name: "<unnamed callback>",
            signature: None,
        })
    }

    /// Retain a generated callback with static diagnostic name and JVM signature.
    ///
    /// The context is recorded at registration; successful invocations perform
    /// no logging, string formatting or diagnostic allocations.
    pub fn new_named(
        env: &mut JNIEnv<'_>,
        object: &JObject<'_>,
        descriptor: &'static str,
        name: &'static str,
    ) -> Result<Self> {
        let mut callback = Self::new(env, object, descriptor)?;
        callback.name = name;
        callback.signature = Some(descriptor);
        Ok(callback)
    }

    #[cold]
    #[inline(never)]
    fn report(&self, error: &str) {
        prebindgen_runtime::report_callback_error(
            self.name,
            self.signature.unwrap_or("<dynamic signature>"),
            error,
        );
    }

    /// Run an upcall on the current native thread with a bounded local frame.
    ///
    /// Callback failures have no live declaring-call error handler. Report them
    /// and clear JVM exceptions so subsequent invocations remain usable.
    #[inline]
    pub fn with_env(&self, capacity: i32, call: impl FnOnce(&mut JNIEnv<'_>) -> Result<()>) {
        let _ = self.with_env_result(capacity, call);
    }

    /// Run a void upcall that creates no JNI local references.
    ///
    /// Generated primitive arguments (including handle addresses) and a void
    /// return need no local frame. Use [`Self::with_env`] if any conversion
    /// creates locals, since an attached worker may never return to Java.
    #[inline]
    pub fn with_primitive_args(&self, call: impl FnOnce(&mut JNIEnv<'_>) -> Result<()>) {
        let _ = self.run(None, call);
    }

    /// Run a void callback whose only local references are created by
    /// [`CallbackLocals::text`]. Absent strings require no frame.
    #[inline]
    pub fn with_text_args(
        &self,
        capacity: i32,
        call: impl for<'local> FnOnce(&mut JNIEnv<'local>, &mut CallbackLocals<'local>) -> Result<()>,
    ) {
        let _ = self.run(None, |env| {
            let mut locals = CallbackLocals {
                capacity: Some(capacity),
                frame: None,
            };
            call(env, &mut locals)
        });
    }

    /// Run a callback returning an owned Rust value inside its JNI local frame.
    ///
    /// Failures are returned after any pending callback exception is reported and
    /// cleared. The source trampoline decides how to propagate the missing result.
    #[inline]
    pub fn with_env_result<R>(
        &self,
        capacity: i32,
        call: impl FnOnce(&mut JNIEnv<'_>) -> Result<R>,
    ) -> Result<R> {
        self.run(Some(capacity), call)
    }

    #[inline]
    fn run<R>(
        &self,
        capacity: Option<i32>,
        call: impl FnOnce(&mut JNIEnv<'_>) -> Result<R>,
    ) -> Result<R> {
        let result = boundary(|| {
            let mut env = self
                .vm
                .attach_current_thread_as_daemon()
                .map_err(|e| e.to_string())?;
            let result = boundary(|| {
                let _frame = capacity
                    .map(|slots| unsafe { LocalFrame::new(&env, slots) })
                    .transpose()?;
                call(&mut env)
            });
            if result.is_err() {
                let _ = env.exception_describe();
                let _ = env.exception_clear();
            }
            result
        });
        if let Err(error) = &result {
            self.report(error);
        }
        result
    }

    /// Invoke a cached non-unit method and keep its result in the caller's frame.
    ///
    /// # Safety
    /// Arguments and `return_type` must match the descriptor passed to [`Self::new`].
    /// References must be live in `env`, which must have no pending JVM exception.
    #[inline]
    pub unsafe fn invoke_return<'local>(
        &self,
        env: &mut JNIEnv<'local>,
        return_type: jni::signature::ReturnType,
        arguments: &[jni::sys::jvalue],
    ) -> Result<jni::objects::JValueOwned<'local>> {
        env.call_method_unchecked(&self.object, self.method, return_type, arguments)
            .map_err(|e| e.to_string())
    }

    /// Invoke the cached method. Committed argument handles are Kotlin-owned.
    ///
    /// Argument ownership transfers without a per-invocation acceptance handshake.
    /// Kotlin cleans up handles after entry; failure to enter the bridge can leak them.
    ///
    /// # Safety
    /// `arguments` must match the descriptor passed to [`Self::new`], with live
    /// references in `env`. The environment must have no pending JVM exception.
    #[inline]
    pub unsafe fn invoke(
        &self,
        env: &mut JNIEnv<'_>,
        arguments: &[jni::sys::jvalue],
    ) -> Result<()> {
        env.call_method_unchecked(
            &self.object,
            self.method,
            jni::signature::ReturnType::Primitive(jni::signature::Primitive::Void),
            arguments,
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
    }
}
