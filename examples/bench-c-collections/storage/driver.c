// Adapted from perftest-c/c/perftest.c and bench-c-collections/driver.c.
#define _GNU_SOURCE
#include "bindings.h"
#include <assert.h>
#include <dlfcn.h>
#include <inttypes.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <time.h>

enum { BATCH = 16 };
static char text[BATCH][32];

#ifdef LEGACY
typedef storage_t Storage;
typedef string_t Label;
typedef payload_t Input;
typedef payload_t Output;
typedef struct { Output *data; size_t len; } Rows;
#define new_storage storage_new
#define drop_storage storage_drop
#define scalar control
#define new_label string_new
#define matches string_matches
#define get storage_get
#define ID(p) ((p).id)
#define LABEL(p) ((p).label)

static void take(Storage *s, Label *label) {
    Input p = {7, -3, 0.25, true, label};
    storage_put_by_take(s, &p);
}
static void put(Storage *s, Input *rows, size_t n) {
    storage_put_slice(s, rows, n);
}
static int get_vec(Storage *s, Rows *rows) {
    return storage_get_vec(s, &rows->data, &rows->len);
}
static void release(Output *p) {
    if (p->label) payload_drop(p);
}
#define free_rows(rows) perftest_free((rows).data)
#define drop_label string_drop
#else
typedef bench_storage Storage;
typedef bench_label Label;
typedef bench_storage_put_slice_p1_w2_row Input;
typedef bench_storage_get_vec_ret_w2_row Output;
typedef bench_storage_get_vec_ret_w2_rows Rows;
#define new_storage bench_storage_new
#define drop_storage bench_drop_storage
#define scalar bench_control
#define ID(p) ((p).v0)
#define LABEL(p) ((p).v4)
#define get_vec bench_storage_get_vec
#define free_rows bench_storage_get_vec_ret_w2_rows_free
#define drop_label bench_drop_label

static bench_buffer buffer(const char *s) {
    return (bench_buffer){(const uint8_t *)s, strlen(s)};
}
static Label *new_label(const char *s) {
    return bench_string_new(buffer(s));
}
static bool matches(const Label *p, const char *s) {
    return bench_string_matches(p, buffer(s));
}
static void take(Storage *s, Label *label) {
    bench_storage_put_by_take(s, 7, -3, 0.25, true, label);
}
static void put(Storage *s, Input *rows, size_t n) {
    bench_storage_put_slice(s, (bench_storage_put_slice_p1_w2_rows){rows, n});
}
static int get(Storage *s, Output *p) {
    return bench_storage_get(s, &p->v0, &p->v1, &p->v2, &p->v3, &p->v4);
}
static void release(Output *p) {
    if (p->v4) drop_label(p->v4);
}
#endif

static void check_row(Output p, int i, bool labelled) {
    assert(ID(p) == 7 + i);
#ifdef LEGACY
    assert(p.seq == -3 - i && p.value == i + 0.25 && p.flag == !(i % 2));
#else
    assert(p.v1 == -3 - i && p.v2 == i + 0.25 && p.v3 == !(i % 2));
#endif
    assert((LABEL(p) != NULL) == labelled);
    if (labelled) assert(matches(LABEL(p), text[i]));
}

static void check_storage(Storage *s, size_t n, bool labelled) {
    Output p;
    Rows rows;
    assert(get(s, &p) == (n != 0));
    assert(get_vec(s, &rows) == (n != 0));
    if (!n) return; // Absent outputs may be uninitialized.
    assert(rows.len == n && rows.data);
    check_row(p, 0, labelled);
    release(&p);
    for (size_t i = 0; i < n; i++) {
        check_row(rows.data[i], i, labelled);
        release(&rows.data[i]);
    }
    free_rows(rows);
}

typedef struct {
    Storage *s;
    Input input[BATCH];
    Label *owners[BATCH];
    size_t n;
    bool labelled;
} Case;

static void prepare(Case *c) {
    c->s = new_storage();
    for (int i = 0; i < (int)c->n; i++) {
        c->owners[i] = c->labelled ? new_label(text[i]) : NULL;
        c->input[i] = (Input){7 + i, -3 - i, i + 0.25, !(i % 2), c->owners[i]};
    }
    put(c->s, c->input, c->n);
}

static void finish(Case *c) {
    for (size_t i = 0; i < c->n; i++) {
        assert(LABEL(c->input[i]) == c->owners[i]);
        if (c->owners[i]) {
            assert(matches(c->owners[i], text[i]));
            drop_label(c->owners[i]);
        }
    }
    check_storage(c->s, c->n, c->labelled);
    drop_storage(c->s);
}

static void verify(void) {
    assert(scalar(37) == 37);
    for (int labelled = 0; labelled <= 1; labelled++) {
        Case c = {.n = BATCH, .labelled = labelled};
        prepare(&c);
        check_storage(c.s, BATCH, labelled);
        put(c.s, c.input, 0);
        check_storage(c.s, 0, labelled);
#ifdef LEGACY
        Input p = {7, -3, 0.25, true, labelled ? new_label(text[0]) : NULL};
        storage_put_by_take(c.s, &p);
        assert(!p.label);
#else
        take(c.s, labelled ? new_label(text[0]) : NULL);
#endif
        check_storage(c.s, 1, labelled);
        put(c.s, c.input, BATCH);
        finish(&c);
    }
}

enum Op { CONTROL, TAKE, GET, PUT_SLICE, GET_VEC };
static uint64_t run(Case *c, enum Op op, uint64_t calls) {
    uint64_t sum = 0;
    switch (op) {
    case CONTROL:
        for (uint64_t i = 0; i < calls; i++) sum += scalar(7);
        break;
    case TAKE:
        for (uint64_t i = 0; i < calls; i++)
            take(c->s, c->labelled ? new_label(text[0]) : NULL);
        break;
    case GET:
        for (uint64_t i = 0; i < calls; i++) {
            Output p;
            if (get(c->s, &p)) {
                sum += ID(p);
                release(&p);
            }
        }
        break;
    case PUT_SLICE:
        for (uint64_t i = 0; i < calls; i++) put(c->s, c->input, c->n);
        break;
    case GET_VEC:
        for (uint64_t i = 0; i < calls; i++) {
            Rows rows;
            if (get_vec(c->s, &rows)) {
                for (size_t j = 0; j < rows.len; j++) {
                    sum += ID(rows.data[j]);
                    release(&rows.data[j]);
                }
                free_rows(rows);
            }
        }
        break;
    }
    return sum;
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
    assert(dladdr((void *)scalar, &lib));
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
    assert(c.n <= BATCH && op <= GET_VEC);
    prepare(&c);
    uint64_t expected = op == CONTROL ? 7 : 0;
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
