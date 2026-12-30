#ifndef z_H
#define z_H
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef struct { uint64_t hi; uint64_t lo; } z_int128;
 typedef struct { const uint8_t *data; size_t len; } z_buffer;
void z_free_buffer(z_buffer b);
void z_free_error(char *error);
/* Trusted C ABI: arguments and callback results are not validated. Required pointers must be nonnull, correctly aligned, live and of the declared type; buffers and row ranges must be valid for their lengths. Strings must be UTF-8; characters, enum tags, option tags, selectors and fixed-array lengths must have valid declared representations. Owned values transfer exactly once. Shared/exclusive loans must satisfy Rust aliasing and lifetime rules, including interior pointers. Output pointers must be writable and disjoint from live inputs and each other. Row storage must remain live and unchanged throughout conversion and cleanup. Violating these preconditions is undefined behavior. Explicitly nullable values retain their documented meaning. */
/* Binding target identity; use the matching Rust library. */
#define z_TARGET "x86_64-unknown-linux-gnu"
#ifdef __cplusplus
static_assert(sizeof(void*) * 8 == 64, "prebindgen: header pointer width differs; regenerate for this target");
#else
_Static_assert(sizeof(void*) * 8 == 64, "prebindgen: header pointer width differs; regenerate for this target");
#endif
typedef int32_t z_reply_key_expr;
#define z_reply_key_expr_Any ((z_reply_key_expr)(0))
#define z_reply_key_expr_MatchingQuery ((z_reply_key_expr)(1))
/* Field paths below start at a source parameter or return and list their ABI values.
 * Optional groups below name their discriminator. Rules apply only in active
 * selector arms and present enclosing groups. Absent payload wires are ignored. */
typedef struct z_query z_query;
void z_drop_query(z_query *ptr);
typedef struct z_keyexpr z_keyexpr;
void z_drop_keyexpr(z_keyexpr *ptr);
typedef struct z_encoding z_encoding;
void z_drop_encoding(z_encoding *ptr);
typedef struct z_zbytes z_zbytes;
void z_drop_zbytes(z_zbytes *ptr);
typedef struct { const uint8_t *data; size_t len; } z_buffer_view;
/* Exclusive borrowed bytes; never free or consume. Keep the owner alive, and do not access it or overlapping storage until the view's last use. */
typedef struct { uint8_t *data; size_t len; } z_buffer_view_mut;
/* Rust signature: (perftest_flat :: Query)->(). The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    void (*run)(void *context, z_query * arg0);
    void *context;
    void (*drop)(void *context);
} z_callback_1a0b2bc8105494ad;
typedef z_callback_1a0b2bc8105494ad z_query_emit_callback;
/* Non-Result calls return their first value directly; additional values use output pointers.
 * Binding failures require explicit .panic() and abort. Destructors return void. */
uint16_t z_encoding_get_id(const z_encoding * p0_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
z_buffer_view z_keyexpr_as_str(const z_keyexpr * p0_w1);
uintptr_t z_projection_clones(void);
uintptr_t z_projection_drops(void);
uintptr_t z_query_drops(void);
/* Option option0: p2_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: p3_w1: 0 = None, 1 = Some; other active flags are errors. */
void z_query_emit(uint8_t p0_w1, uint8_t p1_w1, int32_t p2_w1, uint16_t p2_w3, int32_t p3_w1, z_buffer p3_w3, z_reply_key_expr p4_w1, z_callback_1a0b2bc8105494ad p5_callback);
uintptr_t z_query_encoding_clones(void);
uintptr_t z_query_encoding_drops(void);
z_reply_key_expr z_query_get_accepts_replies(const z_query * p0_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Option option0: return value == NULL means None; non-null means Some. */
const z_zbytes * z_query_get_attachment(const z_query * p0_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Option option0: return value == NULL means None; non-null means Some. */
const z_encoding * z_query_get_encoding(const z_query * p0_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
const z_keyexpr * z_query_get_key_expr(const z_query * p0_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Option option0: return value == NULL means None; non-null means Some. */
const z_zbytes * z_query_get_payload(const z_query * p0_w1);
uintptr_t z_query_key_clones(void);
uintptr_t z_query_key_drops(void);
int64_t z_z_bytes_id(const z_zbytes * p0_w1);
#ifdef __cplusplus
}
#endif
#endif
