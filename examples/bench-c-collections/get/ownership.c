// Compile with the pinned fixture directory and the selected generated header.
// The included main relies on the implicit return reserved for main.
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wreturn-type"
#define main storage_driver_main
#include "driver.c"
#undef main
#pragma GCC diagnostic pop

#ifdef COUNT
static void check_frees(uint64_t expected) {
    uint64_t counts[4];
    stop(counts);
    assert(!counts[0] && !counts[1] && !counts[2] && counts[3] == expected);
}
#else
#define start() ((void)0)
#define check_frees(expected) ((void)0)
#endif

static void check_owner(Output *out, int i, bool present) {
    check_row(*out, i, present);
    start();
    release(out);
    check_frees(present ? 2 : 0); // string bytes and owning handle
}

int main(void) {
    for (int i = 0; i < BATCH; ++i)
        snprintf(text[i], sizeof(text[i]), "hello, row %02d", i);

    // Separate making a label from consuming it into initially empty storage.
    Storage *s = new_storage();
    start();
    Label *label = new_label(text[0]);
#ifdef COUNT
    uint64_t counts[4];
    stop(counts);
    assert(counts[0] == 2 && !counts[1] && counts[2] == 37 && !counts[3]);
#endif
    start();
    take(s, label);
#ifdef COUNT
    stop(counts);
#ifdef LEGACY
    assert(counts[0] == 1 && !counts[1] && counts[2] == 40 && !counts[3]);
#else
    assert(counts[0] == 2 && !counts[1] && counts[2] == 64 && counts[3] == 1);
#endif
#endif
    check_storage(s, 1, true);
    start();
    drop_storage(s);
    check_frees(4); // storage, row, label and bytes

    for (int n = 0; n <= BATCH; n = n ? n * BATCH : 1) {
        for (int mode = 0; mode < 3; ++mode) {
            Case c = {.n = n, .labelled = mode != 0};
            prepare(&c);
            if (mode == 2) {
                for (int i = 1; i < n; i += 2) {
                    LABEL(c.input[i]) = NULL;
                    drop_label(c.owners[i]);
                    c.owners[i] = NULL;
                }
                put(c.s, c.input, n);
            }
            Output first;
            Rows rows, again;
            assert(get(c.s, &first) == (n > 0));
            assert(get_vec(c.s, &rows) == (n > 0));
            assert(get_vec(c.s, &again) == (n > 0));
            drop_storage(c.s);
            for (int i = 0; i < n; ++i)
                if (c.owners[i]) drop_label(c.owners[i]);
            if (!n) continue;
            assert(rows.len == (size_t)n && again.len == rows.len);
            assert(rows.data && again.data && rows.data != again.data);
            check_owner(&first, 0, mode != 0);
            for (int pass = 0; pass < 2; ++pass) {
                Rows batch = pass ? again : rows;
                for (int i = 0; i < n; ++i)
                    check_owner(&batch.data[i], i, mode == 1 || (mode == 2 && i % 2 == 0));
                start();
                free_rows(batch);
                check_frees(1);
            }
        }
    }
}
