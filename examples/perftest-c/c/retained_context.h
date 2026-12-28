#ifndef PERFTEST_RETAINED_CONTEXT_H
#define PERFTEST_RETAINED_CONTEXT_H

#include "bindings.h"
#include <stdio.h>
#include <stdlib.h>

/* These checks also guard accesses to callback loans and owned outputs. */
#define CHECK_RETAINED(condition) do { \
    if (!(condition)) { \
        fprintf(stderr, "%s:%d: %s failed\n", __FILE__, __LINE__, #condition); \
        abort(); \
    } \
} while (0)

struct item_context {
    perftest_storage_put_slice_p1_w2_row expected[3];
    size_t calls;
    size_t drops;
};

static inline struct item_context item_context_new(void) {
    return (struct item_context){
        .expected = {{10, -1, 3.5, 0}, {20, 8, -1.25, 1}, {30, 0, 0.5, 0}}
    };
}

static inline void check_retained_fields(const perftest_storage_put_slice_p1_w2_row *expected,
                                         int64_t id, int32_t seq, double value, uint8_t flag) {
    CHECK_RETAINED(id == expected->v0);
    CHECK_RETAINED(seq == expected->v1);
    CHECK_RETAINED(value == expected->v2);
    CHECK_RETAINED(flag == expected->v3);
}

/* Rust borrows the stored Payload only during delivery. C receives its
 * four fields by value, with no row pointer to retain or free. */
static inline void receive_item(void *context, int64_t id, int32_t seq, double value, uint8_t flag) {
    struct item_context *ctx = context;
    CHECK_RETAINED(ctx->drops == 0 && ctx->calls < 6);
    const perftest_storage_put_slice_p1_w2_row *expected = &ctx->expected[ctx->calls % 3];
    check_retained_fields(expected, id, seq, value, flag);
    ++ctx->calls;
}

static inline void drop_item_context(void *context) {
    struct item_context *ctx = context;
    ++ctx->drops;
}

struct batch_context {
    perftest_storage_put_slice_p1_w2_rows expected;
    size_t calls;
    size_t drops;
};

static inline void drop_batch_context(void *context) {
    struct batch_context *ctx = context;
    ++ctx->drops;
}

#endif
