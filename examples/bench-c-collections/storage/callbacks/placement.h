// Give just the original row callback a chosen offset within a 64-byte line.
// The assembler emits the padding before GCC emits batch in the same section.
#define _GNU_SOURCE
#include "bindings.h"
#define STRINGIFY_(x) #x
#define STRINGIFY(x) STRINGIFY_(x)
__asm__(".pushsection .text.rows,\"ax\"\n"
        ".balign 64\n"
        ".fill " STRINGIFY(OFFSET) ",1,0x90\n"
        ".popsection");
__attribute__((section(".text.rows"), aligned(16)))
#ifdef LEGACY
static void batch(const payload_t *, uintptr_t, void *);
#else
static void batch(void *, labelled_payload_slice_view);
#endif
