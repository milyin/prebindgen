struct item_context {
    perftest_storage_put_slice_p1_w2_row expected[3];
    size_t calls;
    size_t drops;
};

static struct item_context item_context_new(void) {
    return (struct item_context){
        .expected = {{10, -1, 3.5, 0}, {20, 8, -1.25, 1}, {30, 0, 0.5, 0}}
    };
}

static void check_retained_fields(const perftest_storage_put_slice_p1_w2_row *expected,
                                  int64_t id, int32_t seq, double value, uint8_t flag) {
    assert(id == expected->v0);
    assert(seq == expected->v1);
    assert(value == expected->v2);
    assert(flag == expected->v3);
}

/* Rust borrows the stored Payload only during delivery. C receives its
 * four fields by value, with no row pointer to retain or free. */
static void receive_item(void *context, int64_t id, int32_t seq, double value, uint8_t flag) {
    struct item_context *ctx = context;
    assert(ctx->drops == 0 && ctx->calls < 6);
    const perftest_storage_put_slice_p1_w2_row *expected = &ctx->expected[ctx->calls % 3];
    check_retained_fields(expected, id, seq, value, flag);
    ++ctx->calls;
}

static void drop_item_context(void *context) {
    struct item_context *ctx = context;
    ++ctx->drops;
}

static void check_retained_items(void) {
    /* Keep this context live through the synchronous calls and handler drop. */
    struct item_context ctx = item_context_new();
    perftest_storage *storage = perftest_storage_new();
    perftest_payload_handler *handler = perftest_payload_handler_new(
        (perftest_payload_handler_new_f){
            .run = receive_item, .context = &ctx, .drop = drop_item_context
        });
    assert(ctx.calls == 0 && ctx.drops == 0);
    perftest_storage_callback(storage, handler);
    assert(ctx.calls == 0 && ctx.drops == 0);

    perftest_storage_put_slice(storage, (perftest_storage_put_slice_p1_w2_rows){ctx.expected, 3});
    perftest_storage_callback(storage, handler);
    assert(ctx.calls == 3 && ctx.drops == 0);
    perftest_storage_callback(storage, handler);
    assert(ctx.calls == 6 && ctx.drops == 0);

    perftest_storage_put_slice(storage, (perftest_storage_put_slice_p1_w2_rows){NULL, 0});
    assert(perftest_storage_len(storage) == 0);
    perftest_storage_callback(storage, handler);
    assert(ctx.calls == 6 && ctx.drops == 0);

    perftest_drop_payload_handler(handler);
    assert(ctx.drops == 1);
    perftest_storage_put_by_take(storage, 42, 7, 1.5, 1);
    assert(perftest_storage_contains(storage, 42));
    perftest_drop_storage(storage);
    assert(ctx.calls == 6 && ctx.drops == 1);
    puts("C retained items PASS: 0 empty, 3 + 3 ordered, 0 after clear, one context drop and storage reuse");
}
