#include "retained_context.h"
#include <assert.h>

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
