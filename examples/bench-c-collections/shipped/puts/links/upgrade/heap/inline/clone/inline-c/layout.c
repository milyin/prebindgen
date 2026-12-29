#include "bindings.h"
#include <stddef.h>
#include <stdio.h>

#ifdef LEGACY
typedef payload_t Row;
#else
typedef labelled_payload Row;
#endif

int main(void) {
    printf("%zu %zu %zu %zu %zu %zu %zu\n", sizeof(Row), _Alignof(Row),
           offsetof(Row, id), offsetof(Row, seq), offsetof(Row, value),
           offsetof(Row, flag), offsetof(Row, label));
}
