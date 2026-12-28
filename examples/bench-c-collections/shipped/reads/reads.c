// The 0.5.1 get loops and their migration, with separate conditional controls.
#define _GNU_SOURCE
#include "bindings.h"
#include <assert.h>
#include <dlfcn.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>

#ifdef NDEBUG
#error "Run with ownership and checksum checks enabled"
#endif

enum { SINGLE = 2, VECTOR = 4, CONDITIONAL = 7, CONDITIONAL_VEC = 8, ROWS = 16 };
#define TEXT "hello, payload"

#ifdef LEGACY
typedef storage_t Storage;
typedef payload_t Row;
typedef struct { Row *data; uintptr_t len; } Batch;
typedef Batch View;
#define create storage_new
#define destroy storage_drop
#define take storage_put_by_take
#define get storage_get
#define drop_row payload_drop
#define length string_len
#define new_label() string_new(TEXT)

static inline bool get_batch(Storage *s, Batch *b, View *v) {
    b->data = NULL;
    b->len = 0;
    if (!storage_get_vec(s, &b->data, &b->len)) return false;
    *v = *b;
    return true;
}
#else
typedef labelled_storage Storage;
typedef labelled_payload Row;
typedef labelled_batch Batch;
typedef labelled_payload_slice_view View;
#define create labelled_storage_new
#define destroy labelled_drop_storage
#define take labelled_storage_put_by_take
#define get labelled_storage_get
#define drop_row labelled_drop_payload
#define length labelled_string_len
#define new_label() labelled_string_new((labelled_buffer){(const uint8_t *)TEXT, sizeof TEXT - 1})

static inline bool get_batch(Storage *s, Batch *b, View *v) {
    if (!labelled_storage_get_vec(s, b)) return false;
    *v = labelled_batch_view(b);
    return true;
}
#endif

// Only the separate count executable records cleanup calls, including null rows.
#ifdef COUNT
extern void start(void);
extern void stop(uint64_t *out);
static uint64_t row_drops, batch_drops;
#endif

static inline void release_row(Row *p) {
#ifdef COUNT
    ++row_drops;
#endif
    drop_row(p);
}

static inline void release_block(Batch *b) {
#ifdef COUNT
    ++batch_drops;
#endif
#ifdef LEGACY
    perftest_free(b->data);
#else
    labelled_drop_batch(b);
#endif
}

typedef void Loop(Storage *, uint64_t, uint64_t *);
// Give each hot loop a stable symbol and the same entry offset for inspection.
#define ENTRY static __attribute__((noipa, aligned(64))) void

ENTRY single(Storage *s, uint64_t calls, uint64_t *sum) {
    for (uint64_t i = 0; i < calls; ++i) {
        Row p;
        if (get(s, &p)) {
            *sum += p.id;
            release_row(&p);
        }
    }
}

ENTRY conditional(Storage *s, uint64_t calls, uint64_t *sum) {
    for (uint64_t i = 0; i < calls; ++i) {
        Row p;
        if (get(s, &p)) {
            *sum += p.id;
            if (p.label) release_row(&p);
        }
    }
}

#ifdef LEGACY
// Traverse the actual out parameters as in bench_get_vec. Copying them into
// a view lets GCC cache the pointer and bound across calls to payload_drop.
static inline void legacy_batch(Storage *s, uint64_t calls, uint64_t *sum, bool skip_null) {
    for (uint64_t i = 0; i < calls; ++i) {
        Batch rows = {0};
        if (storage_get_vec(s, &rows.data, &rows.len)) {
            for (uintptr_t j = 0; j < rows.len; ++j) {
                *sum += rows.data[j].id;
                if (!skip_null || rows.data[j].label) release_row(&rows.data[j]);
            }
            release_block(&rows);
        }
    }
}

ENTRY vector(Storage *s, uint64_t calls, uint64_t *sum) {
    legacy_batch(s, calls, sum, false);
}

ENTRY conditional_vec(Storage *s, uint64_t calls, uint64_t *sum) {
    legacy_batch(s, calls, sum, true);
}
#else
ENTRY vector(Storage *s, uint64_t calls, uint64_t *sum) {
    for (uint64_t i = 0; i < calls; ++i) {
        Batch b;
        View rows;
        if (get_batch(s, &b, &rows)) {
            for (size_t j = 0; j < rows.len; ++j) *sum += rows.data[j].id;
            release_block(&b);
        }
    }
}

// The earlier shipped control already released the whole batch once.
#define conditional_vec vector
#endif

static Storage *seed(bool one, bool label) {
    Storage *s = create();
    if (one) {
        Row p = {55, 5, 3.5, true, label ? new_label() : NULL};
        take(s, &p);
        assert(!p.label);
    } else {
        Row rows[ROWS];
        for (int i = 0; i < ROWS; ++i)
            rows[i] = (Row){i, i, 3.5, true, label ? new_label() : NULL};
#ifdef LEGACY
        storage_put_slice(s, rows, ROWS);
#else
        labelled_storage_put_slice(s, (View){rows, ROWS});
#endif
        for (int i = 0; i < ROWS; ++i) drop_row(&rows[i]);
    }
    return s;
}

static void check(const Row *p, bool one, int i, bool label) {
    assert(p->id == (one ? 55 : i) && p->seq == (one ? 5 : i));
    assert(p->value == 3.5 && p->flag);
    assert(label ? p->label && length(p->label) == sizeof TEXT - 1 : !p->label);
}

static void check_batch(Batch *b, View v, bool one, bool label) {
    for (size_t i = 0; i < v.len; ++i) {
        check(&v.data[i], one, i, label);
#ifdef LEGACY
        drop_row(&v.data[i]);
#endif
    }
    release_block(b);
}

static void finish(Storage *s, bool one, bool label) {
    Row p, q;
    Batch a, b;
    View x, y;
    assert(get(s, &p) && get(s, &q));
    assert(get_batch(s, &a, &x) && get_batch(s, &b, &y));
    destroy(s);
    assert(x.len == (one ? 1 : ROWS) && y.len == x.len && x.data != y.data);
    if (label) {
        assert(p.label != q.label);
        for (size_t i = 0; i < x.len; ++i) {
            assert(p.label != x.data[i].label && p.label != y.data[i].label);
            assert(q.label != x.data[i].label && q.label != y.data[i].label);
            assert(x.data[i].label != y.data[i].label);
        }
    }
    check(&p, one, 0, label);
    drop_row(&p);
    check_batch(&a, x, one, label);
    check(&q, one, 0, label);
    drop_row(&q);
    check_batch(&b, y, one, label);
}

#ifndef COUNT
static uint64_t now(clockid_t clock) {
    struct timespec t;
    assert(clock_gettime(clock, &t) == 0);
    return (uint64_t)t.tv_sec * 1000000000 + t.tv_nsec;
}
#endif

static void exercise(Loop *loop, bool one, bool label, unsigned ms) {
    Storage *s = seed(one, label);
    uint64_t sum = 0, expected = one ? 55 : 120;
    loop(s, 100, &sum);
    assert(sum == 100 * expected);
    if (ms) {
#ifdef COUNT
        uint64_t v[4];
        row_drops = batch_drops = sum = 0;
        start();
        loop(s, 1000, &sum);
        stop(v);
        assert(sum == 1000 * expected && v[0] == v[3]);
        assert(batch_drops == (one ? 0 : 1000));
        unsigned rows = one && (loop == single || label);
#ifdef LEGACY
        if (!one && (loop == vector || label)) rows = ROWS;
#endif
        assert(row_drops == 1000 * rows);
        for (int i = 0; i < 4; ++i) assert(v[i] % 1000 == 0);
        printf("%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64 "\n",
               v[0]/1000, v[1]/1000, v[2]/1000, v[3]/1000);
#else
        uint64_t calls = 1, wall, cpu;
        do {
            sum = 0;
            wall = now(CLOCK_MONOTONIC);
            loop(s, calls, &sum);
            wall = now(CLOCK_MONOTONIC) - wall;
            assert(sum == calls * expected);
            calls *= 2;
        } while (wall < (uint64_t)ms * 500000);
        sum = 0;
        cpu = now(CLOCK_THREAD_CPUTIME_ID);
        wall = now(CLOCK_MONOTONIC);
        loop(s, calls, &sum);
        wall = now(CLOCK_MONOTONIC) - wall;
        cpu = now(CLOCK_THREAD_CPUTIME_ID) - cpu;
        assert(sum == calls * expected);
        printf("%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64 "\n", calls, wall, cpu, sum);
#endif
    }
    finish(s, one, label);
}

int main(int argc, char **argv) {
    Dl_info lib;
    assert(dladdr((void *)get, &lib));
    puts(lib.dli_fname);
    Loop *loops[] = {[SINGLE] = single, [VECTOR] = vector,
                     [CONDITIONAL] = conditional, [CONDITIONAL_VEC] = conditional_vec};
    if (argc == 1) {
        Storage *empty = create();
        Row p;
        Batch b;
        View v;
        assert(!get(empty, &p) && !get_batch(empty, &b, &v));
        for (int op = SINGLE; op <= CONDITIONAL_VEC; ++op) {
            if (!loops[op]) continue;
            uint64_t sum = 0;
#ifdef COUNT
            row_drops = batch_drops = 0;
#endif
            loops[op](empty, 2, &sum);
            assert(!sum);
#ifdef COUNT
            assert(!row_drops && !batch_drops);
#endif
            for (int label = 0; label <= 1; ++label)
                exercise(loops[op], op == SINGLE || op == CONDITIONAL, label, 0);
        }
        destroy(empty);
        return 0;
    }
    assert(argc == 5);
    int op = atoi(argv[1]), label = atoi(argv[3]);
    assert(op >= SINGLE && op <= CONDITIONAL_VEC && loops[op]);
    bool one = op == SINGLE || op == CONDITIONAL;
    assert(atoi(argv[2]) == (one ? 1 : ROWS) && (label == 0 || label == 1));
#ifdef COUNT
    exercise(loops[op], one, label, 1);
#else
    assert(atoi(argv[4]) > 0);
    exercise(loops[op], one, label, atoi(argv[4]));
#endif
}
