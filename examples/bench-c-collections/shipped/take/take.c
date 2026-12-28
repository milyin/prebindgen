#define _GNU_SOURCE
#include "bindings.h"
#include <assert.h>
#include <dlfcn.h>
#include <inttypes.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#ifdef NDEBUG
#error "Transfer checks require assertions"
#endif

#ifdef LEGACY
typedef storage_t Storage;
typedef payload_t Row;
#define create storage_new
#define destroy storage_drop
#define take storage_put_by_take
#define get storage_get
#define drop payload_drop
#define length string_len
#define make_label string_new
#else
typedef labelled_storage Storage;
typedef labelled_payload Row;
#define create labelled_storage_new
#define destroy labelled_drop_storage
#define take labelled_storage_put_by_take
#define get labelled_storage_get
#define drop labelled_drop_payload
#define length labelled_string_len
static labelled_string *make_label(const char *s) {
    return labelled_string_new((labelled_buffer){(const uint8_t *)s, strlen(s)});
}
#endif

static const char text[] = "hello, payload";

static Row row(const char *s) {
    return (Row){42, 7, 3.5, true, s ? make_label(s) : NULL};
}

static void check(const Row *p, const char *s) {
    assert(p->id == 42 && p->seq == 7 && p->value == 3.5 && p->flag == 1);
    assert(s ? p->label && length(p->label) == strlen(s) : !p->label);
}

static void consumed(const Row *p) {
#ifdef LEGACY
    check(p, NULL);
#else
    assert(!p->id && !p->seq && p->value == 0 && !p->flag && !p->label);
#endif
}

typedef void Loop(Storage *, Row *, bool, uint64_t);

static void repeated(Storage *s, Row *p, bool labelled, uint64_t calls) {
    for (uint64_t i = 0; i < calls; ++i) {
#ifdef LEGACY
        if (labelled) p->label = make_label(text);
#else
        p->id = 42;
        p->seq = 7;
        p->value = 3.5;
        p->flag = true;
        p->label = labelled ? make_label(text) : NULL;
#endif
        take(s, p);
    }
}

// Matched control retains the shipped driver's source check on both ABIs.
static void fresh(Storage *s, Row *unused, bool labelled, uint64_t calls) {
    (void)unused;
    for (uint64_t i = 0; i < calls; ++i) {
        Row p = row(labelled ? text : NULL);
        take(s, &p);
        assert(!p.label);
    }
}

#ifdef COUNT
extern void start(void);
extern void stop(uint64_t *out);

static void expect(uint64_t allocations, uint64_t frees) {
    uint64_t v[4];
    stop(v);
    assert(v[0] == allocations && !v[1] && v[3] == frees);
}
#else
static void start(void) {}
static void expect(uint64_t allocations, uint64_t frees) { (void)allocations; (void)frees; }

static uint64_t now(clockid_t clock) {
    struct timespec t;
    assert(clock_gettime(clock, &t) == 0);
    return (uint64_t)t.tv_sec * 1000000000 + t.tv_nsec;
}
#endif

// Empty text owns the box but no byte buffer.
static unsigned blocks(const char *s) {
    return s ? 1 + (*s != 0) : 0;
}

static void verify(Loop *loop) {
    Storage *s = create();
    Row old = {9, -1, -2.5, false, make_label("old")};
    take(s, &old);
    assert(!old.label);
    Row p = row(NULL);
    const char *labels[] = {NULL, NULL, text, text, "", NULL, "", text};
    enum { N = sizeof(labels) / sizeof(*labels) };
    Row saved[N];
    unsigned previous = 2;
    for (int i = 0; i < N; ++i) {
        const char *label = labels[i];
        unsigned owned = blocks(label);
        start();
        if (label && !*label) {
            p = row("");
            take(s, &p);
        } else {
            loop(s, &p, label != NULL, 1);
        }
        expect(1 + owned, 1 + previous);
        if (loop == repeated || (label && !*label)) consumed(&p);
        previous = owned;
        start();
        assert(get(s, &saved[i]));
        expect(owned, 0);
        check(&saved[i], label);
        for (int j = 0; j < i; ++j)
            assert(!label || saved[j].label != saved[i].label);
    }
    start();
    destroy(s);
    expect(0, 2 + previous); // Storage handle, row array and final label.
    for (int i = 0; i < N; ++i) {
        check(&saved[i], labels[i]);
        start();
        drop(&saved[i]);
        expect(0, blocks(labels[i]));
    }
}

static void exercise(Loop *loop, bool labelled, unsigned ms) {
    Storage *s = create();
    const char *label = labelled ? text : NULL;
    Row seed = row(label);
    take(s, &seed);
    consumed(&seed);
    Row p = row(NULL); // No owner to overwrite on the first legacy refill.
    loop(s, &p, labelled, 100);
    if (ms) {
#ifdef COUNT
        uint64_t v[4], n = 1000, alloc = labelled ? 3 : 1;
        start();
        loop(s, &p, labelled, n);
        stop(v);
        assert(v[0] == n * alloc && !v[1] && v[2] == n * (labelled ? 78 : 40) && v[3] == v[0]);
        printf("%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64 "\n",
               v[0]/n, v[1]/n, v[2]/n, v[3]/n);
#else
        uint64_t calls = 1, wall;
        do {
            assert(calls <= INT32_MAX);
            wall = now(CLOCK_MONOTONIC);
            loop(s, &p, labelled, calls);
            wall = now(CLOCK_MONOTONIC) - wall;
            calls *= 2;
        } while (wall < (uint64_t)ms * 500000);
        uint64_t cpu = now(CLOCK_THREAD_CPUTIME_ID);
        wall = now(CLOCK_MONOTONIC);
        loop(s, &p, labelled, calls);
        wall = now(CLOCK_MONOTONIC) - wall;
        cpu = now(CLOCK_THREAD_CPUTIME_ID) - cpu;
        printf("%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",0\n", calls, wall, cpu);
#endif
    }
    if (loop == repeated) consumed(&p);
    Row result;
    assert(get(s, &result));
    destroy(s);
    check(&result, label);
    drop(&result);
}

int main(int argc, char **argv) {
    Loop *loops[] = {NULL, repeated, fresh};
    Dl_info lib;
    assert(dladdr((void *)take, &lib));
    puts(lib.dli_fname);
    if (argc == 1) {
        for (int i = 1; i <= 2; ++i) {
            verify(loops[i]);
            exercise(loops[i], false, 0);
            exercise(loops[i], true, 0);
        }
        return 0;
    }
    assert(argc == 5 && atoi(argv[2]) == 1);
    int op = atoi(argv[1]);
    assert(op == 1 || op == 2);
#ifdef COUNT
    exercise(loops[op], atoi(argv[3]), 1);
#else
    assert(atoi(argv[4]) > 0);
    exercise(loops[op], atoi(argv[3]), atoi(argv[4]));
#endif
}
