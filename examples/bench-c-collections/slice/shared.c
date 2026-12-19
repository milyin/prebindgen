// Additional untimed checks for the projected ABI, including aliased loans.
#include "bindings.h"
#include <assert.h>
#include <string.h>

static void check(size_t n) {
    const uint8_t bytes[] = "shared label";
    bench_buffer text = {bytes, sizeof bytes - 1};
    bench_label *owner = bench_string_new(text);
    bench_storage *storage = bench_storage_new();
    bench_storage_put_slice_p1_w2_row input[26];
    for (size_t i = 0; i < n; ++i) {
        input[i] = (bench_storage_put_slice_p1_w2_row){
            (int64_t)i, -(int32_t)i, i + 0.5, i % 2, i % 3 ? owner : NULL};
    }
    for (int repeat = 0; repeat < 3; ++repeat) {
        bench_storage_put_slice(storage, (bench_storage_put_slice_p1_w2_rows){input, n});
        assert(bench_string_matches(owner, text));
        for (size_t i = 0; i < n; ++i)
            assert(input[i].v4 == (i % 3 ? owner : NULL));
    }
    bench_drop_label(owner);
    memset(input, 0, sizeof input);
    bench_storage_get_vec_ret_w2_rows out;
    assert(bench_storage_get_vec(storage, &out) == 1 && out.len == n);
    for (size_t i = 0; i < n; ++i) {
        bench_storage_get_vec_ret_w2_row row = out.data[i];
        assert(row.v0 == (int64_t)i && row.v1 == -(int32_t)i);
        assert(row.v2 == i + 0.5 && row.v3 == i % 2);
        assert((row.v4 != NULL) == (i % 3 != 0));
        if (row.v4) {
            assert(bench_string_matches(row.v4, text));
            bench_drop_label(row.v4);
        }
    }
    bench_storage_get_vec_ret_w2_rows_free(out);
    bench_storage_put_slice(storage, (bench_storage_put_slice_p1_w2_rows){NULL, 0});
    assert(bench_storage_get_vec(storage, &out) == 0);
    bench_drop_storage(storage);
}

int main(void) {
    check(24);
    check(25);
    check(26);
}
