// One caller for the two generated ABIs. The sampler supplies op, n=1, label, ms.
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
#define put storage_put_by_read
#define update storage_put_by_read_and_update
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
#define put labelled_storage_put_by_read
#define update labelled_storage_put_by_read_and_update
#define replace labelled_storage_get_into_init
#define fill labelled_storage_get_into_uninit
#define drop labelled_drop_payload
#define length labelled_string_len
static Label *make_label(const char *text) {
    return labelled_string_new((labelled_buffer){(const uint8_t *)text, strlen(text)});
}
#endif

static const char text[] = "hello, payload";

static Row row(int id, int seq, bool labelled) {
    return (Row){id, seq, 2.5, 1, labelled ? make_label(text) : NULL};
}

static void check(const Row *p, int id, int seq, bool labelled) {
    assert(p->id == id && p->seq == seq && p->value == 2.5 && p->flag == 1);
    assert(labelled ? p->label && length(p->label) == strlen(text) : !p->label);
}

#ifdef COUNT
extern void start(void);
extern void stop(uint64_t *out);

static void check_counts(uint64_t allocated, uint64_t freed) {
    uint64_t counts[4];
    stop(counts);
    assert(counts[0] == allocated && counts[1] == 0 && counts[3] == freed);
}
#else
static void start(void) {}
static void check_counts(uint64_t allocated, uint64_t freed) { (void)allocated; (void)freed; }
#endif

static void verify_owners(bool labelled) {
    Storage *s = create();
    Row live = {99, 9, -1.5, 0, make_label("old")}, vacant;
    Label *old = live.label;
    memset(&vacant, 0xa5, sizeof(vacant));
    unsigned char before[sizeof(vacant)];
    memcpy(before, &vacant, sizeof(before));
    start();
    assert(!replace(s, &live));
    assert(!fill(s, &vacant));
    check_counts(0, 0);
    assert(live.id == 99 && live.seq == 9 && live.value == -1.5 && !live.flag);
    assert(live.label == old && length(live.label) == 3);
    assert(!memcmp(before, &vacant, sizeof(before)));

    Row p = row(8, 41, labelled);
    Label *owner = p.label;
    put(s, &p);
    assert(p.label == owner);
    check(&p, 8, 41, labelled);
    start();
    assert(replace(s, &live));
    check_counts(2 * labelled, 2); // The old String box and its buffer, even for a null result.
    check(&live, 8, 41, labelled);
    assert(!labelled || live.label != owner);

    p.seq = 73; // Distinguish the update from the previous stored clone.
    update(s, &p);
    assert(p.label == owner);
    check(&p, 8, 74, labelled);
    start();
    assert(fill(s, &vacant));
    check_counts(2 * labelled, 0);
    check(&vacant, 8, 73, labelled);
    assert(!labelled || (vacant.label != owner && vacant.label != live.label));
    start();
    drop(&p);
    check_counts(0, 2 * labelled);
    start();
    assert(replace(s, &live));
    check_counts(2 * labelled, 2 * labelled);
    destroy(s);
    check(&live, 8, 73, labelled);
    start();
    drop(&live);
    check_counts(0, 2 * labelled);
    check(&vacant, 8, 73, labelled);
    start();
    drop(&vacant);
    check_counts(0, 2 * labelled);
}

enum Op { READ = 7, UPDATE, INIT, UNINIT }; // Follow storage and callback IDs.

static uint64_t run(Storage *s, Row *p, enum Op op, uint64_t calls) {
    uint64_t sum = 0;
    switch (op) {
    case READ:
        for (uint64_t i = 0; i < calls; ++i) put(s, p);
        break;
    case UPDATE:
        for (uint64_t i = 0; i < calls; ++i) update(s, p);
        break;
    case INIT:
        for (uint64_t i = 0; i < calls; ++i) {
            assert(replace(s, p));
            sum += p->id;
        }
        break;
    case UNINIT:
        for (uint64_t i = 0; i < calls; ++i) {
            assert(fill(s, p));
            sum += p->id;
            if (p->label) drop(p);
        }
        break;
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

static void exercise(enum Op op, bool labelled, unsigned ms) {
    Storage *s = create();
    Row seed = row(55, 5, labelled);
    put(s, &seed);
    drop(&seed);
    Row p;
    Label *owner = NULL;
    if (op != UNINIT) {
        p = row(op == READ ? 7 : op == UPDATE ? 8 : 0, op == READ ? 7 : 0, labelled);
        if (op <= UPDATE) owner = p.label;
    }
    const uint64_t expected = op >= INIT ? 55 : 0;
    uint64_t total = 100;
    assert(run(s, &p, op, total) == total * expected);
    if (ms) {
#ifdef COUNT
        uint64_t v[4];
        start();
        uint64_t sum = run(s, &p, op, 1000);
        stop(v);
        total += 1000;
        assert(sum == expected * 1000 && v[0] == v[3]);
        for (int i = 0; i < 4; i++) assert(v[i] % 1000 == 0);
        printf("%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64 "\n",
               v[0]/1000, v[1]/1000, v[2]/1000, v[3]/1000);
#else
        uint64_t calls = 1, wall, cpu, sum;
        do {
            assert(total + calls <= INT32_MAX);
            uint64_t t = now(CLOCK_MONOTONIC);
            sum = run(s, &p, op, calls);
            wall = now(CLOCK_MONOTONIC) - t;
            assert(sum == expected * calls);
            total += calls;
            calls *= 2;
        } while (wall < (uint64_t)ms * 500000);
        assert(total + calls <= INT32_MAX);
        cpu = now(CLOCK_THREAD_CPUTIME_ID);
        wall = now(CLOCK_MONOTONIC);
        sum = run(s, &p, op, calls);
        wall = now(CLOCK_MONOTONIC) - wall;
        cpu = now(CLOCK_THREAD_CPUTIME_ID) - cpu;
        assert(sum == expected * calls);
        total += calls;
        printf("%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64 "\n", calls, wall, cpu, sum);
#endif
    }

    int id = op == READ ? 7 : op == UPDATE ? 8 : 55;
    int seq = op == READ ? 7 : op == UPDATE ? (int)total - 1 : 5;
    if (op != UNINIT) {
        if (op <= UPDATE) assert(p.label == owner);
        check(&p, id, seq + (op == UPDATE), labelled);
        drop(&p);
    }
    Row stored;
    assert(fill(s, &stored));
    destroy(s);
    check(&stored, id, seq, labelled);
    drop(&stored);
}

int main(int argc, char **argv) {
    Dl_info lib;
    assert(dladdr((void *)put, &lib));
    puts(lib.dli_fname);
    if (argc == 1) {
        for (int label = 0; label <= 1; ++label) {
            verify_owners(label);
            for (int op = READ; op <= UNINIT; ++op) exercise(op, label, 0);
        }
        return 0;
    }
    assert(argc == 5 && atoi(argv[2]) == 1);
    enum Op op = atoi(argv[1]);
    assert(op >= READ && op <= UNINIT);
#ifdef COUNT
    exercise(op, atoi(argv[3]), 1); // Count a fixed 1,000 calls regardless of target.
#else
    assert(atoi(argv[4]) > 0);
    exercise(op, atoi(argv[3]), atoi(argv[4]));
#endif
}
