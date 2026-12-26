#ifndef perftest_H
#define perftest_H
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef struct { uint64_t hi; uint64_t lo; } perftest_int128;
 typedef struct { const uint8_t *data; size_t len; } perftest_buffer;
void perftest_free_buffer(perftest_buffer b);
void perftest_free_error(char *error);
/* Trusted C ABI: arguments and callback results are not validated. Required pointers must be nonnull, correctly aligned, live and of the declared type; buffers and row ranges must be valid for their lengths. Strings must be UTF-8; characters, enum tags, option tags, selectors and fixed-array lengths must have valid declared representations. Owned values transfer exactly once. Shared/exclusive loans must satisfy Rust aliasing and lifetime rules, including interior pointers. Output pointers must be writable and disjoint from live inputs and each other. Row storage must remain live and unchanged throughout conversion and cleanup. Violating these preconditions is undefined behavior. Explicitly nullable values retain their documented meaning. */
/* Shared borrowed slice; never free or consume. Keep source storage alive; do not mutate it or obtain overlapping exclusive/mutable access until the view's last use. Empty views may have a non-null dangling data pointer; never dereference when len is zero. Callback argument views last only for that callback invocation. */
typedef struct { const float *data; size_t len; } perftest_f32_slice_view;
/* Shared borrowed slice; never free or consume. Keep source storage alive; do not mutate it or obtain overlapping exclusive/mutable access until the view's last use. Empty views may have a non-null dangling data pointer; never dereference when len is zero. Callback argument views last only for that callback invocation. */
typedef struct { const double *data; size_t len; } perftest_f64_slice_view;
/* Exclusive borrowed slice; never free or consume. Provide aligned, initialized, writable storage for len elements in one allocation. The byte range must fit in Rust isize. Keep storage alive at a stable address and avoid all overlapping access during the call and until any returned loan's last use. A null input data pointer is valid only for len zero. Never dereference an empty view. */
typedef struct { double *data; size_t len; } perftest_f64_slice_view_mut;
/* Shared borrowed slice; never free or consume. Keep source storage alive; do not mutate it or obtain overlapping exclusive/mutable access until the view's last use. Empty views may have a non-null dangling data pointer; never dereference when len is zero. Callback argument views last only for that callback invocation. */
typedef struct { const int16_t *data; size_t len; } perftest_i16_slice_view;
/* Shared borrowed slice; never free or consume. Keep source storage alive; do not mutate it or obtain overlapping exclusive/mutable access until the view's last use. Empty views may have a non-null dangling data pointer; never dereference when len is zero. Callback argument views last only for that callback invocation. */
typedef struct { const int32_t *data; size_t len; } perftest_i32_slice_view;
/* Shared borrowed slice; never free or consume. Keep source storage alive; do not mutate it or obtain overlapping exclusive/mutable access until the view's last use. Empty views may have a non-null dangling data pointer; never dereference when len is zero. Callback argument views last only for that callback invocation. */
typedef struct { const int64_t *data; size_t len; } perftest_i64_slice_view;
/* Exclusive borrowed slice; never free or consume. Provide aligned, initialized, writable storage for len elements in one allocation. The byte range must fit in Rust isize. Keep storage alive at a stable address and avoid all overlapping access during the call and until any returned loan's last use. A null input data pointer is valid only for len zero. Never dereference an empty view. */
typedef struct { int64_t *data; size_t len; } perftest_i64_slice_view_mut;
/* Shared borrowed slice; never free or consume. Keep source storage alive; do not mutate it or obtain overlapping exclusive/mutable access until the view's last use. Empty views may have a non-null dangling data pointer; never dereference when len is zero. Callback argument views last only for that callback invocation. */
typedef struct { const int8_t *data; size_t len; } perftest_i8_slice_view;
/* Shared borrowed slice; never free or consume. Keep source storage alive; do not mutate it or obtain overlapping exclusive/mutable access until the view's last use. Empty views may have a non-null dangling data pointer; never dereference when len is zero. Callback argument views last only for that callback invocation. */
typedef struct { const intptr_t *data; size_t len; } perftest_isize_slice_view;
/* Shared borrowed slice; never free or consume. Keep source storage alive; do not mutate it or obtain overlapping exclusive/mutable access until the view's last use. Empty views may have a non-null dangling data pointer; never dereference when len is zero. Callback argument views last only for that callback invocation. */
typedef struct { const uint16_t *data; size_t len; } perftest_u16_slice_view;
/* Shared borrowed slice; never free or consume. Keep source storage alive; do not mutate it or obtain overlapping exclusive/mutable access until the view's last use. Empty views may have a non-null dangling data pointer; never dereference when len is zero. Callback argument views last only for that callback invocation. */
typedef struct { const uint32_t *data; size_t len; } perftest_u32_slice_view;
/* Shared borrowed slice; never free or consume. Keep source storage alive; do not mutate it or obtain overlapping exclusive/mutable access until the view's last use. Empty views may have a non-null dangling data pointer; never dereference when len is zero. Callback argument views last only for that callback invocation. */
typedef struct { const uint64_t *data; size_t len; } perftest_u64_slice_view;
/* Shared borrowed slice; never free or consume. Keep source storage alive; do not mutate it or obtain overlapping exclusive/mutable access until the view's last use. Empty views may have a non-null dangling data pointer; never dereference when len is zero. Callback argument views last only for that callback invocation. */
typedef struct { const uint8_t *data; size_t len; } perftest_u8_slice_view;
/* Shared borrowed slice; never free or consume. Keep source storage alive; do not mutate it or obtain overlapping exclusive/mutable access until the view's last use. Empty views may have a non-null dangling data pointer; never dereference when len is zero. Callback argument views last only for that callback invocation. */
typedef struct { const uintptr_t *data; size_t len; } perftest_usize_slice_view;
/* Binding target identity; use the matching Rust library. */
#define perftest_TARGET "x86_64-unknown-linux-gnu"
#ifdef __cplusplus
static_assert(sizeof(void*) * 8 == 64, "prebindgen: header pointer width differs; regenerate for this target");
#else
_Static_assert(sizeof(void*) * 8 == 64, "prebindgen: header pointer width differs; regenerate for this target");
#endif
typedef int32_t perftest_callback_return_choice;
#define perftest_callback_return_choice_First ((perftest_callback_return_choice)(0))
#define perftest_callback_return_choice_Second ((perftest_callback_return_choice)(1))
typedef int32_t perftest_enum_names;
#define perftest_enum_names_Companion ((perftest_enum_names)(4))
#define perftest_enum_names_wireValue ((perftest_enum_names)(9))
#define perftest_enum_names_fromWire ((perftest_enum_names)(12))
#define perftest_enum_names_type ((perftest_enum_names)(14))
#define perftest_enum_names_when ((perftest_enum_names)(16))
#define perftest_enum_names_name ((perftest_enum_names)(20))
#define perftest_enum_names_ordinal ((perftest_enum_names)(21))
#define perftest_enum_names_entries ((perftest_enum_names)(22))
#define perftest_enum_names_value ((perftest_enum_names)(24))
#define perftest_enum_names_kotlin ((perftest_enum_names)(25))
typedef int32_t perftest_input_tag;
#define perftest_input_tag_Low ((perftest_input_tag)(-3))
#define perftest_input_tag_Normal ((perftest_input_tag)(0))
#define perftest_input_tag_High ((perftest_input_tag)(17))
typedef int32_t perftest_priority;
#define perftest_priority_Low ((perftest_priority)(0))
#define perftest_priority_Normal ((perftest_priority)(1))
#define perftest_priority_High ((perftest_priority)(2))
typedef int32_t perftest_code;
#define perftest_code_Bottom ((perftest_code)(INT32_MIN))
#define perftest_code_MinusTwo ((perftest_code)(-2))
#define perftest_code_MinusOne ((perftest_code)(-1))
#define perftest_code_Zero ((perftest_code)(0))
#define perftest_code_Seven ((perftest_code)(7))
#define perftest_code_Eight ((perftest_code)(8))
#define perftest_code_Top ((perftest_code)(2147483647))
/* Field paths below start at a source parameter or return and list their ABI values.
 * Optional groups below name their discriminator. Rules apply only in active
 * selector arms and present enclosing groups. Absent payload wires are ignored. */
typedef struct perftest_canonical_token perftest_canonical_token;
void perftest_drop_canonical_token(perftest_canonical_token *ptr);
typedef struct perftest_numeric_loan_owner perftest_numeric_loan_owner;
void perftest_drop_numeric_loan_owner(perftest_numeric_loan_owner *ptr);
typedef struct perftest_mutable_bytes perftest_mutable_bytes;
void perftest_drop_mutable_bytes(perftest_mutable_bytes *ptr);
typedef struct perftest_borrow_packet perftest_borrow_packet;
void perftest_drop_borrow_packet(perftest_borrow_packet *ptr);
typedef struct perftest_borrow_no_clone perftest_borrow_no_clone;
void perftest_drop_borrow_no_clone(perftest_borrow_no_clone *ptr);
typedef struct perftest_c_output_resource perftest_c_output_resource;
void perftest_drop_c_output_resource(perftest_c_output_resource *ptr);
typedef struct perftest_getter_owner perftest_getter_owner;
void perftest_drop_getter_owner(perftest_getter_owner *ptr);
typedef struct perftest_getter_child perftest_getter_child;
void perftest_drop_getter_child(perftest_getter_child *ptr);
typedef struct perftest_getter_leaf perftest_getter_leaf;
void perftest_drop_getter_leaf(perftest_getter_leaf *ptr);
typedef struct perftest_panic_output perftest_panic_output;
void perftest_drop_panic_output(perftest_panic_output *ptr);
typedef struct perftest_callback_return_resource perftest_callback_return_resource;
void perftest_drop_callback_return_resource(perftest_callback_return_resource *ptr);
typedef struct perftest_callback_return_job perftest_callback_return_job;
void perftest_drop_callback_return_job(perftest_callback_return_job *ptr);
typedef struct perftest_callback_return_handler perftest_callback_return_handler;
void perftest_drop_callback_return_handler(perftest_callback_return_handler *ptr);
typedef struct perftest_alias_handler perftest_alias_handler;
void perftest_drop_alias_handler(perftest_alias_handler *ptr);
typedef struct perftest_enum_payload perftest_enum_payload;
void perftest_drop_enum_payload(perftest_enum_payload *ptr);
typedef struct perftest_storage perftest_storage;
void perftest_drop_storage(perftest_storage *ptr);
typedef struct perftest_payload_handler perftest_payload_handler;
void perftest_drop_payload_handler(perftest_payload_handler *ptr);
typedef struct perftest_payload_vec_handler perftest_payload_vec_handler;
void perftest_drop_payload_vec_handler(perftest_payload_vec_handler *ptr);
typedef struct perftest_blob perftest_blob;
void perftest_drop_blob(perftest_blob *ptr);
typedef struct perftest_report perftest_report;
void perftest_drop_report(perftest_report *ptr);
typedef struct perftest_report_struct perftest_report_struct;
void perftest_drop_report_struct(perftest_report_struct *ptr);
typedef struct perftest_summary perftest_summary;
void perftest_drop_summary(perftest_summary *ptr);
typedef struct perftest_unsigned perftest_unsigned;
void perftest_drop_unsigned(perftest_unsigned *ptr);
typedef struct perftest_archive perftest_archive;
void perftest_drop_archive(perftest_archive *ptr);
typedef struct perftest_owned_resource perftest_owned_resource;
void perftest_drop_owned_resource(perftest_owned_resource *ptr);
typedef struct perftest_niche_choice perftest_niche_choice;
void perftest_drop_niche_choice(perftest_niche_choice *ptr);
typedef struct perftest_option_ctor perftest_option_ctor;
void perftest_drop_option_ctor(perftest_option_ctor *ptr);
typedef struct perftest_option_choice perftest_option_choice;
void perftest_drop_option_choice(perftest_option_choice *ptr);
typedef struct { const uint8_t *data; size_t len; } perftest_buffer_view;
/* Exclusive borrowed bytes; never free or consume. Keep the owner alive, and do not access it or overlapping storage until the view's last use. */
typedef struct { uint8_t *data; size_t len; } perftest_buffer_view_mut;
typedef struct {
#ifdef __cplusplus
    alignas(8)
#else
    _Alignas(8)
#endif
    unsigned char _storage[24];
} perftest_owned_string;
/* Owning value: move, never duplicate ownership. Drop after the last use of its views; consumption replaces it with an empty value. */
void perftest_drop_owned_string(perftest_owned_string *value);
size_t perftest_owned_string_len(const perftest_owned_string *value);
/* Borrowed view; never free it. The owner retains the allocation. A later mutable view invalidates earlier views. */
perftest_buffer_view perftest_owned_string_view(const perftest_owned_string *value);
typedef struct {
#ifdef __cplusplus
    alignas(8)
#else
    _Alignas(8)
#endif
    unsigned char _storage[24];
} perftest_owned_vec_i64_8f793c725f29723e;
/* Owning value: move, never duplicate ownership. Drop after the last use of its views; consumption replaces it with an empty value. */
void perftest_drop_owned_vec_i64_8f793c725f29723e(perftest_owned_vec_i64_8f793c725f29723e *value);
size_t perftest_owned_vec_i64_8f793c725f29723e_len(const perftest_owned_vec_i64_8f793c725f29723e *value);
/* Borrowed view; never free. Keep the owner alive; do not mutate it or obtain overlapping exclusive/mutable access until the view's last use. */
perftest_i64_slice_view perftest_owned_vec_i64_8f793c725f29723e_view(const perftest_owned_vec_i64_8f793c725f29723e *value);
/* Borrowed element; index must be smaller than the owner length. */
const int64_t *perftest_owned_vec_i64_8f793c725f29723e_get(const perftest_owned_vec_i64_8f793c725f29723e *value,size_t index);
typedef struct {
#ifdef __cplusplus
    alignas(8)
#else
    _Alignas(8)
#endif
    unsigned char _storage[24];
} perftest_owned_vec_u8_672e72343c1b4cb4;
/* Owning value: move, never duplicate ownership. Drop after the last use of its views; consumption replaces it with an empty value. */
void perftest_drop_owned_vec_u8_672e72343c1b4cb4(perftest_owned_vec_u8_672e72343c1b4cb4 *value);
size_t perftest_owned_vec_u8_672e72343c1b4cb4_len(const perftest_owned_vec_u8_672e72343c1b4cb4 *value);
/* Borrowed view; never free it. The owner retains the allocation. A later mutable view invalidates earlier views. */
perftest_buffer_view perftest_owned_vec_u8_672e72343c1b4cb4_view(const perftest_owned_vec_u8_672e72343c1b4cb4 *value);
/* Exclusive borrowed view; never free it. Keep the owner alive and preserve exclusive access until the view's last use. */
perftest_buffer_view_mut perftest_owned_vec_u8_672e72343c1b4cb4_view_mut(perftest_owned_vec_u8_672e72343c1b4cb4 *value);
#define perftest_WIRE_BARE_COUNT_TAG ((int32_t)0)
#define perftest_WIRE_BARE_PACKET_TAG ((int32_t)1)
#define perftest_WIRE_CHECKED_EVENT_EMPTY_TAG ((int32_t)0)
#define perftest_WIRE_CHECKED_EVENT_DATA_TAG ((int32_t)1)
#define perftest_wire_checked_event_Empty ((int32_t)0)
#define perftest_wire_checked_event_Data ((int32_t)1)
typedef struct {
    int32_t tag;
    union {
    struct {
        perftest_callback_return_resource * first;
        int64_t marker;
        perftest_callback_return_resource * last;
    } Data;
    } payload;
 } perftest_wire_checked_event;
/* Owning tagged value: never copy ownership. Tag -1 is empty. Drop releases only the selected payload. Take transfers the carrier and empties its old slot. */
void perftest_drop_wire_checked_event(perftest_wire_checked_event *value);
perftest_wire_checked_event perftest_take_wire_checked_event(perftest_wire_checked_event *value);
#define perftest_WIRE_EMPTY_UNIT_TAG ((int32_t)0)
#define perftest_WIRE_EMPTY_TUPLE_TAG ((int32_t)1)
#define perftest_WIRE_EMPTY_NAMED_TAG ((int32_t)2)
#define perftest_wire_empty_Unit ((int32_t)0)
#define perftest_wire_empty_Tuple ((int32_t)1)
#define perftest_wire_empty_Named ((int32_t)2)
typedef struct {
    int32_t tag;
 } perftest_wire_empty;
/* Owning tagged value: never copy ownership. Tag -1 is empty. Drop releases only the selected payload. Take transfers the carrier and empties its old slot. */
void perftest_drop_wire_empty(perftest_wire_empty *value);
perftest_wire_empty perftest_take_wire_empty(perftest_wire_empty *value);
#define perftest_WIRE_EVENT_IDLE_TAG ((int32_t)0)
#define perftest_WIRE_EVENT_COUNT_TAG ((int32_t)1)
#define perftest_WIRE_EVENT_PACKET_TAG ((int32_t)2)
#define perftest_WIRE_EVENT_EMPTY_TUPLE_TAG ((int32_t)3)
#define perftest_WIRE_EVENT_EMPTY_RECORD_TAG ((int32_t)4)
#define perftest_wire_event_Idle ((int32_t)0)
#define perftest_wire_event_Count ((int32_t)1)
#define perftest_wire_event_Packet ((int32_t)2)
#define perftest_wire_event_EmptyTuple ((int32_t)3)
#define perftest_wire_event_EmptyRecord ((int32_t)4)
typedef struct {
    int32_t tag;
    union {
    struct {
        uint64_t v0;
    } Count;
    struct {
        uint64_t id;
        perftest_owned_vec_u8_672e72343c1b4cb4 bytes;
    } Packet;
    } payload;
 } perftest_wire_event;
/* Owning tagged value: never copy ownership. Tag -1 is empty. Drop releases only the selected payload. Take transfers the carrier and empties its old slot. */
void perftest_drop_wire_event(perftest_wire_event *value);
perftest_wire_event perftest_take_wire_event(perftest_wire_event *value);
#define perftest_WIRE_OPTIONAL_EVENT_EMPTY_TAG ((int32_t)0)
#define perftest_WIRE_OPTIONAL_EVENT_BYTES_TAG ((int32_t)1)
#define perftest_wire_optional_event_Empty ((int32_t)0)
#define perftest_wire_optional_event_Bytes ((int32_t)1)
typedef struct {
    int32_t tag;
    union {
    struct {
        int32_t payload_v0;
        perftest_owned_vec_u8_672e72343c1b4cb4 payload_v1;
        perftest_callback_return_resource * tail;
    } Bytes;
    } payload;
 } perftest_wire_optional_event;
/* Owning tagged value: never copy ownership. Tag -1 is empty. Drop releases only the selected payload. Take transfers the carrier and empties its old slot. */
void perftest_drop_wire_optional_event(perftest_wire_optional_event *value);
perftest_wire_optional_event perftest_take_wire_optional_event(perftest_wire_optional_event *value);
#define perftest_WIRE_OWNED_EVENT_EMPTY_TAG ((int32_t)0)
#define perftest_WIRE_OWNED_EVENT_PAIR_TAG ((int32_t)1)
#define perftest_WIRE_OWNED_EVENT_TEXT_TAG ((int32_t)2)
#define perftest_wire_owned_event_Empty ((int32_t)0)
#define perftest_wire_owned_event_Pair ((int32_t)1)
#define perftest_wire_owned_event_Text ((int32_t)2)
typedef struct {
    int32_t tag;
    union {
    struct {
        perftest_callback_return_resource * first;
        perftest_callback_return_resource * second;
    } Pair;
    struct {
        perftest_owned_string v0;
    } Text;
    } payload;
 } perftest_wire_owned_event;
/* Owning tagged value: never copy ownership. Tag -1 is empty. Drop releases only the selected payload. Take transfers the carrier and empties its old slot. */
void perftest_drop_wire_owned_event(perftest_wire_owned_event *value);
perftest_wire_owned_event perftest_take_wire_owned_event(perftest_wire_owned_event *value);
#define perftest_RESULT_UNIT_STRING_EDA9924DF8301F5E_OK_TAG ((int32_t)0)
#define perftest_RESULT_UNIT_STRING_EDA9924DF8301F5E_ERR_TAG ((int32_t)1)
#define perftest_wire_notice_Ok ((int32_t)0)
#define perftest_wire_notice_Err ((int32_t)1)
typedef struct {
    int32_t tag;
    union {
    struct {
        perftest_owned_string v0;
    } Err;
    } payload;
 } perftest_wire_notice;
/* Owning tagged value: never copy ownership. Tag -1 is empty. Drop releases only the selected payload. Take transfers the carrier and empties its old slot. */
void perftest_drop_wire_notice(perftest_wire_notice *value);
perftest_wire_notice perftest_take_wire_notice(perftest_wire_notice *value);
#define perftest_RESULT_I64_STRING_9A3B51DD1383E09C_OK_TAG ((int32_t)0)
#define perftest_RESULT_I64_STRING_9A3B51DD1383E09C_ERR_TAG ((int32_t)1)
#define perftest_wire_decision_Ok ((int32_t)0)
#define perftest_wire_decision_Err ((int32_t)1)
typedef struct {
    int32_t tag;
    union {
    struct {
        int64_t v0;
    } Ok;
    struct {
        perftest_owned_string v0;
    } Err;
    } payload;
 } perftest_wire_decision;
/* Owning tagged value: never copy ownership. Tag -1 is empty. Drop releases only the selected payload. Take transfers the carrier and empties its old slot. */
void perftest_drop_wire_decision(perftest_wire_decision *value);
perftest_wire_decision perftest_take_wire_decision(perftest_wire_decision *value);
/* Rust signature: (String)->String. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_buffer (*run)(void *context, perftest_owned_string arg0);
    void *context;
    void (*drop)(void *context);
    void (*release_result)(void *context, const perftest_buffer *result);
} perftest_callback_0254ff800a6840ea;
typedef struct {
    perftest_owned_resource * v0;
    uint32_t v1;
    perftest_buffer v2;
    perftest_owned_resource * v3;
} perftest_callback_0605b38a2f053a56_callback_return_w3_row;
typedef struct { perftest_callback_0605b38a2f053a56_callback_return_w3_row *data; size_t len; } perftest_callback_0605b38a2f053a56_callback_return_w3_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    int32_t v0;
    perftest_callback_0605b38a2f053a56_callback_return_w3_rows v1;
} perftest_callback_0605b38a2f053a56_result;
/* Rust signature: ()->Option < Vec < Option < perftest_flat :: FixedCleanupRecord > > >. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_callback_0605b38a2f053a56_result (*run)(void *context);
    void *context;
    void (*drop)(void *context);
    void (*release_result)(void *context, const perftest_callback_0605b38a2f053a56_result *result);
} perftest_callback_0605b38a2f053a56;
/* Rust signature: (& perftest_flat :: BorrowPacket)->(). The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    void (*run)(void *context, perftest_borrow_packet * arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_078f14fba1e1a0bf;
typedef struct {
    perftest_callback_return_resource * v0;
} perftest_callback_0c7ae0f660edb387_callback_return_w1_row;
typedef struct { perftest_callback_0c7ae0f660edb387_callback_return_w1_row *data; size_t len; } perftest_callback_0c7ae0f660edb387_callback_return_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Rust signature: ()->Vec < perftest_flat :: CallbackReturnResource >. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_callback_0c7ae0f660edb387_callback_return_w1_rows (*run)(void *context);
    void *context;
    void (*drop)(void *context);
    void (*release_result)(void *context, const perftest_callback_0c7ae0f660edb387_callback_return_w1_rows *result);
} perftest_callback_0c7ae0f660edb387;
/* Rust signature: (f64)->f64. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    double (*run)(void *context, double arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_1877262b1efa0588;
/* Rust signature: (& perftest_flat :: Payload)->(). The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    void (*run)(void *context, int64_t arg0, int32_t arg1, double arg2, uint8_t arg3);
    void *context;
    void (*drop)(void *context);
} perftest_callback_1d00a372255fa1f3;
/* Rust signature: (perftest_flat :: CallbackReturnChoice)->perftest_flat :: CallbackReturnChoice. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_callback_return_choice (*run)(void *context, perftest_callback_return_choice arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_1e259c5420a05522;
/* Rust signature: (& [i64])->(). The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    void (*run)(void *context, perftest_i64_slice_view arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_3832b9cb035dc725;
typedef struct {
    perftest_owned_resource * v0;
    perftest_owned_resource * v1;
} perftest_callback_396f37c4ec343c74_result;
/* Rust signature: ()->perftest_flat :: AliasPair. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_callback_396f37c4ec343c74_result (*run)(void *context);
    void *context;
    void (*drop)(void *context);
} perftest_callback_396f37c4ec343c74;
typedef struct {
    int64_t v0;
    perftest_buffer v1;
} perftest_callback_3c5d45f70fd17829_result;
/* Rust signature: (perftest_flat :: CallbackReturnRecord)->perftest_flat :: CallbackReturnRecord. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_callback_3c5d45f70fd17829_result (*run)(void *context, int64_t arg0, perftest_owned_string arg1);
    void *context;
    void (*drop)(void *context);
    void (*release_result)(void *context, const perftest_callback_3c5d45f70fd17829_result *result);
} perftest_callback_3c5d45f70fd17829;
typedef struct {
    int64_t v0;
    int32_t v1;
    double v2;
    uint8_t v3;
} perftest_callback_3ef4db8ef274466f_callback_arg_0_w0_row;
typedef struct { perftest_callback_3ef4db8ef274466f_callback_arg_0_w0_row *data; size_t len; } perftest_callback_3ef4db8ef274466f_callback_arg_0_w0_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_callback_3ef4db8ef274466f_callback_arg_0_w0_rows_free(perftest_callback_3ef4db8ef274466f_callback_arg_0_w0_rows rows);
/* Rust signature: (& [perftest_flat :: Payload])->(). The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    void (*run)(void *context, perftest_callback_3ef4db8ef274466f_callback_arg_0_w0_rows arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_3ef4db8ef274466f;
/* Rust signature: ()->perftest_flat :: CallbackReturnResource. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_callback_return_resource * (*run)(void *context);
    void *context;
    void (*drop)(void *context);
} perftest_callback_4f6170b342252c1b;
/* Rust signature: (perftest_flat :: CanonMillis)->perftest_flat :: CanonMillis. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    int64_t (*run)(void *context, int64_t arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_4f90a51a652b13b2;
typedef struct {
    perftest_owned_resource * v0;
    uint32_t v1;
    perftest_buffer v2;
    perftest_owned_resource * v3;
} perftest_callback_5b6f807c27356f4b_callback_return_w8_row;
typedef struct { perftest_callback_5b6f807c27356f4b_callback_return_w8_row *data; size_t len; } perftest_callback_5b6f807c27356f4b_callback_return_w8_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    perftest_callback_5b6f807c27356f4b_callback_return_w8_rows v0;
} perftest_callback_5b6f807c27356f4b_callback_return_w4_row;
typedef struct { perftest_callback_5b6f807c27356f4b_callback_return_w4_row *data; size_t len; } perftest_callback_5b6f807c27356f4b_callback_return_w4_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    perftest_owned_resource * v0;
    perftest_callback_5b6f807c27356f4b_callback_return_w4_rows v1;
    perftest_owned_resource * v2;
} perftest_callback_5b6f807c27356f4b_result;
/* Rust signature: ()->perftest_flat :: CleanupGroup. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_callback_5b6f807c27356f4b_result (*run)(void *context);
    void *context;
    void (*drop)(void *context);
    void (*release_result)(void *context, const perftest_callback_5b6f807c27356f4b_result *result);
} perftest_callback_5b6f807c27356f4b;
/* Rust signature: (Vec < u8 >)->Vec < u8 >. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_buffer (*run)(void *context, perftest_owned_vec_u8_672e72343c1b4cb4 arg0);
    void *context;
    void (*drop)(void *context);
    void (*release_result)(void *context, const perftest_buffer *result);
} perftest_callback_629e2a5bc2c646bd;
typedef struct {
    perftest_callback_return_resource * v0;
    uint32_t v1;
} perftest_callback_6ad92de9db85defc_result;
/* Rust signature: ()->perftest_flat :: CallbackReturnPair. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_callback_6ad92de9db85defc_result (*run)(void *context);
    void *context;
    void (*drop)(void *context);
} perftest_callback_6ad92de9db85defc;
/* Rust signature: (& perftest_flat :: BorrowNoClone)->(). The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    void (*run)(void *context, const perftest_borrow_no_clone * arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_73d1696b3b705bd1;
typedef struct {
    int32_t v0;
    int64_t v1;
} perftest_callback_7955cb4745523772_result;
/* Rust signature: (Option < i64 >)->Option < i64 >. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_callback_7955cb4745523772_result (*run)(void *context, int32_t arg0, int64_t arg1);
    void *context;
    void (*drop)(void *context);
} perftest_callback_7955cb4745523772;
/* Rust signature: ()->i64. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    int64_t (*run)(void *context);
    void *context;
    void (*drop)(void *context);
} perftest_callback_80df196c35a25faa;
typedef struct {
    perftest_owned_resource * v0;
} perftest_callback_8735da2fee137b57_callback_return_w1_row;
typedef struct { perftest_callback_8735da2fee137b57_callback_return_w1_row *data; size_t len; } perftest_callback_8735da2fee137b57_callback_return_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Rust signature: ()->Vec < perftest_flat :: OwnedResource >. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_callback_8735da2fee137b57_callback_return_w1_rows (*run)(void *context);
    void *context;
    void (*drop)(void *context);
    void (*release_result)(void *context, const perftest_callback_8735da2fee137b57_callback_return_w1_rows *result);
} perftest_callback_8735da2fee137b57;
/* Rust signature: (char)->char. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    uint32_t (*run)(void *context, uint32_t arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_87ab5bb17593ae00;
/* Rust signature: (& perftest_flat :: BorrowPacket)->(). The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    void (*run)(void *context, uintptr_t arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_8df66309051ff0c4;
/* Rust signature: (u128)->u128. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_int128 (*run)(void *context, perftest_int128 arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_932558439be4ffca;
/* Rust signature: (i16)->i16. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    int16_t (*run)(void *context, int16_t arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_9b2f0dd74406582c;
/* Rust signature: (Option < & perftest_flat :: BorrowPacket >)->(). The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    void (*run)(void *context, const perftest_borrow_packet * arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_a1983d7a373db49d;
/* Rust signature: (i64)->i64. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    int64_t (*run)(void *context, int64_t arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_a4bc3153f04892c6;
typedef struct {
    perftest_owned_resource * v0;
    uint32_t v1;
    perftest_buffer v2;
    perftest_owned_resource * v3;
} perftest_callback_a7558edd85392388_result;
/* Rust signature: ()->perftest_flat :: FixedCleanupRecord. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_callback_a7558edd85392388_result (*run)(void *context);
    void *context;
    void (*drop)(void *context);
    void (*release_result)(void *context, const perftest_callback_a7558edd85392388_result *result);
} perftest_callback_a7558edd85392388;
/* Rust signature: (perftest_flat :: CanonMillis)->(). The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    void (*run)(void *context, int64_t arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_a97639874330f1a4;
typedef struct {
    int64_t v0;
} perftest_callback_aaca2bf4492ad16a_callback_arg_0_w0_row;
typedef struct { perftest_callback_aaca2bf4492ad16a_callback_arg_0_w0_row *data; size_t len; } perftest_callback_aaca2bf4492ad16a_callback_arg_0_w0_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_callback_aaca2bf4492ad16a_callback_arg_0_w0_rows_free(perftest_callback_aaca2bf4492ad16a_callback_arg_0_w0_rows rows);
typedef struct {
    int64_t v0;
} perftest_callback_aaca2bf4492ad16a_callback_return_w1_row;
typedef struct { perftest_callback_aaca2bf4492ad16a_callback_return_w1_row *data; size_t len; } perftest_callback_aaca2bf4492ad16a_callback_return_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Rust signature: (Vec < i64 >)->Vec < i64 >. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_callback_aaca2bf4492ad16a_callback_return_w1_rows (*run)(void *context, perftest_callback_aaca2bf4492ad16a_callback_arg_0_w0_rows arg0);
    void *context;
    void (*drop)(void *context);
    void (*release_result)(void *context, const perftest_callback_aaca2bf4492ad16a_callback_return_w1_rows *result);
} perftest_callback_aaca2bf4492ad16a;
/* Rust signature: (& perftest_flat :: BorrowPacket)->(). The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    void (*run)(void *context, const perftest_borrow_packet * arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_ad0b57894c7bbea6;
/* Rust signature: (i128)->i128. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_int128 (*run)(void *context, perftest_int128 arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_af8866ae3e4d0e12;
/* Rust signature: ()->perftest_flat :: WireCheckedEvent. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_wire_checked_event (*run)(void *context);
    void *context;
    void (*drop)(void *context);
} perftest_callback_b3a926c45f75675c;
/* Rust signature: (:: core :: result :: Result < () , String >)->:: core :: result :: Result < i64 , String >. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_wire_decision (*run)(void *context, perftest_wire_notice arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_b7adf34facddaf10;
typedef struct {
    perftest_c_output_resource * v0;
    perftest_owned_string v1;
    perftest_c_output_resource * v2;
} perftest_callback_b98c737eadfea95e_callback_arg_0_w4_row;
typedef struct { perftest_callback_b98c737eadfea95e_callback_arg_0_w4_row *data; size_t len; } perftest_callback_b98c737eadfea95e_callback_arg_0_w4_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_callback_b98c737eadfea95e_callback_arg_0_w4_rows_free(perftest_callback_b98c737eadfea95e_callback_arg_0_w4_rows rows);
typedef struct {
    perftest_callback_b98c737eadfea95e_callback_arg_0_w4_rows v0;
} perftest_callback_b98c737eadfea95e_callback_arg_0_w0_row;
typedef struct { perftest_callback_b98c737eadfea95e_callback_arg_0_w0_row *data; size_t len; } perftest_callback_b98c737eadfea95e_callback_arg_0_w0_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_callback_b98c737eadfea95e_callback_arg_0_w0_rows_free(perftest_callback_b98c737eadfea95e_callback_arg_0_w0_rows rows);
/* Rust signature: (Vec < Vec < perftest_flat :: CallbackRow > >)->(). The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    void (*run)(void *context, perftest_callback_b98c737eadfea95e_callback_arg_0_w0_rows arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_b98c737eadfea95e;
/* Rust signature: ()->Option < perftest_flat :: CallbackReturnResource >. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_callback_return_resource * (*run)(void *context);
    void *context;
    void (*drop)(void *context);
} perftest_callback_bf3665103e007fe6;
/* Rust signature: (u64)->u64. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    uint64_t (*run)(void *context, uint64_t arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_cdccf65221eab046;
/* Rust signature: (i64)->(). The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    void (*run)(void *context, int64_t arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_cfa0a1cf790c7d8d;
/* Rust signature: (f32)->f32. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    float (*run)(void *context, float arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_d47c7bdcce5eb73a;
/* Rust signature: (perftest_flat :: WireEvent)->perftest_flat :: WireEvent. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_wire_event (*run)(void *context, perftest_wire_event arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_d67524396b65a6b2;
/* Rust signature: (perftest_flat :: CanonOwned)->perftest_flat :: CanonOwned. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_canonical_token * (*run)(void *context, perftest_canonical_token * arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_e00f09649cf788a6;
/* Rust signature: ()->char. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    uint32_t (*run)(void *context);
    void *context;
    void (*drop)(void *context);
} perftest_callback_e79b477ebab70ab0;
/* Rust signature: (i8)->i8. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    int8_t (*run)(void *context, int8_t arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_e7c993c21d79dcc8;
/* Rust signature: (perftest_flat :: WireOwnedEvent)->perftest_flat :: WireOwnedEvent. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_wire_owned_event (*run)(void *context, perftest_wire_owned_event arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_f371ab967149fa90;
typedef struct {
    perftest_callback_return_resource * v0;
    uint32_t v1;
} perftest_callback_f8aec5520f68a9c7_result;
/* Rust signature: ()->perftest_flat :: CallbackReturnBorrowedPair. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    perftest_callback_f8aec5520f68a9c7_result (*run)(void *context);
    void *context;
    void (*drop)(void *context);
} perftest_callback_f8aec5520f68a9c7;
/* Rust signature: (bool)->bool. The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    uint8_t (*run)(void *context, uint8_t arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_fac4c5ae31f5b10e;
/* Mutable opaque argument loans require exclusive access for the duration of run. Use them only within that invocation and never free or consume them. */
/* Rust signature: (Option < & mut perftest_flat :: BorrowNoClone >)->(). The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    void (*run)(void *context, perftest_borrow_no_clone * arg0);
    void *context;
    void (*drop)(void *context);
} perftest_callback_fd120b3559161d56;
typedef perftest_callback_8735da2fee137b57 perftest_alias_callback_rows_callback;
typedef perftest_callback_8735da2fee137b57_callback_return_w1_rows perftest_alias_callback_rows_callback_return;
typedef perftest_callback_8735da2fee137b57_callback_return_w1_row perftest_alias_callback_rows_callback_return_row;
typedef perftest_callback_396f37c4ec343c74 perftest_alias_handler_new_callback;
typedef perftest_callback_396f37c4ec343c74_result perftest_alias_handler_new_callback_return;
typedef perftest_callback_73d1696b3b705bd1 perftest_borrow_no_clone_emit_callback;
typedef perftest_callback_fd120b3559161d56 perftest_borrow_no_clone_emit_mut_callback;
typedef perftest_callback_ad0b57894c7bbea6 perftest_borrow_packet_emit_callback;
typedef perftest_callback_078f14fba1e1a0bf perftest_borrow_packet_emit_copy_callback;
typedef perftest_callback_8df66309051ff0c4 perftest_borrow_packet_emit_expanded_callback;
typedef perftest_callback_8df66309051ff0c4 perftest_borrow_packet_emit_expanded_other_callback;
typedef perftest_callback_a1983d7a373db49d perftest_borrow_packet_emit_optional_callback;
typedef perftest_callback_ad0b57894c7bbea6 perftest_borrow_packet_emit_worker_callback;
typedef perftest_callback_b98c737eadfea95e perftest_c_output_callback_callback;
typedef perftest_callback_b98c737eadfea95e_callback_arg_0_w0_rows perftest_c_output_callback_callback_arg0;
static inline void perftest_c_output_callback_callback_arg0_free(perftest_c_output_callback_callback_arg0 value) { perftest_callback_b98c737eadfea95e_callback_arg_0_w0_rows_free(value); }
typedef perftest_callback_fac4c5ae31f5b10e perftest_callback_return_bool_callback;
typedef uint8_t perftest_callback_return_bool_callback_return;
typedef perftest_callback_f8aec5520f68a9c7 perftest_callback_return_borrowed_pair_catch_callback;
typedef perftest_callback_f8aec5520f68a9c7_result perftest_callback_return_borrowed_pair_catch_callback_return;
typedef perftest_callback_629e2a5bc2c646bd perftest_callback_return_bytes_callback;
typedef perftest_buffer perftest_callback_return_bytes_callback_return;
typedef perftest_callback_87ab5bb17593ae00 perftest_callback_return_c_result_callback;
typedef uint32_t perftest_callback_return_c_result_callback_return;
typedef perftest_callback_a4bc3153f04892c6 perftest_callback_return_catch_callback;
typedef int64_t perftest_callback_return_catch_callback_return;
typedef perftest_callback_87ab5bb17593ae00 perftest_callback_return_char_callback;
typedef uint32_t perftest_callback_return_char_callback_return;
typedef perftest_callback_e79b477ebab70ab0 perftest_callback_return_char_catch_callback;
typedef uint32_t perftest_callback_return_char_catch_callback_return;
typedef perftest_callback_1e259c5420a05522 perftest_callback_return_enum_callback;
typedef perftest_callback_return_choice perftest_callback_return_enum_callback_return;
typedef perftest_callback_d47c7bdcce5eb73a perftest_callback_return_f32_callback;
typedef float perftest_callback_return_f32_callback_return;
typedef perftest_callback_1877262b1efa0588 perftest_callback_return_float_callback;
typedef double perftest_callback_return_float_callback_return;
typedef perftest_callback_a4bc3153f04892c6 perftest_callback_return_handler_many_handlers;
typedef int64_t perftest_callback_return_handler_many_handlers_return;
typedef perftest_callback_a4bc3153f04892c6 perftest_callback_return_handler_new_callback;
typedef int64_t perftest_callback_return_handler_new_callback_return;
typedef perftest_callback_a4bc3153f04892c6 perftest_callback_return_handler_value_handler;
typedef int64_t perftest_callback_return_handler_value_handler_return;
typedef perftest_callback_9b2f0dd74406582c perftest_callback_return_i16_callback;
typedef int16_t perftest_callback_return_i16_callback_return;
typedef perftest_callback_a4bc3153f04892c6 perftest_callback_return_i64_callback;
typedef int64_t perftest_callback_return_i64_callback_return;
typedef perftest_callback_e7c993c21d79dcc8 perftest_callback_return_i8_callback;
typedef int8_t perftest_callback_return_i8_callback_return;
typedef perftest_callback_7955cb4745523772 perftest_callback_return_optional_callback;
typedef perftest_callback_7955cb4745523772_result perftest_callback_return_optional_callback_return;
typedef perftest_callback_4f6170b342252c1b perftest_callback_return_owned_callback;
typedef perftest_callback_return_resource * perftest_callback_return_owned_callback_return;
typedef perftest_callback_bf3665103e007fe6 perftest_callback_return_owned_optional_callback;
typedef perftest_callback_return_resource * perftest_callback_return_owned_optional_callback_return;
typedef perftest_callback_0c7ae0f660edb387 perftest_callback_return_owned_vector_callback;
typedef perftest_callback_0c7ae0f660edb387_callback_return_w1_rows perftest_callback_return_owned_vector_callback_return;
typedef perftest_callback_0c7ae0f660edb387_callback_return_w1_row perftest_callback_return_owned_vector_callback_return_row;
typedef perftest_callback_0c7ae0f660edb387 perftest_callback_return_owned_vector_catch_callback;
typedef perftest_callback_0c7ae0f660edb387_callback_return_w1_rows perftest_callback_return_owned_vector_catch_callback_return;
typedef perftest_callback_0c7ae0f660edb387_callback_return_w1_row perftest_callback_return_owned_vector_catch_callback_return_row;
typedef perftest_callback_6ad92de9db85defc perftest_callback_return_pair_catch_callback;
typedef perftest_callback_6ad92de9db85defc_result perftest_callback_return_pair_catch_callback_return;
typedef perftest_callback_3c5d45f70fd17829 perftest_callback_return_record_callback;
typedef perftest_callback_3c5d45f70fd17829_result perftest_callback_return_record_callback_return;
typedef perftest_callback_a4bc3153f04892c6 perftest_callback_return_spawn_callback;
typedef int64_t perftest_callback_return_spawn_callback_return;
typedef perftest_callback_0254ff800a6840ea perftest_callback_return_text_callback;
typedef perftest_buffer perftest_callback_return_text_callback_return;
typedef perftest_callback_932558439be4ffca perftest_callback_return_u128_callback;
typedef perftest_int128 perftest_callback_return_u128_callback_return;
typedef perftest_callback_cfa0a1cf790c7d8d perftest_callback_return_unit_callback;
typedef perftest_callback_cdccf65221eab046 perftest_callback_return_unsigned_callback;
typedef uint64_t perftest_callback_return_unsigned_callback_return;
typedef perftest_callback_aaca2bf4492ad16a perftest_callback_return_vector_callback;
typedef perftest_callback_aaca2bf4492ad16a_callback_return_w1_rows perftest_callback_return_vector_callback_return;
typedef perftest_callback_aaca2bf4492ad16a_callback_return_w1_row perftest_callback_return_vector_callback_return_row;
typedef perftest_callback_aaca2bf4492ad16a_callback_arg_0_w0_rows perftest_callback_return_vector_callback_arg0;
static inline void perftest_callback_return_vector_callback_arg0_free(perftest_callback_return_vector_callback_arg0 value) { perftest_callback_aaca2bf4492ad16a_callback_arg_0_w0_rows_free(value); }
typedef perftest_callback_af8866ae3e4d0e12 perftest_callback_return_wide_callback;
typedef perftest_int128 perftest_callback_return_wide_callback_return;
typedef perftest_callback_80df196c35a25faa perftest_callback_return_zero_callback;
typedef int64_t perftest_callback_return_zero_callback_return;
typedef perftest_callback_4f90a51a652b13b2 perftest_canonical_millis_callback_callback;
typedef int64_t perftest_canonical_millis_callback_callback_return;
typedef perftest_callback_a97639874330f1a4 perftest_canonical_millis_notify_callback;
typedef perftest_callback_e00f09649cf788a6 perftest_canonical_owned_callback_callback;
typedef perftest_canonical_token * perftest_canonical_owned_callback_callback_return;
typedef perftest_callback_5b6f807c27356f4b perftest_cleanup_group_call_callback;
typedef perftest_callback_5b6f807c27356f4b_result perftest_cleanup_group_call_callback_return;
typedef perftest_callback_0605b38a2f053a56 perftest_cleanup_optional_call_callback;
typedef perftest_callback_0605b38a2f053a56_result perftest_cleanup_optional_call_callback_return;
typedef perftest_callback_a7558edd85392388 perftest_fixed_cleanup_call_callback;
typedef perftest_callback_a7558edd85392388_result perftest_fixed_cleanup_call_callback_return;
typedef perftest_callback_3832b9cb035dc725 perftest_numeric_loan_emit_callback;
typedef perftest_callback_1d00a372255fa1f3 perftest_payload_handler_new_f;
typedef perftest_callback_3ef4db8ef274466f perftest_payload_vec_handler_new_f;
typedef perftest_callback_3ef4db8ef274466f_callback_arg_0_w0_rows perftest_payload_vec_handler_new_f_arg0;
static inline void perftest_payload_vec_handler_new_f_arg0_free(perftest_payload_vec_handler_new_f_arg0 value) { perftest_callback_3ef4db8ef274466f_callback_arg_0_w0_rows_free(value); }
typedef perftest_callback_b3a926c45f75675c perftest_wire_checked_callback_callback;
typedef perftest_wire_checked_event perftest_wire_checked_callback_callback_return;
typedef perftest_callback_d67524396b65a6b2 perftest_wire_event_callback_callback;
typedef perftest_wire_event perftest_wire_event_callback_callback_return;
typedef perftest_callback_f371ab967149fa90 perftest_wire_owned_callback_callback;
typedef perftest_wire_owned_event perftest_wire_owned_callback_callback_return;
typedef perftest_callback_b7adf34facddaf10 perftest_wire_result_callback_callback;
typedef perftest_wire_decision perftest_wire_result_callback_callback_return;
typedef struct {
    int32_t code;
} perftest_canonical_error;
/* Frees owned error fields and clears them; repeated calls are harmless. */
void perftest_drop_canonical_error(perftest_canonical_error *error);
/* Field error.code: error->code. */
typedef struct {
    int64_t code;
    perftest_owned_string message;
} perftest_result_error;
/* Frees owned error fields and clears them; repeated calls are harmless. */
void perftest_drop_result_error(perftest_result_error *error);
/* Field error.code: error->code. */
/* Field error.message: error->message. */
typedef struct {
    perftest_owned_string message;
} perftest_panic_error;
/* Frees owned error fields and clears them; repeated calls are harmless. */
void perftest_drop_panic_error(perftest_panic_error *error);
/* Field error.message: error->message. */
typedef struct {
    perftest_code kind;
    int32_t v1;
    perftest_owned_string v2;
} perftest_rich_error;
/* Frees owned error fields and clears them; repeated calls are harmless. */
void perftest_drop_rich_error(perftest_rich_error *error);
/* Field error.kind: error->kind. */
/* Field error.message: error->v1, error->v2. */
/* Option option0: error->v1: 0 = None, 1 = Some; other active flags are errors. */
typedef struct {
    perftest_owned_resource * resource;
} perftest_drop_error;
/* Frees owned error fields and clears them; repeated calls are harmless. */
void perftest_drop_drop_error(perftest_drop_error *error);
/* Field error.resource: error->resource. */
typedef struct {
    perftest_owned_resource * resource;
    perftest_owned_string message;
} perftest_resource_error;
/* Frees owned error fields and clears them; repeated calls are harmless. */
void perftest_drop_resource_error(perftest_resource_error *error);
/* Field error.resource: error->resource. */
/* Field error.message: error->message. */
typedef struct {
    perftest_owned_resource * v0;
} perftest_error_collection_error_ret_w1_row;
typedef struct { perftest_error_collection_error_ret_w1_row *data; size_t len; } perftest_error_collection_error_ret_w1_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_error_collection_error_ret_w1_rows_free(perftest_error_collection_error_ret_w1_rows rows);
typedef struct {
    int64_t v0;
} perftest_error_collection_error_ret_w10_row;
typedef struct { perftest_error_collection_error_ret_w10_row *data; size_t len; } perftest_error_collection_error_ret_w10_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_error_collection_error_ret_w10_rows_free(perftest_error_collection_error_ret_w10_rows rows);
typedef struct {
    perftest_error_collection_error_ret_w10_rows v0;
} perftest_error_collection_error_ret_w6_row;
typedef struct { perftest_error_collection_error_ret_w6_row *data; size_t len; } perftest_error_collection_error_ret_w6_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_error_collection_error_ret_w6_rows_free(perftest_error_collection_error_ret_w6_rows rows);
typedef struct {
    perftest_error_collection_error_ret_w1_rows resources;
    perftest_error_collection_error_ret_w6_rows codes;
} perftest_collection_error;
/* Frees owned error fields and clears them; repeated calls are harmless. */
void perftest_drop_collection_error(perftest_collection_error *error);
/* Field error.resources: error->resources. */
/* Collection error.resources: ret_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Field error.codes: error->codes. */
/* Collection error.codes: ret_w6 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Collection error.codes[]: ret_w10 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Non-Result calls return their first value directly; additional values use output pointers.
 * Binding failures require explicit .panic() and abort. Destructors return void. */
uint64_t perftest_duration_max_millis(void);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_alias_callback_rows(perftest_callback_8735da2fee137b57 p0_callback, int64_t *out0, size_t *ownership, char * *error);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_alias_handler_call(const perftest_alias_handler * p0_w1, int64_t *out0, char * *error);
perftest_alias_handler * perftest_alias_handler_new(perftest_callback_396f37c4ec343c74 p0_callback);
/* Field return.count: return value. */
/* Field return.omitted: no boundary values. */
/* Field return.omitted_opt: no boundary values. */
/* Field return.omitted_vec: no boundary values. */
int64_t perftest_api_record_new(void);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Option option0: return value == NULL means None; non-null means Some. */
const perftest_summary * perftest_archive_latest(const perftest_archive * p0_w1);
perftest_archive * perftest_archive_new(void);
void perftest_archive_store(perftest_archive * p0_w1, int32_t p1_w1, int64_t p1_w4, double p1_w6, perftest_summary * p1_w8);
perftest_blob * perftest_blob_value_echo(perftest_blob * p0_w1);
perftest_blob * perftest_blob_value_new(int64_t p0_w1, perftest_buffer p1_w1);
void perftest_borrow_no_clone_add(perftest_borrow_no_clone * p0_w1, int64_t p1_w1);
void perftest_borrow_no_clone_emit(const perftest_borrow_no_clone * p0_w1, perftest_callback_73d1696b3b705bd1 p1_callback);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_borrow_no_clone_emit_mut(perftest_borrow_no_clone * p0_w1, perftest_callback_fd120b3559161d56 p1_callback, uint8_t p2_w1, int64_t *out0, size_t *ownership, char * *error);
perftest_borrow_no_clone * perftest_borrow_no_clone_new(void);
int64_t perftest_borrow_no_clone_value(const perftest_borrow_no_clone * p0_w1);
uintptr_t perftest_borrow_packet_counter(uintptr_t p0_w1);
void perftest_borrow_packet_emit(const perftest_borrow_packet * p0_w1, perftest_callback_ad0b57894c7bbea6 p1_callback, uintptr_t p2_w1);
void perftest_borrow_packet_emit_copy(const perftest_borrow_packet * p0_w1, perftest_callback_078f14fba1e1a0bf p1_callback, uintptr_t p2_w1);
void perftest_borrow_packet_emit_expanded(const perftest_borrow_packet * p0_w1, perftest_callback_8df66309051ff0c4 p1_callback, uintptr_t p2_w1);
void perftest_borrow_packet_emit_expanded_other(const perftest_borrow_packet * p0_w1, perftest_callback_8df66309051ff0c4 p1_callback, uintptr_t p2_w1);
void perftest_borrow_packet_emit_optional(const perftest_borrow_packet * p0_w1, perftest_callback_a1983d7a373db49d p1_callback, uint8_t p2_w1);
void perftest_borrow_packet_emit_worker(const perftest_borrow_packet * p0_w1, perftest_callback_ad0b57894c7bbea6 p1_callback);
uintptr_t perftest_borrow_packet_len(const perftest_borrow_packet * p0_w1);
perftest_borrow_packet * perftest_borrow_packet_new(uintptr_t p0_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Option option0: return value == NULL means None; non-null means Some. */
const perftest_borrow_packet * perftest_borrow_packet_optional(const perftest_borrow_packet * p0_w1, uint8_t p1_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
const perftest_borrow_packet * perftest_borrow_packet_ref(const perftest_borrow_packet * p0_w1);
uintptr_t perftest_buffer_row_constructor_calls(void);
uintptr_t perftest_buffer_row_function_calls(void);
void perftest_buffer_row_reset_counts(void);
typedef struct {
    int32_t v0;
    perftest_owned_resource * v1;
    int32_t v2;
    perftest_buffer v3;
    int32_t v4;
    perftest_buffer v5;
    const perftest_owned_resource * v6;
    perftest_buffer v7;
    perftest_buffer v8;
} perftest_buffer_rows_alternatives_p0_w1_row;
typedef struct { perftest_buffer_rows_alternatives_p0_w1_row *data; size_t len; } perftest_buffer_rows_alternatives_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection rows: p0_w1 carries rows of 9 ABI fields; element-owned fields are released separately from row storage. */
/* Option option0: row.v2: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: row.v4: 0 = None, 1 = Some; other active flags are errors. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_buffer_rows_alternatives(perftest_buffer_rows_alternatives_p0_w1_rows p0_w1, int64_t *out0, size_t *ownership, char * *error);
typedef struct {
    const perftest_owned_resource * v0;
    perftest_buffer v1;
    perftest_buffer v2;
} perftest_buffer_rows_borrowed_p1_w1_row;
typedef struct { perftest_buffer_rows_borrowed_p1_w1_row *data; size_t len; } perftest_buffer_rows_borrowed_p1_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection rows: p1_w1 carries rows of 3 ABI fields; element-owned fields are released separately from row storage. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_buffer_rows_borrowed(perftest_owned_resource * p0_w1, perftest_buffer_rows_borrowed_p1_w1_rows p1_w1, int64_t *out0, char * *error);
typedef struct {
    perftest_owned_resource * v0;
    perftest_code v1;
    int32_t v2;
    perftest_buffer v3;
    int32_t v4;
    perftest_buffer v5;
} perftest_buffer_rows_enum_p0_w1_row;
typedef struct { perftest_buffer_rows_enum_p0_w1_row *data; size_t len; } perftest_buffer_rows_enum_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection rows: p0_w1 carries rows of 6 ABI fields; element-owned fields are released separately from row storage. */
/* Option option0: row.v2: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: row.v4: 0 = None, 1 = Some; other active flags are errors. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_buffer_rows_enum(perftest_buffer_rows_enum_p0_w1_rows p0_w1, int64_t *out0, size_t *ownership, char * *error);
typedef struct {
    perftest_owned_resource * v0;
    perftest_buffer v1;
    perftest_buffer v2;
} perftest_buffer_rows_optional_p0_w3_row;
typedef struct { perftest_buffer_rows_optional_p0_w3_row *data; size_t len; } perftest_buffer_rows_optional_p0_w3_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Collection rows: p0_w3 carries rows of 3 ABI fields; element-owned fields are released separately from row storage. */
/* Option option1: row.v0 == NULL means None; non-null means Some; only when option0 is present. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_buffer_rows_optional(int32_t p0_w1, perftest_buffer_rows_optional_p0_w3_rows p0_w3, int64_t *out0, size_t *ownership, char * *error);
typedef struct {
    perftest_owned_resource * v0;
    int32_t v1;
    perftest_buffer v2;
    int32_t v3;
    perftest_buffer v4;
} perftest_buffer_rows_optional_temporaries_p0_w1_row;
typedef struct { perftest_buffer_rows_optional_temporaries_p0_w1_row *data; size_t len; } perftest_buffer_rows_optional_temporaries_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection rows: p0_w1 carries rows of 5 ABI fields; element-owned fields are released separately from row storage. */
/* Option option0: row.v1: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: row.v3: 0 = None, 1 = Some; other active flags are errors. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_buffer_rows_optional_temporaries(perftest_buffer_rows_optional_temporaries_p0_w1_rows p0_w1, int64_t *out0, size_t *ownership, char * *error);
typedef struct {
    perftest_owned_resource * v0;
    perftest_buffer v1;
    perftest_buffer v2;
} perftest_buffer_rows_sum_p0_w1_row;
typedef struct { perftest_buffer_rows_sum_p0_w1_row *data; size_t len; } perftest_buffer_rows_sum_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection rows: p0_w1 carries rows of 3 ABI fields; element-owned fields are released separately from row storage. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_buffer_rows_sum(perftest_buffer_rows_sum_p0_w1_rows p0_w1, int64_t *out0, size_t *ownership, char * *error);
typedef struct {
    perftest_owned_resource * v0;
    perftest_buffer v1;
    perftest_buffer v2;
} perftest_buffer_rows_temporaries_p0_w1_row;
typedef struct { perftest_buffer_rows_temporaries_p0_w1_row *data; size_t len; } perftest_buffer_rows_temporaries_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection rows: p0_w1 carries rows of 3 ABI fields; element-owned fields are released separately from row storage. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_buffer_rows_temporaries(perftest_buffer_rows_temporaries_p0_w1_rows p0_w1, int64_t *out0, size_t *ownership, char * *error);
typedef struct {
    perftest_owned_resource * v0;
    int32_t v1;
    perftest_buffer v2;
    int32_t v3;
    perftest_buffer v4;
} perftest_buffer_rows_views_p0_w1_row;
typedef struct { perftest_buffer_rows_views_p0_w1_row *data; size_t len; } perftest_buffer_rows_views_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection rows: p0_w1 carries rows of 5 ABI fields; element-owned fields are released separately from row storage. */
/* Option option0: row.v1: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: row.v3: 0 = None, 1 = Some; other active flags are errors. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_buffer_rows_views(perftest_buffer_rows_views_p0_w1_rows p0_w1, int64_t *out0, size_t *ownership, char * *error);
uintptr_t perftest_buffer_views_address(void);
perftest_owned_vec_u8_672e72343c1b4cb4 perftest_buffer_views_bytes(uintptr_t *out1);
/* Option option0: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_buffer_views_optional_bytes(uint8_t p0_w1, perftest_owned_vec_u8_672e72343c1b4cb4 *out1, uintptr_t *out2);
/* Option option0: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_buffer_views_optional_text(uint8_t p0_w1, perftest_owned_string *out1, uintptr_t *out2);
perftest_owned_string perftest_buffer_views_text(uintptr_t *out1);
void perftest_c_output_callback(int64_t p0_w1, perftest_callback_b98c737eadfea95e p1_callback);
typedef struct {
    perftest_c_output_resource * v0;
    perftest_owned_string v1;
    perftest_c_output_resource * v2;
} perftest_c_output_nested_ret_w6_row;
typedef struct { perftest_c_output_nested_ret_w6_row *data; size_t len; } perftest_c_output_nested_ret_w6_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_c_output_nested_ret_w6_rows_free(perftest_c_output_nested_ret_w6_rows rows);
typedef struct {
    perftest_c_output_nested_ret_w6_rows v0;
} perftest_c_output_nested_ret_w2_row;
typedef struct { perftest_c_output_nested_ret_w2_row *data; size_t len; } perftest_c_output_nested_ret_w2_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_c_output_nested_ret_w2_rows_free(perftest_c_output_nested_ret_w2_rows rows);
/* Collection return: ret_w2 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Collection return[]: ret_w6 carries rows of 3 ABI fields; element-owned fields are released separately from row storage. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_c_output_nested(int64_t p0_w1, perftest_c_output_nested_ret_w2_rows *out0, char * *error);
typedef struct {
    perftest_c_output_resource * v0;
    perftest_owned_string v1;
    perftest_c_output_resource * v2;
} perftest_c_output_pair_ret_w3_row;
typedef struct { perftest_c_output_pair_ret_w3_row *data; size_t len; } perftest_c_output_pair_ret_w3_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_c_output_pair_ret_w3_rows_free(perftest_c_output_pair_ret_w3_rows rows);
typedef struct {
    perftest_c_output_resource * v0;
    perftest_owned_string v1;
    perftest_c_output_resource * v2;
} perftest_c_output_pair_ret_w13_row;
typedef struct { perftest_c_output_pair_ret_w13_row *data; size_t len; } perftest_c_output_pair_ret_w13_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_c_output_pair_ret_w13_rows_free(perftest_c_output_pair_ret_w13_rows rows);
/* Field return.first: *out0. */
/* Collection return.first: ret_w3 carries rows of 3 ABI fields; element-owned fields are released separately from row storage. */
/* Field return.second: *out1. */
/* Collection return.second: ret_w13 carries rows of 3 ABI fields; element-owned fields are released separately from row storage. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_c_output_pair(int64_t p0_w1, perftest_c_output_pair_ret_w3_rows *out0, perftest_c_output_pair_ret_w13_rows *out1, char * *error);
typedef struct {
    perftest_c_output_resource * v0;
    perftest_owned_string v1;
    perftest_c_output_resource * v2;
} perftest_c_output_rows_ret_w2_row;
typedef struct { perftest_c_output_rows_ret_w2_row *data; size_t len; } perftest_c_output_rows_ret_w2_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_c_output_rows_ret_w2_rows_free(perftest_c_output_rows_ret_w2_rows rows);
/* Collection return: ret_w2 carries rows of 3 ABI fields; element-owned fields are released separately from row storage. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_c_output_rows(int64_t p0_w1, perftest_c_output_rows_ret_w2_rows *out0, char * *error);
perftest_panic_output * perftest_c_panic_output_new(void);
int64_t perftest_c_plain_panic(void);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_c_result_bool(uint8_t p0_w1, uint8_t *out0, perftest_result_error *error);
/* Result: success field v0 is returned directly; NULL means failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
perftest_owned_resource * perftest_c_result_drop_panic(perftest_result_error *error);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_c_result_error_drop(perftest_drop_error *error);
/* Field return.number: *out0. */
/* Field return.character: the return value. */
/* Result: success field v1 is returned directly; 1114112 means failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
uint32_t perftest_c_result_late_niche(uint8_t p0_w1, int64_t *out0, perftest_result_error *error);
/* Option option0: *out0 == NULL means None; non-null means Some. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_c_result_optional_handle(int32_t p0_w1, perftest_owned_resource * *out0, perftest_result_error *error);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_c_result_panic_error(perftest_panic_error *error);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_c_result_resource_error(uint8_t p0_w1, perftest_resource_error *error);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_c_result_rich_error(uint8_t p0_w1, perftest_rich_error *error);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_c_result_structured(perftest_buffer p0_w1, int32_t p1_w1, int64_t *out0, perftest_result_error *error);
uint8_t perftest_callback_return_bool(perftest_callback_fac4c5ae31f5b10e p0_callback);
int64_t perftest_callback_return_borrowed_pair_catch(perftest_callback_f8aec5520f68a9c7 p0_callback);
perftest_owned_vec_u8_672e72343c1b4cb4 perftest_callback_return_bytes(perftest_callback_629e2a5bc2c646bd p0_callback);
/* Result: success field v0 is returned directly; 1114112 means failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
uint32_t perftest_callback_return_c_result(perftest_callback_87ab5bb17593ae00 p0_callback, size_t *ownership, char * *error);
int64_t perftest_callback_return_catch(perftest_callback_a4bc3153f04892c6 p0_callback);
uint32_t perftest_callback_return_char(perftest_callback_87ab5bb17593ae00 p0_callback);
uint32_t perftest_callback_return_char_catch(perftest_callback_e79b477ebab70ab0 p0_callback);
uint8_t perftest_callback_return_enum(perftest_callback_1e259c5420a05522 p0_callback);
float perftest_callback_return_f32(perftest_callback_d47c7bdcce5eb73a p0_callback);
double perftest_callback_return_float(perftest_callback_1877262b1efa0588 p0_callback);
int64_t perftest_callback_return_handler_call(const perftest_callback_return_handler * p0_w1, int64_t p1_w1);
typedef struct {
    perftest_callback_a4bc3153f04892c6 v0;
} perftest_callback_return_handler_many_p0_w1_row;
typedef struct { perftest_callback_return_handler_many_p0_w1_row *data; size_t len; } perftest_callback_return_handler_many_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection handlers: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
int64_t perftest_callback_return_handler_many(perftest_callback_return_handler_many_p0_w1_rows p0_w1);
/* Result: success field v0 is returned directly; NULL means failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
perftest_callback_return_handler * perftest_callback_return_handler_new(perftest_callback_a4bc3153f04892c6 p0_callback, uint8_t p1_w1, size_t *ownership, char * *error);
int64_t perftest_callback_return_handler_value(perftest_callback_a4bc3153f04892c6 p0_w2);
int16_t perftest_callback_return_i16(perftest_callback_9b2f0dd74406582c p0_callback);
int64_t perftest_callback_return_i64(perftest_callback_a4bc3153f04892c6 p0_callback);
int8_t perftest_callback_return_i8(perftest_callback_e7c993c21d79dcc8 p0_callback);
int64_t perftest_callback_return_join(perftest_callback_return_job * p0_w1);
/* Option option0: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_callback_return_optional(perftest_callback_7955cb4745523772 p0_callback, uint8_t p1_w1, int64_t *out1);
int64_t perftest_callback_return_owned(perftest_callback_4f6170b342252c1b p0_callback);
/* Option option0: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_callback_return_owned_optional(perftest_callback_bf3665103e007fe6 p0_callback, int64_t *out1);
int64_t perftest_callback_return_owned_vector(perftest_callback_0c7ae0f660edb387 p0_callback);
int64_t perftest_callback_return_owned_vector_catch(perftest_callback_0c7ae0f660edb387 p0_callback);
int64_t perftest_callback_return_pair_catch(perftest_callback_6ad92de9db85defc p0_callback);
int64_t perftest_callback_return_record(perftest_callback_3c5d45f70fd17829 p0_callback);
int64_t perftest_callback_return_resource_id(const perftest_callback_return_resource * p0_w1);
uint64_t perftest_callback_return_resource_live(void);
perftest_callback_return_resource * perftest_callback_return_resource_new(int64_t p0_w1);
perftest_callback_return_job * perftest_callback_return_spawn(perftest_callback_a4bc3153f04892c6 p0_callback);
perftest_owned_string perftest_callback_return_text(perftest_callback_0254ff800a6840ea p0_callback);
perftest_int128 perftest_callback_return_u128(perftest_callback_932558439be4ffca p0_callback);
void perftest_callback_return_unit(perftest_callback_cfa0a1cf790c7d8d p0_callback);
uint64_t perftest_callback_return_unsigned(perftest_callback_cdccf65221eab046 p0_callback);
typedef struct {
    int64_t v0;
} perftest_callback_return_vector_ret_w0_row;
typedef struct { perftest_callback_return_vector_ret_w0_row *data; size_t len; } perftest_callback_return_vector_ret_w0_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_callback_return_vector_ret_w0_rows_free(perftest_callback_return_vector_ret_w0_rows rows);
/* Collection return: ret_w0 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
perftest_callback_return_vector_ret_w0_rows perftest_callback_return_vector(perftest_callback_aaca2bf4492ad16a p0_callback);
perftest_int128 perftest_callback_return_wide(perftest_callback_af8866ae3e4d0e12 p0_callback);
int64_t perftest_callback_return_zero(perftest_callback_80df196c35a25faa p0_callback);
int64_t perftest_callback_row_resource_id(const perftest_c_output_resource * p0_w1);
int64_t perftest_callback_row_resource_live(void);
int32_t perftest_canonical_celsius(int32_t p0_w3);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_canonical_consume(perftest_canonical_token * p0_w3, perftest_canonical_token * p1_w3, perftest_canonical_token * p2_w3, int64_t *out0, size_t *ownership, perftest_canonical_error *error);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_canonical_domain_error(int64_t p0_w3, int64_t *out0, perftest_canonical_error *error);
int64_t perftest_canonical_live(void);
int64_t perftest_canonical_millis_borrow(int64_t p0_w4);
/* Option option0: p0_w2: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_canonical_millis_boxed(int32_t p0_w2, int64_t p0_w7, int64_t *out1);
int64_t perftest_canonical_millis_callback(perftest_callback_4f90a51a652b13b2 p0_callback);
int64_t perftest_canonical_millis_echo(int64_t p0_w3);
int32_t perftest_canonical_millis_echo_i32(int32_t p0_w3);
int64_t perftest_seconds_to_micros(int32_t p0_w3);
int64_t perftest_canonical_millis_from_token(const perftest_canonical_token * p0_w3);
int32_t perftest_canonical_millis_local(int32_t p0_w3);
void perftest_canonical_millis_notify(perftest_callback_a97639874330f1a4 p0_callback);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_canonical_millis_optional(int32_t p0_w1, int64_t p0_w5, int64_t *out1);
typedef struct {
    int64_t v0;
} perftest_canonical_millis_rows_p0_w1_row;
typedef struct { perftest_canonical_millis_rows_p0_w1_row *data; size_t len; } perftest_canonical_millis_rows_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    int64_t v0;
} perftest_canonical_millis_rows_ret_w0_row;
typedef struct { perftest_canonical_millis_rows_ret_w0_row *data; size_t len; } perftest_canonical_millis_rows_ret_w0_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_canonical_millis_rows_ret_w0_rows_free(perftest_canonical_millis_rows_ret_w0_rows rows);
/* Collection value: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Collection return: ret_w0 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
perftest_canonical_millis_rows_ret_w0_rows perftest_canonical_millis_rows(perftest_canonical_millis_rows_p0_w1_rows p0_w1);
int64_t perftest_canonical_millis_static(void);
perftest_canonical_token * perftest_canonical_owned_callback(perftest_callback_e00f09649cf788a6 p0_callback);
perftest_canonical_token * perftest_canonical_token_new(int64_t p0_w1);
int64_t perftest_canonical_token_value(const perftest_canonical_token * p0_w1);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_cleanup_group_call(perftest_callback_5b6f807c27356f4b p0_callback, int64_t *out0, size_t *ownership, char * *error);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_cleanup_optional_call(perftest_callback_0605b38a2f053a56 p0_callback, int64_t *out0, size_t *ownership, char * *error);
typedef struct {
    perftest_owned_resource * v0;
} perftest_collection_alias_p0_w1_row;
typedef struct { perftest_collection_alias_p0_w1_row *data; size_t len; } perftest_collection_alias_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
int64_t perftest_collection_alias(perftest_collection_alias_p0_w1_rows p0_w1, const perftest_owned_resource * p1_w1);
typedef struct {
    int64_t v0;
} perftest_collection_borrow_p0_w2_row;
typedef struct { perftest_collection_borrow_p0_w2_row *data; size_t len; } perftest_collection_borrow_p0_w2_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    int64_t v0;
} perftest_collection_borrow_ret_w0_row;
typedef struct { perftest_collection_borrow_ret_w0_row *data; size_t len; } perftest_collection_borrow_ret_w0_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_borrow_ret_w0_rows_free(perftest_collection_borrow_ret_w0_rows rows);
/* Collection values: p0_w2 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Collection return: ret_w0 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
perftest_collection_borrow_ret_w0_rows perftest_collection_borrow(perftest_collection_borrow_p0_w2_rows p0_w2);
typedef struct {
    int64_t v0;
} perftest_collection_borrow_each_p0_w2_row;
typedef struct { perftest_collection_borrow_each_p0_w2_row *data; size_t len; } perftest_collection_borrow_each_p0_w2_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection values: p0_w2 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Callback sequence return: ret_w0 reports the delivered element count; the visitor receives 1 fields per element. */
/* Each callback invocation transfers ownership of its element fields. Earlier deliveries remain caller-owned on later failure. Moved inputs already belong to Rust during callbacks; the ownership output is written on return. Borrowed inputs must stay live throughout callbacks; callbacks must not unwind or longjmp. */
uintptr_t perftest_collection_borrow_each(perftest_collection_borrow_each_p0_w2_rows p0_w2, void (*callback)(void *context, int64_t v0), void *context);
typedef struct {
    perftest_owned_resource * v0;
} perftest_collection_bundle_ret_w2_row;
typedef struct { perftest_collection_bundle_ret_w2_row *data; size_t len; } perftest_collection_bundle_ret_w2_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_bundle_ret_w2_rows_free(perftest_collection_bundle_ret_w2_rows rows);
/* Field return.values: return value. */
/* Collection return.values: ret_w2 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Field return.tag: *out1. */
perftest_collection_bundle_ret_w2_rows perftest_collection_bundle(int64_t *out1);
typedef struct {
    perftest_buffer v0;
} perftest_collection_bytes_p0_w1_row;
typedef struct { perftest_collection_bytes_p0_w1_row *data; size_t len; } perftest_collection_bytes_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    perftest_owned_vec_u8_672e72343c1b4cb4 v0;
} perftest_collection_bytes_ret_w0_row;
typedef struct { perftest_collection_bytes_ret_w0_row *data; size_t len; } perftest_collection_bytes_ret_w0_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_bytes_ret_w0_rows_free(perftest_collection_bytes_ret_w0_rows rows);
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Collection return: ret_w0 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
perftest_collection_bytes_ret_w0_rows perftest_collection_bytes(perftest_collection_bytes_p0_w1_rows p0_w1);
typedef struct {
    perftest_buffer v0;
} perftest_collection_bytes_each_p0_w1_row;
typedef struct { perftest_collection_bytes_each_p0_w1_row *data; size_t len; } perftest_collection_bytes_each_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Callback sequence return: ret_w0 reports the delivered element count; the visitor receives 1 fields per element. */
/* Each callback invocation transfers ownership of its element fields. Earlier deliveries remain caller-owned on later failure. Moved inputs already belong to Rust during callbacks; the ownership output is written on return. Borrowed inputs must stay live throughout callbacks; callbacks must not unwind or longjmp. */
uintptr_t perftest_collection_bytes_each(perftest_collection_bytes_each_p0_w1_rows p0_w1, void (*callback)(void *context, perftest_owned_vec_u8_672e72343c1b4cb4 v0), void *context);
typedef struct {
    perftest_owned_resource * v0;
} perftest_collection_construct_all_p0_w1_row;
typedef struct { perftest_collection_construct_all_p0_w1_row *data; size_t len; } perftest_collection_construct_all_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
int64_t perftest_collection_construct_all(perftest_collection_construct_all_p0_w1_rows p0_w1);
typedef struct {
    perftest_code v0;
} perftest_collection_enum_p0_w1_row;
typedef struct { perftest_collection_enum_p0_w1_row *data; size_t len; } perftest_collection_enum_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    perftest_code v0;
} perftest_collection_enum_ret_w0_row;
typedef struct { perftest_collection_enum_ret_w0_row *data; size_t len; } perftest_collection_enum_ret_w0_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_enum_ret_w0_rows_free(perftest_collection_enum_ret_w0_rows rows);
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Collection return: ret_w0 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
perftest_collection_enum_ret_w0_rows perftest_collection_enum(perftest_collection_enum_p0_w1_rows p0_w1);
typedef struct {
    perftest_code v0;
} perftest_collection_enum_each_p0_w1_row;
typedef struct { perftest_collection_enum_each_p0_w1_row *data; size_t len; } perftest_collection_enum_each_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Callback sequence return: ret_w0 reports the delivered element count; the visitor receives 1 fields per element. */
/* Each callback invocation transfers ownership of its element fields. Earlier deliveries remain caller-owned on later failure. Moved inputs already belong to Rust during callbacks; the ownership output is written on return. Borrowed inputs must stay live throughout callbacks; callbacks must not unwind or longjmp. */
uintptr_t perftest_collection_enum_each(perftest_collection_enum_each_p0_w1_rows p0_w1, void (*callback)(void *context, perftest_code v0), void *context);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_collection_fail(perftest_collection_error *error);
typedef struct {
    perftest_owned_resource * v0;
} perftest_collection_handles_p0_w1_row;
typedef struct { perftest_collection_handles_p0_w1_row *data; size_t len; } perftest_collection_handles_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    perftest_owned_resource * v0;
} perftest_collection_handles_ret_w2_row;
typedef struct { perftest_collection_handles_ret_w2_row *data; size_t len; } perftest_collection_handles_ret_w2_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_handles_ret_w2_rows_free(perftest_collection_handles_ret_w2_rows rows);
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Collection return: ret_w2 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_collection_handles(perftest_collection_handles_p0_w1_rows p0_w1, uint32_t p1_w1, int32_t p2_w1, perftest_collection_handles_ret_w2_rows *out0, size_t *ownership, char * *error);
typedef struct {
    perftest_owned_resource * v0;
} perftest_collection_handles_each_p0_w1_row;
typedef struct { perftest_collection_handles_each_p0_w1_row *data; size_t len; } perftest_collection_handles_each_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Each callback invocation transfers ownership of its element fields. Earlier deliveries remain caller-owned on later failure. Moved inputs already belong to Rust during callbacks; the ownership output is written on return. Borrowed inputs must stay live throughout callbacks; callbacks must not unwind or longjmp. */
/* Callback sequence return: ret_w2 reports the delivered element count; the visitor receives 1 fields per element. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_collection_handles_each(perftest_collection_handles_each_p0_w1_rows p0_w1, uint32_t p1_w1, int32_t p2_w1, void (*callback)(void *context, perftest_owned_resource * v0), void *context, uintptr_t *out0, size_t *ownership, char * *error);
typedef struct {
    int64_t v0;
} perftest_collection_i64_p0_w1_row;
typedef struct { perftest_collection_i64_p0_w1_row *data; size_t len; } perftest_collection_i64_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    int64_t v0;
} perftest_collection_i64_ret_w0_row;
typedef struct { perftest_collection_i64_ret_w0_row *data; size_t len; } perftest_collection_i64_ret_w0_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_i64_ret_w0_rows_free(perftest_collection_i64_ret_w0_rows rows);
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Collection return: ret_w0 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
perftest_collection_i64_ret_w0_rows perftest_collection_i64(perftest_collection_i64_p0_w1_rows p0_w1);
typedef struct {
    int64_t v0;
} perftest_collection_i64_each_p0_w1_row;
typedef struct { perftest_collection_i64_each_p0_w1_row *data; size_t len; } perftest_collection_i64_each_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Callback sequence return: ret_w0 reports the delivered element count; the visitor receives 1 fields per element. */
/* Each callback invocation transfers ownership of its element fields. Earlier deliveries remain caller-owned on later failure. Moved inputs already belong to Rust during callbacks; the ownership output is written on return. Borrowed inputs must stay live throughout callbacks; callbacks must not unwind or longjmp. */
uintptr_t perftest_collection_i64_each(perftest_collection_i64_each_p0_w1_rows p0_w1, void (*callback)(void *context, int64_t v0), void *context);
typedef struct {
    int64_t v0;
} perftest_collection_input_array_p0_w1_row;
typedef struct { perftest_collection_input_array_p0_w1_row *data; size_t len; } perftest_collection_input_array_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
int64_t perftest_collection_input_array(perftest_collection_input_array_p0_w1_rows p0_w1);
typedef struct {
    int64_t v0;
} perftest_collection_input_custom_p0_w1_row;
typedef struct { perftest_collection_input_custom_p0_w1_row *data; size_t len; } perftest_collection_input_custom_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
int64_t perftest_collection_input_custom(perftest_collection_input_custom_p0_w1_rows p0_w1, uint8_t p1_w1);
typedef struct {
    int64_t v0;
} perftest_collection_input_optional_p0_w3_row;
typedef struct { perftest_collection_input_optional_p0_w3_row *data; size_t len; } perftest_collection_input_optional_p0_w3_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Collection values: p0_w3 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
int64_t perftest_collection_input_optional(int32_t p0_w1, perftest_collection_input_optional_p0_w3_rows p0_w3);
typedef struct {
    int64_t v0;
} perftest_collection_input_optional_array_p0_w3_row;
typedef struct { perftest_collection_input_optional_array_p0_w3_row *data; size_t len; } perftest_collection_input_optional_array_p0_w3_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Collection values: p0_w3 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
int64_t perftest_collection_input_optional_array(int32_t p0_w1, perftest_collection_input_optional_array_p0_w3_rows p0_w3);
typedef struct {
    int64_t v0;
} perftest_collection_input_plain_p0_w1_row;
typedef struct { perftest_collection_input_plain_p0_w1_row *data; size_t len; } perftest_collection_input_plain_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
int64_t perftest_collection_input_plain(perftest_collection_input_plain_p0_w1_rows p0_w1, uint8_t p1_w1);
int64_t perftest_collection_input_slice(perftest_i64_slice_view p0_w1);
typedef struct {
    perftest_owned_resource * v0;
} perftest_collection_late_drop_ret_w7_row;
typedef struct { perftest_collection_late_drop_ret_w7_row *data; size_t len; } perftest_collection_late_drop_ret_w7_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_late_drop_ret_w7_rows_free(perftest_collection_late_drop_ret_w7_rows rows);
typedef struct {
    perftest_collection_late_drop_ret_w7_rows v0;
} perftest_collection_late_drop_ret_w3_row;
typedef struct { perftest_collection_late_drop_ret_w3_row *data; size_t len; } perftest_collection_late_drop_ret_w3_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_late_drop_ret_w3_rows_free(perftest_collection_late_drop_ret_w3_rows rows);
/* Collection return: ret_w3 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Collection return[]: ret_w7 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_collection_late_drop(perftest_collection_late_drop_ret_w3_rows *out0, perftest_result_error *error);
typedef struct {
    perftest_owned_resource * v0;
} perftest_collection_make_items_ret_w0_row;
typedef struct { perftest_collection_make_items_ret_w0_row *data; size_t len; } perftest_collection_make_items_ret_w0_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_make_items_ret_w0_rows_free(perftest_collection_make_items_ret_w0_rows rows);
/* Collection return: ret_w0 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Field return[].resource: row.v0. */
perftest_collection_make_items_ret_w0_rows perftest_collection_make_items(void);
typedef struct {
    int64_t v0;
} perftest_collection_nested_p0_w5_row;
typedef struct { perftest_collection_nested_p0_w5_row *data; size_t len; } perftest_collection_nested_p0_w5_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    perftest_collection_nested_p0_w5_rows v0;
} perftest_collection_nested_p0_w1_row;
typedef struct { perftest_collection_nested_p0_w1_row *data; size_t len; } perftest_collection_nested_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    int64_t v0;
} perftest_collection_nested_ret_w4_row;
typedef struct { perftest_collection_nested_ret_w4_row *data; size_t len; } perftest_collection_nested_ret_w4_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_nested_ret_w4_rows_free(perftest_collection_nested_ret_w4_rows rows);
typedef struct {
    perftest_collection_nested_ret_w4_rows v0;
} perftest_collection_nested_ret_w0_row;
typedef struct { perftest_collection_nested_ret_w0_row *data; size_t len; } perftest_collection_nested_ret_w0_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_nested_ret_w0_rows_free(perftest_collection_nested_ret_w0_rows rows);
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Collection values[]: p0_w5 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Collection return: ret_w0 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Collection return[]: ret_w4 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
perftest_collection_nested_ret_w0_rows perftest_collection_nested(perftest_collection_nested_p0_w1_rows p0_w1);
typedef struct {
    int64_t v0;
} perftest_collection_nested_each_p0_w5_row;
typedef struct { perftest_collection_nested_each_p0_w5_row *data; size_t len; } perftest_collection_nested_each_p0_w5_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    perftest_collection_nested_each_p0_w5_rows v0;
} perftest_collection_nested_each_p0_w1_row;
typedef struct { perftest_collection_nested_each_p0_w1_row *data; size_t len; } perftest_collection_nested_each_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    int64_t v0;
} perftest_collection_nested_each_ret_w4_row;
typedef struct { perftest_collection_nested_each_ret_w4_row *data; size_t len; } perftest_collection_nested_each_ret_w4_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_nested_each_ret_w4_rows_free(perftest_collection_nested_each_ret_w4_rows rows);
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Collection values[]: p0_w5 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Callback sequence return: ret_w0 reports the delivered element count; the visitor receives 1 fields per element. */
/* Collection return[]: ret_w4 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Each callback invocation transfers ownership of its element fields. Earlier deliveries remain caller-owned on later failure. Moved inputs already belong to Rust during callbacks; the ownership output is written on return. Borrowed inputs must stay live throughout callbacks; callbacks must not unwind or longjmp. */
uintptr_t perftest_collection_nested_each(perftest_collection_nested_each_p0_w1_rows p0_w1, void (*callback)(void *context, perftest_collection_nested_each_ret_w4_rows v0), void *context);
typedef struct {
    perftest_owned_resource * v0;
} perftest_collection_nested_handles_p0_w5_row;
typedef struct { perftest_collection_nested_handles_p0_w5_row *data; size_t len; } perftest_collection_nested_handles_p0_w5_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    perftest_collection_nested_handles_p0_w5_rows v0;
} perftest_collection_nested_handles_p0_w1_row;
typedef struct { perftest_collection_nested_handles_p0_w1_row *data; size_t len; } perftest_collection_nested_handles_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    perftest_owned_resource * v0;
} perftest_collection_nested_handles_ret_w4_row;
typedef struct { perftest_collection_nested_handles_ret_w4_row *data; size_t len; } perftest_collection_nested_handles_ret_w4_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_nested_handles_ret_w4_rows_free(perftest_collection_nested_handles_ret_w4_rows rows);
typedef struct {
    perftest_collection_nested_handles_ret_w4_rows v0;
} perftest_collection_nested_handles_ret_w0_row;
typedef struct { perftest_collection_nested_handles_ret_w0_row *data; size_t len; } perftest_collection_nested_handles_ret_w0_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_nested_handles_ret_w0_rows_free(perftest_collection_nested_handles_ret_w0_rows rows);
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Collection values[]: p0_w5 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Collection return: ret_w0 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Collection return[]: ret_w4 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
perftest_collection_nested_handles_ret_w0_rows perftest_collection_nested_handles(perftest_collection_nested_handles_p0_w1_rows p0_w1);
typedef struct {
    perftest_owned_resource * v0;
} perftest_collection_nested_handles_each_p0_w5_row;
typedef struct { perftest_collection_nested_handles_each_p0_w5_row *data; size_t len; } perftest_collection_nested_handles_each_p0_w5_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    perftest_collection_nested_handles_each_p0_w5_rows v0;
} perftest_collection_nested_handles_each_p0_w1_row;
typedef struct { perftest_collection_nested_handles_each_p0_w1_row *data; size_t len; } perftest_collection_nested_handles_each_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    perftest_owned_resource * v0;
} perftest_collection_nested_handles_each_ret_w4_row;
typedef struct { perftest_collection_nested_handles_each_ret_w4_row *data; size_t len; } perftest_collection_nested_handles_each_ret_w4_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_nested_handles_each_ret_w4_rows_free(perftest_collection_nested_handles_each_ret_w4_rows rows);
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Collection values[]: p0_w5 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Callback sequence return: ret_w0 reports the delivered element count; the visitor receives 1 fields per element. */
/* Collection return[]: ret_w4 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Each callback invocation transfers ownership of its element fields. Earlier deliveries remain caller-owned on later failure. Moved inputs already belong to Rust during callbacks; the ownership output is written on return. Borrowed inputs must stay live throughout callbacks; callbacks must not unwind or longjmp. */
uintptr_t perftest_collection_nested_handles_each(perftest_collection_nested_handles_each_p0_w1_rows p0_w1, void (*callback)(void *context, perftest_collection_nested_handles_each_ret_w4_rows v0), void *context);
typedef struct {
    int64_t v0;
} perftest_collection_numbers_ret_w2_row;
typedef struct { perftest_collection_numbers_ret_w2_row *data; size_t len; } perftest_collection_numbers_ret_w2_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_numbers_ret_w2_rows_free(perftest_collection_numbers_ret_w2_rows rows);
/* Field return.values: return value. */
/* Collection return.values: ret_w2 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Field return.tag: *out1. */
perftest_collection_numbers_ret_w2_rows perftest_collection_numbers(int64_t *out1);
typedef struct {
    int64_t v0;
} perftest_collection_optional_p0_w3_row;
typedef struct { perftest_collection_optional_p0_w3_row *data; size_t len; } perftest_collection_optional_p0_w3_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    int64_t v0;
} perftest_collection_optional_ret_w2_row;
typedef struct { perftest_collection_optional_ret_w2_row *data; size_t len; } perftest_collection_optional_ret_w2_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_optional_ret_w2_rows_free(perftest_collection_optional_ret_w2_rows rows);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Collection values: p0_w3 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Option option1: return value: 0 = None, 1 = Some; other active flags are errors. */
/* Collection return: ret_w2 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
int32_t perftest_collection_optional(int32_t p0_w1, perftest_collection_optional_p0_w3_rows p0_w3, perftest_collection_optional_ret_w2_rows *out1);
typedef struct {
    int64_t v0;
} perftest_collection_optional_each_p0_w3_row;
typedef struct { perftest_collection_optional_each_p0_w3_row *data; size_t len; } perftest_collection_optional_each_p0_w3_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Collection values: p0_w3 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Option option1: return value: 0 = None, 1 = Some; other active flags are errors. */
/* Callback sequence return: ret_w2 reports the delivered element count; the visitor receives 1 fields per element. */
/* Each callback invocation transfers ownership of its element fields. Earlier deliveries remain caller-owned on later failure. Moved inputs already belong to Rust during callbacks; the ownership output is written on return. Borrowed inputs must stay live throughout callbacks; callbacks must not unwind or longjmp. */
int32_t perftest_collection_optional_each(int32_t p0_w1, perftest_collection_optional_each_p0_w3_rows p0_w3, void (*callback)(void *context, int64_t v0), void *context, uintptr_t *out1);
typedef struct {
    perftest_owned_resource * v0;
} perftest_collection_optional_handles_p0_w3_row;
typedef struct { perftest_collection_optional_handles_p0_w3_row *data; size_t len; } perftest_collection_optional_handles_p0_w3_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    perftest_owned_resource * v0;
} perftest_collection_optional_handles_ret_w2_row;
typedef struct { perftest_collection_optional_handles_ret_w2_row *data; size_t len; } perftest_collection_optional_handles_ret_w2_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_optional_handles_ret_w2_rows_free(perftest_collection_optional_handles_ret_w2_rows rows);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Collection values: p0_w3 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Option option1: return value: 0 = None, 1 = Some; other active flags are errors. */
/* Collection return: ret_w2 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
int32_t perftest_collection_optional_handles(int32_t p0_w1, perftest_collection_optional_handles_p0_w3_rows p0_w3, perftest_collection_optional_handles_ret_w2_rows *out1);
typedef struct {
    perftest_owned_resource * v0;
} perftest_collection_optional_handles_each_p0_w3_row;
typedef struct { perftest_collection_optional_handles_each_p0_w3_row *data; size_t len; } perftest_collection_optional_handles_each_p0_w3_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Collection values: p0_w3 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Option option1: return value: 0 = None, 1 = Some; other active flags are errors. */
/* Callback sequence return: ret_w2 reports the delivered element count; the visitor receives 1 fields per element. */
/* Each callback invocation transfers ownership of its element fields. Earlier deliveries remain caller-owned on later failure. Moved inputs already belong to Rust during callbacks; the ownership output is written on return. Borrowed inputs must stay live throughout callbacks; callbacks must not unwind or longjmp. */
int32_t perftest_collection_optional_handles_each(int32_t p0_w1, perftest_collection_optional_handles_each_p0_w3_rows p0_w3, void (*callback)(void *context, perftest_owned_resource * v0), void *context, uintptr_t *out1);
typedef struct {
    int32_t v0;
    int64_t v1;
} perftest_collection_optional_items_p0_w3_row;
typedef struct { perftest_collection_optional_items_p0_w3_row *data; size_t len; } perftest_collection_optional_items_p0_w3_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    int32_t v0;
    int64_t v1;
} perftest_collection_optional_items_ret_w2_row;
typedef struct { perftest_collection_optional_items_ret_w2_row *data; size_t len; } perftest_collection_optional_items_ret_w2_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_optional_items_ret_w2_rows_free(perftest_collection_optional_items_ret_w2_rows rows);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Collection values: p0_w3 carries rows of 2 ABI fields; element-owned fields are released separately from row storage. */
/* Option option1: row.v0: 0 = None, 1 = Some; other active flags are errors; only when option0 is present. */
/* Option option2: return value: 0 = None, 1 = Some; other active flags are errors. */
/* Collection return: ret_w2 carries rows of 2 ABI fields; element-owned fields are released separately from row storage. */
/* Option option3: row.v0: 0 = None, 1 = Some; other active flags are errors; only when option2 is present. */
int32_t perftest_collection_optional_items(int32_t p0_w1, perftest_collection_optional_items_p0_w3_rows p0_w3, perftest_collection_optional_items_ret_w2_rows *out1);
typedef struct {
    int32_t v0;
    int64_t v1;
} perftest_collection_optional_items_each_p0_w3_row;
typedef struct { perftest_collection_optional_items_each_p0_w3_row *data; size_t len; } perftest_collection_optional_items_each_p0_w3_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Collection values: p0_w3 carries rows of 2 ABI fields; element-owned fields are released separately from row storage. */
/* Option option1: row.v0: 0 = None, 1 = Some; other active flags are errors; only when option0 is present. */
/* Option option2: return value: 0 = None, 1 = Some; other active flags are errors. */
/* Callback sequence return: ret_w2 reports the delivered element count; the visitor receives 2 fields per element. */
/* Option option3: row.v0: 0 = None, 1 = Some; other active flags are errors; only when option2 is present. */
/* Each callback invocation transfers ownership of its element fields. Earlier deliveries remain caller-owned on later failure. Moved inputs already belong to Rust during callbacks; the ownership output is written on return. Borrowed inputs must stay live throughout callbacks; callbacks must not unwind or longjmp. */
int32_t perftest_collection_optional_items_each(int32_t p0_w1, perftest_collection_optional_items_each_p0_w3_rows p0_w3, void (*callback)(void *context, int32_t v0, int64_t v1), void *context, uintptr_t *out1);
typedef struct {
    int32_t v0;
    int64_t v1;
} perftest_collection_options_p0_w1_row;
typedef struct { perftest_collection_options_p0_w1_row *data; size_t len; } perftest_collection_options_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    int32_t v0;
    int64_t v1;
} perftest_collection_options_ret_w0_row;
typedef struct { perftest_collection_options_ret_w0_row *data; size_t len; } perftest_collection_options_ret_w0_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_options_ret_w0_rows_free(perftest_collection_options_ret_w0_rows rows);
/* Collection values: p0_w1 carries rows of 2 ABI fields; element-owned fields are released separately from row storage. */
/* Option option0: row.v0: 0 = None, 1 = Some; other active flags are errors. */
/* Collection return: ret_w0 carries rows of 2 ABI fields; element-owned fields are released separately from row storage. */
/* Option option1: row.v0: 0 = None, 1 = Some; other active flags are errors. */
perftest_collection_options_ret_w0_rows perftest_collection_options(perftest_collection_options_p0_w1_rows p0_w1, int16_t p1_w1);
typedef struct {
    int32_t v0;
    int64_t v1;
} perftest_collection_options_each_p0_w1_row;
typedef struct { perftest_collection_options_each_p0_w1_row *data; size_t len; } perftest_collection_options_each_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection values: p0_w1 carries rows of 2 ABI fields; element-owned fields are released separately from row storage. */
/* Option option0: row.v0: 0 = None, 1 = Some; other active flags are errors. */
/* Callback sequence return: ret_w0 reports the delivered element count; the visitor receives 2 fields per element. */
/* Option option1: row.v0: 0 = None, 1 = Some; other active flags are errors. */
/* Each callback invocation transfers ownership of its element fields. Earlier deliveries remain caller-owned on later failure. Moved inputs already belong to Rust during callbacks; the ownership output is written on return. Borrowed inputs must stay live throughout callbacks; callbacks must not unwind or longjmp. */
uintptr_t perftest_collection_options_each(perftest_collection_options_each_p0_w1_rows p0_w1, int16_t p1_w1, void (*callback)(void *context, int32_t v0, int64_t v1), void *context);
typedef struct {
    uint32_t v0;
} perftest_collection_probe_p0_w1_row;
typedef struct { perftest_collection_probe_p0_w1_row *data; size_t len; } perftest_collection_probe_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    uint32_t v0;
} perftest_collection_probe_ret_w0_row;
typedef struct { perftest_collection_probe_ret_w0_row *data; size_t len; } perftest_collection_probe_ret_w0_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_probe_ret_w0_rows_free(perftest_collection_probe_ret_w0_rows rows);
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Collection return: ret_w0 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
perftest_collection_probe_ret_w0_rows perftest_collection_probe(perftest_collection_probe_p0_w1_rows p0_w1, perftest_buffer p1_w1);
typedef struct {
    const perftest_owned_resource * v0;
} perftest_collection_resource_ids_p0_w2_row;
typedef struct { perftest_collection_resource_ids_p0_w2_row *data; size_t len; } perftest_collection_resource_ids_p0_w2_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    int64_t v0;
} perftest_collection_resource_ids_ret_w0_row;
typedef struct { perftest_collection_resource_ids_ret_w0_row *data; size_t len; } perftest_collection_resource_ids_ret_w0_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_resource_ids_ret_w0_rows_free(perftest_collection_resource_ids_ret_w0_rows rows);
/* Collection values: p0_w2 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Collection return: ret_w0 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
perftest_collection_resource_ids_ret_w0_rows perftest_collection_resource_ids(perftest_collection_resource_ids_p0_w2_rows p0_w2);
perftest_owned_resource * perftest_collection_resource_new(int64_t p0_w1);
typedef struct {
    int64_t v0;
} perftest_collection_result_p0_w1_row;
typedef struct { perftest_collection_result_p0_w1_row *data; size_t len; } perftest_collection_result_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    int64_t v0;
} perftest_collection_result_ret_w2_row;
typedef struct { perftest_collection_result_ret_w2_row *data; size_t len; } perftest_collection_result_ret_w2_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_result_ret_w2_rows_free(perftest_collection_result_ret_w2_rows rows);
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Collection return: ret_w2 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_collection_result(perftest_collection_result_p0_w1_rows p0_w1, uint8_t p1_w1, perftest_collection_result_ret_w2_rows *out0, char * *error);
typedef struct {
    int64_t v0;
} perftest_collection_result_each_p0_w1_row;
typedef struct { perftest_collection_result_each_p0_w1_row *data; size_t len; } perftest_collection_result_each_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Each callback invocation transfers ownership of its element fields. Earlier deliveries remain caller-owned on later failure. Moved inputs already belong to Rust during callbacks; the ownership output is written on return. Borrowed inputs must stay live throughout callbacks; callbacks must not unwind or longjmp. */
/* Callback sequence return: ret_w2 reports the delivered element count; the visitor receives 1 fields per element. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_collection_result_each(perftest_collection_result_each_p0_w1_rows p0_w1, uint8_t p1_w1, void (*callback)(void *context, int64_t v0), void *context, uintptr_t *out0, char * *error);
typedef struct {
    perftest_owned_resource * v0;
} perftest_collection_result_optional_p0_w1_row;
typedef struct { perftest_collection_result_optional_p0_w1_row *data; size_t len; } perftest_collection_result_optional_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    perftest_owned_resource * v0;
} perftest_collection_result_optional_ret_w4_row;
typedef struct { perftest_collection_result_optional_ret_w4_row *data; size_t len; } perftest_collection_result_optional_ret_w4_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_result_optional_ret_w4_rows_free(perftest_collection_result_optional_ret_w4_rows rows);
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Option option0: *out0: 0 = None, 1 = Some; other active flags are errors. */
/* Collection return: ret_w4 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_collection_result_optional(perftest_collection_result_optional_p0_w1_rows p0_w1, int32_t p1_w1, int32_t *out0, perftest_collection_result_optional_ret_w4_rows *out1, size_t *ownership, char * *error);
typedef struct {
    perftest_owned_resource * v0;
} perftest_collection_result_optional_each_p0_w1_row;
typedef struct { perftest_collection_result_optional_each_p0_w1_row *data; size_t len; } perftest_collection_result_optional_each_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Each callback invocation transfers ownership of its element fields. Earlier deliveries remain caller-owned on later failure. Moved inputs already belong to Rust during callbacks; the ownership output is written on return. Borrowed inputs must stay live throughout callbacks; callbacks must not unwind or longjmp. */
/* Option option0: *out0: 0 = None, 1 = Some; other active flags are errors. */
/* Callback sequence return: ret_w4 reports the delivered element count; the visitor receives 1 fields per element. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_collection_result_optional_each(perftest_collection_result_optional_each_p0_w1_rows p0_w1, int32_t p1_w1, void (*callback)(void *context, perftest_owned_resource * v0), void *context, int32_t *out0, uintptr_t *out1, size_t *ownership, char * *error);
typedef struct {
    int64_t v0;
} perftest_collection_slice_ret_w0_row;
typedef struct { perftest_collection_slice_ret_w0_row *data; size_t len; } perftest_collection_slice_ret_w0_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_slice_ret_w0_rows_free(perftest_collection_slice_ret_w0_rows rows);
/* Collection return: ret_w0 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
perftest_collection_slice_ret_w0_rows perftest_collection_slice(perftest_i64_slice_view p0_w1);
/* Callback sequence return: ret_w0 reports the delivered element count; the visitor receives 1 fields per element. */
/* Each callback invocation transfers ownership of its element fields. Earlier deliveries remain caller-owned on later failure. Moved inputs already belong to Rust during callbacks; the ownership output is written on return. Borrowed inputs must stay live throughout callbacks; callbacks must not unwind or longjmp. */
uintptr_t perftest_collection_slice_each(perftest_i64_slice_view p0_w1, void (*callback)(void *context, int64_t v0), void *context);
typedef struct {
    perftest_buffer v0;
} perftest_collection_text_p0_w1_row;
typedef struct { perftest_collection_text_p0_w1_row *data; size_t len; } perftest_collection_text_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    perftest_owned_string v0;
} perftest_collection_text_ret_w0_row;
typedef struct { perftest_collection_text_ret_w0_row *data; size_t len; } perftest_collection_text_ret_w0_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_text_ret_w0_rows_free(perftest_collection_text_ret_w0_rows rows);
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Collection return: ret_w0 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
perftest_collection_text_ret_w0_rows perftest_collection_text(perftest_collection_text_p0_w1_rows p0_w1);
typedef struct {
    perftest_buffer v0;
} perftest_collection_text_each_p0_w1_row;
typedef struct { perftest_collection_text_each_p0_w1_row *data; size_t len; } perftest_collection_text_each_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Callback sequence return: ret_w0 reports the delivered element count; the visitor receives 1 fields per element. */
/* Each callback invocation transfers ownership of its element fields. Earlier deliveries remain caller-owned on later failure. Moved inputs already belong to Rust during callbacks; the ownership output is written on return. Borrowed inputs must stay live throughout callbacks; callbacks must not unwind or longjmp. */
uintptr_t perftest_collection_text_each(perftest_collection_text_each_p0_w1_rows p0_w1, void (*callback)(void *context, perftest_owned_string v0), void *context);
typedef struct {
    perftest_owned_resource * v0;
} perftest_collection_try_construct_all_p0_w1_row;
typedef struct { perftest_collection_try_construct_all_p0_w1_row *data; size_t len; } perftest_collection_try_construct_all_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_collection_try_construct_all(perftest_collection_try_construct_all_p0_w1_rows p0_w1, int64_t *out0, size_t *ownership, char * *error);
typedef struct {
    perftest_owned_resource * v0;
} perftest_collection_try_make_items_ret_w2_row;
typedef struct { perftest_collection_try_make_items_ret_w2_row *data; size_t len; } perftest_collection_try_make_items_ret_w2_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_collection_try_make_items_ret_w2_rows_free(perftest_collection_try_make_items_ret_w2_rows rows);
/* Collection return: ret_w2 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Field return[].resource: row.v0. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_collection_try_make_items(perftest_collection_try_make_items_ret_w2_rows *out0, char * *error);
typedef struct {
    int32_t v0;
    perftest_owned_resource * v1;
    perftest_input_tag v2;
    const perftest_owned_resource * v3;
    perftest_input_tag v4;
} perftest_enum_inputs_alternatives_p0_w1_row;
typedef struct { perftest_enum_inputs_alternatives_p0_w1_row *data; size_t len; } perftest_enum_inputs_alternatives_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection rows: p0_w1 carries rows of 5 ABI fields; element-owned fields are released separately from row storage. */
/* Option option0: row.v4 == -1 means None; other values encode Some and must be valid payloads. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_enum_inputs_alternatives(perftest_enum_inputs_alternatives_p0_w1_rows p0_w1, int64_t *out0, size_t *ownership, char * *error);
typedef struct {
    const perftest_owned_resource * v0;
    perftest_input_tag v1;
} perftest_enum_inputs_borrow_p1_w1_row;
typedef struct { perftest_enum_inputs_borrow_p1_w1_row *data; size_t len; } perftest_enum_inputs_borrow_p1_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection rows: p1_w1 carries rows of 2 ABI fields; element-owned fields are released separately from row storage. */
/* Option option0: row.v1 == -1 means None; other values encode Some and must be valid payloads. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_enum_inputs_borrow(perftest_owned_resource * p0_w1, perftest_enum_inputs_borrow_p1_w1_rows p1_w1, int64_t *out0, char * *error);
uintptr_t perftest_enum_inputs_calls(void);
uintptr_t perftest_enum_inputs_constructors(void);
typedef struct {
    perftest_owned_resource * v0;
    perftest_input_tag v1;
} perftest_enum_inputs_optional_p0_w3_row;
typedef struct { perftest_enum_inputs_optional_p0_w3_row *data; size_t len; } perftest_enum_inputs_optional_p0_w3_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Collection rows: p0_w3 carries rows of 2 ABI fields; element-owned fields are released separately from row storage. */
/* Option option1: row.v0 == NULL means None; non-null means Some; only when option0 is present. */
/* Option option2: row.v1 == -1 means None; other values encode Some and must be valid payloads; only when option0 and option1 is present. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_enum_inputs_optional(int32_t p0_w1, perftest_enum_inputs_optional_p0_w3_rows p0_w3, int64_t *out0, size_t *ownership, char * *error);
void perftest_enum_inputs_reset(void);
typedef struct {
    perftest_owned_resource * v0;
    perftest_input_tag v1;
} perftest_enum_inputs_take_p0_w1_row;
typedef struct { perftest_enum_inputs_take_p0_w1_row *data; size_t len; } perftest_enum_inputs_take_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection rows: p0_w1 carries rows of 2 ABI fields; element-owned fields are released separately from row storage. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_enum_inputs_take(perftest_enum_inputs_take_p0_w1_rows p0_w1, int64_t *out0, size_t *ownership, char * *error);
perftest_enum_names perftest_enum_names_echo(perftest_enum_names p0_w1);
perftest_enum_payload * perftest_enum_payload_new(double p0_w1);
/* Option option0: p0_w6 == -3 means None; other values encode Some and must be valid payloads. */
/* Field return.priority: return value. */
/* Field return.code: *out1. */
/* Option option1: *out1 == -3 means None; other values encode Some and must be valid payloads. */
perftest_priority perftest_enum_record_echo(perftest_priority p0_w2, perftest_code p0_w6, perftest_code *out1);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_fixed_cleanup_call(perftest_callback_a7558edd85392388 p0_callback, int64_t *out0, size_t *ownership, char * *error);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
perftest_buffer_view perftest_getter_child_name(const perftest_getter_child * p0_w1);
int64_t perftest_getter_child_number(const perftest_getter_child * p0_w1);
void perftest_getter_child_set_number(perftest_getter_child * p0_w1, int64_t p1_w1);
typedef struct {
    uintptr_t v0;
} perftest_getter_counts_ret_w0_row;
typedef struct { perftest_getter_counts_ret_w0_row *data; size_t len; } perftest_getter_counts_ret_w0_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_getter_counts_ret_w0_rows_free(perftest_getter_counts_ret_w0_rows rows);
/* Collection return: ret_w0 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
perftest_getter_counts_ret_w0_rows perftest_getter_counts(void);
/* Field return.number: *out1. */
/* Field return.text: *out2. */
perftest_getter_owner * perftest_getter_fields_new(int64_t *out1, perftest_owned_string *out2);
int64_t perftest_getter_leaf_id(const perftest_getter_leaf * p0_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
const perftest_getter_child * perftest_getter_owner_child(const perftest_getter_owner * p0_w1);
uint8_t perftest_getter_owner_child_matches(const perftest_getter_owner * p0_w1, const perftest_getter_child * p1_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
perftest_getter_child * perftest_getter_owner_child_mut(perftest_getter_owner * p0_w1);
int64_t perftest_getter_owner_id(const perftest_getter_owner * p0_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
perftest_getter_owner * perftest_getter_owner_new(uint8_t p0_w1, int64_t *out1, perftest_buffer_view *out2, perftest_getter_leaf * *out3);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Option option0: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_getter_owner_optional(const perftest_getter_owner * p0_w1, int64_t *out1, perftest_buffer_view *out2);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Option option0: return value == NULL means None; non-null means Some. */
perftest_getter_child * perftest_getter_owner_optional_mut(perftest_getter_owner * p0_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Option option0: return value == NULL means None; non-null means Some. */
const perftest_getter_child * perftest_getter_owner_optional_pointer(const perftest_getter_owner * p0_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
int64_t perftest_getter_owner_read(const perftest_getter_owner * p0_w1, perftest_buffer_view *out1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Result: success field v0 is returned directly; NULL means failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
const perftest_getter_child * perftest_getter_owner_try_child(const perftest_getter_owner * p0_w1, uint8_t p1_w1, char * *error);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Result: success field v0 is returned directly; NULL means failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
perftest_getter_child * perftest_getter_owner_try_child_mut(perftest_getter_owner * p0_w1, uint8_t p1_w1, char * *error);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Option option0: *out0 == NULL means None; non-null means Some. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_getter_owner_try_optional_child(const perftest_getter_owner * p0_w1, int32_t p1_w1, const perftest_getter_child * *out0, char * *error);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Option option0: *out0 == NULL means None; non-null means Some. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_getter_owner_try_optional_mut(perftest_getter_owner * p0_w1, int32_t p1_w1, perftest_getter_child * *out0, char * *error);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
const perftest_getter_child * perftest_getter_static_child(perftest_buffer p0_w2);
perftest_getter_leaf * perftest_getter_two_clones_new(perftest_getter_leaf * *out1);
/* Field pair.v0: p0_w4. */
/* Field pair.v1: p0_w8. */
/* Field return.v0: return value. */
/* Field return.v1: *out1. */
int64_t perftest_millis_accumulate(int64_t p0_w4, int64_t p0_w8, int64_t *out1);
int64_t perftest_millis_add(int64_t p0_w3, int64_t p1_w3);
uintptr_t perftest_mutable_bytes_address(const perftest_mutable_bytes * p0_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
perftest_buffer_view_mut perftest_mutable_bytes_boxed(perftest_mutable_bytes * p0_w1);
uintptr_t perftest_mutable_bytes_capacity(const perftest_mutable_bytes * p0_w1);
uintptr_t perftest_mutable_bytes_drops(void);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
perftest_buffer_view_mut perftest_mutable_bytes_mut(perftest_mutable_bytes * p0_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Option option0: return value: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: *out1: 0 = None, 1 = Some; other active flags are errors; only when option0 is present. */
int32_t perftest_mutable_bytes_nested(perftest_mutable_bytes * p0_w1, int32_t p1_w1, int32_t *out1, perftest_buffer_view_mut *out2);
perftest_mutable_bytes * perftest_mutable_bytes_new(uintptr_t p0_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Option option0: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_mutable_bytes_optional(perftest_mutable_bytes * p0_w1, uint8_t p1_w1, perftest_buffer_view_mut *out1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_mutable_bytes_result(perftest_mutable_bytes * p0_w1, uint8_t p1_w1, perftest_buffer_view_mut *out0, char * *error);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Option option0: *out0: 0 = None, 1 = Some; other active flags are errors. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_mutable_bytes_result_optional(perftest_mutable_bytes * p0_w1, uint8_t p1_w1, uint8_t p2_w1, int32_t *out0, perftest_buffer_view_mut *out1, char * *error);
uint8_t perftest_mutable_bytes_value(const perftest_mutable_bytes * p0_w1, uintptr_t p1_w1);
perftest_owned_vec_u8_672e72343c1b4cb4 perftest_mutable_bytes_vector(uintptr_t p0_w1);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: p0_w8 == 1114112 means None; other values encode Some and must be valid payloads; only when option0 is present. */
int64_t perftest_niche_choice_id(int32_t p0_w1, int32_t p0_w3, uint32_t p0_w8, perftest_niche_choice * p0_w10);
/* Option option0: p0_w3 == 1114112 means None; other values encode Some and must be valid payloads. */
perftest_niche_choice * perftest_niche_choice_new(uint32_t p0_w3);
uintptr_t perftest_numeric_loan_address(const perftest_numeric_loan_owner * p0_w1, uint8_t p1_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Mutable byte inputs require exclusive access to len initialized, writable bytes in one allocation. The byte range must fit in Rust isize. A null input data pointer is valid only for len zero. */
perftest_buffer_view_mut perftest_numeric_loan_bytes_mut(perftest_buffer_view_mut p0_w1);
uintptr_t perftest_numeric_loan_capacity(const perftest_numeric_loan_owner * p0_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_numeric_loan_checked(const perftest_numeric_loan_owner * p0_w1, uint8_t p1_w1, perftest_i64_slice_view *out0, char * *error);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Option option0: *out0: 0 = None, 1 = Some; other active flags are errors. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_numeric_loan_checked_mut(perftest_numeric_loan_owner * p0_w1, uint8_t p1_w1, int32_t *out0, perftest_i64_slice_view_mut *out1, char * *error);
typedef struct {
    int64_t v0;
} perftest_numeric_loan_copy_ret_w0_row;
typedef struct { perftest_numeric_loan_copy_ret_w0_row *data; size_t len; } perftest_numeric_loan_copy_ret_w0_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_numeric_loan_copy_ret_w0_rows_free(perftest_numeric_loan_copy_ret_w0_rows rows);
/* Collection return: ret_w0 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
perftest_numeric_loan_copy_ret_w0_rows perftest_numeric_loan_copy(const perftest_numeric_loan_owner * p0_w1);
void perftest_numeric_loan_emit(const perftest_numeric_loan_owner * p0_w1, perftest_callback_3832b9cb035dc725 p1_callback, uintptr_t p2_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
perftest_f64_slice_view perftest_numeric_loan_fixed(const perftest_numeric_loan_owner * p0_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* p0_w1 (values): Fixed-array input requires len == 3. If len is nonzero, data must be non-null and point to len initialized, correctly aligned elements. */
perftest_f64_slice_view_mut perftest_numeric_loan_fixed_mut(perftest_f64_slice_view_mut p0_w1);
perftest_numeric_loan_owner * perftest_numeric_loan_new(uintptr_t p0_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Option option0: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_numeric_loan_optional(const perftest_numeric_loan_owner * p0_w1, uint8_t p1_w1, perftest_i64_slice_view *out1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
perftest_numeric_loan_owner * perftest_numeric_loan_owned(uintptr_t p0_w1, perftest_i64_slice_view *out1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
perftest_i64_slice_view_mut perftest_numeric_loan_slice_mut(perftest_i64_slice_view_mut p0_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
perftest_buffer_view perftest_numeric_loan_static_bytes(void);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
perftest_buffer_view perftest_numeric_loan_static_text(void);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
perftest_i64_slice_view perftest_numeric_loan_values(const perftest_numeric_loan_owner * p0_w1);
perftest_owned_vec_i64_8f793c725f29723e perftest_numeric_loan_vector(uintptr_t p0_w1);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_option_bool(int32_t p0_w1, uint8_t p0_w3, uint8_t *out1);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_option_bytes(int32_t p0_w1, perftest_buffer p0_w3, perftest_owned_vec_u8_672e72343c1b4cb4 *out1);
/* Option option0: p0_w3 == 1114112 means None; other values encode Some and must be valid payloads. */
/* Option option1: return value == 1114112 means None; other values encode Some and must be valid payloads. */
uint32_t perftest_option_char(uint32_t p0_w3);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
int64_t perftest_option_choice_id(int32_t p0_w1, int32_t p0_w3, int64_t p0_w6, perftest_option_choice * p0_w8);
/* Option option0: p0_w4: 0 = None, 1 = Some; other active flags are errors. */
int64_t perftest_option_ctor_id(int32_t p0_w1, int32_t p0_w4, int64_t p0_w6, perftest_option_ctor * p0_w8);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
perftest_option_ctor * perftest_option_ctor_new(int32_t p0_w1, int64_t p0_w3);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_option_i64(int32_t p0_w1, int64_t p0_w3, int64_t *out1);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_option_i64_ref(int32_t p0_w1, int64_t p0_w3, int64_t *out1);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: p0_w3: 0 = None, 1 = Some; other active flags are errors; only when option0 is present. */
/* Option option2: return value: 0 = None, 1 = Some; other active flags are errors. */
/* Option option3: *out1: 0 = None, 1 = Some; other active flags are errors; only when option2 is present. */
int32_t perftest_option_nested(int32_t p0_w1, int32_t p0_w3, int64_t p0_w5, int32_t *out1, int64_t *out2);
/* Option option0: p0_w5 == 1114113 means None; other values encode Some and must be valid payloads. */
/* Option option1: p0_w5 == 1114112 means None; other values encode Some and must be valid payloads; only when option0 is present. */
/* Option option2: return value == 1114113 means None; other values encode Some and must be valid payloads. */
/* Option option3: return value == 1114112 means None; other values encode Some and must be valid payloads; only when option2 is present. */
uint32_t perftest_option_nested_char(uint32_t p0_w5);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: p0_w5 == NULL means None; non-null means Some; only when option0 is present. */
/* Option option2: return value: 0 = None, 1 = Some; other active flags are errors. */
/* Option option3: *out1 == NULL means None; non-null means Some; only when option2 is present. */
int32_t perftest_option_nested_resource(int32_t p0_w1, perftest_owned_resource * p0_w5, perftest_owned_resource * *out1);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: p0_w3: 0 = None, 1 = Some; other active flags are errors; only when option0 is present. */
/* Option option2: return value: 0 = None, 1 = Some; other active flags are errors. */
/* Option option3: *out1: 0 = None, 1 = Some; other active flags are errors; only when option2 is present. */
int32_t perftest_option_nested_u32(int32_t p0_w1, int32_t p0_w3, uint32_t p0_w5, int32_t *out1, uint32_t *out2);
/* Option option0: p0_w3 == NULL means None; non-null means Some. */
/* Option option1: return value == NULL means None; non-null means Some. */
perftest_owned_resource * perftest_option_resource_echo(perftest_owned_resource * p0_w3, uint32_t p1_w1);
/* Option option0: p0_w3 == NULL means None; non-null means Some. */
int64_t perftest_option_resource_id(const perftest_owned_resource * p0_w3);
/* Option option0: return value == NULL means None; non-null means Some. */
perftest_owned_resource * perftest_option_resource_new(uint8_t p0_w1);
/* Option option0: p0_w3 == NULL means None; non-null means Some. */
/* Option option1: p1_w3 == NULL means None; non-null means Some. */
int64_t perftest_option_resource_pair(perftest_owned_resource * p0_w3, perftest_owned_resource * p1_w3);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_option_slice_echo(int32_t p0_w1, perftest_buffer p0_w3, perftest_buffer_view *out1);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_option_slice_len(int32_t p0_w1, perftest_buffer p0_w3, uintptr_t *out1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_option_str_echo(int32_t p0_w1, perftest_buffer p0_w3, perftest_buffer_view *out1);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_option_str_len(int32_t p0_w1, perftest_buffer p0_w3, uintptr_t *out1);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_option_string_len(int32_t p0_w1, perftest_buffer p0_w4, uintptr_t *out1);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_option_text(int32_t p0_w1, perftest_buffer p0_w3, perftest_owned_string *out1);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_option_u8(int32_t p0_w1, uint8_t p0_w3, uint8_t *out1);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_option_unit(int32_t p0_w1);
/* Option option0: p0_w14 == 1114113 means None; other values encode Some and must be valid payloads. */
/* Option option1: p0_w4: 0 = None, 1 = Some; other active flags are errors; only when option0 is present. */
/* Option option2: p0_w8: 0 = None, 1 = Some; other active flags are errors; only when option0 is present. */
/* Option option3: p0_w14 == 1114112 means None; other values encode Some and must be valid payloads; only when option0 is present. */
/* Option option4: *out4 == 1114113 means None; other values encode Some and must be valid payloads. */
/* Field return.count: return value, *out1. */
/* Option option5: return value: 0 = None, 1 = Some; other active flags are errors; only when option4 is present. */
/* Field return.text: *out2, *out3. */
/* Option option6: *out2: 0 = None, 1 = Some; other active flags are errors; only when option4 is present. */
/* Field return.letter: *out4. */
/* Option option7: *out4 == 1114112 means None; other values encode Some and must be valid payloads; only when option4 is present. */
int32_t perftest_optional_fields_echo(int32_t p0_w4, int64_t p0_w6, int32_t p0_w8, perftest_buffer p0_w10, uint32_t p0_w14, int64_t *out1, int32_t *out2, perftest_owned_string *out3, uint32_t *out4);
uintptr_t perftest_owned_resource_drops(void);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Result: success field v0 is returned directly; NULL means failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
perftest_getter_owner * perftest_owner_view_checked(uint8_t p0_w1, const perftest_getter_child * *out1, int64_t *out2, char * *error);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
perftest_getter_owner * perftest_owner_view_from_temporary(perftest_buffer p0_w2, const perftest_getter_child * *out1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Option option0: return value == NULL means None; non-null means Some. */
perftest_getter_owner * perftest_owner_view_maybe(uint8_t p0_w1, const perftest_getter_child * *out1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
perftest_getter_owner * perftest_owner_view_mutable(uint8_t p0_w1, perftest_getter_child * *out1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Option option0: *out1 == NULL means None; non-null means Some. */
perftest_getter_owner * perftest_owner_view_optional(uint8_t p0_w1, const perftest_getter_child * *out1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Option option0: *out1 == NULL means None; non-null means Some. */
perftest_getter_owner * perftest_owner_view_optional_mut(uint8_t p0_w1, perftest_getter_child * *out1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
const perftest_getter_child * perftest_owner_view_reordered(uint8_t p0_w1, perftest_getter_owner * *out1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
/* Result: success field v0 is returned directly; NULL means failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
perftest_getter_owner * perftest_owner_view_rollback(const perftest_getter_child * *out1, perftest_owned_resource * *out2, char * *error);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
perftest_getter_owner * perftest_owner_view_shared(uint8_t p0_w1, const perftest_getter_child * *out1);
perftest_payload_handler * perftest_payload_handler_new(perftest_callback_1d00a372255fa1f3 p0_callback);
/* Field return.id: return value. */
/* Field return.seq: *out1. */
/* Field return.value: *out2. */
/* Field return.flag: *out3. */
int64_t perftest_payload_new(int64_t p0_w1, int32_t p1_w1, double p2_w1, uint8_t p3_w1, int32_t *out1, double *out2, uint8_t *out3);
perftest_priority perftest_payload_priority(const perftest_enum_payload * p0_w1);
perftest_payload_vec_handler * perftest_payload_vec_handler_new(perftest_callback_3ef4db8ef274466f p0_callback);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_plain_note_echo(int32_t p0_w1, perftest_buffer p0_w3, perftest_owned_string *out1);
uint8_t perftest_primitive_bool(uint8_t p0_w1);
uint32_t perftest_primitive_char(uint32_t p0_w1);
float perftest_primitive_f32(float p0_w1);
double perftest_primitive_f64(double p0_w1);
perftest_int128 perftest_primitive_i128(perftest_int128 p0_w1);
int16_t perftest_primitive_i16(int16_t p0_w1);
int32_t perftest_primitive_i32(int32_t p0_w1);
int64_t perftest_primitive_i64(int64_t p0_w1);
int8_t perftest_primitive_i8(int8_t p0_w1);
intptr_t perftest_primitive_isize(intptr_t p0_w1);
perftest_int128 perftest_primitive_u128(perftest_int128 p0_w1);
uint16_t perftest_primitive_u16(uint16_t p0_w1);
uint32_t perftest_primitive_u32(uint32_t p0_w1);
uint64_t perftest_primitive_u64(uint64_t p0_w1);
uint8_t perftest_primitive_u8(uint8_t p0_w1);
void perftest_primitive_unit(void);
uintptr_t perftest_primitive_usize(uintptr_t p0_w1);
/* Option option0: p0_w3 == -1 means None; other values encode Some and must be valid payloads. */
perftest_priority perftest_priority_or(perftest_priority p0_w3, perftest_priority p1_w1);
int32_t perftest_priority_weight(perftest_priority p0_w1);
perftest_report_struct * perftest_report_into_struct(int32_t p0_w1, perftest_report * p0_w3, int64_t p0_w6, double p0_w8, perftest_buffer p0_w10);
perftest_owned_string perftest_report_label(int32_t p0_w2, int64_t p0_w5, double p0_w7, perftest_summary * p0_w9, perftest_buffer p0_w11);
/* Field return.summary: return value, *out1. */
/* Field return.origin: *out2, *out3. */
/* Field return.label: *out4. */
int64_t perftest_report_new(int64_t p0_w1, double p1_w1, perftest_buffer p2_w1, double *out1, int64_t *out2, int64_t *out3, perftest_owned_string *out4, perftest_report * *out5);
/* Option option0: p0_w4 == NULL means None; non-null means Some. */
int64_t perftest_resource_choice_id(perftest_owned_resource * p0_w4, int64_t p0_w6);
uintptr_t perftest_result_error_drops(void);
/* Option option0: the return value == -3 means None; other values encode Some and must be valid payloads. */
/* Result: success field v0 is returned directly; -4 means failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
perftest_code perftest_result_optional(int32_t p0_w1, char * *error);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_result_other(uint8_t p0_w1, int64_t *out0, char * *error);
/* Result: success field v0 is returned directly; NULL means failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
perftest_owned_resource * perftest_result_owned(perftest_owned_resource * p0_w1, int32_t p1_w1, uint32_t p2_w1, size_t *ownership, char * *error);
/* Field return.priority: the return value. */
/* Field return.code: *out1. */
/* Option option0: *out1 == -3 means None; other values encode Some and must be valid payloads. */
/* Result: success field v0 is returned directly; -1 means failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
perftest_priority perftest_result_record(uint8_t p0_w1, perftest_code *out1, char * *error);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_result_scalar(int64_t p0_w1, int64_t *out0, char * *error);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_result_text(uint8_t p0_w1, perftest_owned_string *out0, char * *error);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_result_unit(uint8_t p0_w1, char * *error);
uintptr_t perftest_scoped_input_drops(void);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_scoped_input_failure(perftest_owned_resource * scoped_first, int64_t p1_w3, perftest_owned_resource * p1_w5, int64_t *out0, size_t *ownership, char * *error);
int64_t perftest_scoped_input_id(const perftest_owned_resource * p0_w1);
perftest_owned_resource * perftest_scoped_input_new(int64_t p0_w1);
int64_t perftest_scoped_input_pair(const perftest_owned_resource * scoped_first, perftest_owned_resource * p1_w1);
int64_t perftest_scoped_input_select(const perftest_owned_resource * p0_w1, int32_t p1_w1, perftest_buffer p1_w5, const perftest_owned_resource * p1_w8, perftest_u8_slice_view p2_w1);
/* Each callback invocation transfers ownership of its element fields. Earlier deliveries remain caller-owned on later failure. Moved inputs already belong to Rust during callbacks; the ownership output is written on return. Borrowed inputs must stay live throughout callbacks; callbacks must not unwind or longjmp. */
/* Callback sequence return: ret_w3 reports the delivered element count; the visitor receives 1 fields per element. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_sequence_late_drop_each(void (*callback)(void *context, perftest_owned_resource * v0), void *context, uintptr_t *out0, char * *error);
/* Each callback invocation transfers ownership of its element fields. Earlier deliveries remain caller-owned on later failure. Moved inputs already belong to Rust during callbacks; the ownership output is written on return. Borrowed inputs must stay live throughout callbacks; callbacks must not unwind or longjmp. */
/* Callback sequence return: ret_w2 reports the delivered element count; the visitor receives 3 fields per element. */
/* Field return[].number: row.v0. */
/* Field return[].text: row.v1. */
/* Field return[].resource: row.v2. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_sequence_parts_each(int32_t p0_w1, void (*callback)(void *context, int64_t v0, perftest_owned_string v1, perftest_owned_resource * v2), void *context, uintptr_t *out0, char * *error);
/* Callback sequence return: ret_w0 reports the delivered element count; the visitor receives 10 fields per element. */
/* Field return[].flag: row.v0. */
/* Field return[].byte: row.v1. */
/* Field return[].short: row.v2. */
/* Field return[].number: row.v3. */
/* Field return[].long: row.v4. */
/* Field return[].float: row.v5. */
/* Field return[].double: row.v6. */
/* Field return[].wide: row.v7. */
/* Field return[].text: row.v8, row.v9. */
/* Option option0: row.v8: 0 = None, 1 = Some; other active flags are errors. */
/* Each callback invocation transfers ownership of its element fields. Earlier deliveries remain caller-owned on later failure. Moved inputs already belong to Rust during callbacks; the ownership output is written on return. Borrowed inputs must stay live throughout callbacks; callbacks must not unwind or longjmp. */
uintptr_t perftest_sequence_scalars_each(void (*callback)(void *context, uint8_t v0, int8_t v1, int16_t v2, int32_t v3, int64_t v4, float v5, double v6, perftest_int128 v7, int32_t v8, perftest_owned_string v9), void *context);
uintptr_t perftest_shared_input_bytes(perftest_buffer p0_w2);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_shared_input_checked(perftest_i64_slice_view p0_w1, uintptr_t p1_w1, uintptr_t *out0, char * *error);
typedef struct {
    int64_t v0;
} perftest_shared_input_copy_p0_w2_row;
typedef struct { perftest_shared_input_copy_p0_w2_row *data; size_t len; } perftest_shared_input_copy_p0_w2_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection values: p0_w2 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
uintptr_t perftest_shared_input_copy(perftest_shared_input_copy_p0_w2_rows p0_w2);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
perftest_i64_slice_view perftest_shared_input_echo(perftest_i64_slice_view p0_w1);
uintptr_t perftest_shared_input_f32(perftest_f32_slice_view p0_w1);
uintptr_t perftest_shared_input_f64(perftest_f64_slice_view p0_w1);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_shared_input_fixed(perftest_f64_slice_view p0_w1, double *out0, char * *error);
uintptr_t perftest_shared_input_i16(perftest_i16_slice_view p0_w1);
uintptr_t perftest_shared_input_i32(perftest_i32_slice_view p0_w1);
uintptr_t perftest_shared_input_i64(perftest_i64_slice_view p0_w1);
uintptr_t perftest_shared_input_i8(perftest_i8_slice_view p0_w1);
uintptr_t perftest_shared_input_isize(perftest_isize_slice_view p0_w1);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_shared_input_move(perftest_owned_resource * p0_w2, uint32_t p1_w1, int64_t *out0, size_t *ownership, char * *error);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
uintptr_t perftest_shared_input_optional(int32_t p0_w1, perftest_i64_slice_view p0_w3);
typedef struct {
    int64_t v0;
} perftest_shared_input_optional_vector_p0_w4_row;
typedef struct { perftest_shared_input_optional_vector_p0_w4_row *data; size_t len; } perftest_shared_input_optional_vector_p0_w4_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Collection values: p0_w4 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
uintptr_t perftest_shared_input_optional_vector(int32_t p0_w1, perftest_shared_input_optional_vector_p0_w4_rows p0_w4);
uintptr_t perftest_shared_input_qualified_bytes(perftest_u8_slice_view p0_w1);
typedef struct {
    perftest_i64_slice_view v0;
} perftest_shared_input_rows_p0_w1_row;
typedef struct { perftest_shared_input_rows_p0_w1_row *data; size_t len; } perftest_shared_input_rows_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection rows: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
int64_t perftest_shared_input_rows(perftest_shared_input_rows_p0_w1_rows p0_w1);
uintptr_t perftest_shared_input_string(perftest_buffer p0_w2);
uintptr_t perftest_shared_input_text(perftest_buffer p0_w1);
uintptr_t perftest_shared_input_u16(perftest_u16_slice_view p0_w1);
uintptr_t perftest_shared_input_u32(perftest_u32_slice_view p0_w1);
uintptr_t perftest_shared_input_u64(perftest_u64_slice_view p0_w1);
uintptr_t perftest_shared_input_usize(perftest_usize_slice_view p0_w1);
typedef struct {
    int64_t v0;
} perftest_shared_input_vector_p0_w2_row;
typedef struct { perftest_shared_input_vector_p0_w2_row *data; size_t len; } perftest_shared_input_vector_p0_w2_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection values: p0_w2 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
uintptr_t perftest_shared_input_vector(perftest_shared_input_vector_p0_w2_rows p0_w2);
perftest_code perftest_sparse_borrowed(perftest_code p0_w1);
perftest_code perftest_sparse_echo(perftest_code p0_w1);
/* Option option0: p0_w5 == -4 means None; other values encode Some and must be valid payloads. */
/* Option option1: p0_w5 == -3 means None; other values encode Some and must be valid payloads; only when option0 is present. */
/* Option option2: return value == -4 means None; other values encode Some and must be valid payloads. */
/* Option option3: return value == -3 means None; other values encode Some and must be valid payloads; only when option2 is present. */
perftest_code perftest_sparse_nested(perftest_code p0_w5);
/* Option option0: p0_w3 == -3 means None; other values encode Some and must be valid payloads. */
/* Option option1: return value == -3 means None; other values encode Some and must be valid payloads. */
perftest_code perftest_sparse_optional(perftest_code p0_w3);
int32_t perftest_sparse_ref(perftest_code p0_w1);
int64_t perftest_stamp_new(int64_t p0_w1, int64_t p1_w1, int64_t *out1);
/* Option option0: p8_w3 == NULL means None; non-null means Some. */
int64_t perftest_storage_accumulate_lengths(perftest_storage * p0_w1, const perftest_storage * p1_w1, const perftest_storage * p2_w1, const perftest_storage * p3_w1, const perftest_storage * p4_w1, const perftest_storage * p5_w1, const perftest_storage * p6_w1, const perftest_storage * p7_w1, const perftest_storage * p8_w3);
void perftest_storage_callback(const perftest_storage * p0_w1, const perftest_payload_handler * p1_w1);
void perftest_storage_callback_vec(const perftest_storage * p0_w1, const perftest_payload_vec_handler * p1_w1);
uint8_t perftest_storage_contains(const perftest_storage * p0_w1, int64_t p1_w1);
/* Option option0: return value: 0 = None, 1 = Some; other active flags are errors. */
/* Field return.id: *out1. */
/* Field return.seq: *out2. */
/* Field return.value: *out3. */
/* Field return.flag: *out4. */
int32_t perftest_storage_get(const perftest_storage * p0_w1, int64_t *out1, int32_t *out2, double *out3, uint8_t *out4);
typedef struct {
    int64_t v0;
    int32_t v1;
    double v2;
    uint8_t v3;
} perftest_storage_get_vec_ret_w2_row;
typedef struct { perftest_storage_get_vec_ret_w2_row *data; size_t len; } perftest_storage_get_vec_ret_w2_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_storage_get_vec_ret_w2_rows_free(perftest_storage_get_vec_ret_w2_rows rows);
/* Option option0: return value: 0 = None, 1 = Some; other active flags are errors. */
/* Collection return: ret_w2 carries rows of 4 ABI fields; element-owned fields are released separately from row storage. */
/* Field return[].id: row.v0. */
/* Field return[].seq: row.v1. */
/* Field return[].value: row.v2. */
/* Field return[].flag: row.v3. */
int32_t perftest_storage_get_vec(const perftest_storage * p0_w1, perftest_storage_get_vec_ret_w2_rows *out1);
/* Option option0: return value: 0 = None, 1 = Some; other active flags are errors. */
/* Callback sequence return: ret_w2 reports the delivered element count; the visitor receives 4 fields per element. */
/* Field return[].id: row.v0. */
/* Field return[].seq: row.v1. */
/* Field return[].value: row.v2. */
/* Field return[].flag: row.v3. */
/* Each callback invocation transfers ownership of its element fields. Earlier deliveries remain caller-owned on later failure. Moved inputs already belong to Rust during callbacks; the ownership output is written on return. Borrowed inputs must stay live throughout callbacks; callbacks must not unwind or longjmp. */
int32_t perftest_storage_get_vec_each(const perftest_storage * p0_w1, void (*callback)(void *context, int64_t v0, int32_t v1, double v2, uint8_t v3), void *context, uintptr_t *out1);
int64_t perftest_storage_len(const perftest_storage * p0_w1);
perftest_storage * perftest_storage_new(void);
void perftest_storage_put_by_take(perftest_storage * p0_w1, int64_t p1_w2, int32_t p1_w4, double p1_w6, uint8_t p1_w8);
/* Option option0: p1_w1: 0 = None, 1 = Some; other active flags are errors. */
uint8_t perftest_storage_put_opt(perftest_storage * p0_w1, int32_t p1_w1, int64_t p1_w4, int32_t p1_w6, double p1_w8, uint8_t p1_w10);
typedef struct {
    int64_t v0;
    int32_t v1;
    double v2;
    uint8_t v3;
} perftest_storage_put_slice_p1_w2_row;
typedef struct { perftest_storage_put_slice_p1_w2_row *data; size_t len; } perftest_storage_put_slice_p1_w2_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
/* Collection payloads: p1_w2 carries rows of 4 ABI fields; element-owned fields are released separately from row storage. */
void perftest_storage_put_slice(perftest_storage * p0_w1, perftest_storage_put_slice_p1_w2_rows p1_w2);
perftest_summary * perftest_storage_summary_handle(const perftest_storage * p0_w1);
int64_t perftest_storage_total_len(const perftest_storage * p0_w1, const perftest_storage * p1_w1, const perftest_storage * p2_w1);
/* Result: success field v0 is returned directly; NULL means failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
perftest_storage * perftest_storage_try_with_label(perftest_buffer p0_w1, char * *error);
perftest_storage * perftest_storage_with_payload(int64_t p0_w2, int32_t p0_w4, double p0_w6, uint8_t p0_w8);
uintptr_t perftest_string_len(perftest_buffer p0_w2);
perftest_owned_string perftest_string_new(perftest_buffer p0_w1);
int64_t perftest_summary_merge(int32_t p0_w1, int64_t p0_w4, double p0_w6, perftest_summary * p0_w8, int32_t p1_w1, int64_t p1_w4, double p1_w6, perftest_summary * p1_w8, double *out1);
int64_t perftest_summary_new(int64_t p0_w1, double p1_w1, double *out1);
double perftest_summary_total(const perftest_summary * p0_w1);
double perftest_summary_total_raw(int32_t p0_w1, int64_t p0_w4, double p0_w6, perftest_summary * p0_w8);
/* Option option0: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_unsigned_data_maybe(const perftest_unsigned * p0_w1, uint64_t *out1);
/* Option option0: p0_w1: 0 = None, 1 = Some; other active flags are errors. */
/* Option option1: return value: 0 = None, 1 = Some; other active flags are errors. */
int32_t perftest_unsigned_optional(int32_t p0_w1, uint64_t p0_w3, uint64_t *out1);
/* Option option0: p4_w1: 0 = None, 1 = Some; other active flags are errors. */
perftest_unsigned * perftest_unsigned_round_trip(uint8_t p0_w1, uint16_t p1_w1, uint32_t p2_w1, uint64_t p3_w1, int32_t p4_w1, uint64_t p4_w3);
int32_t perftest_wire_bare_echo(int32_t p0_w1_tag, int64_t p0_w1_a0_f0, uint64_t p0_w1_a1_f0, double p0_w1_a1_f1, int64_t *out1, uint64_t *out2, double *out3);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_wire_checked_callback(perftest_callback_b3a926c45f75675c p0_callback, int64_t *out0, size_t *ownership, char * *error);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool perftest_wire_checked_new(int64_t p0_w1, perftest_wire_checked_event *out0, char * *error);
perftest_wire_empty perftest_wire_empty_echo(perftest_wire_empty p0_w1);
perftest_wire_event perftest_wire_event_callback(perftest_callback_d67524396b65a6b2 p0_callback);
perftest_wire_event perftest_wire_event_echo(perftest_wire_event * p0_w1);
perftest_wire_optional_event perftest_wire_optional_echo(perftest_wire_optional_event * p0_w1);
perftest_wire_optional_event perftest_wire_optional_none(void);
perftest_wire_owned_event perftest_wire_owned_callback(perftest_callback_f371ab967149fa90 p0_callback);
perftest_wire_owned_event perftest_wire_owned_echo(perftest_wire_owned_event * p0_w1);
perftest_wire_owned_event perftest_wire_owned_new(void);
typedef struct {
    perftest_wire_owned_event * v0;
} perftest_wire_owned_rows_p0_w1_row;
typedef struct { perftest_wire_owned_rows_p0_w1_row *data; size_t len; } perftest_wire_owned_rows_p0_w1_rows;
/* Keep input rows and descriptors alive and unchanged for the whole call, including calls made by source constructors. This excludes pointed-to inline owner storage: each consumed owner is replaced with an empty value in its original slot. Discard that empty slot or call its typed drop; do not free consumed opaque pointer handles again. */
typedef struct {
    perftest_wire_owned_event v0;
} perftest_wire_owned_rows_ret_w0_row;
typedef struct { perftest_wire_owned_rows_ret_w0_row *data; size_t len; } perftest_wire_owned_rows_ret_w0_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_wire_owned_rows_ret_w0_rows_free(perftest_wire_owned_rows_ret_w0_rows rows);
/* Collection values: p0_w1 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
/* Collection return: ret_w0 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
perftest_wire_owned_rows_ret_w0_rows perftest_wire_owned_rows(perftest_wire_owned_rows_p0_w1_rows p0_w1);
typedef struct {
    perftest_wire_owned_event v0;
} perftest_wire_owned_rows_new_ret_w0_row;
typedef struct { perftest_wire_owned_rows_new_ret_w0_row *data; size_t len; } perftest_wire_owned_rows_new_ret_w0_rows;
/* Release only the row allocation. Free or transfer owned element fields separately. Only pass buffers returned by this library. */
void perftest_wire_owned_rows_new_ret_w0_rows_free(perftest_wire_owned_rows_new_ret_w0_rows rows);
/* Collection return: ret_w0 carries rows of 1 ABI fields; element-owned fields are released separately from row storage. */
perftest_wire_owned_rows_new_ret_w0_rows perftest_wire_owned_rows_new(void);
perftest_wire_decision perftest_wire_result_callback(perftest_callback_b7adf34facddaf10 p0_callback);
perftest_wire_decision perftest_wire_result_echo(perftest_wire_decision * p0_w1);
#ifdef __cplusplus
}
#endif
#endif
