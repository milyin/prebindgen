package io.prebindgen.covertest

/**
 * The generated native objects, including `JNINative` and `esc_pkg.Cov_Native`,
 * call [ensureLoaded] from their static initializers. The binding configures
 * each with `.set_jni_native_init(...)` so the library loads before JNI lookup.
 *
 * The Gradle `run` task puts `target/release` on `java.library.path`, so
 * `System.loadLibrary("covertest_kotlin")` finds `libcovertest_kotlin.{dylib,so}`.
 */
internal object NativeLibrary {
    init {
        System.loadLibrary("covertest_kotlin")
    }

    /** No-op trigger: forces this object's `<clinit>` (which loads the library). */
    fun ensureLoaded() {}
}
