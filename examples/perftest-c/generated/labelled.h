#ifndef labelled_H
#define labelled_H
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef struct { uint64_t hi; uint64_t lo; } labelled_int128;
 typedef struct { const uint8_t *data; size_t len; } labelled_buffer;
void labelled_free_buffer(labelled_buffer b);
void labelled_free_error(char *error);
/* Trusted C ABI: arguments and callback results are not validated. Required pointers must be nonnull, correctly aligned, live and of the declared type; buffers and row ranges must be valid for their lengths. Strings must be UTF-8; characters, enum tags, option tags, selectors and fixed-array lengths must have valid declared representations. Owned values transfer exactly once. Shared/exclusive loans must satisfy Rust aliasing and lifetime rules, including interior pointers. Output pointers must be writable and disjoint from live inputs and each other. Row storage must remain live and unchanged throughout conversion and cleanup. Violating these preconditions is undefined behavior. Explicitly nullable values retain their documented meaning. */
/* Binding target identity; use the matching Rust library. */
#define labelled_TARGET "x86_64-unknown-linux-gnu"
#ifdef __cplusplus
static_assert(sizeof(void*) * 8 == 64, "prebindgen: header pointer width differs; regenerate for this target");
#else
_Static_assert(sizeof(void*) * 8 == 64, "prebindgen: header pointer width differs; regenerate for this target");
#endif
/* Field paths below start at a source parameter or return and list their ABI values.
 * Optional groups below name their discriminator. Rules apply only in active
 * selector arms and present enclosing groups. Absent payload wires are ignored. */
typedef struct labelled_string labelled_string;
void labelled_drop_string(labelled_string *ptr);
typedef struct labelled_storage labelled_storage;
void labelled_drop_storage(labelled_storage *ptr);
typedef struct labelled_item_handler labelled_item_handler;
void labelled_drop_item_handler(labelled_item_handler *ptr);
typedef struct labelled_batch_handler labelled_batch_handler;
void labelled_drop_batch_handler(labelled_batch_handler *ptr);
typedef struct { const uint8_t *data; size_t len; } labelled_buffer_view;
/* Exclusive borrowed bytes; never free or consume. Keep the owner alive, and do not access it or overlapping storage until the view's last use. */
typedef struct { uint8_t *data; size_t len; } labelled_buffer_view_mut;
typedef struct {
#ifdef __cplusplus
    alignas(8)
#else
    _Alignas(8)
#endif
    unsigned char _storage[24];
} labelled_batch;
/* Owning value: move, never duplicate ownership. Drop after the last use of its views; consumption replaces it with an empty value. */
void labelled_drop_batch(labelled_batch *value);
/* Direct mirror. Preserve valid Rust fields (bool 0 or 1, declared enum values) and unique Box ownership. Loans require stable storage and mutable loans are exclusive. */
typedef struct {
    int64_t id;
    int32_t seq;
    double value;
    uint8_t flag;
    /* Unique Rust Box, or NULL for None. */
    labelled_string * label;
} labelled_payload;
/* Unique owner. Never copy ownership or drop a loan. Consuming calls and take leave a drop-safe empty slot. Reinitialize before reuse. */
void labelled_drop_payload(labelled_payload *value);
labelled_payload labelled_take_payload(labelled_payload *value);
/* Shared loan. Keep all records and their pointees alive and immutable. */
typedef struct { const labelled_payload *data; size_t len; } labelled_payload_slice_view;
size_t labelled_batch_len(const labelled_batch *value);
labelled_payload_slice_view labelled_batch_view(const labelled_batch *value);
/* Borrowed element; index must be smaller than the owner length. */
const labelled_payload *labelled_batch_get(const labelled_batch *value,size_t index);
/* Rust signature: (& perftest_flat :: LabelledPayload)->(). The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    void (*run)(void *context, const labelled_payload * arg0);
    void *context;
    void (*drop)(void *context);
} labelled_callback_2014f03cc1d56af2;
/* Rust signature: (& [perftest_flat :: LabelledPayload])->(). The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    void (*run)(void *context, labelled_payload_slice_view arg0);
    void *context;
    void (*drop)(void *context);
} labelled_callback_7a241820d8292662;
typedef labelled_callback_2014f03cc1d56af2 labelled_item_handler_new_f;
typedef labelled_callback_7a241820d8292662 labelled_batch_handler_new_f;
/* Non-Result calls return their first value directly; additional values use output pointers.
 * Binding failures require explicit .panic() and abort. Destructors return void. */
labelled_item_handler * labelled_item_handler_new(labelled_callback_2014f03cc1d56af2 p0_callback);
labelled_batch_handler * labelled_batch_handler_new(labelled_callback_7a241820d8292662 p0_callback);
void labelled_storage_callback(const labelled_storage * p0_w1, const labelled_item_handler * p1_w1);
void labelled_storage_callback_vec(const labelled_storage * p0_w1, const labelled_batch_handler * p1_w1);
/* Option option0: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t labelled_storage_get(const labelled_storage * p0_w1, labelled_payload *out1);
uint8_t labelled_storage_get_into_init(const labelled_storage * p0_w1, labelled_payload * p1_w1);
/* p1_w1 (slot): exclusive writable storage. Follow the source function's initialization and consumption contract. */
uint8_t labelled_storage_get_into_uninit(const labelled_storage * p0_w1, labelled_payload * p1_w1);
/* Option option0: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t labelled_storage_get_vec(const labelled_storage * p0_w1, labelled_batch *out1);
labelled_storage * labelled_storage_new(void);
void labelled_storage_put_by_read(labelled_storage * p0_w1, const labelled_payload * p1_w1);
void labelled_storage_put_by_read_and_update(labelled_storage * p0_w1, labelled_payload * p1_w1);
void labelled_storage_put_by_take(labelled_storage * p0_w1, labelled_payload * p1_w1);
void labelled_storage_put_slice(labelled_storage * p0_w1, labelled_payload_slice_view p1_w1);
uintptr_t labelled_string_len(const labelled_string * p0_w1);
labelled_string * labelled_string_new(labelled_buffer p0_w1);
#ifdef __cplusplus
}
#endif
#endif
