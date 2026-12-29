// ASan hooks from the read study. The heap fixture has three independent
// windows (input allocation, replacement, input cleanup), the control one.
#include <assert.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

extern int __sanitizer_install_malloc_and_free_hooks(
    void (*on_malloc)(const volatile void *, size_t),
    void (*on_free)(const volatile void *));
extern size_t __sanitizer_get_allocated_size(const volatile void *);

static bool installed, active;
static uint64_t allocations, requested, releases, released;

static void allocated(const volatile void *p, size_t n) {
    if (active && p) {
        allocations++;
        requested += n;
    }
}

static void freed(const volatile void *p) {
    if (active && p) {
        releases++;
        released += __sanitizer_get_allocated_size(p);
    }
}

void start(void) {
    assert(!active);
    if (!installed) {
        assert(__sanitizer_install_malloc_and_free_hooks(allocated, freed) > 0);
        installed = true;
    }
    allocations = requested = releases = released = 0;
    active = true;
}

void stop(uint64_t *out) {
    assert(active);
    active = false;
    if (allocations && releases) {
        assert(allocations == releases && requested == released);
    }
    out[0] = allocations;
    out[1] = 0; // ASan sees allocation and release events, not reallocations.
    out[2] = requested;
    out[3] = releases;
}
