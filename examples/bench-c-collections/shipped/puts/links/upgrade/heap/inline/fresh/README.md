# Reserving a vector and pushing each cloned row

C callers can keep their 16 rows after replacing
`storage_put_slice(s, batch, n)` with
`labelled_storage_put_slice(s, (labelled_payload_slice_view){batch, n})`.
The [upgrade review](https://github.com/milyin/prebindgen/issues/1043#issuecomment-8162418427)
measured about 48 ns before and 53 ns after without labels. We tested
whether spelling out the copy would remove a redundant loop check.

**Keep `payloads.to_vec()`.** The duplicate end check goes away, but
`push` checks capacity on every row. On both ordinary links, replacing
16 unlabelled rows with another 16 takes 575 instructions inside the Rust
writer on develop and 589 with the [disposable loop](build_fresh.py).
Each call counts as one instruction and excludes its callee. This fails
the [first condition](https://github.com/milyin/prebindgen/issues/1238)
for timing the change. These counts cannot establish a speed change.

## What changed in the loop

The [builder](build_fresh.py) replaces just the assignment in
[the original writer](https://github.com/milyin/prebindgen/blob/a8c2a099cbc17bd773529deb0e41b798a22a2c54/examples/perftest-flat/src/labelled_storage.rs#L51-L54)
in a temporary Git tree. Both versions take the same loan and replace
storage only after cloning finishes.

```rust
let mut next = Vec::with_capacity(payloads.len());
for payload in payloads {
    next.push(payload.clone());
}
*s = next;
```

[Counts from instruction bytes](counts.md) cover the successful path.
Offsets below are relative to the Rust writer. Each 315-byte C entry
still calls it indirectly at +0x18. The empty loan handling and panic
boundary remain in the entry. Addresses are hexadecimal. Clone and
cleanup targets are the backward branches' destinations without labels.

| Source bytes | Listing | Entry | Writer (bytes) | Clone target | Cleanup target |
|---:|---|---|---|---|---|
| 106 | [Develop](results/106-develop.txt) | 74770 | 8a730 (604) | 8a7a0 | 8a8d0 |
| 106 | [Fresh](results/106-fresh.txt) | 747b0 | 8ce00 (674) | 8ce70 | 8cfc0 |
| 119 | [Develop](results/119-develop.txt) | 747c0 | 8a780 (604) | 8a7f0 | 8a920 |
| 119 | [Fresh](results/119-fresh.txt) | 74800 | 8ce50 (674) | 8cec0 | 8d010 |

* **Develop** enters at +0xaf. It compares the byte offset with the
  limit there and at +0xa6 after each row. Both tests exit at +0x149.
  For 16 rows the initial jump and the last exit give 16 visits to
  each test. The null path spills and reloads the ID, sequence and
  flag. The [106](../results/106/legacy.txt) and
  [119](../results/119/legacy.txt) byte 0.5.1 controls have the same
  null loop, so the double check alone cannot explain the upgrade loss.
* **Fresh** enters at +0xb6. A null label branches to +0x130. At +0x132
  the length is compared with capacity on the stack. The branch at
  +0x137 skips `grow_one` at +0x142 on every push. The sole end test
  at +0xad compares the advanced pointer with the reloaded end. ID and
  sequence stay in registers. Value and flag spill and reload. Loading
  capacity, the destination pointer and the end pointer and saving
  length bring stack accesses from six to eight despite a smaller
  frame reservation (120 to 88 bytes).
* **Per unlabelled row** there are still three conditional branches.
  The clone goes from 26 to 27 instructions. Dropping each old null
  row still takes six. Other writer work shrinks from 63 to 61
  instructions. The totals are `63 + 16 × (26 + 6)` and
  `61 + 16 × (27 + 6)`, including return.
* **Text** takes a different branch. The clone falls from 43 to 41
  instructions inside the writer. Both allocate a box, clone the
  string (+0x110 or +0x105), then store the row. The candidate tests
  capacity at +0x122. Both free the previous buffers and boxes, then
  the previous array (+0x1e1 or +0x201) before installing the new
  owner. Unwind paths drop the initialized prefix. The new one also
  has cleanup for a cloned row waiting to be pushed. No label copying
  or allocation cost inside callees is included in the counts.

## Limits and checks

The [unchanged timing comparison](../README.md#results) stands. At
106 bytes the unlabelled control lost 7.42% and 7.05% against 0.5.1.
The heap caller lost 28 of 32 rounds and exceeded repeat noise once.
At 119 bytes both gained. Text remains unresolved. The new links move
code as well as changing the loop. The trial stopped before timing or
a new JVM campaign. The earlier [ID 7](../reads.md),
[ID 55](../singles/README.md) and [JNI](../jni/README.md) timings
concern the discarded inline hint. No hint or shared change ships here.

[Build and check records](results/links.json) include hashes for each
library, generated labelled API, client and listing. The same optimized
C clients and separate ASan/UBSan clients with leak detection ran
against each release Rust library. Each driver reporting a loaded
library had to resolve to the intended file. The [heap client](../../heap.c)
reuses the input, frees it before reading two independent ordered
snapshots, replaces and clears storage and checks saved rows after
destruction. [Additional checks](../../../collect.py) cover mixed
labels and empty loans. Both read policies, take and the ID-only and
weighted subscribers ran in verification mode.

The heap and control counters each report allocations, reallocations,
requested bytes and frees per replacement over 1,000 calls after
warmup. Empty, unlabelled and text writes used 0, 1 and 33 allocations
with matching frees and zero reallocations. The vector requested 640
bytes. Text brought the total to 1,248 bytes on the heap caller and
1,232 on the control.

## Replay

Run here with Python 3, Git, GNU objdump and the archived inputs.
[Replay](audit_fresh.py) reconstructs the Rust writers from the encoded
bytes, decodes them at address zero and follows the listed blocks.
Branches, stack reads and writes refer to one null clone. Cleanup is
per old unlabelled row. Fixed covers setup, transition and return for
nonempty input and nonempty previous storage.

```sh
set -eo pipefail
python3 -B audit_fresh.py | diff -u counts.md -
python3 -B ../audit_inline.py | diff -u ../tables.md -
python3 -B ../reads.py | diff -u ../reads.md -
python3 -B ../singles/replay_singles.py | diff -u ../singles/tables.md -
bash ../jni/tables.sh | diff -u ../jni/tables.md -
```

For a fresh build follow the [cache instructions](../../../README.md#reproduce)
through the fetch step. Use an empty 86-byte absolute `ROOT`, a 92-byte
cache name, upstream Rust and Cargo 1.93.1 on x86-64 Linux, LLD 21.1.8,
GCC 15.2 and binutils 2.46. Return here. The [builder](../builds.py)
uses fresh archives successively at the same name within each pair
and the adjusted develop lock. It runs Cargo with `--release --locked
--offline --config profile.release.build-override.opt-level=3`.
The [recorder](record.py) checks the linked libraries and runs the
clients. The saved develop writers match the earlier instruction bytes
at both lengths. In each C entry only the displacement of the cold
panic message at +0xd2 changed. Check addresses on rebuild.

```sh
set -eo pipefail
export ROOT CARGO_HOME="$ROOT/cache" CARGO_BUILD_JOBS=4
python3 -B build_fresh.py "$ROOT/run"
python3 -B record.py "$ROOT/run"
python3 -B audit_fresh.py "$ROOT/run/results"
```

As a separate check, [GDB 17.1](steps.gdb) stepped through the second
warmup write on the heap counter client, stepping over calls. The
[observations](steps.txt) reproduce 575 and 589 instructions for null
(label 0) and give 1,023 and 989 for text (label 1). The capacity checks
are at +0x132 for null and +0x122 for text **only on fresh**. On develop
+0x132 is the jump back after the string clone. The growth call at
+0x142 on fresh is never reached. To repeat with Python-enabled GDB
on these instruction layouts, use the same shell after recording.

```sh
{
    for n in 106 119; do
        for side in develop fresh; do
            for label in 0 1; do
                echo "$n $side $label"
                gdb -nx -iex 'set auto-load off' -batch -x steps.gdb --args \
                    "$ROOT/run/$n/heap/public/$side/count" 3 16 "$label" 0 | tail -7
            done
        done
    done
} | diff -u steps.txt -
```
