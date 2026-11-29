package io.prebindgen.covertest.members

internal object JNINative {
    init { io.prebindgen.covertest.NativeLibrary.ensureLoaded() }
    @JvmStatic external fun drop_Key_cf5cb6be5bb2f9b8(id: Long)
    @JvmStatic external fun call_binding_key_as_str_7584e166b2d67680_46214b515712e8af(p0_w1: Long, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): String?
    @JvmStatic external fun call_key_append_ecf2387125eb4e52(p0_w1: Long, p1_w1: String?, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): Unit
    @JvmStatic external fun call_key_consume_6b8ddb40e9ec3de5(p0_w1: Long, ownership: LongArray, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): Long
    @JvmStatic external fun call_key_new_df0e93b0f600fe0b(p0_w1: String?, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): Long
    @JvmStatic external fun call_row_offset_52792c96363e763a(p0_w1: Long, p1_w2_f0: Long, p1_w2_f1: ByteArray?, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): Long
    @JvmStatic external fun call_binding_row_new_2669baeff4262c91_7ccce29cb494d3a7(p0_w2: String?, p1_w1: ByteArray?, returns: Return_Long_ByteArray2_ErrorEmpty_ba4ae63caa9287c1): Unit
    @JvmStatic external fun call_binding_key_as_str_3515b43a51222477_da8e9c2c76447cb0(p0_w1: Long, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): String?
    @JvmStatic external fun call_binding_row_new_46adf2b65fd351e2_4362511d4f116cbb(p0_w1: Long, p1_w1: ByteArray?, returns: Return_Long_ByteArray2_ErrorEmpty_ba4ae63caa9287c1): Unit
}
