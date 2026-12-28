#include "labelled_storage.h"
#include "owned_storage.h"

int main(void) {
    check_labelled_storage("update");
    check_labelled_storage("");
    check_labelled_storage(NULL);
    check_vacant_reuse();
    check_owned_storage();
    return 0;
}
