#include "../../c_abort.h"
#include "bindings.h"
#include <assert.h>
#include <dlfcn.h>
#include <stdio.h>
#include <string.h>

int main(void) {
    example_calculator * result = {0};
    result = example_calculator_new();
    assert(result != 0);
#ifdef EXAMPLE_UNSTABLE
    example_calculator_reset(result);
#else
    void *program = dlopen(NULL, RTLD_NOW);
    assert(program != NULL);
    assert(dlsym(program, "example_calculator_reset") == NULL);
    dlclose(program);
#endif
    example_drop_calculator(result);
    example_drop_calculator(NULL);
    const unsigned char text[] = {'h', 'i', 0, 'x'};
    example_caption * caption = {0};
    caption = example_caption_new(UINT64_MAX, (example_buffer){text, sizeof(text)}, 255);
    assert(caption != 0);
    example_drop_caption(caption);
    caption = NULL;

    assert(caption == NULL);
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
    example_foo * foo = {0};
    uint64_t id = {0};
    foo = example_foo_new(UINT64_MAX);
    id = example_foo_get_id(foo); assert(id == UINT64_MAX);
    example_local_counter * counter = {0};
    example_local_counter * labeled = {0};
    uint64_t value = {0};
    counter = example_local_counter_new(42);
    value = example_local_counter_value(counter); assert(value == 42);

    value = example_local_counter_value(counter); assert(value == 42);
    labeled = example_local_counter_label(counter, (example_buffer){text, sizeof(text)});
    value = example_local_counter_value(labeled); assert(value == 46);
    example_drop_local_counter(labeled);
    puts("example-cbindgen PASS: typed pointers, non-Send counter and Caption constructor");
}
