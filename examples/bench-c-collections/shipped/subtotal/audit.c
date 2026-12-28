// Exercise the actual subscriber outside the timing executable.
// The renamed main loses C's implicit return 0. The audit never calls it.
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wreturn-type"
#define main benchmark_main
#include "subscriber.c"
#undef main
#pragma GCC diagnostic pop

static void twice(Case *c, uint64_t increment) {
    for (int i = 0; i < 2; ++i) {
        uint64_t before = c->sum, deliveries = c->deliveries;
        dispatch_batch(c->storage, c->batch);
        assert(c->deliveries == deliveries + 1 && !c->drops);
        assert(c->sum == before + increment);
    }
}

int main(void) {
    Dl_info lib;
    assert(dladdr((void *)dispatch_batch, &lib));
    puts(lib.dli_fname);
    for (int present = 0; present < 2; ++present) {
        Case c = {.sum = 37};
        uint64_t expected = present ? 4080 : 2312;
        assert(prepare(&c, BATCH, ROWS, present) == expected);
        assert(c.sum == 37);
        twice(&c, expected);

        // No loan survives its call. Reuse the handler after destroying the store.
        drop_storage(c.storage);
        c.storage = new_storage();
        twice(&c, 0);
        Row rows[] = {{.id = 29}, {.id = 4, .label = new_label()}, {.id = 12}};
#ifdef LEGACY
        storage_put_slice(c.storage, rows, 3);
#else
        labelled_storage_put_slice(c.storage, (labelled_payload_slice_view){rows, 3});
#endif
        for (size_t i = 0; i < 3; ++i) drop_row(&rows[i]);
        twice(&c, 29 + 2 * (4 + 13) + 3 * 12);
        assert(c.deliveries == 6 && !c.drops);
        drop_batch(c.batch);
        assert(c.drops == 1);
        drop_storage(c.storage);
        assert(c.drops == 1);
    }
}
