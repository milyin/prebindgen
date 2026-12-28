// Inserted before main in an untimed copy of the two-ABI driver.
static void check_mixed(void) {
    Storage *s = create();
    Row input[BATCH], first;
    Batch snapshot, empty;
    View rows, absent;
    for (int i = 0; i < BATCH; ++i) {
        if (i % 3 == 1) text[i][0] = 0;
        input[i] = row(i, i % 3 != 2);
    }
    for (int pass = 0; pass < 2; ++pass) put(s, input, BATCH);
    for (int i = 0; i < BATCH; ++i) drop_row(&input[i]);
    assert(read_batch(s, &snapshot, &rows));
    put(s, NULL, 0);
    assert(!get(s, &first) && !read_batch(s, &empty, &absent));
    destroy(s);

    assert(rows.len == BATCH);
    for (int i = 0; i < BATCH; ++i) check(&rows.data[i], i, i % 3 != 2);
    drop_batch(&snapshot);
}
