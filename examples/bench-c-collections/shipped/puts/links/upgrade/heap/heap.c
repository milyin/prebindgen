// The perftest-c put_vec caller with the shipped sampler's timing protocol.
#define _GNU_SOURCE
#include "bindings.h"
#include <assert.h>
#include <dlfcn.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>

#ifdef NDEBUG
#error "The benchmark requires assertions"
#endif

static const char text[] = "hello, payload";
enum { N = 16 };

#ifdef LEGACY
typedef storage_t Storage;
typedef payload_t Row;
typedef string_t Label;
typedef struct { Row *data; uintptr_t len; } Batch;
typedef Batch View;
#define create storage_new
#define destroy storage_drop
#define take storage_put_by_take
#define put storage_put_slice
#define new_label() string_new(text)
#define drop_label string_drop
#define label_len string_len

static bool read_batch(Storage *s, Batch *out, View *view) {
    if (!storage_get_vec(s, &out->data, &out->len)) return false;
    *view = *out;
    return true;
}

static void drop_batch(Batch *b) {
    for (size_t i = 0; i < b->len; i++) payload_drop(&b->data[i]);
    perftest_free(b->data);
}
#else
typedef labelled_storage Storage;
typedef labelled_payload Row;
typedef labelled_string Label;
typedef labelled_batch Batch;
typedef labelled_payload_slice_view View;
#define create labelled_storage_new
#define destroy labelled_drop_storage
#define take labelled_storage_put_by_take
#define new_label() labelled_string_new((labelled_buffer){(const uint8_t *)text, sizeof text - 1})
#define drop_label labelled_drop_string
#define label_len labelled_string_len
#define drop_batch labelled_drop_batch

static void put(Storage *s, const Row *batch, size_t n) {
    labelled_storage_put_slice(s, (View){batch, n});
}

static bool read_batch(Storage *s, Batch *out, View *view) {
    if (!labelled_storage_get_vec(s, out)) return false;
    *view = labelled_batch_view(out);
    return true;
}
#endif

static Row *make_batch(size_t n, bool labelled) {
    Row *batch = malloc(n * sizeof *batch);
    assert(batch || !n);
    for (size_t i = 0; i < n; i++)
        batch[i] = (Row){(int64_t)i, (int32_t)i, 3.5, true, labelled ? new_label() : NULL};
    return batch;
}

static void free_batch(Row *batch, size_t n) {
    for (size_t i = 0; i < n; i++)
        if (batch[i].label) drop_label(batch[i].label);
    free(batch);
}

static void check(const Row *rows, size_t n, bool labelled) {
    for (size_t i = 0; i < n; i++) {
        const Row *p = &rows[i];
        assert(p->id == (int64_t)i && p->seq == (int32_t)i && p->value == 3.5 && p->flag);
        assert((p->label != NULL) == labelled);
        if (labelled) {
            assert(label_len(p->label) == sizeof text - 1);
            for (size_t j = 0; j < i; j++) assert(rows[j].label != p->label);
        }
    }
}

static void verify(void) {
    Storage *s = create();
    Batch saved[2], other;
    View views[2], copy;
    for (int pass = 0; pass < 2; pass++) {
        bool labelled = pass == 0;
        Row *batch = make_batch(N, labelled);
        Label *owners[N];
        for (size_t i = 0; i < N; i++) owners[i] = batch[i].label;
        for (int r = 0; r < 2; r++) {
            put(s, batch, N);
            check(batch, N, labelled);
            for (size_t i = 0; i < N; i++) assert(owners[i] == batch[i].label);
        }
        free_batch(batch, N);
        assert(read_batch(s, &saved[pass], &views[pass]) && views[pass].len == N);
        assert(read_batch(s, &other, &copy) && copy.len == N);
        assert(copy.data != views[pass].data);
        check(copy.data, N, labelled);
        if (labelled)
            for (size_t i = 0; i < N; i++) assert(copy.data[i].label != views[pass].data[i].label);
        drop_batch(&other);
    }
    put(s, NULL, 0);
    assert(!read_batch(s, &other, &copy));
    destroy(s);
    for (int pass = 0; pass < 2; pass++) {
        check(views[pass].data, N, pass == 0);
        drop_batch(&saved[pass]);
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

static uint64_t run(Storage *s, Row *batch, size_t n, uint64_t calls, uint64_t *cpu) {
    uint64_t begin = now(CLOCK_THREAD_CPUTIME_ID);
    uint64_t wall = now(CLOCK_MONOTONIC);
    for (uint64_t i = 0; i < calls; i++) put(s, batch, n);
    wall = now(CLOCK_MONOTONIC) - wall;
    *cpu = now(CLOCK_THREAD_CPUTIME_ID) - begin;
    return wall;
}

// Restore the last callback.null or put_vec.str result after calibration.
static void prior(Storage *s, size_t n, bool labelled) {
    if (labelled) {
        Row last = {55, 5, 3.5, true, NULL};
        take(s, &last);
    } else {
        Row *previous = make_batch(n, true);
        put(s, previous, n);
        free_batch(previous, n);
    }
}
#endif

int main(int argc, char **argv) {
    Dl_info lib;
#ifdef LEGACY
    assert(dladdr((void *)storage_put_slice, &lib));
#else
    assert(dladdr((void *)labelled_storage_put_slice, &lib));
#endif
    puts(lib.dli_fname);
    if (argc == 1) {
        verify();
        return 0;
    }
    assert(argc == 5 && atoi(argv[1]) == 3);
    size_t n = strtoull(argv[2], NULL, 10);
    bool labelled = atoi(argv[3]);
    assert(n <= N);
    Storage *s = create();
#ifdef COUNT
    uint64_t setup[4], cleanup[4];
    start();
#endif
    Row *batch = make_batch(n, labelled);
#ifdef COUNT
    stop(setup);
    // malloc(0) is implementation-defined. Only the populated input is compared.
    if (n) {
        assert(setup[0] == 1 + 2 * n * labelled && !setup[1] && !setup[3]);
        assert(setup[2] == n * (sizeof *batch + (24 + sizeof text - 1) * labelled));
    }
#endif
    for (int i = 0; i < 100; i++) put(s, batch, n);
#ifdef COUNT
    uint64_t v[4];
    start();
    for (int i = 0; i < 1000; i++) put(s, batch, n);
    stop(v);
    assert(v[0] == v[3]);
    for (int i = 0; i < 4; i++) assert(v[i] % 1000 == 0);
    printf("%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64 "\n",
           v[0]/1000, v[1]/1000, v[2]/1000, v[3]/1000);
#else
    uint64_t calls = 1, cpu, wall;
    uint64_t target = strtoull(argv[4], NULL, 10) * 1000000;
    while (run(s, batch, n, calls, &cpu) < target / 2) calls *= 2;
    calls *= 2;
    prior(s, n, labelled);
    wall = run(s, batch, n, calls, &cpu);
    printf("%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",0\n", calls, wall, cpu);
#endif
    check(batch, n, labelled);
#ifdef COUNT
    start();
#endif
    free_batch(batch, n);
#ifdef COUNT
    stop(cleanup);
    assert(!cleanup[0] && !cleanup[1] && !cleanup[2] && cleanup[3] == setup[0]);
#endif
    destroy(s);
}
