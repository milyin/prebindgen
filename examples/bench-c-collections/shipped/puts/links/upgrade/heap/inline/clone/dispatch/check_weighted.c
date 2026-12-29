// Exercise the original retained handler one dispatch at a time outside timing.
#include "dispatch.c"

__attribute__((constructor)) static void check_each_dispatch(void) {
    for (int present = 0; present <= 1; ++present) {
        Case c = {0};
        uint64_t expected = present ? 4080 : 2312;
        assert(prepare(&c, BATCH, ROWS, present) == expected);
        for (unsigned i = 1; i <= 4; ++i) {
            dispatch_batch(c.storage, c.batch);
            assert(c.deliveries == i && c.sum == i * expected && !c.drops);
        }
        finish(&c);
    }
}
