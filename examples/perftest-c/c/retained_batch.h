struct batch_context {
    perftest_storage_put_slice_p1_w2_rows expected;
    size_t calls;
    size_t drops;
};

static void receive_batch(void *context, perftest_payload_vec_handler_new_f_arg0 batch) {
    struct batch_context *ctx = context;
    assert(ctx->drops == 0);
    ++ctx->calls;
    assert(batch.len == ctx->expected.len);
    for (size_t i = 0; i < batch.len; ++i) {
        const perftest_storage_put_slice_p1_w2_row *expected = &ctx->expected.data[i];
        assert(batch.data[i].v0 == expected->v0);
        assert(batch.data[i].v1 == expected->v1);
        assert(batch.data[i].v2 == expected->v2);
        assert(batch.data[i].v3 == expected->v3);
    }
    perftest_payload_vec_handler_new_f_arg0_free(batch);
}

static void drop_batch_context(void *context) {
    struct batch_context *ctx = context;
    ++ctx->drops;
}

static void check_retained_batch(void) {
    struct batch_context ctx = {0};
    perftest_storage *storage = perftest_storage_new();
    perftest_payload_vec_handler *handler = perftest_payload_vec_handler_new(
        (perftest_payload_vec_handler_new_f){
            .run = receive_batch, .context = &ctx, .drop = drop_batch_context
        });
    assert(ctx.calls == 0 && ctx.drops == 0);
    perftest_storage_callback_vec(storage, handler);
    assert(ctx.calls == 1);

    perftest_storage_put_slice_p1_w2_row records[] = {
        {10, -1, 3.5, 0}, {20, 8, -1.25, 1}, {30, 0, 0.5, 0}
    };
    ctx.expected = (perftest_storage_put_slice_p1_w2_rows){records, 3};
    perftest_storage_put_slice(storage, ctx.expected);
    perftest_storage_callback_vec(storage, handler);
    assert(ctx.calls == 2);
    perftest_storage_callback_vec(storage, handler);
    assert(ctx.calls == 3 && ctx.drops == 0);

    perftest_drop_payload_vec_handler(handler);
    assert(ctx.drops == 1);
    assert(perftest_storage_len(storage) == 3);
    perftest_drop_storage(storage);
    assert(ctx.drops == 1);
    puts("C retained batch PASS: empty, two ordered deliveries and one context drop");
}
