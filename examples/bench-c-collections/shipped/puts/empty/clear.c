// Included before main in a separate copy of the shipped driver.
static void check_clear(void) {
    for (int null_view = 0; null_view <= 1; ++null_view) {
        Case c = {.n = BATCH, .labelled = true};
        prepare(&c);
        const Row *data = null_view ? NULL : c.input;
        Row first;
        Batch batch;
        View view;
        assert(get(c.s, &first));
        check(&first, 0, true);
        drop_row(&first);

#ifdef COUNT
        uint64_t counts[4];
        start();
#endif
        put(c.s, data, 0);
#ifdef COUNT
        stop(counts);
        // Release one vector, 16 boxes and 16 string buffers.
        assert(!counts[0] && !counts[1] && !counts[2] && counts[3] == 33);
#endif
        assert(!get(c.s, &first) && !read_batch(c.s, &batch, &view));
        put(c.s, data, 0);
        assert(!get(c.s, &first) && !read_batch(c.s, &batch, &view));

        put(c.s, c.input, c.n);
        finish(&c);
    }
}
