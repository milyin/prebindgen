#include "labelled.h"
#include <stdlib.h>

/* Keep both the calls and their checks active in release clients. */
static void require_owned(int condition) {
    if (!condition) abort();
}

static labelled_payload owned_row(int i) {
    const uint8_t bytes[] = {0xc3, 0xa9, 0, 'z'};
    labelled_string *label = i % 3 == 2 ? NULL :
        labelled_string_new((labelled_buffer){bytes, i % 3 == 0 ? sizeof bytes : 0});
    return (labelled_payload){7 + i, -3 - i, i + 0.25, i % 2, label};
}

static void check_owned_row(const labelled_payload *p, int i) {
    require_owned(p->id == 7 + i && p->seq == -3 - i);
    require_owned(p->value == i + 0.25 && p->flag == i % 2);
    require_owned((p->label == NULL) == (i % 3 == 2));
    if (p->label) require_owned(labelled_string_len(p->label) == (i % 3 == 0 ? 4 : 0));
}

static void check_owned_storage(void) {
    labelled_storage *s = labelled_storage_new();
    labelled_payload single;
    labelled_batch first, second;
    require_owned(!labelled_storage_get(s, &single));
    require_owned(!labelled_storage_get_vec(s, &first));

    labelled_payload input[16];
    for (int i = 0; i < 16; ++i) input[i] = owned_row(i);
    labelled_storage_put_slice(s, (labelled_payload_slice_view){input, 16});
    for (int i = 0; i < 16; ++i) labelled_drop_payload(&input[i]);

    require_owned(labelled_storage_get(s, &single));
    require_owned(labelled_storage_get_vec(s, &first));
    require_owned(labelled_storage_get_vec(s, &second));

    /* Transfer the single result back, replacing all 16 stored rows. */
    labelled_storage_put_by_take(s, &single);
    require_owned(single.label == NULL);
    labelled_drop_payload(&single);
    labelled_batch one;
    require_owned(labelled_storage_get_vec(s, &one));
    require_owned(labelled_batch_len(&one) == 1);
    labelled_payload replacement = owned_row(1);
    labelled_storage_put_by_take(s, &replacement);
    require_owned(replacement.label == NULL);
    require_owned(labelled_storage_get(s, &single));
    labelled_drop_storage(s);

    labelled_payload_slice_view a = labelled_batch_view(&first);
    labelled_payload_slice_view b = labelled_batch_view(&second);
    require_owned(a.len == 16 && b.len == 16 && a.data != b.data);
    for (int i = 0; i < 16; ++i) {
        require_owned(labelled_batch_get(&first, i) == &a.data[i]);
        check_owned_row(&a.data[i], i);
        if (a.data[i].label) require_owned(a.data[i].label != b.data[i].label);
    }
    const labelled_payload *only = labelled_batch_get(&one, 0);
    require_owned(only->label != a.data[0].label && only->label != b.data[0].label);
    labelled_drop_batch(&first);
    check_owned_row(only, 0);
    labelled_drop_batch(&one);
    check_owned_row(&single, 1);
    labelled_drop_payload(&single);
    for (int i = 0; i < 16; ++i) check_owned_row(&b.data[i], i);
    labelled_drop_batch(&second);
}
