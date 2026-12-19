# C storage getter costs

[Issue 1000](https://github.com/milyin/prebindgen/issues/1000) · 19 December 2026

**Parity is unresolved.** An unlabelled single and both empty reads no
longer show a repeatable slowdown. Returning 16 rows saves one 640-byte
allocation against both earlier builds. The candidate still takes 101.5%
longer than 0.5.1 for those unlabelled rows and 42.1% longer with labels.
A labelled single takes 43.0% longer. Every present label still costs one
extra allocation, including on take.

## Matched release calls

- 0.5.1 at `5e149f869710dfb71162c5af854c20e3ccb44cef`
- develop at `af5fbe3ef23b89b59de469b3a6410d29d51dcdd1`. Its changes since
  the assessed `e0d342f846cb7814e6458b7a61a8062fff2722d8` add benchmark evidence.
- Candidate at `062fbf94bbea36005d8ceb4dba08bc4e9ce4252c`. Subsequent
  commits record tests, generated snapshots and evidence.

The [same driver](../storage/driver.c) seeds storage and consumes the
returned IDs, frees each present label and releases the block through
the library. A zero-row get returns None. The two empty cases are identical.
Calls include the required source clone. The measured payload includes an
optional boxed label, unlike the four-field stock example.

Median wall ns per call. Each change column gives the paired median %
and p90 same-build noise %. A star means the magnitude exceeded that
threshold and at least 16 of 18 rounds agreed on direction.

| Operation | Label | 0.5.1 | Develop | Candidate | vs 0.5.1 | vs develop |
|---|---|---:|---:|---:|---:|---:|
| `control` | — | 1.98 | 1.97 | 1.99 | +0.3 / 2.1 | +0.3 / 2.2 |
| `put_by_take 1` | absent | 22.52 | 20.93 | 17.09 | -23.4 / 10.7\* | -18.0 / 6.9\* |
| `put_by_take 1` | present | 54.68 | 56.27 | 51.13 | -7.1 / 4.6\* | -9.3 / 2.9\* |
| `get 1` | absent | 10.79 | 12.74 | 9.86 | -2.9 / 18.5 | -22.4 / 4.0\* |
| `get 1` | present | 30.57 | 45.22 | 43.02 | +43.0 / 7.3\* | -5.1 / 6.5 |
| `put_slice 0` | absent | 9.21 | 12.78 | 10.86 | +18.6 / 3.5\* | -15.0 / 4.8\* |
| `put_slice 0` | present | 9.23 | 12.78 | 10.85 | +17.8 / 4.2\* | -15.0 / 2.6\* |
| `put_slice 16` | absent | 46.87 | 202.02 | 196.07 | +301.4 / 15.1\* | -2.0 / 19.6 |
| `put_slice 16` | present | 473.26 | 1051.08 | 1034.76 | +118.4 / 7.5\* | -1.5 / 8.6 |
| `get_vec 0` | absent | 4.48 | 5.48 | 3.97 | -11.7 / 14.6 | -27.4 / 6.6\* |
| `get_vec 0` | present | 4.48 | 5.48 | 3.97 | -11.9 / 3.3\* | -28.4 / 4.3\* |
| `get_vec 16` | absent | 78.18 | 212.57 | 158.42 | +101.5 / 7.6\* | -22.8 / 19.4\* |
| `get_vec 16` | present | 528.34 | 837.56 | 747.11 | +42.1 / 3.9\* | -10.6 / 6.1\* |

The same run reproduced the earlier losses on develop against 0.5.1.
Paired medians were +25.7% and +48.8% on single gets, +150.3% and +58.6%
on vectors. Both take timings stayed within noise on develop. No candidate
case regressed repeatably against develop. The 5.1% labelled single gain
fell within 6.5% noise. Empty reads improved against develop in every
pair. Sub-nanosecond differences against legacy are sensitive to placement.

Separate steady-state allocations / requested bytes per call follow.
Both count processes agreed, with zero reallocations and balanced frees.

| Operation | Label | 0.5.1 | Develop | Candidate |
|---|---|---:|---:|---:|
| Scalar and all empty operations | either | 0 / 0 | 0 / 0 | 0 / 0 |
| Take | absent | 1 / 40 | 1 / 40 | 1 / 40 |
| Take | present | 3 / 77 | 4 / 101 | 4 / 101 |
| Get | absent | 0 / 0 | 0 / 0 | 0 / 0 |
| Get | present | 2 / 37 | 3 / 61 | 3 / 61 |
| Get 16 | absent | 2 / 1280 | 2 / 1280 | 1 / 640 |
| Get 16 | present | 34 / 1872 | 50 / 2256 | 49 / 1616 |
| Put slice 16 | absent | 1 / 640 | 2 / 1280 | 2 / 1280 |
| Put slice 16 | present | 33 / 1232 | 66 / 2464 | 66 / 2464 |

## Where the costs arise

On develop the exported getter calls a separate monomorphization of
`prebindgen_runtime::boundary`, passes temporary output storage and reads
the result back before writing C's out parameters. Inlining the boundary
keeps panic handling and lets the compiler eliminate this call and staging.
Compare `objdump -dC --disassemble=bench_storage_get` and
`nm -C` on both develop-style libraries. This shared annotation also
affects take, control and other runtime users. It can change code size and
placement. GNU size reported 318,287 versus 315,979 text bytes for these
two libraries. This comparison does not establish a JNI performance result.

The vector path previously allocated final typed rows alongside the
source Vec. For owned, infallibly converted groups the C adapter now opts
into mapping and collecting. The standard library can reuse compatible
storage. Every source projection still runs. A transparent guard around
each converted row owns completed fields until commit. On panic, Rust
drops the converted prefix, current temporaries and remaining source
elements. The boxed slice has the exact length and alignment required by
the existing typed freer, including when the source has spare capacity.
Reuse is an optimization, sensitive to compiler, layout and capacity.
Fallible conversions, borrowed sequences and callback delivery retain
their ordinary loops. The C header and slice input recipes are unchanged.

[Diagnostic stages](phases.rs) link the same release flat crate and
separate the source calls from projection and handle creation. Medians in
ns per single or batch across 16 samples of 131,072 calls each follow.
The probe stages 64 calls at a time in preallocated scratch vectors.
Flatten moves cloned batches into scratch and frees their blocks.
Transfer writes the four scalars and nullable handle. Release drops
present handles. The single flatten column measures loop overhead.
These times include extra scratch writes, timer and loop costs. Do not
sum them or subtract them from the interleaved C measurements.

| Rows | Label | Clone | Flatten | Unpack | Transfer | Release |
|---:|---|---:|---:|---:|---:|---:|
| 1 | absent | 11.78 | 0.41 | 10.02 | 3.09 | 0.69 |
| 1 | present | 27.14 | 0.41 | 12.65 | 8.93 | 13.07 |
| 16 | absent | 49.59 | 21.57 | 150.84 | 49.47 | 5.78 |
| 16 | present | 311.63 | 20.00 | 200.02 | 153.60 | 207.82 |

[Separate stage counts](results/phases-count.csv) show the required
clone costs 37 bytes per label (13 bytes and a 24-byte box), plus a
640-byte source block for a batch. [The fixture](../storage/develop-flat.rs)
consumes every payload through `unpack`, including rows without labels.
It explicitly moves the String out and frees its box. The adapter receives
an owned String, so each opaque handle requires a fresh 24-byte box.
The 16 labels cost 384 bytes of new handles. Reusing the source block saves
640 bytes, leaving 15 more allocations but 256 fewer bytes than legacy.
The stock typed free only releases the block. Each handle needs its own
release, freeing both string bytes and box.

[The independent C check](ownership.c) also splits labelled take. Making
the label costs two allocations / 37 bytes on both ABIs. On empty storage
legacy then allocates just the 40-byte row. Develop and candidate free the
input handle, allocate the row and box the moved String again in `take`.
No additional string bytes are cloned. This explains the extra allocation
even when latency is within noise or faster.

Eliminating that round trip requires preserving `Option<Box<String>>`
through the source conversion and transferring the box itself
([wrapper support](https://github.com/milyin/prebindgen/issues/926)).
Removing the compulsory per-row helper call needs an equivalent field
mapping or a verified compatible representation
([visible records](https://github.com/milyin/prebindgen/issues/937)).
The pinned type alias and consuming helper provide neither guarantee.
Skipping an arbitrary user function or casting a source record to the wire
type would be unsound. A direct representation would need its own matched
measurement before claiming parity. Slice reconstruction remains separate.

## Evidence and reproduction

[Provenance](results/provenance.json) records the release generator and
library profiles (optimization 3), compilers, hashes, Ryzen 7 5800H host
under WSL2 and CPU 6. [Raw timings](results/samples.csv) contain 1,404
fresh processes. Each shuffled round cycles through a permutation of the
three builds followed by its reverse. Every order occurs three times.
The [summary](results/summary.json) retains quartiles, direction counts and
noise for all 39 comparisons. Each round pairs the two-run mean on each
side. Noise pools the absolute second-to-first percentage changes for
each binary in the pair. [Counts](results/counts.csv) contain 78 separate
observations of 1,000 calls after 100 warmups. The [base](results/base/)
and [candidate](results/candidate/) directories retain the two preliminary
16-round runs against legacy. Their runner calls the second side develop.
The table uses only the subsequent three-way run. [Stage timings](results/phases-time.csv)
use the time column only, and the counting build uses just the count columns.

Both the pinned driver and the additional ownership client passed Valgrind
on all three builds. The latter holds a single and two independent vectors
past input and storage destruction, checks every field and label for
0, 1 and 16 rows including alternating presence, and counts each owner's
frees and one free per returned block separately. The stock C smoke test
injects a projection panic on row two and checks an untouched sentinel
and exact drop counts. Rust output-owner tests cover nested, paired and
partially converted results.

Use a full Git checkout with the measured commits, cached Cargo dependencies,
GNU C, Python, Valgrind and an allowed CPU. The scheduler comes from the
[reviewed comparison](https://github.com/milyin/prebindgen/blob/92058ed1cf960dbd0dcadb1bbdce8b241f361c8f/examples/bench-c-collections/slice/compare.py)
with only its candidate pin replaced. Fetch that object if missing.
The [script](reproduce.sh) exports the pinned fixture read-only and runs
its `--develop` option on each revision. The pinned lock predates the
renamed example helper. In disposable exports only, the Cargo shim omits
that unused dependency from perftest-c and refreshes the lock offline.
The scheduler checks both adjusted hashes. This keeps the original
generator, runtime, flat operations and C caller on each revision.

```sh
git cat-file -e 92058ed1cf960dbd0dcadb1bbdce8b241f361c8f^{commit} ||
    git fetch origin refs/pull/1010/head
get=examples/bench-c-collections/get
python3 -B "$get/verify.py"
bash "$get/reproduce.sh" "$(mktemp -d)" 6
```
