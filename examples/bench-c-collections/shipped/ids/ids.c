#define _GNU_SOURCE
#include "bindings.h"
#include <assert.h>
#include <dlfcn.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>

#ifdef NDEBUG
#error "The benchmark requires its checks"
#endif

#define TEXT "hello, payload"
enum { ITEM = 5, BATCH = 6, ROWS = 16 };

#ifdef LEGACY
typedef payload_t Row;
typedef storage_t Storage;
typedef payload_handler_t Item;
typedef payload_vec_handler_t Batch;
#define new_storage storage_new
#define drop_storage storage_drop
#define put_one storage_put_by_take
#define drop_row payload_drop
#define drop_item payload_handler_drop
#define drop_batch payload_vec_handler_drop
#define dispatch_item storage_callback
#define dispatch_batch storage_callback_vec
#define label_len string_len
#define new_label() string_new(TEXT)
#define ITEM_ARGS const Row *row, void *ctx
#define BATCH_ARGS const Row *rows, uintptr_t n, void *ctx
#define new_item(fn, ctx, drop) payload_handler_new((closure_payload_t){ctx, fn, drop})
#define new_batch(fn, ctx, drop) payload_vec_handler_new((closure_payload_vec_t){ctx, fn, drop})
#else
typedef labelled_payload Row;
typedef labelled_storage Storage;
typedef labelled_item_handler Item;
typedef labelled_batch_handler Batch;
#define new_storage labelled_storage_new
#define drop_storage labelled_drop_storage
#define put_one labelled_storage_put_by_take
#define drop_row labelled_drop_payload
#define drop_item labelled_drop_item_handler
#define drop_batch labelled_drop_batch_handler
#define dispatch_item labelled_storage_callback
#define dispatch_batch labelled_storage_callback_vec
#define label_len labelled_string_len
#define new_label() labelled_string_new((labelled_buffer){(const uint8_t *)TEXT, sizeof TEXT - 1})
#define ITEM_ARGS void *ctx, const Row *row
#define BATCH_ARGS void *ctx, labelled_payload_slice_view view
#define new_item(fn, ctx, drop) labelled_item_handler_new((labelled_item_handler_new_f){fn, ctx, drop})
#define new_batch(fn, ctx, drop) labelled_batch_handler_new((labelled_batch_handler_new_f){fn, ctx, drop})
#endif

// Only these two callbacks run in the measured loops.
static void on_payload(ITEM_ARGS) {
    *(uint64_t *)ctx += row->id;
}

static void on_payload_vec(BATCH_ARGS) {
#ifndef LEGACY
    const Row *rows = view.data;
    size_t n = view.len;
#endif
    for (size_t i = 0; i < n; ++i) *(uint64_t *)ctx += rows[i].id;
}

static Storage *seed(int op, int present) {
    Storage *s = new_storage();
    if (op == ITEM) {
        Row row = {55, 5, 3.5, true, present ? new_label() : NULL};
        put_one(s, &row);
        assert(!row.label);
    } else {
        Row rows[ROWS];
        for (int i = 0; i < ROWS; ++i)
            rows[i] = (Row){i, i, 3.5, true, present ? new_label() : NULL};
#ifdef LEGACY
        storage_put_slice(s, rows, ROWS);
#else
        labelled_storage_put_slice(s, (labelled_payload_slice_view){rows, ROWS});
#endif
        for (int i = 0; i < ROWS; ++i) drop_row(&rows[i]);
    }
    return s;
}

// Separate retained handlers check each loan while it is live. Only scalar
// observations survive the call, including when we replace the storage.
typedef struct {
    int present, calls, drops;
} Audit;

static void check_row(const Row *row, int id, int seq, int present) {
    assert(row->id == id && row->seq == seq && row->value == 3.5 && row->flag);
    assert(!!row->label == present);
    if (present) assert(label_len(row->label) == sizeof TEXT - 1);
}

static void check_item(ITEM_ARGS) {
    Audit *a = ctx;
    check_row(row, 55, 5, a->present);
    ++a->calls;
}

static void check_batch(BATCH_ARGS) {
#ifndef LEGACY
    const Row *rows = view.data;
    size_t n = view.len;
#endif
    Audit *a = ctx;
    assert(n == ROWS);
    for (int i = 0; i < ROWS; ++i) check_row(&rows[i], i, i, a->present);
    ++a->calls;
}

static void dropped(void *ctx) {
    ++((Audit *)ctx)->drops;
}

static void audit(int op) {
    Audit a = {0};
    Item *item = op == ITEM ? new_item(check_item, &a, dropped) : NULL;
    Batch *batch = op == BATCH ? new_batch(check_batch, &a, dropped) : NULL;
    for (int present = 0; present <= 1; ++present) {
        Storage *s = seed(op, present);
        a.present = present;
        for (int i = 0; i < 2; ++i) {
            if (item) dispatch_item(s, item);
            else dispatch_batch(s, batch);
            assert(a.calls == 2 * present + i + 1 && !a.drops);
        }
        drop_storage(s);
        assert(!a.drops);
    }
    if (item) drop_item(item);
    else drop_batch(batch);
    assert(a.drops == 1 && a.calls == 4);
}

static void dispatch(Storage *s, Item *item, Batch *batch, uint64_t calls) {
    if (item) {
        for (uint64_t i = 0; i < calls; ++i) dispatch_item(s, item);
    } else {
        for (uint64_t i = 0; i < calls; ++i) dispatch_batch(s, batch);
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

static void exercise(int op, int present, const char *target_ms) {
    Storage *s = seed(op, present);
    uint64_t sum = 0, expected = op == ITEM ? 55 : 120;
    Item *item = op == ITEM ? new_item(on_payload, &sum, NULL) : NULL;
    Batch *batch = op == BATCH ? new_batch(on_payload_vec, &sum, NULL) : NULL;
    dispatch(s, item, batch, 100);
    assert(sum == 100 * expected);
    if (target_ms) {
#ifdef COUNT
        uint64_t v[4];
        start();
        Row probe = {.label = new_label()};
        drop_row(&probe);
        stop(v);
        assert(v[0] >= 2 && v[2] >= 38 && v[0] == v[3]);
        sum = 0;
        start();
        dispatch(s, item, batch, 1000);
        stop(v);
        assert(sum == 1000 * expected);
        for (int i = 0; i < 4; ++i) assert(!v[i]);
        printf("%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64 "\n", v[0], v[1], v[2], v[3]);
#else
        uint64_t ms = strtoull(target_ms, NULL, 10);
        assert(ms);
        uint64_t calls = 1, wall, cpu;
        while (1) {
            sum = 0;
            wall = now(CLOCK_MONOTONIC);
            dispatch(s, item, batch, calls);
            wall = now(CLOCK_MONOTONIC) - wall;
            assert(sum == expected * calls);
            calls *= 2;
            if (wall >= ms * 500000) break;
        }
        sum = 0;
        cpu = now(CLOCK_THREAD_CPUTIME_ID);
        wall = now(CLOCK_MONOTONIC);
        dispatch(s, item, batch, calls);
        wall = now(CLOCK_MONOTONIC) - wall;
        cpu = now(CLOCK_THREAD_CPUTIME_ID) - cpu;
        assert(sum == expected * calls);
        printf("%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64 "\n", calls, wall, cpu, sum);
#endif
    }
    if (item) drop_item(item);
    else drop_batch(batch);
    drop_storage(s);
}

int main(int argc, char **argv) {
    Dl_info lib;
    assert(dladdr((void *)dispatch_item, &lib));
    puts(lib.dli_fname);
    if (argc == 1) {
        for (int op = ITEM; op <= BATCH; ++op) {
            audit(op);
            for (int present = 0; present <= 1; ++present) exercise(op, present, NULL);
        }
        return 0;
    }
    assert(argc == 5);
    int op = atoi(argv[1]), n = atoi(argv[2]), present = atoi(argv[3]);
    assert((op == ITEM && n == 1) || (op == BATCH && n == ROWS));
    assert(present == 0 || present == 1);
    exercise(op, present, argv[4]);
}
