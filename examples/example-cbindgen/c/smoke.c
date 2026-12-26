#include "../../c_abort.h"
#include "bindings.h"
#include <assert.h>
#include <dlfcn.h>
#include <stdio.h>
#include <string.h>

static void check_text(const example_string *label, example_buffer expected) {
    assert(label);
    example_buffer_view view = example_labelled_text(label);
    assert(view.len == expected.len && !memcmp(view.data, expected.data, view.len));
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
    assert(example_labelled_read(rows) == rows && rows[0].active == 1);
    assert(example_labelled_flip(rows) == rows && rows[0].active == 0);
    rows[0].op = example_operation_Div;
    example_labelled_slice_view view = example_labelled_rows((example_labelled_slice_view){rows, 3});
    assert(view.data == rows && view.len == 3);
    assert(view.data[0].label == original && view.data[1].label == NULL);
    check_text(view.data[2].label, text);
    assert(example_labelled_rows((example_labelled_slice_view){NULL, 0}).len == 0);
    example_labelled moved = example_labelled_echo(rows);
    assert(rows[0].label == NULL && moved.label == original && moved.op == example_operation_Div);
    check_text(moved.label, text);
    rows[0] = example_take_labelled(&moved);
    assert(moved.label == NULL && rows[0].label == original);
    example_drop_labelled(&moved);
    example_labelled absent = example_labelled_echo(&rows[1]);
    assert(absent.label == NULL && absent.op == example_operation_Sub);
    example_drop_labelled(&absent);
    for (size_t i = 0; i < 3; ++i) {
        example_drop_labelled(&rows[i]);
        assert(!rows[i].label);
        example_drop_labelled(&rows[i]);
    }
}

static void check_calculator(void) {
    example_calculator *original = example_calculator_new();
    assert(original != NULL);
#ifdef EXAMPLE_UNSTABLE
    example_calculator_reset(original);
#else
    void *program = dlopen(NULL, RTLD_NOW);
    assert(program != NULL);
    assert(dlsym(program, "example_calculator_reset") == NULL);
    dlclose(program);
#endif
    example_calculator *clone = example_calculator_new_clone(original);
    assert(clone != NULL && clone != original);
    example_drop_calculator(original);

    assert(example_calculator_get_value(clone) == 0.0);
    assert(example_calculator_get_count(clone) == 0);
    example_string *rendered = example_calculator_to_string(clone);
    example_drop_calculator(clone);

    const unsigned char expected[] = "Calculator(0)";
    check_text(rendered, (example_buffer){expected, sizeof(expected) - 1});
    example_drop_string(rendered);
    example_drop_calculator(NULL);
}

int main(void) {
    check_calculator();
    const unsigned char text[] = {'h', 'i', 0, 'x'};
    example_buffer bytes = {text, sizeof(text)};
    example_caption caption = example_caption_new(UINT64_MAX, bytes, 255);
    assert(caption.id == UINT64_MAX && caption.emphatic == 1);
    check_text(caption.text, bytes);
    example_caption moved = example_take_caption(&caption);
    assert(caption.text == NULL);
    example_drop_caption(&caption);
    example_drop_caption(&moved);
    assert(moved.text == NULL);
    example_drop_caption(&moved);

    example_note note = example_note_new_titled(34, bytes, 0);
    assert(note.tag == example_note_Titled);
    assert(note.payload.Titled.v0.id == 34);
    check_text(note.payload.Titled.v0.text, bytes);
    note.payload.Titled.v0.emphatic = 255; /* converted bool */
    assert(example_note_emphatic(&note) == 1 && note.tag == -1);
    example_drop_note(&note);
    note = example_note_new_after(1234);
    assert(note.tag == example_note_After && note.payload.After.v0 == 1234);
    assert(example_note_value(&note) == 1234);
    note = example_note_new_sketched(79, bytes);
    assert(note.tag == example_note_Sketched);
    assert(note.payload.Sketched.v0.shape.tag == example_shape_Labeled);
    check_text(note.payload.Sketched.v0.shape.payload.Labeled.v0, bytes);
    example_drop_note(&note);
    example_drop_note(&note);
    note = example_note_new_sketched(80, bytes);
    assert(example_note_value(&note) == 80 && note.tag == -1);

    example_shape shape = example_shape_new_labeled(bytes, example_operation_Mul);
    example_drawing drawing = example_drawing_new(99, &shape);
    assert(shape.tag == -1 && drawing.id == 99);
    assert(drawing.shape.payload.Labeled.v1 == example_operation_Mul);
    shape = example_drawing_get_shape(&drawing);
    assert(drawing.shape.tag == -1);
    check_text(shape.payload.Labeled.v0, bytes);
    example_drop_shape(&shape);
    example_drop_drawing(&drawing);

    check_direct_records(bytes);
#if defined(__x86_64__) || defined(__aarch64__)
#if defined(__x86_64__)
    _Static_assert(example_inside_foo_DouddleDee == 42 && example_inside_foo_DouddleDum == 24, "x86_64");
#else
    _Static_assert(example_inside_foo_DouddleDee == 14 && example_inside_foo_DouddleDum == 88, "aarch64");
#endif
    example_inside_foo first = example_inside_foo_default();
    assert(first == example_inside_foo_DouddleDee);
    assert(example_inside_foo_value(first) == example_inside_foo_DouddleDee);
    assert(example_inside_foo_value(example_inside_foo_DouddleDum) == example_inside_foo_DouddleDum);
#endif
    example_foo foo = example_foo_new(UINT64_MAX);
    assert(foo.id == UINT64_MAX);
#if defined(__x86_64__)
    assert(foo.x86_64_field == 0);
#elif defined(__aarch64__)
    assert(foo.aarch64_field == 0);
#endif
#ifdef EXAMPLE_UNSTABLE
    assert(foo.unstable_field == 0);
#else
    assert(foo.stable_field == 0);
#endif
    foo.id = 42;
    assert(example_foo_get_id(foo) == 42);
    example_local_counter * counter = {0};
    example_local_counter * labeled = {0};
    uint64_t value = {0};
    counter = example_local_counter_new(42);
    value = example_local_counter_value(counter); assert(value == 42);

    value = example_local_counter_value(counter); assert(value == 42);
    labeled = example_local_counter_label(counter, (example_buffer){text, sizeof(text)});
    value = example_local_counter_value(labeled); assert(value == 46);
    example_drop_local_counter(labeled);
    puts("example-cbindgen PASS: typed pointers, non-Send counter and visible C records");
}
