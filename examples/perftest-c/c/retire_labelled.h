#ifndef PERFTEST_RETIRE_LABELLED_H
#define PERFTEST_RETIRE_LABELLED_H

#include "labelled.h"

/* After the last use of a successful vacant read, discard the slot.
 * Only label owns anything (see null_label_has_no_other_owner in owned.rs).
 * With NULL the scalar fields stay stale. Reinitialize before any further use. */
static inline void retire_labelled_row(labelled_payload *row) {
    if (row->label) labelled_drop_payload(row);
}

#endif
