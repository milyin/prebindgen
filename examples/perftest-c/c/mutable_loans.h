static void check_mutable_numeric_loans(void) {
    int64_t data[] = {7, 8, 9};
    perftest_i64_slice_view_mut slice = perftest_numeric_loan_slice_mut(
        (perftest_i64_slice_view_mut){data, 3});
    assert(slice.data == data && slice.len == 3 && slice.data[0] == 8);
    slice.data[1] = 17;
    assert(data[1] == 17);
    slice = perftest_numeric_loan_slice_mut((perftest_i64_slice_view_mut){NULL, 0});
    assert(slice.len == 0);

    double fixed[] = {1.25, 0, INFINITY};
    perftest_f64_slice_view_mut array = perftest_numeric_loan_fixed_mut(
        (perftest_f64_slice_view_mut){fixed, 3});
    assert(array.data == fixed && array.len == 3 && array.data[1] == -2.0);
    array.data[2] = 3.5;
    assert(fixed[2] == 3.5);

    uint8_t bytes[] = {5};
    perftest_buffer_view_mut byte_view = perftest_numeric_loan_bytes_mut(
        (perftest_buffer_view_mut){bytes, 1});
    assert(byte_view.data == bytes && byte_view.len == 1);
    byte_view.data[0] = 6;
    assert(bytes[0] == 6);

    perftest_numeric_loan_owner *owner = perftest_numeric_loan_new(3);
    uintptr_t address = perftest_numeric_loan_address(owner, false);
    for (uint8_t mode = 0; mode <= 3; ++mode) {
        char *error = NULL;
        perftest_i64_slice_view_mut loan = {data, 3};
        int32_t present = 99;
        bool success = perftest_numeric_loan_checked_mut(owner, mode, &present, &loan, &error);
        assert(success == (mode != 3));
        assert((error != NULL) == (mode == 3));
        if (mode == 3) {
            assert(present == 99 && loan.data == data && loan.len == 3);
            assert(strcmp(error, "no mutable numeric loan") == 0);
        } else if (mode == 0) {
            assert(present == 0 && loan.len == 0 && loan.data == NULL);
        } else {
            assert(present == 1 && (uintptr_t)loan.data == address);
            assert(loan.len == (mode == 1 ? 0u : 3u));
            if (loan.len != 0) loan.data[0] = 41;
        }
        perftest_free_error(error);
    }
    assert(perftest_numeric_loan_values(owner).data[0] == 41);
    perftest_drop_numeric_loan_owner(owner);
    puts("C mutable numeric loans PASS: original storage, writes in both directions, empty and error paths");
}

struct mutable_callback_context {
    uintptr_t address;
    size_t calls;
    size_t drops;
};
static void receive_mutable_opaque(void *context, perftest_borrow_no_clone *value) {
    struct mutable_callback_context *state = context;
    if (state->calls == 0) {
        assert(value == NULL);
    } else {
        assert((uintptr_t)value == state->address);
        assert(perftest_borrow_no_clone_value(value) == 90 + (int64_t)state->calls);
        perftest_borrow_no_clone_add(value, 1);
    }
    ++state->calls;
}
static void release_mutable_callback(void *context) {
    struct mutable_callback_context *state = context;
    ++state->drops;
}
static void check_mutable_opaque_callback(void) {
    for (uint8_t mode = 0; mode <= 2; ++mode) {
        perftest_borrow_no_clone *value = perftest_borrow_no_clone_new();
        struct mutable_callback_context state = {(uintptr_t)value, 0, 0};
        perftest_borrow_no_clone_emit_mut_callback callback = {
            receive_mutable_opaque, &state, release_mutable_callback
        };
        char *error = NULL;
        int64_t returned = -1;
        size_t consumed = 99;
        bool success = perftest_borrow_no_clone_emit_mut(value, callback, mode, &returned, &consumed, &error);
        assert(success == (mode == 0) && consumed == 1);
        assert(state.calls == (mode == 1 ? 0u : 3u) && state.drops == 1);
        assert(perftest_borrow_no_clone_value(value) == (mode == 1 ? 91 : 93));
        if (mode == 0) {
            assert(returned == 93 && error == NULL);
        } else {
            assert(returned == -1 && error != NULL);
            assert(strcmp(error, mode == 1 ? "before callback" : "after callback") == 0);
        }
        perftest_free_error(error);
        perftest_drop_borrow_no_clone(value);
    }
    puts("C mutable opaque callback loans PASS: original address, invocation-scoped mutation, context cleanup");
}
