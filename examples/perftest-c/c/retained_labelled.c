#include <assert.h>
#include <string.h>
#include "labelled.h"
#include "retained_context.h"

static int force_absence;
static size_t reads, input_drops, result_drops;
static labelled_payload *owned;

static int32_t counted_get(const labelled_storage *storage, labelled_payload *out) {
    ++reads;
    CHECK_RETAINED(input_drops == 3 && !owned);
    if (reads == 1 && force_absence) return 0;
    int32_t present = labelled_storage_get(storage, out);
    if (present) owned = out;
    return present;
}

static void counted_drop(labelled_payload *row) {
    if (reads == 0) {
        CHECK_RETAINED(input_drops < 3);
        ++input_drops;
    } else {
        CHECK_RETAINED(reads == 1 && row == owned);
        ++result_drops;
        owned = NULL;
    }
    labelled_drop_payload(row);
}

/* Intercept only this client's calls. Link the real generated API. */
#define labelled_storage_get counted_get
#define labelled_drop_payload counted_drop
#include "retained_labelled.h"
#undef labelled_drop_payload
#undef labelled_storage_get

#ifndef NDEBUG
#error Run the isolated retained callback client with assertions disabled
#endif

int main(int argc, char **argv) {
    force_absence = argc == 2 && strcmp(argv[1], "--missing") == 0;
    check_retained_labelled();
    CHECK_RETAINED(reads == 2 && result_drops == 1 && !owned);
    return 0;
}
