// Adapted from ../storage/driver.c for the two shipped perftest-c ABIs.
#define _GNU_SOURCE
#include "bindings.h"
#include <assert.h>
#include <dlfcn.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#ifdef NDEBUG
#error "The benchmark requires assertions"
#endif

enum { BATCH = 16 };
static char text[BATCH][32];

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
#define get storage_get
#define drop_row payload_drop
#define new_label string_new
#define label_len string_len

static bool read_batch(Storage *s, Batch *b, View *v) {
    if (!storage_get_vec(s, &b->data, &b->len)) return false;
    *v = *b;
    return true;
}

static void drop_batch(Batch *b) {
    for (size_t j = 0; j < b->len; ++j)
        if (b->data[j].label) payload_drop(&b->data[j]);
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
#define get labelled_storage_get
#define drop_row labelled_drop_payload
#define drop_batch labelled_drop_batch
#define label_len labelled_string_len

static Label *new_label(const char *s) {
    return labelled_string_new((labelled_buffer){(const uint8_t *)s, strlen(s)});
}

static void put(Storage *s, const Row *rows, size_t n) {
    labelled_storage_put_slice(s, (View){rows, n});
}

static bool read_batch(Storage *s, Batch *b, View *v) {
    if (!labelled_storage_get_vec(s, b)) return false;
    *v = labelled_batch_view(b);
    return true;
}
#endif

typedef struct {
    Storage *s;
    Row input[BATCH];
    Label *owners[BATCH];
    size_t n;
    bool labelled;
} Case;

static Row row(int i, bool labelled) {
    return (Row){7 + i, -3 - i, i + 0.25, !(i % 2), labelled ? new_label(text[i]) : NULL};
}

static void check(const Row *p, int i, bool labelled) {
    assert(p->id == 7 + i && p->seq == -3 - i);
    assert(p->value == i + 0.25 && p->flag == !(i % 2));
    assert((p->label != NULL) == labelled);
    if (labelled) assert(label_len(p->label) == strlen(text[i]));
}

static void prepare(Case *c) {
    c->s = create();
    for (size_t i = 0; i < c->n; ++i) {
        c->input[i] = row(i, c->labelled);
        c->owners[i] = c->input[i].label;
    }
    put(c->s, c->input, c->n);
}

static void finish(Case *c) {
    for (size_t i = 0; i < c->n; ++i) {
        assert(c->input[i].label == c->owners[i]);
        check(&c->input[i], i, c->labelled);
        drop_row(&c->input[i]);
    }
    Row single;
    Batch a, b;
    View x = {0}, y = {0};
    assert(get(c->s, &single) == (c->n != 0));
    assert(read_batch(c->s, &a, &x) == (c->n != 0));
    assert(read_batch(c->s, &b, &y) == (c->n != 0));
    destroy(c->s);
    if (!c->n) return; // No initialized owners on absence.
    assert(x.len == c->n && y.len == c->n && x.data != y.data);
    for (size_t i = 0; i < c->n; ++i) {
        check(&x.data[i], i, c->labelled);
        if (c->labelled) assert(x.data[i].label != y.data[i].label);
    }
    if (c->labelled)
        assert(single.label != x.data[0].label && single.label != y.data[0].label);
    drop_batch(&a);
    check(&single, 0, c->labelled);
    drop_row(&single);
    for (size_t i = 0; i < c->n; ++i) check(&y.data[i], i, c->labelled);
    drop_batch(&b);
}

enum Op { TAKE = 1, GET, PUT_SLICE, GET_VEC };
static uint64_t run(Case *c, enum Op op, uint64_t calls) {
    uint64_t sum = 0;
    switch (op) {
    case TAKE:
        for (uint64_t i = 0; i < calls; ++i) {
            Row p = row(0, c->labelled);
            take(c->s, &p);
            assert(!p.label);
        }
        break;
    case GET:
        for (uint64_t i = 0; i < calls; ++i) {
            Row p;
            if (get(c->s, &p)) {
                sum += p.id;
                if (p.label) drop_row(&p);
            }
        }
        break;
    case PUT_SLICE:
        for (uint64_t i = 0; i < calls; ++i) put(c->s, c->input, c->n);
        break;
    case GET_VEC:
        for (uint64_t i = 0; i < calls; ++i) {
            Batch b;
            View v;
            if (read_batch(c->s, &b, &v)) {
                // Keep 0.5.1's per-row cleanup in the original traversal.
                for (size_t j = 0; j < v.len; ++j) {
                    sum += v.data[j].id;
#ifdef LEGACY
                    if (v.data[j].label) payload_drop(&v.data[j]);
#endif
                }
#ifdef LEGACY
                perftest_free(b.data);
#else
                drop_batch(&b);
#endif
            }
        }
        break;
    }
    return sum;
}

static void verify(void) {
    // Distinct lengths expose reordered labels even with a length-only API.
    for (int i = 0; i < BATCH; ++i) snprintf(text[i], sizeof(text[i]), "%0*d", i + 1, i);
    for (int label = 0; label <= 1; ++label) {
        for (int op = TAKE; op <= GET_VEC; ++op) {
            Case c = {.n = op <= GET ? 1 : BATCH, .labelled = label};
            prepare(&c);
            assert(run(&c, op, 2) == (op == GET ? 14 : op == GET_VEC ? 464 : 0));
            finish(&c);
        }
        Case empty = {.n = 0, .labelled = label};
        prepare(&empty);
        Row p = row(0, label);
        take(empty.s, &p);
        assert(!p.label);
        run(&empty, PUT_SLICE, 2);
        assert(run(&empty, GET_VEC, 2) == 0);
        finish(&empty);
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
    assert(dladdr((void *)get, &lib));
    puts(lib.dli_fname);
    for (int i = 0; i < BATCH; i++)
        snprintf(text[i], sizeof(text[i]), "hello, row %02d", i);
    if (argc == 1) {
        verify();
        return 0;
    }
    assert(argc == 5);
    enum Op op = atoi(argv[1]);
    Case c = {.n = atoi(argv[2]), .labelled = atoi(argv[3])};
    assert(c.n <= BATCH && op >= TAKE && op <= GET_VEC);
    prepare(&c);
    uint64_t expected = 0;
    if (op == GET || op == GET_VEC)
        for (size_t i = 0; i < c.n; i++) expected += 7 + i;
    assert(run(&c, op, 100) == 100 * expected);
#ifdef COUNT
    uint64_t v[4];
    start();
    uint64_t sum = run(&c, op, 1000);
    stop(v);
    assert(sum == expected * 1000 && v[0] == v[3]);
    for (int i = 0; i < 4; i++) assert(v[i] % 1000 == 0);
    printf("%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64 "\n",
           v[0]/1000, v[1]/1000, v[2]/1000, v[3]/1000);
#else
    uint64_t calls = 1, wall, cpu, sum;
    uint64_t target = strtoull(argv[4], NULL, 10) * 1000000;
    do {
        uint64_t t = now(CLOCK_MONOTONIC);
        sum = run(&c, op, calls);
        wall = now(CLOCK_MONOTONIC) - t;
        assert(sum == expected * calls);
        if (wall < target / 2) calls *= 2;
    } while (wall < target / 2);
    calls *= 2;
    cpu = now(CLOCK_THREAD_CPUTIME_ID);
    wall = now(CLOCK_MONOTONIC);
    sum = run(&c, op, calls);
    wall = now(CLOCK_MONOTONIC) - wall;
    cpu = now(CLOCK_THREAD_CPUTIME_ID) - cpu;
    assert(sum == expected * calls);
    printf("%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64 "\n", calls, wall, cpu, sum);
#endif
    finish(&c);
}
