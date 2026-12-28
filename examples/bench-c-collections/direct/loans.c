#include "bindings.h"
#include <assert.h>
#include <stddef.h>
#include <string.h>

_Static_assert(sizeof(bench_payload) == 40, "size");
_Static_assert(_Alignof(bench_payload) == 8, "alignment");
_Static_assert(sizeof(bench_payload[2]) == 80, "stride");
_Static_assert(offsetof(bench_payload, id) == 0, "id");
_Static_assert(offsetof(bench_payload, seq) == 8, "seq");
_Static_assert(offsetof(bench_payload, value) == 16, "value");
_Static_assert(offsetof(bench_payload, flag) == 24, "flag");
_Static_assert(offsetof(bench_payload, label) == 32, "label");

int main(void) {
    const uint8_t first[] = "first", last[] = "last";
    bench_buffer a = {first, sizeof first - 1}, b = {last, sizeof last - 1};
    bench_payload rows[] = {
        {7, -3, 0.25, 1, bench_string_new(a)},
        {8, -4, 1.25, 0, NULL},
        {9, -5, 2.25, 1, bench_string_new(b)},
    };
    bench_storage *s = bench_storage_new();
    bench_payload_slice_view view = {rows, 3};
    bench_label *left = rows[0].label, *right = rows[2].label;
    assert(left && right && left != right);
    for (int repeat = 0; repeat < 3; ++repeat) {
        for (size_t i = 0; i < view.len; ++i) {
            assert(rows[i].flag <= 1);
            assert(bench_payload_at(view, i) == &rows[i]);
        }
        bench_storage_put_slice(s, view);
        assert(rows[0].label == left && !rows[1].label && rows[2].label == right);
        assert(bench_string_matches(left, a) && bench_string_matches(right, b));
    }
    for (size_t i = 0; i < view.len; ++i) {
        bench_drop_payload(&rows[i]);
        assert(!rows[i].label);
    }
    memset(rows, 0, sizeof rows);
    bench_storage_get_vec_ret_w2_rows out;
    assert(bench_storage_get_vec(s, &out) && out.len == 3);
    bench_storage_put_slice(s, (bench_payload_slice_view){NULL, 0});
    bench_storage_get_vec_ret_w2_rows empty;
    assert(!bench_storage_get_vec(s, &empty));
    bench_drop_storage(s);
    for (int i = 0; i < 3; ++i) {
        bench_storage_get_vec_ret_w2_row p = out.data[i];
        assert(p.v0 == 7 + i && p.v1 == -3 - i && p.v2 == i + 0.25);
        assert(p.v3 == (i != 1) && (p.v4 != NULL) == (i != 1));
        if (p.v4) {
            assert(bench_string_matches(p.v4, i == 0 ? a : b));
            bench_drop_label(p.v4);
        }
    }
    bench_storage_get_vec_ret_w2_rows_free(out);
}
