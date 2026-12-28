#include "labelled.h"
#include "retained_context.h"

static void check_label(const labelled_payload *row, size_t index) {
    if (index == 1) {
        CHECK_RETAINED(row->label == NULL);
    } else {
        CHECK_RETAINED(row->label && labelled_string_len(row->label) == (index == 0 ? 1 : 3));
    }
}

static void receive_labelled_item(void *context, const labelled_payload *row) {
    struct item_context *ctx = context;
    check_label(row, ctx->calls % 3);
    receive_item(context, row->id, row->seq, row->value, row->flag);
}

static void receive_labelled_batch(void *context, labelled_payload_slice_view batch) {
    struct batch_context *ctx = context;
    CHECK_RETAINED(ctx->drops == 0 && batch.len == ctx->expected.len);
    ++ctx->calls;
    for (size_t i = 0; i < batch.len; ++i) {
        const labelled_payload *row = &batch.data[i];
        check_retained_fields(&ctx->expected.data[i], row->id, row->seq, row->value, row->flag);
        check_label(row, i);
    }
    /* The slice and every nested label expire on return. */
}

static void check_retained_labelled(void) {
    struct item_context items = item_context_new();
    struct batch_context batches = {0};
    labelled_storage *storage = labelled_storage_new();
    labelled_item_handler *item = labelled_item_handler_new((labelled_item_handler_new_f){
        .run = receive_labelled_item, .context = &items, .drop = drop_item_context
    });
    labelled_batch_handler *batch = labelled_batch_handler_new((labelled_batch_handler_new_f){
        .run = receive_labelled_batch, .context = &batches, .drop = drop_batch_context
    });
    CHECK_RETAINED(items.calls == 0 && batches.calls == 0);
    labelled_storage_callback(storage, item);
    labelled_storage_callback_vec(storage, batch);
    CHECK_RETAINED(items.calls == 0 && batches.calls == 1);

    labelled_payload rows[] = {
        {10, -1, 3.5, 0, labelled_string_new((labelled_buffer){(const uint8_t *)"a", 1})},
        {20, 8, -1.25, 1, NULL},
        {30, 0, 0.5, 0, labelled_string_new((labelled_buffer){(const uint8_t *)"xyz", 3})}
    };
    labelled_storage_put_slice(storage, (labelled_payload_slice_view){rows, 3});
    for (size_t i = 0; i < 3; ++i) {
        check_label(&rows[i], i);
        labelled_drop_payload(&rows[i]);
    }
    batches.expected = (perftest_storage_put_slice_p1_w2_rows){items.expected, 3};
    for (size_t pass = 1; pass <= 2; ++pass) {
        labelled_storage_callback(storage, item);
        CHECK_RETAINED(items.calls == 3 * pass && items.drops == 0);
        labelled_storage_callback_vec(storage, batch);
        CHECK_RETAINED(batches.calls == 1 + pass && batches.drops == 0);
    }

    /* Callback loans have expired. Only a successful get gives us a row to drop. */
    labelled_payload first;
    if (labelled_storage_get(storage, &first) != 1) {
        fputs("Missing first row after retained callbacks\n", stderr);
        abort();
    }
    check_retained_fields(items.expected, first.id, first.seq, first.value, first.flag);
    check_label(&first, 0);
    labelled_drop_payload(&first);

    labelled_storage_put_slice(storage, (labelled_payload_slice_view){NULL, 0});
    CHECK_RETAINED(labelled_storage_get(storage, &first) == 0);
    batches.expected.len = 0;
    labelled_storage_callback(storage, item);
    labelled_storage_callback_vec(storage, batch);
    CHECK_RETAINED(items.calls == 6 && batches.calls == 4);
    CHECK_RETAINED(items.drops == 0 && batches.drops == 0);
    labelled_drop_item_handler(item);
    CHECK_RETAINED(items.drops == 1 && batches.drops == 0);
    labelled_drop_batch_handler(batch);
    labelled_drop_storage(storage);
    CHECK_RETAINED(items.drops == 1 && batches.drops == 1);
    puts("C retained labels PASS: empty, two ordered 1/absent/3 deliveries, clear, one drop each");
}
