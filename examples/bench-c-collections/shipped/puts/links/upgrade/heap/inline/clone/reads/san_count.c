// Use ASan's allocator so the sanitizers still see every allocation.
// Both single-threaded clients call start and stop once per count process.
#include <assert.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

extern int __sanitizer_install_malloc_and_free_hooks(
    void (*on_malloc)(const volatile void *, size_t),
    void (*on_free)(const volatile void *));
extern size_t __sanitizer_get_allocated_size(const volatile void *);

static bool active;
static uint64_t allocations, released_bytes, requested_bytes, releases;

static void allocated(const volatile void *p, size_t n) {
    if (active && p) {
        allocations++;
        requested_bytes += n;
    }
}

static void released(const volatile void *p) {
    if (active && p) {
        releases++;
        released_bytes += __sanitizer_get_allocated_size(p);
    }
}

void start(void) {
    assert(__sanitizer_install_malloc_and_free_hooks(allocated, released) > 0);
    active = true;
}

void stop(uint64_t *out) {
    active = false;
    assert(allocations == releases && requested_bytes == released_bytes);
    out[0] = allocations;
    out[1] = released_bytes; // ASan reports allocation and release events.
    out[2] = requested_bytes;
    out[3] = releases;
}
