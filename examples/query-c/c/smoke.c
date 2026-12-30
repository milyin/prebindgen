#include "bindings.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define CHECK(condition) do { \
    if (!(condition)) { \
        fprintf(stderr, "%s:%d: %s failed\n", __FILE__, __LINE__, #condition); \
        abort(); \
    } \
} while (0)

struct fields {
    bool payload, attachment, has_encoding;
    uint16_t encoding_id;
    z_reply_key_expr replies;
};

static void read_query(const z_query *query, struct fields expected) {
    CHECK(query);
    const z_keyexpr *key = z_query_get_key_expr(query);
    CHECK(key);
    z_buffer_view text = z_keyexpr_as_str(key);
    CHECK(text.len == 3 && text.data && memcmp(text.data, "a/b", 3) == 0);

    const z_zbytes *payload = z_query_get_payload(query);
    const z_zbytes *attachment = z_query_get_attachment(query);
    CHECK((payload != NULL) == expected.payload);
    CHECK((attachment != NULL) == expected.attachment);
    if (payload) CHECK(z_z_bytes_id(payload) == 42);
    if (attachment) CHECK(z_z_bytes_id(attachment) == 7);

    const z_encoding *encoding = z_query_get_encoding(query);
    CHECK((encoding != NULL) == expected.has_encoding);
    if (encoding) CHECK(z_encoding_get_id(encoding) == expected.encoding_id);
    CHECK(z_query_get_accepts_replies(query) == expected.replies);
}

// Only this client uses the fixture counters in this process.
static size_t queries, encodings, buffers;

static void check_counts(void) {
    CHECK(z_query_drops() == queries);
    CHECK(z_query_key_drops() == queries);
    CHECK(z_query_encoding_drops() == encodings);
    CHECK(z_projection_drops() == buffers);
    CHECK(z_query_key_clones() == 0);
    CHECK(z_query_encoding_clones() == 0);
    CHECK(z_projection_clones() == 0);
}

static void expect_drop(struct fields fields) {
    ++queries;
    encodings += fields.has_encoding;
    buffers += fields.payload + fields.attachment;
    check_counts();
}

struct slot {
    z_query *query;
};

struct context {
    struct fields expected;
    struct slot *slot;
    bool called, released;
};

static void handle_query(void *context, z_query *query) {
    struct context *ctx = context;
    CHECK(!ctx->called && !ctx->released);
    read_query(query, ctx->expected);
    struct slot *slot = ctx->slot;
    if (slot && !slot->query) {
        slot->query = query;
    } else {
        z_drop_query(query);
    }
    ctx->called = true;
}

static void release_context(void *context) {
    struct context *ctx = context;
    CHECK(ctx->called && !ctx->released);
    ctx->released = true;
}

// The fixture calls and releases the closure synchronously. Its context
// goes out of scope here even when the recipient still owns a query.
static void emit(struct fields fields, struct slot *slot) {
    bool retain = slot && !slot->query;
    struct context ctx = {.expected = fields, .slot = slot};
    z_query_emit(fields.payload, fields.attachment, fields.has_encoding, fields.encoding_id,
                 0, (z_buffer){0}, fields.replies,
                 (z_query_emit_callback){handle_query, &ctx, release_context});
    CHECK(ctx.called && ctx.released);
    if (retain) {
        CHECK(slot->query);
        check_counts();
    } else {
        expect_drop(fields);
    }
}

static void consume(struct slot *slot, struct fields expected) {
    read_query(slot->query, expected);
    z_drop_query(slot->query);
    slot->query = NULL;
}

int main(void) {
    const struct fields cases[] = {
        {false, false, false, 0, z_reply_key_expr_Any},
        {true,  true,  true,  0, z_reply_key_expr_MatchingQuery},
        {true,  false, false, 0, z_reply_key_expr_MatchingQuery},
        {false, true,  true,  40001, z_reply_key_expr_Any},
    };
    const size_t count = sizeof cases / sizeof cases[0];
    struct slot slot = {0};
    for (size_t i = 0; i < count; ++i) {
        emit(cases[i], NULL);                       // immediate
        emit(cases[i], &slot);                      // retained
        emit(cases[(i + 1) % count], &slot);        // full, reject a different query
        consume(&slot, cases[i]);
        expect_drop(cases[i]);
    }
    puts("C query ownership PASS");
    return 0;
}
