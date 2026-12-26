package io.prebindgen.covertest.esc_pkg

internal object Cov_Native {
    init { io.prebindgen.covertest.NativeLibrary.ensureLoaded() }
    @JvmStatic external fun drop_BulkHandle_393b82dfa5eaa2d5(id: Long)
    @JvmStatic external fun call_bulk_handle_new_e5a9aa77fa861745(p0_w1: Long, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): Long
    @JvmStatic external fun call_bulk_handle_value_4d14e8e3b89bd1bd(p0_w1: Long, returns: HandleValidationFailure.Companion): Long
}
