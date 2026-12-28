// One executable per ABI. Each loop has a separate entry for linked inspection.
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
#error "Slot reads and checks require assertions"
#endif

#ifdef LEGACY
typedef storage_t Storage;
typedef payload_t Row;
typedef string_t Label;
#define create storage_new
#define destroy storage_drop
#define seed storage_put_by_take
#define replace storage_get_into_init
#define fill storage_get_into_uninit
#define drop payload_drop
#define length string_len
#define make_label string_new
#else
typedef labelled_storage Storage;
typedef labelled_payload Row;
typedef labelled_string Label;
#define create labelled_storage_new
#define destroy labelled_drop_storage
#define seed labelled_storage_put_by_take
#define replace labelled_storage_get_into_init
#define fill labelled_storage_get_into_uninit
#define drop labelled_drop_payload
#define length labelled_string_len
static Label *make_label(const char *s) {
    return labelled_string_new((labelled_buffer){(const uint8_t *)s, strlen(s)});
}
#endif

static const char text[] = "hello, payload";

static Row row(int id, bool labelled) {
    return (Row){id, 5, 2.5, 1, labelled ? make_label(text) : NULL};
}

static void check(const Row *p, bool labelled) {
    assert(p->id == 55 && p->seq == 5 && p->value == 2.5 && p->flag == 1);
    assert(labelled ? p->label && length(p->label) == strlen(text) : !p->label);
}

#ifdef COUNT
extern void start(void);
extern void stop(uint64_t *out);

static void check_counts(uint64_t allocated, uint64_t freed) {
    uint64_t v[4];
    stop(v);
    assert(v[0] == allocated && !v[1] && v[3] == freed);
}
#else
static void start(void) {}
static void check_counts(uint64_t allocated, uint64_t freed) { (void)allocated; (void)freed; }
#endif

static void verify_owners(bool labelled) {
    Storage *s = create();
    Row live = {99, 9, -1.5, 0, make_label("old")}, vacant;
    Label *old = live.label;
    unsigned char before[sizeof(vacant)];
    memset(&vacant, 0xa5, sizeof(vacant));
    memcpy(before, &vacant, sizeof(before));
    start();
    assert(!replace(s, &live));
    assert(!fill(s, &vacant));
    check_counts(0, 0);
    assert(live.id == 99 && live.seq == 9 && live.value == -1.5 && !live.flag);
    assert(live.label == old && length(old) == 3);
    assert(!memcmp(before, &vacant, sizeof(before)));

    Row input = row(55, labelled);
    seed(s, &input);
    start();
    assert(replace(s, &live));
    check_counts(2 * labelled, 2); // Release the old box and buffer even for a null result.
    start();
    assert(fill(s, &vacant));
    check_counts(2 * labelled, 0);
    assert(!labelled || live.label != vacant.label);
    destroy(s);
    check(&live, labelled);
    start();
    drop(&live);
    check_counts(0, 2 * labelled);
    check(&vacant, labelled);
    start();
    drop(&vacant);
    check_counts(0, 2 * labelled);
}

static inline void release(Row *p) {
#ifdef LEGACY
    if (p->label) string_drop(p->label);
#else
    drop(p);
#endif
}

typedef uint64_t Loop(Storage *, Row *, uint64_t);

static uint64_t live(Storage *s, Row *p, uint64_t calls) {
    uint64_t sum = 0;
    for (uint64_t i = 0; i < calls; ++i) {
        assert(replace(s, p));
        sum += p->id;
    }
    return sum;
}

static uint64_t vacant(Storage *s, Row *p, uint64_t calls) {
    uint64_t sum = 0;
    for (uint64_t i = 0; i < calls; ++i) {
        assert(fill(s, p));
        sum += p->id;
        release(p);
    }
    return sum;
}

static uint64_t conditional(Storage *s, Row *p, uint64_t calls) {
    uint64_t sum = 0;
    for (uint64_t i = 0; i < calls; ++i) {
        assert(fill(s, p));
        sum += p->id;
        if (p->label) drop(p);
    }
    return sum;
}

#ifndef COUNT
static uint64_t now(clockid_t clock) {
    struct timespec t;
    assert(clock_gettime(clock, &t) == 0);
    return (uint64_t)t.tv_sec * 1000000000 + t.tv_nsec;
}
#endif

static void exercise(Loop *loop, bool labelled, unsigned ms) {
    Storage *s = create();
    Row input = row(55, labelled), p;
    seed(s, &input);
    if (loop == live) p = row(0, labelled);
    assert(loop(s, &p, 100) == 5500);
    if (ms) {
#ifdef COUNT
        uint64_t v[4];
        start();
        uint64_t sum = loop(s, &p, 1000);
        stop(v);
        assert(sum == 55000 && v[0] == v[3]);
        for (int i = 0; i < 4; ++i) assert(v[i] % 1000 == 0);
        printf("%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64 "\n",
               v[0]/1000, v[1]/1000, v[2]/1000, v[3]/1000);
#else
        uint64_t calls = 1, wall, cpu, sum;
        do {
            assert(calls <= INT32_MAX);
            wall = now(CLOCK_MONOTONIC);
            sum = loop(s, &p, calls);
            wall = now(CLOCK_MONOTONIC) - wall;
            assert(sum == 55 * calls);
            calls *= 2;
        } while (wall < (uint64_t)ms * 500000);
        cpu = now(CLOCK_THREAD_CPUTIME_ID);
        wall = now(CLOCK_MONOTONIC);
        sum = loop(s, &p, calls);
        wall = now(CLOCK_MONOTONIC) - wall;
        cpu = now(CLOCK_THREAD_CPUTIME_ID) - cpu;
        assert(sum == 55 * calls);
        printf("%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64 "\n", calls, wall, cpu, sum);
#endif
    }
    destroy(s);
    if (loop == live) {
        check(&p, labelled);
        release(&p);
    }
}

int main(int argc, char **argv) {
    Loop *loops[] = {live, vacant, conditional};
    Dl_info lib;
    assert(dladdr((void *)fill, &lib));
    puts(lib.dli_fname);
    if (argc == 1) {
        for (int label = 0; label <= 1; ++label) {
            verify_owners(label);
            for (int i = 0; i < 3; ++i) exercise(loops[i], label, 0);
        }
        return 0;
    }
    assert(argc == 5 && atoi(argv[2]) == 1);
    int op = atoi(argv[1]);
    assert(op >= 0 && op < 3);
#ifdef COUNT
    exercise(loops[op], atoi(argv[3]), 1);
#else
    assert(atoi(argv[4]) > 0);
    exercise(loops[op], atoi(argv[3]), atoi(argv[4]));
#endif
}
