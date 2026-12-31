#ifndef COUNT
static void start(void) {}
static void stop(uint64_t *counts) {
    for (size_t i = 0; i < 4; ++i) counts[i] = 0;
}
#endif

static const uint64_t *prefixes;
static uint64_t base;
static size_t observed, length;

static void observe(uint64_t sum) {
    assert(observed < length);
    assert(sum == base + prefixes[observed]);
    ++observed;
}

static void install(Storage *s, Row *rows, size_t n) {
#ifdef LEGACY
    storage_put_slice(s, rows, n);
#else
    labelled_storage_put_slice(s, (labelled_payload_slice_view){rows, n});
#endif
}

static void check(Case *c, const uint64_t *expected, size_t n) {
    prefixes = expected;
    length = n;
    for (size_t delivery = 0; delivery < 3; ++delivery) {
        base = c->sum;
        observed = 0;
        uint64_t deliveries = c->deliveries, counts[4];
        start();
        dispatch_batch(c->storage, c->batch);
        stop(counts);
        assert(c->deliveries == deliveries + 1 && c->drops == 0);
        assert(observed == n && c->sum == base + (n ? expected[n - 1] : 0));
        for (size_t i = 0; i < 4; ++i) assert(counts[i] == 0);
    }
}

static void replace(Case *c, const int *ids, const char *const *labels, size_t n) {
    Row *rows = calloc(n, sizeof(*rows));
    assert(rows);
    for (size_t i = 0; i < n; ++i) {
        rows[i].id = ids[i];
        if (!labels || !labels[i]) continue;
#ifdef LEGACY
        rows[i].label = string_new(labels[i]);
#else
        rows[i].label = labelled_string_new((labelled_buffer){
            (const uint8_t *)labels[i], strlen(labels[i])});
#endif
    }
    install(c->storage, rows, n);
    for (size_t i = 0; i < n; ++i) drop_row(&rows[i]);
    free(rows);
}

int main(void) {
    Dl_info lib;
    assert(dladdr((void *)dispatch_batch, &lib));
    puts(lib.dli_fname);
#ifdef COUNT
    uint64_t probe[4];
    start();
    Row row = {.label = new_label()};
    drop_row(&row);
    stop(probe);
    assert(probe[0] >= 2 && probe[2] >= 37 && probe[0] == probe[3]);
#endif
    const int ids[] = {7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22};
    const char *text[16];
    for (size_t i = 0; i < 16; ++i) text[i] = "hello, row 00";
    // Independent fixtures, with mixed prefix deltas of 7, 16, 15, 44 and 60.
    const uint64_t null[] = {7, 23, 50, 90, 145, 217, 308, 420,
                             555, 715, 902, 1118, 1365, 1645, 1960, 2312};
    const uint64_t labelled[] = {20, 62, 128, 220, 340, 490, 672, 888,
                                 1140, 1430, 1760, 2132, 2548, 3010, 3520, 4080};
    const int mixed_ids[] = {7, 8, 2, 10, 5};
    const char *mixed_labels[] = {NULL, NULL, "abc", "x", "1234567"};
    const uint64_t mixed[] = {7, 23, 38, 82, 142};

    Case c = {0};
    c.storage = new_storage();
#ifdef LEGACY
    c.batch = payload_vec_handler_new((closure_payload_vec_t){&c, batch, drop_context});
#else
    c.batch = labelled_batch_handler_new((labelled_batch_handler_new_f){batch, &c, drop_context});
#endif
    check(&c, NULL, 0);
    replace(&c, ids, NULL, 1);
    check(&c, null, 1);
    replace(&c, ids, text, 3);
    check(&c, labelled, 3);
    replace(&c, ids, NULL, 16);
    c.sum = 0;
    check(&c, null, 16);
    assert(c.sum == 3 * 2312);
    replace(&c, ids, text, 16);
    c.sum = 0;
    check(&c, labelled, 16);
    assert(c.sum == 3 * 4080);
    replace(&c, mixed_ids, mixed_labels, 5);
    c.sum = 0;
    check(&c, mixed, 5);
    Row vacant = {0};
    install(c.storage, &vacant, 0);
    check(&c, NULL, 0);
    assert(c.deliveries == 21 && c.sum == 3 * 142);
    finish(&c);
    puts("21 deliveries, every prefix matched, one context drop"
#ifdef COUNT
         ", zero dispatch allocations"
#endif
    );
}
