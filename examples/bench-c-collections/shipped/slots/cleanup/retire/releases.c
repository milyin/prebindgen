/* Count the actual helper's calls and frees, including the empty box. */
#include "retire_labelled.h"
#include <stdlib.h>
#include <string.h>

extern void start(void);
extern void stop(uint64_t *out);
extern void __real_labelled_drop_payload(labelled_payload *);
static unsigned drops;

void __wrap_labelled_drop_payload(labelled_payload *p) {
    ++drops;
    __real_labelled_drop_payload(p);
}

static void check_empty(const labelled_payload *p) {
    if (p->id || p->seq || p->value || p->flag || p->label) abort();
}

int main(void) {
    const char *labels[] = {NULL, "", "hello, payload"};
    labelled_payload p;
    for (unsigned i = 0; i < 3; ++i) {
        labelled_storage *s = labelled_storage_new();
        labelled_string *label = i ? labelled_string_new((labelled_buffer){
            (const uint8_t *)labels[i], strlen(labels[i])}) : NULL;
        labelled_payload input = {55, 5, 2.5, 1, label};
        labelled_storage_put_by_take(s, &input);
        check_empty(&input);
        if (!labelled_storage_get_into_uninit(s, &p)) abort();
        labelled_drop_storage(s);
        if (p.id != 55 || !!p.label != !!i) abort();
        uint64_t counts[4];
        drops = 0;
        start();
        retire_labelled_row(&p);
        stop(counts);
        if (drops != !!i || counts[0] || counts[1] || counts[2] || counts[3] != i) abort();
    }
    labelled_payload plain = {55, 5, 2.5, 1, NULL};
    labelled_drop_payload(&plain);
    check_empty(&plain);
}
