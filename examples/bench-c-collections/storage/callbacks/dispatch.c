#define _GNU_SOURCE
#include "bindings.h"
#include <assert.h>
#include <dlfcn.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>

#ifdef LEGACY
typedef payload_t Row;
typedef storage_t Storage;
typedef payload_handler_t Item;
typedef payload_vec_handler_t Batch;
#define new_storage storage_new
#define drop_storage storage_drop
#define drop_row payload_drop
#define drop_item payload_handler_drop
#define drop_batch payload_vec_handler_drop
#define dispatch_item storage_callback
#define dispatch_batch storage_callback_vec
#define label_len string_len
#define new_label() string_new("hello, row 00")
#else
typedef labelled_payload Row;
typedef labelled_storage Storage;
typedef labelled_item_handler Item;
typedef labelled_batch_handler Batch;
#define new_storage labelled_storage_new
#define drop_storage labelled_drop_storage
#define drop_row labelled_drop_payload
#define drop_item labelled_drop_item_handler
#define drop_batch labelled_drop_batch_handler
#define dispatch_item labelled_storage_callback
#define dispatch_batch labelled_storage_callback_vec
#define label_len labelled_string_len
#define new_label() labelled_string_new((labelled_buffer){(const uint8_t *)"hello, row 00", 13})
#endif

enum { ITEM = 5, BATCH = 6, ROWS = 16 };

typedef struct {
    Storage *storage;
    Item *item;
    Batch *batch;
    uint64_t sum, deliveries, drops;
} Case;

static uint64_t read_row(const Row *row) {
    return row->id + (row->label ? label_len(row->label) : 0);
}

#ifdef LEGACY
static void item(const Row *row, void *context) {
#else
static void item(void *context, const Row *row) {
#endif
    Case *c = context;
    ++c->deliveries;
    c->sum += read_row(row);
}

#ifdef LEGACY
static void batch(const Row *rows, uintptr_t len, void *context) {
#else
static void batch(void *context, labelled_payload_slice_view view) {
    const Row *rows = view.data;
    size_t len = view.len;
#endif
    Case *c = context;
    ++c->deliveries;
    for (size_t i = 0; i < len; ++i) c->sum += (i + 1) * read_row(&rows[i]);
}

static void drop_context(void *context) {
    ++((Case *)context)->drops;
}

static uint64_t prepare(Case *c, int op, size_t n, int present) {
    assert((op == ITEM && n == 1) || (op == BATCH && n == ROWS));
    c->storage = new_storage();
    Row rows[ROWS];
    uint64_t expected = 0;
    for (size_t i = 0; i < n; ++i) {
        rows[i] = (Row){7 + (int)i, -3 - (int)i, i + 0.25, !(i % 2), present ? new_label() : NULL};
        expected += (i + 1) * (7 + i + 13 * present);
    }
#ifdef LEGACY
    storage_put_slice(c->storage, rows, n);
    if (op == ITEM)
        c->item = payload_handler_new((closure_payload_t){c, item, drop_context});
    else
        c->batch = payload_vec_handler_new((closure_payload_vec_t){c, batch, drop_context});
#else
    labelled_storage_put_slice(c->storage, (labelled_payload_slice_view){rows, n});
    if (op == ITEM)
        c->item = labelled_item_handler_new((labelled_item_handler_new_f){item, c, drop_context});
    else
        c->batch = labelled_batch_handler_new((labelled_batch_handler_new_f){batch, c, drop_context});
#endif
    for (size_t i = 0; i < n; ++i) drop_row(&rows[i]);
    assert(!c->deliveries && !c->drops);
    return expected;
}

static void finish(Case *c) {
    assert(!c->drops);
    if (c->item) drop_item(c->item);
    else drop_batch(c->batch);
    drop_storage(c->storage);
    assert(c->drops == 1);
}

// Both ABIs lend all fields and the entire slice. No per-delivery owner escapes.
static void run(Case *c, uint64_t calls) {
    c->sum = c->deliveries = 0;
    if (c->item) {
        for (uint64_t i = 0; i < calls; ++i) dispatch_item(c->storage, c->item);
    } else {
        for (uint64_t i = 0; i < calls; ++i) dispatch_batch(c->storage, c->batch);
    }
}

#ifdef COUNT
extern void start(void);
extern void stop(uint64_t *out);
#else
static uint64_t now(clockid_t clock) {
    struct timespec t;
    assert(clock_gettime(clock, &t) == 0);
    return (uint64_t)t.tv_sec * 1000000000 + t.tv_nsec;
}
#endif

int main(int argc, char **argv) {
    Dl_info lib;
    assert(dladdr((void *)dispatch_item, &lib));
    puts(lib.dli_fname);
    if (argc == 1) {
        for (int op = ITEM; op <= BATCH; ++op) {
            for (int present = 0; present <= 1; ++present) {
                Case c = {0};
                uint64_t expected = prepare(&c, op, op == ITEM ? 1 : ROWS, present);
                run(&c, 2);
                assert(c.deliveries == 2 && c.sum == 2 * expected);
                finish(&c);
            }
        }
        return 0;
    }
    assert(argc == 5);
    Case c = {0};
    uint64_t expected = prepare(&c, atoi(argv[1]), atoi(argv[2]), atoi(argv[3]));
    run(&c, 100);
    assert(c.deliveries == 100 && c.sum == 100 * expected);
#ifdef COUNT
    uint64_t v[4];
    // Prove the counter sees Rust's allocator even for allocation-free dispatch.
    start();
    Row probe = {.label = new_label()};
    drop_row(&probe);
    stop(v);
    assert(v[0] >= 2 && v[2] >= 37 && v[0] == v[3]);
    start();
    run(&c, 1000);
    stop(v);
    assert(c.deliveries == 1000 && c.sum == expected * 1000 && v[0] == v[3]);
    for (int i = 0; i < 4; ++i) assert(v[i] % 1000 == 0);
    printf("%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64 "\n",
           v[0]/1000, v[1]/1000, v[2]/1000, v[3]/1000);
#else
    uint64_t calls = 1, wall, cpu;
    uint64_t target = strtoull(argv[4], NULL, 10) * 1000000;
    do {
        wall = now(CLOCK_MONOTONIC);
        run(&c, calls);
        wall = now(CLOCK_MONOTONIC) - wall;
        assert(c.deliveries == calls && c.sum == expected * calls);
        if (wall < target / 2) calls *= 2;
    } while (wall < target / 2);
    calls *= 2;
    cpu = now(CLOCK_THREAD_CPUTIME_ID);
    wall = now(CLOCK_MONOTONIC);
    run(&c, calls);
    wall = now(CLOCK_MONOTONIC) - wall;
    cpu = now(CLOCK_THREAD_CPUTIME_ID) - cpu;
    assert(c.deliveries == calls && c.sum == expected * calls);
    printf("%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64 "\n", calls, wall, cpu, c.sum);
#endif
    finish(&c);
}
