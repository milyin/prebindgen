#include "owned_storage.h"

int main(void) {
    check_owned_storage();
    labelled_storage *s = labelled_storage_new();
    labelled_payload rows[16], first;
    labelled_batch batch, empty;
    for (int i = 0; i < 16; ++i) rows[i] = owned_row(i);
    for (int pass = 0; pass < 2; ++pass)
        labelled_storage_put_slice(s, (labelled_payload_slice_view){rows, 16});
    for (int i = 0; i < 16; ++i) labelled_drop_payload(&rows[i]);

    require_owned(labelled_storage_get_vec(s, &batch));
    labelled_storage_put_slice(s, (labelled_payload_slice_view){NULL, 0});
    require_owned(!labelled_storage_get(s, &first));
    require_owned(!labelled_storage_get_vec(s, &empty));
    labelled_drop_storage(s);

    require_owned(labelled_batch_len(&batch) == 16);
    for (int i = 0; i < 16; ++i) check_owned_row(labelled_batch_get(&batch, i), i);
    labelled_drop_batch(&batch);
    return 0;
}
