#define _GNU_SOURCE
#include "bindings.h"
#include <assert.h>
#include <dlfcn.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>

#ifdef LEGACY
typedef calculator_t Calculator;
#define create calculator_new
#define apply calculator_apply
#define add_op Add
#define destroy calculator_drop
#else
typedef example_calculator Calculator;
#define create example_calculator_new
#define apply example_calculator_apply
#define add_op example_operation_Add
#define destroy example_drop_calculator
#endif

static Calculator *prepare(size_t n) {
    Calculator *c = create();
    assert(c);
    for (size_t i = 0; i < n; ++i) {
        char *error = NULL;
        double value;
        assert(apply(c, add_op, 1.0, &value, &error));
        assert(!error && value == i + 1);
    }
    return c;
}

static uint64_t read_history(const Calculator *c, size_t n, uint64_t calls) {
    uint64_t sum = 0;
    for (uint64_t i = 0; i < calls; ++i) {
#ifdef LEGACY
        uintptr_t len;
        double *data = calculator_get_history(c, &len);
        assert(len == n && (data != NULL) == (n != 0));
        double last = len ? data[len - 1] : 0;
        example_free(data);
#elif defined(PARENT)
        example_calculator_history *owner = example_calculator_get_history(c);
        assert(owner);
        example_f64_slice_view view = example_calculator_history_view(owner);
        assert(view.len == n);
        double last = view.len ? view.data[view.len - 1] : 0;
        example_drop_calculator_history(owner);
#else
        example_calculator_get_history_ret_w0_rows rows = example_calculator_get_history(c);
        assert(rows.len == n && (rows.data != NULL) == (n != 0));
        double last = rows.len ? rows.data[rows.len - 1].v0 : 0;
        example_calculator_get_history_ret_w0_rows_free(rows);
#endif
        assert(last == n);
        sum += (uint64_t)last;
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
    assert(dladdr((void *)create, &lib));
    puts(lib.dli_fname);
    if (argc == 1) {
        const size_t sizes[] = {0, 1, 2, 16};
        for (size_t i = 0; i < sizeof(sizes) / sizeof(*sizes); ++i) {
            Calculator *c = prepare(sizes[i]);
            assert(read_history(c, sizes[i], 2) == 2 * sizes[i]);
            destroy(c);
        }
        return 0;
    }
    // The storage sampler passes operation, size, label and target milliseconds.
    assert(argc == 5);
    size_t n = strtoul(argv[2], NULL, 10);
    Calculator *c = prepare(n);
    assert(read_history(c, n, 100) == 100 * n);
#ifdef COUNT
    uint64_t expected[4] = {0};
    for (int i = 0; i < 1000; ++i) {
        uint64_t v[4];
        start();
        uint64_t sum = read_history(c, n, 1);
        stop(v);
        assert(sum == n && v[0] == v[3] && !v[1]);
        for (int j = 0; j < 4; ++j) {
            if (!i) expected[j] = v[j];
            assert(expected[j] == v[j]);
        }
    }
    printf("%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64 "\n",
           expected[0], expected[1], expected[2], expected[3]);
#else
    uint64_t calls = 1, wall, cpu, sum;
    uint64_t target = strtoull(argv[4], NULL, 10) * 1000000;
    do {
        wall = now(CLOCK_MONOTONIC);
        sum = read_history(c, n, calls);
        wall = now(CLOCK_MONOTONIC) - wall;
        assert(sum == calls * n);
        if (wall < target / 2) calls *= 2;
    } while (wall < target / 2);
    calls *= 2;
    cpu = now(CLOCK_THREAD_CPUTIME_ID);
    wall = now(CLOCK_MONOTONIC);
    sum = read_history(c, n, calls);
    wall = now(CLOCK_MONOTONIC) - wall;
    cpu = now(CLOCK_THREAD_CPUTIME_ID) - cpu;
    assert(sum == calls * n);
    printf("%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64 "\n", calls, wall, cpu, sum);
#endif
    destroy(c);
}
