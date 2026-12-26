#ifndef example_H
#define example_H
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef struct { uint64_t hi; uint64_t lo; } example_int128;
 typedef struct { const uint8_t *data; size_t len; } example_buffer;
void example_free_buffer(example_buffer b);
void example_free_error(char *error);
/* Trusted C ABI: arguments and callback results are not validated. Required pointers must be nonnull, correctly aligned, live and of the declared type; buffers and row ranges must be valid for their lengths. Strings must be UTF-8; characters, enum tags, option tags, selectors and fixed-array lengths must have valid declared representations. Owned values transfer exactly once. Shared/exclusive loans must satisfy Rust aliasing and lifetime rules, including interior pointers. Output pointers must be writable and disjoint from live inputs and each other. Row storage must remain live and unchanged throughout conversion and cleanup. Violating these preconditions is undefined behavior. Explicitly nullable values retain their documented meaning. */
/* Shared borrowed slice; never free or consume. Keep source storage alive; do not mutate it or obtain overlapping exclusive/mutable access until the view's last use. Empty views may have a non-null dangling data pointer; never dereference when len is zero. Callback argument views last only for that callback invocation. */
typedef struct { const double *data; size_t len; } example_f64_slice_view;
/* Binding target identity; use the matching Rust library. */
#define example_TARGET "x86_64-unknown-linux-gnu"
#ifdef __cplusplus
static_assert(sizeof(void*) * 8 == 64, "prebindgen: header pointer width differs; regenerate for this target");
#else
_Static_assert(sizeof(void*) * 8 == 64, "prebindgen: header pointer width differs; regenerate for this target");
#endif
typedef int32_t example_inside_foo;
#define example_inside_foo_DouddleDee ((example_inside_foo)(42))
#define example_inside_foo_DouddleDum ((example_inside_foo)(24))
typedef int32_t example_operation;
#define example_operation_Add ((example_operation)(0))
#define example_operation_Sub ((example_operation)(1))
#define example_operation_Mul ((example_operation)(2))
#define example_operation_Div ((example_operation)(3))
/* Field paths below start at a source parameter or return and list their ABI values.
 * Optional groups below name their discriminator. Rules apply only in active
 * selector arms and present enclosing groups. Absent payload wires are ignored. */
typedef struct example_calculator example_calculator;
void example_drop_calculator(example_calculator *ptr);
typedef struct example_string example_string;
void example_drop_string(example_string *ptr);
typedef struct example_local_counter example_local_counter;
void example_drop_local_counter(example_local_counter *ptr);
typedef struct { const uint8_t *data; size_t len; } example_buffer_view;
/* Exclusive borrowed bytes; never free or consume. Keep the owner alive, and do not access it or overlapping storage until the view's last use. */
typedef struct { uint8_t *data; size_t len; } example_buffer_view_mut;
typedef struct {
#ifdef __cplusplus
    alignas(8)
#else
    _Alignas(8)
#endif
    unsigned char _storage[24];
} example_owned_vec_f64_eff40c4f4e4b6d03;
/* Owning value: move, never duplicate ownership. Drop after the last use of its views; consumption replaces it with an empty value. */
void example_drop_owned_vec_f64_eff40c4f4e4b6d03(example_owned_vec_f64_eff40c4f4e4b6d03 *value);
size_t example_owned_vec_f64_eff40c4f4e4b6d03_len(const example_owned_vec_f64_eff40c4f4e4b6d03 *value);
/* Borrowed view; never free. Keep the owner alive; do not mutate it or obtain overlapping exclusive/mutable access until the view's last use. */
example_f64_slice_view example_owned_vec_f64_eff40c4f4e4b6d03_view(const example_owned_vec_f64_eff40c4f4e4b6d03 *value);
/* Borrowed element; index must be smaller than the owner length. */
const double *example_owned_vec_f64_eff40c4f4e4b6d03_get(const example_owned_vec_f64_eff40c4f4e4b6d03 *value,size_t index);
/* Converted field values. This record cannot be borrowed as Rust storage. */
typedef struct {
    uint64_t id;
    example_string * text;
    uint8_t emphatic;
} example_caption;
/* Unique owner. Never copy ownership or drop a loan. Consuming calls and take leave a drop-safe empty slot. Reinitialize before reuse. */
void example_drop_caption(example_caption *value);
example_caption example_take_caption(example_caption *value);
#define example_SHAPE_EMPTY_TAG ((int32_t)0)
#define example_SHAPE_CIRCLE_TAG ((int32_t)1)
#define example_SHAPE_RECT_TAG ((int32_t)2)
#define example_SHAPE_LABELED_TAG ((int32_t)3)
#define example_shape_Empty ((int32_t)0)
#define example_shape_Circle ((int32_t)1)
#define example_shape_Rect ((int32_t)2)
#define example_shape_Labeled ((int32_t)3)
typedef struct {
    int32_t tag;
    union {
    struct {
        double v0;
    } Circle;
    struct {
        double width;
        double height;
    } Rect;
    struct {
        example_string * v0;
        example_operation v1;
    } Labeled;
    } payload;
 } example_shape;
/* Owning tagged value: never copy ownership. Tag -1 is empty. Drop releases only the selected payload. Take transfers the carrier and empties its old slot. */
void example_drop_shape(example_shape *value);
example_shape example_take_shape(example_shape *value);
/* Converted field values. This record cannot be borrowed as Rust storage. */
typedef struct {
    uint64_t id;
    example_shape shape;
} example_drawing;
/* Unique owner. Never copy ownership or drop a loan. Consuming calls and take leave a drop-safe empty slot. Reinitialize before reuse. */
void example_drop_drawing(example_drawing *value);
example_drawing example_take_drawing(example_drawing *value);
/* Direct mirror. Preserve valid Rust fields (bool 0 or 1, declared enum values) and unique Box ownership. Loans require stable storage and mutable loans are exclusive. */
typedef struct {
    uint64_t id;
    uint64_t x86_64_field;
    uint64_t stable_field;
} example_foo;
/* Shared loan. Keep all records and their pointees alive and immutable. */
typedef struct { const example_foo *data; size_t len; } example_foo_slice_view;
/* Direct mirror. Preserve valid Rust fields (bool 0 or 1, declared enum values) and unique Box ownership. Loans require stable storage and mutable loans are exclusive. */
typedef struct {
    uint8_t active;
    example_operation op;
    /* Unique Rust Box, or NULL for None. */
    example_string * label;
} example_labelled;
/* Unique owner. Never copy ownership or drop a loan. Consuming calls and take leave a drop-safe empty slot. Reinitialize before reuse. */
void example_drop_labelled(example_labelled *value);
example_labelled example_take_labelled(example_labelled *value);
/* Shared loan. Keep all records and their pointees alive and immutable. */
typedef struct { const example_labelled *data; size_t len; } example_labelled_slice_view;
#define example_NOTE_SILENT_TAG ((int32_t)0)
#define example_NOTE_TITLED_TAG ((int32_t)1)
#define example_NOTE_AFTER_TAG ((int32_t)2)
#define example_NOTE_FLAGGED_TAG ((int32_t)3)
#define example_NOTE_SKETCHED_TAG ((int32_t)4)
#define example_note_Silent ((int32_t)0)
#define example_note_Titled ((int32_t)1)
#define example_note_After ((int32_t)2)
#define example_note_Flagged ((int32_t)3)
#define example_note_Sketched ((int32_t)4)
typedef struct {
    int32_t tag;
    union {
    struct {
        example_caption v0;
    } Titled;
    struct {
        uint64_t v0;
    } After;
    struct {
        uint8_t v0;
    } Flagged;
    struct {
        example_drawing v0;
    } Sketched;
    } payload;
 } example_note;
/* Owning tagged value: never copy ownership. Tag -1 is empty. Drop releases only the selected payload. Take transfers the carrier and empties its old slot. */
void example_drop_note(example_note *value);
example_note example_take_note(example_note *value);
/* Rust signature: (f64)->(). The callback context transfers and counts as one consumed input; drop(context) runs once when the Rust closure is released. run must support the source's thread bounds. Owning values passed to run are callback-owned; borrowed views are valid only during run. Returned buffers, rows and descriptors must remain live and unchanged until Rust finishes decoding them, including source constructor invocations; optional release_result runs after decoding (also on failure) and frees only returned buffer/row storage, never moved handles or inline owners (including owners left in returned rows). */
typedef struct {
    void (*run)(void *context, double arg0);
    void *context;
    void (*drop)(void *context);
} example_callback_d682f575f31aa1b1;
typedef example_callback_d682f575f31aa1b1 example_calculator_for_each_f;
/* Non-Result calls return their first value directly; additional values use output pointers.
 * Binding failures require explicit .panic() and abort. Destructors return void. */
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool example_calculator_absorb(example_calculator * p0_w1, const example_calculator * p1_w1, double *out0, size_t *ownership, char * *error);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool example_calculator_apply(example_calculator * p0_w1, example_operation p1_w1, double p2_w1, double *out0, char * *error);
void example_calculator_for_each(const example_calculator * p0_w1, example_callback_d682f575f31aa1b1 p1_callback);
uint64_t example_calculator_get_count(const example_calculator * p0_w1);
example_owned_vec_f64_eff40c4f4e4b6d03 example_calculator_get_history(const example_calculator * p0_w1);
double example_calculator_get_value(const example_calculator * p0_w1);
uint8_t example_calculator_is(const example_calculator * p0_w1, double p1_w1);
/* Result: success field v0 is returned directly; NULL means failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
example_calculator * example_calculator_merge(example_calculator * p0_w1, example_calculator * p1_w1, size_t *ownership, char * *error);
example_calculator * example_calculator_new(void);
example_calculator * example_calculator_new_clone(const example_calculator * p0_w1);
/* Result: success field v0 is returned directly; NULL means failure. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
example_calculator * example_calculator_new_from_str(example_buffer p0_w1, char * *error);
example_string * example_calculator_to_string(const example_calculator * p0_w1);
example_caption example_caption_new(uint64_t p0_w1, example_buffer p1_w1, uint8_t p2_w1);
example_shape example_drawing_get_shape(example_drawing * p0_w1);
example_drawing example_drawing_new(uint64_t p0_w1, example_shape * p1_w1);
uint64_t example_foo_get_id(example_foo p0_w1);
example_foo example_foo_new(uint64_t p0_w1);
example_inside_foo example_inside_foo_default(void);
int32_t example_inside_foo_value(example_inside_foo p0_w1);
example_labelled example_labelled_echo(example_labelled * p0_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
example_labelled * example_labelled_flip(example_labelled * p0_w1);
example_labelled example_labelled_new(example_buffer p0_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
const example_labelled * example_labelled_read(const example_labelled * p0_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
example_labelled_slice_view example_labelled_rows(example_labelled_slice_view p0_w1);
/* Borrowed opaque outputs must never be freed or consumed. Keep their source storage alive at a stable address; mutable borrows require exclusive access. */
example_buffer_view example_labelled_text(const example_string * p0_w1);
example_local_counter * example_local_counter_label(example_local_counter * p0_w1, example_buffer p1_w1);
example_local_counter * example_local_counter_new(uint64_t p0_w1);
uint64_t example_local_counter_value(const example_local_counter * p0_w1);
uint8_t example_note_emphatic(example_note * p0_w1);
example_note example_note_new_after(uint64_t p0_w1);
example_note example_note_new_flagged(uint8_t p0_w1);
example_note example_note_new_silent(void);
example_note example_note_new_sketched(uint64_t p0_w1, example_buffer p1_w1);
example_note example_note_new_titled(uint64_t p0_w1, example_buffer p1_w1, uint8_t p2_w1);
uint64_t example_note_value(example_note * p0_w1);
double example_shape_area(example_shape * p0_w1);
example_string * example_shape_get_label(example_shape * p0_w1);
example_shape example_shape_new_circle(double p0_w1);
example_shape example_shape_new_empty(void);
example_shape example_shape_new_labeled(example_buffer p0_w1, example_operation p1_w1);
example_shape example_shape_new_rect(double p0_w1, double p1_w1);
/* Result: true = success; false = failure. Success outputs are unchanged on failure. */
/* ownership is required: the count of owned wire values consumed in argument/row/field order, including on failure. Consumed allocations and all their aliases must not be reused or destroyed. */
/* error may be NULL to discard details. Failure initializes nonnull error with caller-owned data (or an empty record if error conversion fails). Success leaves error unchanged. Free a prior error before reusing its storage. All output/ownership/error storage must be disjoint. */
bool example_shape_try_area(example_shape * p0_w1, double *out0, size_t *ownership, char * *error);
#ifdef __cplusplus
}
#endif
#endif
