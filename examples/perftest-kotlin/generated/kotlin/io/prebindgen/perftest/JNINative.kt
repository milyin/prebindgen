package io.prebindgen.perftest

internal object JNINative {
    init { io.prebindgen.perftest.NativeLibrary.ensureLoaded() }
    @JvmStatic external fun drop_LabelledPayloadHandler_e8dc1950fce1ddc1(id: Long)
    @JvmStatic external fun drop_LabelledPayloadVecHandler_68a8fdbbd22d5995(id: Long)
    @JvmStatic external fun drop_LabelledStorage_3ad31ad267509dc5(id: Long)
    @JvmStatic external fun drop_PayloadHandler_8f188783a3c63cb5(id: Long)
    @JvmStatic external fun drop_PayloadVecHandler_f1e2cc74851fd7f9(id: Long)
    @JvmStatic external fun drop_Storage_9651261943550368(id: Long)
    @JvmStatic external fun bulkLayouts(): LongArray
    @JvmStatic external fun call_labelled_payload_label_len_833a8ddd6778f33d(p0_w2_f0: Long, p0_w2_f1: Int, p0_w2_f2: Double, p0_w2_f3: Boolean, p0_w2_f4_some: String?, returns: Return_Int_Long2_ErrorEmpty_62eb913ef507b63c): Unit
    @JvmStatic external fun call_labelled_storage_new_c52c85b24869dc43(returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): Long
    @JvmStatic external fun call_labelled_storage_put_by_take_6addd7c6a396ddbb(p0_w1: Long, p1_w1_f0: Long, p1_w1_f1: Int, p1_w1_f2: Double, p1_w1_f3: Boolean, p1_w1_f4_some: String?, returns: HandleValidationFailure.Companion): Unit
    @JvmStatic external fun call_labelled_storage_put_by_read_081e4f43a32d306f(p0_w1: Long, p1_w2_f0: Long, p1_w2_f1: Int, p1_w2_f2: Double, p1_w2_f3: Boolean, p1_w2_f4_some: String?, returns: HandleValidationFailure.Companion): Unit
    @JvmStatic external fun call_labelled_storage_put_slice_80045d16fb6b2c09(p0_w1: Long, p1_w1: ByteArray?, p1_w1_length: Int, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): Unit
    @JvmStatic external fun call_labelled_storage_get_84d96ed809ad33ab(p0_w1: Long, returns: Return_Int_Long_Int6_ErrorEmpty_c66503abe9c84882): Unit
    @JvmStatic external fun call_labelled_storage_get_vec_30f2c7af991c197f(p0_w1: Long, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): ByteArray?
    @JvmStatic external fun call_labelled_storage_labels_4428e6bfa4f3b950(p0_w1: Long, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): ByteArray?
    @JvmStatic external fun call_labelled_storage_put_opt_edf8f581428e2ccb(p0_w1: Long, p1_w1: Int, p1_w3_f0: Long, p1_w3_f1: Int, p1_w3_f2: Double, p1_w3_f3: Boolean, p1_w3_f4_some: String?, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): Boolean
    @JvmStatic external fun call_labelled_payload_handler_new_c1aa82311837331b(p0_callback: Any?, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): Long
    @JvmStatic external fun call_labelled_storage_callback_d06e0b81f5e3e10a(p0_w1: Long, p1_w1: Long, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): Unit
    @JvmStatic external fun call_labelled_payload_vec_handler_new_c2268a9ac5cac9be(p0_callback: Any?, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): Long
    @JvmStatic external fun call_labelled_storage_callback_vec_0dea659162c6fb9c(p0_w1: Long, p1_w1: Long, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): Unit
    @JvmStatic external fun call_storage_new_a15b46920214a065(returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): Long
    @JvmStatic external fun call_storage_get_b38090762950a015(p0_w1: Long, returns: Return_Int_Long_Int5_ErrorEmpty_1e88956ed04b15f0): Unit
    @JvmStatic external fun call_payload_handler_new_8f0187f8ce08f8e1(p0_callback: Any?, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): Long
    @JvmStatic external fun call_storage_callback_43051aaafb4e1514(p0_w1: Long, p1_w1: Long, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): Unit
    @JvmStatic external fun call_payload_vec_handler_new_f56caadbd369b5e0(p0_callback: Any?, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): Long
    @JvmStatic external fun call_storage_callback_vec_e53133937e7b5b7f(p0_w1: Long, p1_w1: Long, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): Unit
    @JvmStatic external fun call_storage_put_by_take_b2b6012205db749f(p0_w1: Long, p1_w1_f0: Long, p1_w1_f1: Int, p1_w1_f2: Double, p1_w1_f3: Boolean, returns: HandleValidationFailure.Companion): Unit
    @JvmStatic external fun call_storage_put_by_read_715ed235aa18b099(p0_w1: Long, p1_w2_f0: Long, p1_w2_f1: Int, p1_w2_f2: Double, p1_w2_f3: Boolean, returns: HandleValidationFailure.Companion): Unit
    @JvmStatic external fun call_storage_put_slice_2321b992f47ae6b3(p0_w1: Long, p1_w1: ByteArray?, p1_w1_length: Int, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): Unit
    @JvmStatic external fun call_storage_get_vec_41fb29ce4d0d84db(p0_w1: Long, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): ByteArray?
    @JvmStatic external fun call_payload_new_4db541865be00283(p0_w1: Long, p1_w1: Int, p2_w1: Double, p3_w1: Boolean, returns: Return_Long_Int_Double4_ErrorEmpty_f89d68e81a93e976): Unit
    @JvmStatic external fun call_storage_with_payload_b44f150bf309e573(p0_w2: Long, p0_w4: Int, p0_w6: Double, p0_w8: Boolean, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): Long
    @JvmStatic external fun call_storage_put_opt_179bf292b0cec6bb(p0_w1: Long, p1_w1: Int, p1_w4: Long, p1_w6: Int, p1_w8: Double, p1_w10: Boolean, returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): Boolean
    @JvmStatic external fun call_encoding_factory_calls_6c220d6089e26a75(returns: HandleValidationFailure.Companion): Int
    @JvmStatic external fun call___pb_constant_encoding_demo_bytes_80d67db036acbda9_d00d4b640d9f5ca1(returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): String?
    @JvmStatic external fun call___pb_constant_encoding_demo_bytes_id_d6c26eca5a38cd5e_6b781cef6bb72298(returns: HandleValidationFailure.Companion): Int
    @JvmStatic external fun call___pb_constant_encoding_demo_text_9d3247ca37aea480_d3f498e9c76d838d(returns: Return_Empty_ErrorEmpty_a7ee757e32992e01): String?
    @JvmStatic external fun call___pb_constant_encoding_demo_text_id_34f7dae9b7e0a10d_35f3849f8a6378fb(returns: HandleValidationFailure.Companion): Int
}
