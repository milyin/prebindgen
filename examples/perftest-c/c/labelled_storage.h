#include "retire_labelled.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* Reads establish ownership. Always evaluate them and stop before using a failed output. */
#define CHECK_LABELLED(condition) do { \
    if (!(condition)) { \
        fprintf(stderr, "%s:%d: %s failed\n", __FILE__, __LINE__, #condition); \
        abort(); \
    } \
} while (0)

static labelled_string *new_label(const char *text) {
    return text ? labelled_string_new((labelled_buffer){(const uint8_t *)text, strlen(text)}) : NULL;
}

static void check_labelled_row(const labelled_payload *row, int32_t seq, const char *text) {
    CHECK_LABELLED(row->id == 8 && row->seq == seq && row->value == 2.5 && row->flag == 1);
    if (text) {
        CHECK_LABELLED(row->label && labelled_string_len(row->label) == strlen(text));
    } else {
        CHECK_LABELLED(row->label == NULL);
    }
}

static void check_labelled_storage(const char *text) {
    labelled_storage *storage = labelled_storage_new();
    labelled_payload slot = {99, 9, -1.5, 0, new_label("old")};
    const labelled_string *old = slot.label;
    CHECK_LABELLED(!labelled_storage_get_into_init(storage, &slot));
    CHECK_LABELLED(slot.id == 99 && slot.seq == 9 && slot.value == -1.5 && slot.flag == 0);
    CHECK_LABELLED(slot.label == old && labelled_string_len(slot.label) == 3);

    /* Compare only bytes until a successful write establishes a live record. */
    labelled_payload vacant;
    memset(&vacant, 0xa5, sizeof(vacant));
    unsigned char before[sizeof(vacant)];
    memcpy(before, &vacant, sizeof(before));
    CHECK_LABELLED(!labelled_storage_get_into_uninit(storage, &vacant));
    CHECK_LABELLED(memcmp(before, &vacant, sizeof(before)) == 0);

    labelled_payload caller = {8, 41, 2.5, 1, new_label(text)};
    const labelled_string *original = caller.label;
    labelled_storage_put_by_read(storage, &caller);
    CHECK_LABELLED(caller.label == original);
    check_labelled_row(&caller, 41, text);
    CHECK_LABELLED(labelled_storage_get_into_init(storage, &slot));
    check_labelled_row(&slot, 41, text);
    CHECK_LABELLED(!text || slot.label != original);

    /* Force a different stored row so a skipped update cannot pass. */
    labelled_payload other = {7, 3, 0.5, 0, NULL};
    labelled_storage_put_by_take(storage, &other);
    CHECK_LABELLED(labelled_storage_get_into_init(storage, &slot));
    CHECK_LABELLED(slot.id == 7 && slot.seq == 3 && slot.value == 0.5 && slot.flag == 0 && !slot.label);

    labelled_storage_put_by_read_and_update(storage, &caller);
    CHECK_LABELLED(caller.label == original);
    check_labelled_row(&caller, 42, text);
    labelled_drop_payload(&caller);
    CHECK_LABELLED(labelled_storage_get_into_init(storage, &slot));
    check_labelled_row(&slot, 41, text);

    /* Both the poisoned bytes and fresh stack storage must be write-only. */
    CHECK_LABELLED(labelled_storage_get_into_uninit(storage, &vacant));
    check_labelled_row(&vacant, 41, text);
    CHECK_LABELLED(!text || vacant.label != slot.label);
    retire_labelled_row(&vacant);
    CHECK_LABELLED(labelled_storage_get_into_uninit(storage, &vacant));
    labelled_payload fresh;
    CHECK_LABELLED(labelled_storage_get_into_uninit(storage, &fresh));
    CHECK_LABELLED(!text || (fresh.label != vacant.label && fresh.label != slot.label));
    labelled_drop_storage(storage);

    check_labelled_row(&slot, 41, text);
    labelled_drop_payload(&slot);
    check_labelled_row(&vacant, 41, text);
    retire_labelled_row(&vacant);
    check_labelled_row(&fresh, 41, text);
    retire_labelled_row(&fresh);
}

/* Reuse the same bytes across changes in ownership, including an empty box. */
static void check_vacant_reuse(void) {
    labelled_storage *storage = labelled_storage_new();
    labelled_payload slot;
    const char *labels[] = {NULL, "", "hello, payload", NULL, "again", ""};
    for (size_t i = 0; i < sizeof(labels) / sizeof(labels[0]); ++i) {
        labelled_payload input = {8, (int32_t)i, 2.5, 1, new_label(labels[i])};
        labelled_storage_put_by_take(storage, &input);
        CHECK_LABELLED(labelled_storage_get_into_uninit(storage, &slot));
        check_labelled_row(&slot, (int32_t)i, labels[i]);
        retire_labelled_row(&slot);
    }
    labelled_drop_storage(storage);
}

#undef CHECK_LABELLED
