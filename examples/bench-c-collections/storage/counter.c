// Linked only into the single-threaded counting executable. Count the Rust
// system allocator and 0.5.1's direct malloc for the returned array together.
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

extern void *__libc_malloc(size_t);
extern void *__libc_calloc(size_t, size_t);
extern void *__libc_realloc(void *, size_t);
extern void __libc_free(void *);

static bool active;
static uint64_t allocations, reallocations, bytes, releases;

void start(void) {
    allocations = reallocations = bytes = releases = 0;
    active = true;
}

void stop(uint64_t *out) {
    active = false;
    out[0] = allocations;
    out[1] = reallocations;
    out[2] = bytes;
    out[3] = releases;
}

void *malloc(size_t size) {
    void *p = __libc_malloc(size);
    if (active && p) {
        allocations++;
        bytes += size;
    }
    return p;
}

void *calloc(size_t n, size_t size) {
    void *p = __libc_calloc(n, size);
    if (active && p) {
        allocations++;
        bytes += n * size;
    }
    return p;
}

void *realloc(void *old, size_t size) {
    void *p = __libc_realloc(old, size);
    if (active && p) {
        reallocations++;
        bytes += size;
    }
    return p;
}

void free(void *p) {
    if (active && p) releases++;
    __libc_free(p);
}
