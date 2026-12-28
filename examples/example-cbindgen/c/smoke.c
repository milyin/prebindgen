#include "bindings.h"
#include <dlfcn.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* Calls here transfer ownership. Evaluate every check once, even with NDEBUG. */
#define CHECK(condition) do { \
    if (!(condition)) { \
        fprintf(stderr, "%s:%d: %s failed\n", __FILE__, __LINE__, #condition); \
        abort(); \
    } \
} while (0)

static void check_text(const example_string *label, example_buffer expected) {
    CHECK(label);
    example_buffer_view view = example_labelled_text(label);
    CHECK(view.len == expected.len && !memcmp(view.data, expected.data, view.len));
}

static void check_direct_records(example_buffer text) {
    _Static_assert(offsetof(example_labelled, active) == 0, "flag");
    _Static_assert(offsetof(example_labelled, op) == 4, "padding");
    _Static_assert(offsetof(example_labelled, label) == 8, "pointer");
    _Static_assert(_Alignof(example_labelled) == _Alignof(void *), "alignment");
    _Static_assert(sizeof(example_labelled) == 8 + sizeof(void *), "stride");
    example_labelled rows[] = {
        example_labelled_new(text),
        {0, example_operation_Sub, NULL},
        example_labelled_new(text)
    };
    example_string *original = rows[0].label;
    CHECK(example_labelled_read(rows) == rows && rows[0].active == 1);
    CHECK(example_labelled_flip(rows) == rows && rows[0].active == 0);
    rows[0].op = example_operation_Div;
    example_labelled_slice_view view = example_labelled_rows((example_labelled_slice_view){rows, 3});
    CHECK(view.data == rows && view.len == 3);
    CHECK(view.data[0].label == original && view.data[1].label == NULL);
    check_text(view.data[2].label, text);
    CHECK(example_labelled_rows((example_labelled_slice_view){NULL, 0}).len == 0);
    example_labelled moved = example_labelled_echo(rows);
    CHECK(rows[0].label == NULL && moved.label == original && moved.op == example_operation_Div);
    check_text(moved.label, text);
    rows[0] = example_take_labelled(&moved);
    CHECK(moved.label == NULL && rows[0].label == original);
    example_drop_labelled(&moved);
    example_labelled absent = example_labelled_echo(&rows[1]);
    CHECK(absent.label == NULL && absent.op == example_operation_Sub);
    example_drop_labelled(&absent);
    for (size_t i = 0; i < 3; ++i) {
        example_drop_labelled(&rows[i]);
        CHECK(!rows[i].label);
        example_drop_labelled(&rows[i]);
    }
}

static void check_consumed_shape(example_shape *shape) {
    CHECK(shape->tag == -1);
    example_drop_shape(shape);
}

static void check_shape_areas(example_buffer bytes) {
    example_shape shape = example_shape_new_empty();
    CHECK(shape.tag == example_shape_Empty);
    CHECK(example_shape_area(&shape) == 0.0);
    check_consumed_shape(&shape);

    shape = example_shape_new_circle(2.0);
    CHECK(shape.tag == example_shape_Circle && shape.payload.Circle.v0 == 2.0);
    CHECK(fabs(example_shape_area(&shape) - 4.0 * 3.14159265358979323846) < 1e-9);
    check_consumed_shape(&shape);

    shape = example_shape_new_rect(3.0, 4.0);
    CHECK(shape.tag == example_shape_Rect);
    CHECK(shape.payload.Rect.width == 3.0 && shape.payload.Rect.height == 4.0);
    CHECK(example_shape_area(&shape) == 12.0);
    check_consumed_shape(&shape);

    shape = example_shape_new_rect(2.0, 5.0);
    example_drawing drawing = example_drawing_new(1, &shape);
    check_consumed_shape(&shape);
    CHECK(drawing.id == 1 && drawing.shape.tag == example_shape_Rect);
    CHECK(drawing.shape.payload.Rect.width == 2.0 && drawing.shape.payload.Rect.height == 5.0);
    shape = example_drawing_get_shape(&drawing);
    CHECK(drawing.shape.tag == -1);
    example_drop_drawing(&drawing);
    CHECK(shape.tag == example_shape_Rect);
    CHECK(shape.payload.Rect.width == 2.0 && shape.payload.Rect.height == 5.0);

    double area = -1.0;
    size_t consumed = 0;
    char *error = NULL;
    bool ok = example_shape_try_area(&shape, &area, &consumed, &error);
    CHECK(ok && area == 10.0 && consumed == 1 && error == NULL);
    check_consumed_shape(&shape);

    shape = example_shape_new_labeled(bytes, example_operation_Add);
    CHECK(shape.tag == example_shape_Labeled);
    consumed = 0;
    area = -42.0;
    ok = example_shape_try_area(&shape, &area, &consumed, &error);
    CHECK(!ok && area == -42.0 && consumed == 1);
    check_consumed_shape(&shape);
    CHECK(error && !strcmp(error, "a labeled shape has no area"));
    example_free_error(error);
}

static void check_shape_labels(example_buffer bytes) {
    example_shape shape = example_shape_new_labeled(bytes, example_operation_Mul);
    CHECK(shape.tag == example_shape_Labeled);
    example_drawing drawing = example_drawing_new(99, &shape);
    check_consumed_shape(&shape);
    CHECK(drawing.id == 99 && drawing.shape.tag == example_shape_Labeled);
    CHECK(drawing.shape.payload.Labeled.v1 == example_operation_Mul);
    shape = example_drawing_get_shape(&drawing);
    CHECK(drawing.shape.tag == -1);
    example_drop_drawing(&drawing);
    CHECK(shape.tag == example_shape_Labeled && shape.payload.Labeled.v1 == example_operation_Mul);
    check_text(shape.payload.Labeled.v0, bytes);
    example_drop_shape(&shape);

    shape = example_shape_new_labeled(bytes, example_operation_Mul);
    example_string *label = example_shape_get_label(&shape);
    check_consumed_shape(&shape);
    check_text(label, bytes);
    example_drop_string(label);

    shape = example_shape_new_circle(1.0);
    label = example_shape_get_label(&shape);
    check_consumed_shape(&shape);
    CHECK(label && example_labelled_text(label).len == 0);
    example_drop_string(label);
}

static void check_note_value(example_note *note, uint64_t expected) {
    CHECK(example_note_value(note) == expected);
    CHECK(note->tag == -1);
    example_drop_note(note);
}

static void check_simple_notes(void) {
    example_note note = example_note_new_silent();
    CHECK(note.tag == example_note_Silent);
    check_note_value(&note, 0);

    note = example_note_new_flagged(false);
    CHECK(note.tag == example_note_Flagged && note.payload.Flagged.v0 == 0);
    check_note_value(&note, 0);
    note = example_note_new_flagged(true);
    CHECK(note.tag == example_note_Flagged && note.payload.Flagged.v0 == 1);
    check_note_value(&note, 1);

    /* Each call consumes a fresh note. Flagged carries a converted uint8_t. */
    const uint8_t nonzero[] = {2, UINT8_MAX};
    for (size_t i = 0; i < sizeof(nonzero) / sizeof(nonzero[0]); ++i) {
        note = example_note_new_flagged(false);
        CHECK(note.tag == example_note_Flagged && note.payload.Flagged.v0 == 0);
        note.payload.Flagged.v0 = nonzero[i];
        check_note_value(&note, 1);
    }
}

static void check_calculator(void) {
    example_calculator *original = example_calculator_new();
    CHECK(original != NULL);
    example_calculator_get_history_ret_w0_rows empty = example_calculator_get_history(original);
    CHECK(empty.len == 0 && empty.data == NULL);
    example_calculator_get_history_ret_w0_rows_free(empty);
#ifdef EXAMPLE_UNSTABLE
    example_calculator_reset(original);
#else
    void *program = dlopen(NULL, RTLD_NOW);
    CHECK(program != NULL);
    CHECK(dlsym(program, "example_calculator_reset") == NULL);
    dlclose(program);
#endif
    example_calculator *clone = example_calculator_new_clone(original);
    CHECK(clone != NULL && clone != original);
    example_drop_calculator(original);

    CHECK(example_calculator_get_value(clone) == 0.0);
    CHECK(example_calculator_get_count(clone) == 0);
    example_string *rendered = example_calculator_to_string(clone);
    example_drop_calculator(clone);

    const unsigned char expected[] = "Calculator(0)";
    check_text(rendered, (example_buffer){expected, sizeof(expected) - 1});
    example_drop_string(rendered);
    example_drop_calculator(NULL);
}

struct replay {
    double values[2];
    size_t count;
    size_t drops;
};

static void record_value(void *context, double value) {
    struct replay *replay = context;
    CHECK(replay->drops == 0 && replay->count < 2);
    replay->values[replay->count++] = value;
}

static void finish_replay(void *context) {
    struct replay *replay = context;
    ++replay->drops;
}

static void check_calculator_history(void) {
    const unsigned char invalid[] = "bad";
    const unsigned char three[] = "3";
    char *error = NULL;
    example_calculator *calc = example_calculator_new_from_str(
        (example_buffer){invalid, sizeof(invalid) - 1}, &error);
    CHECK(!calc && error && !strncmp(error, "parse error: ", sizeof("parse error: ") - 1));
    example_free_error(error);
    error = NULL;

    calc = example_calculator_new_from_str((example_buffer){three, sizeof(three) - 1}, &error);
    CHECK(calc && !error && example_calculator_is(calc, 3.0));
    double value = -1.0;
    bool ok = example_calculator_apply(calc, example_operation_Add, 2.0, &value, &error);
    CHECK(ok && !error && value == 5.0);
    CHECK(example_calculator_is(calc, 5.0) && !example_calculator_is(calc, 3.0));
    CHECK(example_calculator_get_value(calc) == 5.0 && example_calculator_get_count(calc) == 2);

    value = -42.0;
    ok = example_calculator_apply(calc, example_operation_Div, 0.0, &value, &error);
    CHECK(!ok && value == -42.0 && error && !strcmp(error, "division by zero"));
    example_free_error(error);
    CHECK(example_calculator_get_value(calc) == 5.0 && example_calculator_get_count(calc) == 2);

    example_calculator_get_history_ret_w0_rows history = example_calculator_get_history(calc);
    /* Replay is synchronous. The context stays live through the drop callback. */
    struct replay replay = {0};
    example_calculator_for_each(calc, (example_calculator_for_each_f){
        .run = record_value, .context = &replay, .drop = finish_replay
    });
    CHECK(replay.count == 2 && replay.drops == 1);

    /* Recovery and destruction must leave the earlier snapshot intact. */
    error = NULL;
    ok = example_calculator_apply(calc, example_operation_Add, 1.0, &value, &error);
    CHECK(ok && !error && value == 6.0 && example_calculator_get_count(calc) == 3);
    example_drop_calculator(calc);

    CHECK(history.len == 2 && history.data);
    CHECK(history.data[0].v0 == 3.0 && history.data[1].v0 == 5.0);
    CHECK(replay.values[0] == history.data[0].v0 && replay.values[1] == history.data[1].v0);
    example_calculator_get_history_ret_w0_rows_free(history);
}

static void check_calculator_transfers(void) {
    example_calculator *two = example_calculator_new();
    example_calculator *five = example_calculator_new();
    CHECK(two && five && two != five);

    double value = -1.0;
    char *error = NULL;
    bool ok = example_calculator_apply(two, example_operation_Add, 2.0, &value, &error);
    CHECK(ok && value == 2.0 && !error);
    ok = example_calculator_apply(five, example_operation_Add, 5.0, &value, &error);
    CHECK(ok && value == 5.0 && !error);

    size_t consumed = 0;
    ok = example_calculator_absorb(two, five, &value, &consumed, &error);
    CHECK(ok && value == 7.0 && consumed == 1 && !error);
    /* Only the borrowed calculator is still ours. */
    CHECK(example_calculator_get_value(five) == 5.0);
    CHECK(example_calculator_get_count(five) == 1);
    example_drop_calculator(five);

    example_calculator *left = example_calculator_new();
    example_calculator *right = example_calculator_new();
    CHECK(left && right && left != right);
    consumed = 0;
    example_calculator *merged = example_calculator_merge(left, right, &consumed, &error);
    CHECK(merged && consumed == 2 && !error);
    CHECK(example_calculator_get_value(merged) == 0.0);
    CHECK(example_calculator_get_count(merged) == 0);
    example_drop_calculator(merged);
}

int main(void) {
    check_calculator();
    check_calculator_history();
    check_calculator_transfers();
    const unsigned char text[] = {'h', 'i', 0, 'x'};
    example_buffer bytes = {text, sizeof(text)};
    example_caption caption = example_caption_new(UINT64_MAX, bytes, 255);
    CHECK(caption.id == UINT64_MAX && caption.emphatic == 1);
    check_text(caption.text, bytes);
    example_caption moved = example_take_caption(&caption);
    CHECK(caption.text == NULL);
    example_drop_caption(&caption);
    example_drop_caption(&moved);
    CHECK(moved.text == NULL);
    example_drop_caption(&moved);

    example_note note = example_note_new_titled(34, bytes, 0);
    CHECK(note.tag == example_note_Titled);
    CHECK(note.payload.Titled.v0.id == 34);
    check_text(note.payload.Titled.v0.text, bytes);
    note.payload.Titled.v0.emphatic = 255; /* converted bool */
    CHECK(example_note_emphatic(&note) == 1 && note.tag == -1);
    example_drop_note(&note);
    note = example_note_new_after(1234);
    CHECK(note.tag == example_note_After && note.payload.After.v0 == 1234);
    check_note_value(&note, 1234);
    note = example_note_new_sketched(79, bytes);
    CHECK(note.tag == example_note_Sketched);
    CHECK(note.payload.Sketched.v0.shape.tag == example_shape_Labeled);
    check_text(note.payload.Sketched.v0.shape.payload.Labeled.v0, bytes);
    example_drop_note(&note);
    example_drop_note(&note);
    note = example_note_new_sketched(80, bytes);
    check_note_value(&note, 80);

    check_simple_notes();
    check_shape_areas(bytes);
    check_shape_labels(bytes);
    check_direct_records(bytes);
#if defined(__x86_64__) || defined(__aarch64__)
#if defined(__x86_64__)
    _Static_assert(example_inside_foo_DouddleDee == 42 && example_inside_foo_DouddleDum == 24, "x86_64");
#else
    _Static_assert(example_inside_foo_DouddleDee == 14 && example_inside_foo_DouddleDum == 88, "aarch64");
#endif
    example_inside_foo first = example_inside_foo_default();
    CHECK(first == example_inside_foo_DouddleDee);
    CHECK(example_inside_foo_value(first) == example_inside_foo_DouddleDee);
    CHECK(example_inside_foo_value(example_inside_foo_DouddleDum) == example_inside_foo_DouddleDum);
#endif
    example_foo foo = example_foo_new(UINT64_MAX);
    CHECK(foo.id == UINT64_MAX);
#if defined(__x86_64__)
    CHECK(foo.x86_64_field == 0);
#elif defined(__aarch64__)
    CHECK(foo.aarch64_field == 0);
#endif
#ifdef EXAMPLE_UNSTABLE
    CHECK(foo.unstable_field == 0);
#else
    CHECK(foo.stable_field == 0);
#endif
    foo.id = 42;
    CHECK(example_foo_get_id(foo) == 42);
    example_local_counter * counter = {0};
    example_local_counter * labeled = {0};
    uint64_t value = {0};
    counter = example_local_counter_new(42);
    value = example_local_counter_value(counter); CHECK(value == 42);

    value = example_local_counter_value(counter); CHECK(value == 42);
    labeled = example_local_counter_label(counter, (example_buffer){text, sizeof(text)});
    value = example_local_counter_value(labeled); CHECK(value == 46);
    example_drop_local_counter(labeled);
    puts("example-cbindgen PASS: typed pointers, non-Send counter and visible C records");
}
