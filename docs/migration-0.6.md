# Migrating C and JNI build scripts from 0.5.1 to 0.6.0

Keep the source capture. Change the declarations in each binding crate, then
rebuild the native library and its callers together. These examples preserve a
C ID round trip and Kotlin reads from empty and populated storage.
Use the same checkout for all prebindgen crates. The 0.6.0 development snapshot
still has 0.5.1 package versions.

## Keep capture and target dependencies separate

In [example-flat](../examples/example-flat/Cargo.toml) and
[perftest-flat](../examples/perftest-flat/Cargo.toml), keep `prebindgen` as a
build and regular dependency and `prebindgen-proc-macro` as a regular dependency.
Call `prebindgen::init_prebindgen_out_dir()` in [build.rs](../examples/example-flat/build.rs).
Keep `#[prebindgen]` on exported items and expose
`pub const PREBINDGEN_OUT_DIR: &str = prebindgen_out_dir!();`
as in [the source crate](../examples/example-flat/src/lib.rs).

In each binding crate, keep the source crate in **both** dependency sections.
The build script reads the host build's capture via `.source(...)`. The generated
Rust calls the target build. Keep their API features aligned.

| Binding crate | `[build-dependencies]` | `[dependencies]` for the cdylib |
| --- | --- | --- |
| [C before](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/example-cbindgen/Cargo.toml) → [now](../examples/example-cbindgen/Cargo.toml) | example-flat, prebindgen, prebindgen-c, syn | example-flat, prebindgen-runtime, konst |
| [JNI before](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-kotlin/Cargo.toml) → [now](../examples/perftest-kotlin/Cargo.toml) | perftest-flat, prebindgen-jni | perftest-flat, prebindgen-runtime, prebindgen-jni-runtime, konst |

The C example uses `prebindgen::TargetTriple` to match the source's `target_arch`
when selecting the target-specific `InsideFoo` exports.

Replace `prebindgen-c-runtime` with `prebindgen-runtime` for C. JNI adds
the same runtime alongside `prebindgen-jni-runtime`. The generated JNI code
no longer needs direct `jni` or `tracing` dependencies in this example.

Remove `prebindgen-registry`. Each adapter attaches declarations to the
captured Flat model, then resolves and compiles them in `build()`. Import `fun!` and
the expansion macros from the chosen adapter. Add `prebindgen-declarations`
as a build dependency for shared declarations such as `convert!` and `from!`
([example](../examples/perftest-c/build.rs)). Neither caller below needs it directly.

In both binding crates, include the generated Rust in [src/lib.rs](../examples/perftest-kotlin/src/lib.rs)
with `include!(concat!(env!("OUT_DIR"), "/bindings.rs"));`. Each crate has
its own Cargo output directory. The [committed copies](../examples/GENERATED.md)
are for review.

## C — read a Foo ID once

The [0.5.1 builder](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/example-cbindgen/build.rs#L73-L157)
used `source_module`, name manglers, `data_struct(pq!(Foo))` and
`function(pq!(foo_new))`. It published variant-specific Rust under `generated/`
and ran external cbindgen to produce [the header](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/example-cbindgen/include/example_flat_x86_64.h#L154-L156).
Use the [current builder](../examples/example-cbindgen/build.rs) to write both files directly.
Here is a minimal build script for [Foo](../examples/example-flat/src/lib.rs).

<!-- migration: foo-build -->
```rust
use prebindgen_c::{fun, Cbindgen};
use syn::parse_quote as pq;

fn main() {
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let api = Cbindgen::builder()
        .source(example_flat::PREBINDGEN_OUT_DIR)
        .prefix("example")
        .repr_c_struct("foo", pq!(Foo))
        .function(fun!(foo_new)).panic()
        .function(fun!(foo_get_id)).panic()
        .build().unwrap();
    api.write_rust(out.join("bindings.rs")).unwrap();
    api.write_header(out.join("bindings.h")).unwrap();
}
```

Replace `foo_get_id(foo_new(UINT64_MAX))` with the [smoke client's](../examples/example-cbindgen/c/smoke.c)
prefixed calls. Compile against this build's `bindings.h` and link `example_cbindgen`.

<!-- migration: foo-client -->
```c
#include "bindings.h"
#include <assert.h>

int main(void) {
    example_foo foo = example_foo_new(UINT64_MAX);
    assert(foo.id == UINT64_MAX);
    uint64_t id = example_foo_get_id(foo);
    assert(id == UINT64_MAX);
}
```

**Record layout.** The example now declares Rust `Foo` with `#[repr(C)]`.
Its scalar fields are visible in `example_foo`, and the getter takes a copy.
Regenerate the header for the same target and source features as the library.
For a source with a different layout, use `.data_struct("foo", pq!(Foo))`
to convert its fields. See the [ownership rules](../README.md#visible-c-records)
before moving records containing pointers or other owned fields.

`.panic()` selects abort on binding failure for the preceding non-`Result`
export. The [C contract](../examples/example-cbindgen/generated/bindings.h)
requires live, correctly typed pointers and valid tags and transfers. Validate
before calling. Invalid tags or aliased transfers that previously produced
recoverable errors can now cause undefined behavior.

## C — validate Calculator transfers and recover from errors

Before calling, check that each handle is live and that the operation is
a declared `example_operation` value. Give `example_calculator_apply`
exclusive access to the calculator. Use distinct owners for absorb and
merge, even though absorb only borrows its second argument. The wrappers
do not check for aliases. Keep output, ownership and error slots separate
from each other and from the inputs.

Read the consumed count even on failure. It counts owned inputs in argument
order. Never reuse or drop a consumed handle. In the
[smoke client](../examples/example-cbindgen/c/smoke.c),
`example_calculator_absorb` consumes the first calculator and returns 7.
The caller can still read 5 from the second calculator. A successful
`example_calculator_merge` takes both owners and returns a new one.
Release each remaining owner with `example_drop_calculator`.

Bad numeric text in a valid UTF-8 buffer makes `example_calculator_new_from_str`
return `NULL`. Division by zero makes `example_calculator_apply` return
false and leaves the output, value and history unchanged. You can keep
using that calculator. Initialize `char *error = NULL`, free each returned
message with `example_free_error(error)` and reset the slot to `NULL` before
reuse. Success leaves the error slot untouched.

Replace 0.5.1's separate history pointer and length with the rows returned by
`example_calculator_get_history(calc)`. The wrapper copies the values in
application order before returning. You can change or drop the calculator
before reading the snapshot. An empty history returns `len == 0` and
`data == NULL` without allocating. Read `history.data[i].v0` only for
`i < history.len`. Release the whole result once, including an empty one,
with `example_calculator_get_history_ret_w0_rows_free(history)`. Do not
free the data separately. The C caller sees only rows and a length, so
cross-target generation needs no Rust vector layout.

## C — transfer Shape and Note payloads

The [0.5.1 caller](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/example-cbindgen/c/smoke.c#L105-L135)
passed a shape by value and kept its own copy of the label. With the
[current example builder](../examples/example-cbindgen/build.rs),
`example_drawing_new(id, &shape)` transfers the payload into the drawing.
`example_drawing_get_shape(&drawing)` moves it back out. Both calls leave
the source shape tag at `-1`. The empty slot is safe to drop with
`example_drop_shape` or `example_drop_drawing`. Never copy a live owner
or reuse the emptied slot as input until you initialize it again.

The [smoke client](../examples/example-cbindgen/c/smoke.c) uses a fresh
shape for each consuming call. `example_shape_get_label(&shape)` returns
an owned `example_string *`, even for the empty fallback. Read the bytes
and length with `example_labelled_text` while the string is live, then
call `example_drop_string`. A label can contain embedded zero bytes.

For `example_shape_try_area(&shape, &area, &consumed, &error)`, check
`consumed` even on failure. A valid labeled shape counts as one transfer
and leaves `area` untouched. Release the returned message with
`example_free_error(error)`.

`example_note_value(&note)` consumes even a Silent or Flagged note. Drop
the empty slot with `example_drop_note`. Any nonzero byte in the converted
`note.payload.Flagged.v0` means true. Direct Rust boolean fields such as
`example_labelled.active` require 0 or 1.

## C — replace a live payload or initialize a vacant slot

The [0.5.1 storage client](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-c/c/perftest.c#L109-L134)
freed individual strings with `string_drop(p.label)`. With the generated
[labelled header](../examples/perftest-c/generated/labelled.h), release each
owned record with `labelled_drop_payload(&p)`. This releases its optional
boxed string too. Never copy a live owner by assignment or free its label
separately. Use a unique `labelled_string_new` handle or null, a flag of
0 or 1 and aligned, writable slots disjoint from storage and other live loans.

- Change `storage_put_by_read(s, &p)` to `labelled_storage_put_by_read(s, &p)`.
  Storage clones the record and the caller keeps the original label.
  `labelled_storage_put_by_read_and_update(s, &p)` requires exclusive access.
  It stores sequence 41 before advancing the caller to 42.
- Change `storage_get_into_init(s, &p)` to `labelled_storage_get_into_init(s, &p)`
  for a live record. Zero preserves the same label. Success releases the
  previous label and leaves an independent copy. Drop the live record once
  in either case.
- Change `storage_get_into_uninit(s, &p)` to `labelled_storage_get_into_uninit(s, &p)`
  for fresh storage or a slot vacated by a drop or move. It never reads or
  drops the previous contents. Passing a live owner here would leak it.
  Zero leaves the bytes untouched. Only inspect or drop the record on success.

For repeated vacant reads of this [five-field row](../examples/perftest-flat/src/labelled_storage.rs),
you can skip the drop when discarding a result with no label. For example,
to add ID 55 to a running sum, change the unconditional
`labelled_drop_payload(&p)` after a successful read to the pointer check below.

```c
labelled_payload p;
if (labelled_storage_get_into_uninit(s, &p)) {
    sum += p.id;
    if (p.label) labelled_drop_payload(&p);
}
```

The [client helper](../examples/perftest-c/c/retire_labelled.h) relies on
`label` being the only owner. Even an empty string has a non-null box.
Never test length to decide whether to drop. After the last use, a null
label leaves only stale scalars, so treat the slot as vacant and overwrite
it before reading again. Use the unconditional record drop if you need the
fields reset, or if the record acquires another owner. Keep using the live
getter for replacement.

The [C storage checks](../examples/perftest-c/c/labelled_storage.h) keep
the returned copies alive across `labelled_drop_storage(s)` and reuse a
vacated slot for text, empty strings and absent labels.

## C — retain callbacks for records with optional labels

For the [0.5.1 storage callbacks](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-c/include/perftest.h#L34-L75),
use the [labelled header](../examples/perftest-c/generated/labelled.h) and
[matching build declarations](../examples/perftest-c/build.rs). The
`#[repr(C)]` record now goes through `.repr_c_struct("payload", pq!(LabelledPayload))`
with `String` opaque. Regenerate for the library's target and features.
Use 0 or 1 for the flag and a unique `labelled_string_new` handle for each
present label. A null pointer means absence. An empty string has a
non-null handle and length zero.

- Seed with `labelled_storage_put_slice`. Storage clones the rows. Release
  each input with `labelled_drop_payload`, which also drops its label.
  A successful `labelled_storage_get` gives you another owned record to drop.
  Skip the output when the getter returns zero.
- Register once with `labelled_item_handler_new` and `labelled_batch_handler_new`.
  Move the old trailing context argument to the front of `run`. The item
  gets a `const labelled_payload *` per row. The batch gets one
  `labelled_payload_slice_view` per dispatch, even at length zero.
- Read `row->label` only inside `run`. Check for null before calling
  `labelled_string_len` for the UTF-8 byte count. Never keep, mutate or free
  the borrowed row, slice or label. Leave storage alive and unchanged through
  dispatch. The separate four-field batch example still owns its copied
  block and calls its generated row freer.
- Keep each context valid until its handler releases it. The
  [smoke client](../examples/perftest-c/c/retained_labelled.h) dispatches
  synchronously on one thread. Use thread-safe contexts if handlers can run
  concurrently. Release the handlers with `labelled_drop_item_handler` and
  `labelled_drop_batch_handler`, then release storage with `labelled_drop_storage`.

## C — transfer a labelled row and keep independent snapshots

With the same [generated API](../examples/perftest-c/generated/labelled.h),
replace `storage_get(s, &p)` with `labelled_storage_get(s, &p)` and
`payload_drop(&p)` with `labelled_drop_payload(&p)`. Pass vacant output
slots to `labelled_storage_get` and `labelled_storage_get_vec`, even when
you expect empty storage. Zero means absent, with no result to release.
If `p` already owns a row, use `labelled_storage_get_into_init(s, &p)`
to replace it only on success.

Replace `storage_put_by_take(s, &p)` with
`labelled_storage_put_by_take(s, &p)`. It replaces the stored rows and
moves the original box into storage. The caller's slot is empty and safe
to drop. Reinitialize it before using it as input again. A successful
single get can supply that input directly.

The old `storage_get_vec(s, &rows, &len)` required a loop over
`payload_drop(&rows[i])` followed by `perftest_free(rows)`. Now the
[bindings](../examples/perftest-c/build.rs) keep the cloned vector in
one inline `labelled_batch`. Regenerate with matching target and features,
including the external `std.vec` measurement for cross builds.

```c
labelled_batch batch;
if (labelled_storage_get_vec(s, &batch)) {
    labelled_payload_slice_view rows = labelled_batch_view(&batch);
    for (size_t i = 0; i < rows.len; ++i) {
        const labelled_payload *p = &rows.data[i];
        if (p->label) (void)labelled_string_len(p->label);
    }
    labelled_drop_batch(&batch);
}
```

The [C client](../examples/perftest-c/c/owned_storage.h) keeps two
snapshots across replacement and storage destruction. Keep each batch
stationary and live while reading its view. Never copy the owner, take
a borrowed row, or free individual labels or the view's data pointer.
The typed batch drop releases all labels and the block together. Explicit
field projections still use their own generated row types and cleanup.

## C — use a query now or hand it to a queue

The [old handler](https://github.com/milyin/zenoh-flat-c/blob/3f75262ebae66a23101427e9afb8a2e4bd6e1160/examples/z_queryable.c#L31-L59)
takes `(z_query_t *query, void *context)`, reads `z_query_keyexpr(query)`
and returns for caller cleanup. To defer the reply, it can move the value
with `z_query_take(&saved, query)` and later call `z_query_drop(&saved)`.
With the [generated test binding](../examples/query-c/generated/bindings.h),
returning without a drop or a transfer would leak the query. These names
illustrate the ownership change. The fork's public API is still open.

Use [`.opaque_ptr("query", pq!(Query))`](../examples/query-c/build.rs)
for the by-value callback argument. An inline owner needs a resource-free
replacement because the caller may discard it after a drop or move.
The [old replacement](https://github.com/milyin/zenoh-flat-c/blob/3f75262ebae66a23101427e9afb8a2e4bd6e1160/src/gravestone.rs#L39-L43)
uses [`Query::empty()`](https://github.com/eclipse-zenoh/zenoh/blob/076437647e88ffd12ea58606a162fa46b096a5b2/zenoh/src/api/queryable.rs#L486-L493),
which owns an allocated `Arc`.

Pass `(z_query_emit_callback){handle_query, &ctx, release_context}` to
`z_query_emit`. The [C client](../examples/query-c/c/smoke.c) puts the
context first and reads `z_query_get_key_expr(query)` inside `read_query`.
A null slot requests immediate use. An occupied slot rejects the handoff.
In either case the handler drops the incoming query after its last read.

<!-- migration: c-query-handler -->
```c
static void handle_query(void *context, z_query *query) {
    struct context *ctx = context;
    CHECK(!ctx->called && !ctx->released);
    read_query(query, ctx->expected);
    struct slot *slot = ctx->slot;
    if (slot && !slot->query) {
        slot->query = query;
    } else {
        z_drop_query(query);
    }
    ctx->called = true;
}
```

Rust calls `release_context(context)` once when it releases the closure,
even on rejection. This fixture runs synchronously, so the stack context
lives long enough. For a retained callback, keep the context alive until
release and synchronize concurrent access. Keep the queue independent of
the context so its owner can use the query after release.

Save only the query pointer. Reacquire the key, its string view, payload,
attachment and encoding from the live query. A null result from an optional
getter means absence. A present encoding can have ID zero. Never free
these loans or use them after dropping the query.

<!-- migration: c-query-consume -->
```c
static void consume(struct slot *slot, struct fields expected) {
    read_query(slot->query, expected);
    z_drop_query(slot->query);
    slot->query = NULL;
}
```

## Kotlin — read the first payload and close Storage

Keep the [0.5.1 package and loader](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-kotlin/build.rs#L24-L57)
and both `ptr_class!(Storage)` and `data_class!(Payload)`. The [old single-payload caller](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-kotlin/kotlin/io/prebindgen/perftest/Bench.kt#L141-L155)
can keep calling `storagePutByTake` and reading a nullable `Payload`. Move the
`fun!` import from `prebindgen_registry` to `prebindgen_jni`. The following
build script selects just those functions and the constructor from the
[current Rust source](../examples/perftest-flat/src/lib.rs).

<!-- migration: storage-build -->
```rust
use prebindgen_jni::{data_class, fun, package, ptr_class, JniGen};

fn main() {
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let api = JniGen::builder()
        .source(perftest_flat::PREBINDGEN_OUT_DIR)
        .set_package_prefix("io.prebindgen.perftest")
        .set_jni_native_init("io.prebindgen.perftest.NativeLibrary.ensureLoaded()")
        .package(package!().class(ptr_class!(Storage)).class(data_class!(Payload)))
        .package(package!("storage")
            .fun(fun!(storage_new))
            .fun(fun!(storage_get))
            .fun(fun!(storage_put_by_take)))
        .build().unwrap();
    api.write_rust("bindings.rs").unwrap();
    let kotlin = out.join("kotlin");
    if kotlin.exists() {
        std::fs::remove_dir_all(&kotlin).unwrap();
    }
    api.write_kotlin(&kotlin).unwrap();
}
```

The [old outputs](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-kotlin/build.rs#L119-L139)
were `src/generated_bindings.rs` and `kotlin/generated/`. Now the relative
Rust path resolves under `OUT_DIR`. Cargo can reuse this directory, so clear
only the dedicated `kotlin` subtree to avoid compiling stale declarations.
Compile that tree with [NativeLibrary.kt](../examples/perftest-kotlin/kotlin/io/prebindgen/perftest/NativeLibrary.kt)
and the client. The initializer calls `System.loadLibrary("perftest_kotlin")`.
Put the matching cdylib directory on `java.library.path`.

Rust `storage_get` still becomes `storageGet` in the `storage` subpackage.
Use `.name("...")` on a declaration for a specific override. For named calls,
use the Rust parameter names in camelCase. This example takes four arguments
for `Payload`. See [Keep optional boxed labels](#keep-optional-boxed-labels)
for the five-field version.

<!-- migration: storage-client -->
```kotlin
import io.prebindgen.perftest.*
import io.prebindgen.perftest.storage.*
fun main() {
    storageNew().use { s ->
        check(storageGet(s) == null)
        val p = Payload(42, -1, 3.5, false)
        storagePutByTake(s, p)
        check(storageGet(s) == p)
        val next = p.copy(id = 7)
        storagePutByTake(s, next)
        check(storageGet(s) == next)
    }
}
```

The calls borrow `Storage`. Each put replaces the batch, and each get returns
a value that needs no cleanup. `use` closes the owner even on failure.
For explicit lifecycle checks, change `s.isClosed()` to `s.isClosed`.

The [repository build script](../examples/perftest-kotlin/build.rs) uses a
different configuration for [Smoke.kt](../examples/perftest-kotlin/kotlin/io/prebindgen/perftest/Smoke.kt).
It expands `Payload` with `payload_new` and `payload_to_struct`. The
[generated wrapper](../examples/perftest-kotlin/generated/kotlin/io/prebindgen/perftest/storage/Functions.kt)
takes `build: (Long, Int, Double, Boolean) -> R` and returns `R?`. Empty storage
returns null without invoking the builder. Pass the constructor directly and
move any fallback outside the lambda, as in the
[checked example](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/OptionalBuilder.kt).

```kotlin
val first: Payload? = storageGet(s, build = ::Payload)
val label = storageGet(s) { id, _, _, _ -> id.toString() } ?: "empty"
```

A present payload with all zeros and a false flag still invokes the builder
once. If a payload field is optional in Rust, its Kotlin argument stays nullable.

Its [storage_put_opt](../examples/perftest-flat/src/ext.rs) appends when present.
Keep the declarations above if the caller relies on replacement.

### Keep optional boxed labels

When migrating the [0.5.1 storage caller](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Test.kt#L1041-L1063),
keep the Rust `label: Option<Box<String>>` field. The
[Flat example](../examples/perftest-flat/src/labelled_storage.rs) uses
`LabelledPayload` and an opaque `LabelledStorage` alias for the owned vector
so it can coexist with the four-field example. The [JNI declarations](../examples/perftest-kotlin/build.rs)
keep the Kotlin function names in `io.prebindgen.perftest.labelled`.
For `storagePutByRead`, `.reconstruct()` builds a temporary record that
Rust borrows for the call and clones into storage.

In the [shipped Kotlin check](../examples/perftest-kotlin/kotlin/io/prebindgen/perftest/labelled/StorageSmoke.kt),
replace the old payload helper with `LabelledPayload(42, 1, 1.0, false, "a")`.
The last argument is `String?`. Use `storageNew().use { s -> … }` and omit
the old `boom` argument to use the default throwing handler.
`storagePutOpt(s, null)` skips the append, while a record with a null label
is a present row. `storageLabels(s)` skips only absent labels, keeping empty
strings and duplicates in order. After `storagePutSlice(s, emptyList())`,
both `storageGet(s)` and `storageGetVec(s)` return null and `storageLabels(s)`
returns an empty list.

The [0.5.1 length call](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Test.kt#L1034-L1038)
still works as `row.labelLen(boom)` with a `JniErrorHandler<Long?>`, or
`val bytes: Long? = row.labelLen()` with the default handler. Declare
`.method(fun!(labelled_payload_label_len).name("labelLen"))` on
`data_class!(LabelledPayload)`. Rust borrows the reconstructed receiver
for the call. You can reuse the same row, including one from `storageGet`.
An absent label returns null without invoking the handler. Empty text
returns `0L` and `"é"` returns `2L` because Rust counts UTF-8 bytes.

For the [0.5.1 per-item callback](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Test.kt#L1811-L1829),
register once with `payloadHandlerNew({ row -> received.add(row) })` in the
same labelled package. Each `storageCallback(s, handler)` borrows the stored
rows in order. Kotlin receives a `LabelledPayload` value for each row, with
`row.label` set to the text or null. Scope the handler with `use` inside the
storage block. Check the collected values after delivery because JNI reports
and clears exceptions thrown by the callback.

For the [0.5.1 whole-batch callback](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-kotlin/kotlin/io/prebindgen/perftest/Bench.kt#L88-L113),
use `payloadVecHandlerNew` and `storageCallbackVec` from the same labelled
package. Inside the storage block, register once and reuse the handler
after replacing the rows.

```kotlin
val received = mutableListOf<List<LabelledPayload>>()
payloadVecHandlerNew({ batch -> received.add(batch) }).use { handler ->
    storageCallbackVec(s, handler)
    storagePutSlice(s, emptyList())
    storageCallbackVec(s, handler)
    check(received.size == 2 && received.last().isEmpty())
}
```

Rust borrows `&[LabelledPayload]` for each call. Kotlin receives one ordered
list of values, preserving both `""` and `null` labels. Cleared storage
delivers one empty list even though both getters return null.

### Retain a Storage callback and keep a delivered owner

In the [0.5.1 caller](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Test.kt#L1493-L1511),
replace `st.len(boom)` with `storageLen(st)` and `st.isClosed()` with
`st.isClosed`. The [covertest declarations](../examples/covertest-kotlin/build.rs)
put `storageHandlerNew`, `storageEmit` and `storageLen` in the base package.
Register once with `storageHandlerNew({ st -> … })` and reuse the handler
across calls to `storageEmit(n, handler)`.

The proxy closes each original when the callback returns or throws. JNI
reports and clears the exception, so the handler can receive another call.
To keep a delivery, save the owner returned by `st.take()` inside the callback.
This closes the original immediately. Scope the handler with `use` and
close the taken owner separately after its last read, even if the handler
has already closed. [RetainedStorage.kt](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/RetainedStorage.kt)
checks both lifetimes and uses `finally` for cleanup.

## Kotlin — keep a query after its callback returns

A Java or Kotlin service can queue a query for `a/b` and inspect its
key, encoding, payload and attachment later. In 0.6.0 the old declarations
stop generation on [borrowed getters](https://github.com/eclipse-zenoh/zenoh-flat/blob/1a38efef52613dbedcb7c171bf266d8e921874d1/src/base/query/mod.rs#L19-L58).
Keep the callback key as text and the encoding as values. For example,
ID 0 with no schema must survive delivery as a present encoding. Request
an independent handle only when you need one after delivery.

In the [query binding](https://github.com/eclipse-zenoh/zenoh-flat-jni/blob/2e655577c52a9bc7569ff206f129518a54756582/build.rs#L624-L634),
each bare `.method(fun!(query_get_key_expr))` or
`.method(fun!(query_get_encoding))` fails with `borrowed opaque JNI output`.
Add `.expand_return(expand_return!(KeyExpr).field_self_cloned())` or
`.expand_return(expand_return!(Encoding).field_self_cloned())` to the
respective method's `fun!` declaration. Leave their callback fields alone.

The two byte getters return `Option<&ZBytes>`. Each of
`.field(fun!(query_get_payload))`, `.field(fun!(query_get_attachment))`,
`.method(fun!(query_get_payload))` and `.method(fun!(query_get_attachment))`
needs its own explicit copy. Keep `.class(ptr_class!(ZBytes))` and
`.expand(expand_return!(ZBytes).field_self())` so subscribers can still
move a payload. The [example builder](../examples/covertest-kotlin/build.rs)
uses `query_emit` and counters for local testing.

<!-- migration: query-build -->
```rust
.expand(expand_return!(KeyExpr).field(fun!(keyexpr_as_str)))
.expand(expand_return!(Encoding)
    .field(fun!(encoding_get_id))
    .field(fun!(encoding_get_schema)))
.expand(expand_return!(Query)
    .field(fun!(query_get_key_expr))
    .field(fun!(query_get_parameters))
    .field(fun!(query_get_payload).expand_return(expand_return!(ZBytes).field_self_cloned()))
    .field(fun!(query_get_encoding))
    .field(fun!(query_get_attachment).expand_return(expand_return!(ZBytes).field_self_cloned()))
    .field(fun!(query_get_accepts_replies))
    .field_self())
.package(package!("resources")
    .class(enum_class!(ReplyKeyExpr))
    .class(ptr_class!(KeyExpr).method(fun!(keyexpr_as_str)))
    .class(ptr_class!(Encoding)
        .method(fun!(encoding_get_id))
        .method(fun!(encoding_get_schema)))
    .class(ptr_class!(Query).gc_managed()
        .method(fun!(query_get_key_expr).expand_return(expand_return!(KeyExpr).field_self_cloned()))
        .method(fun!(query_get_parameters))
        .method(fun!(query_get_payload).expand_return(expand_return!(ZBytes).field_self_cloned()))
        .method(fun!(query_get_encoding).expand_return(expand_return!(Encoding).field_self_cloned()))
        .method(fun!(query_get_attachment).expand_return(expand_return!(ZBytes).field_self_cloned()))
        .method(fun!(query_get_accepts_replies)))
    .fun(fun!(query_emit))
    .fun(fun!(query_key_clones))
    .fun(fun!(query_key_drops))
    .fun(fun!(query_encoding_clones))
    .fun(fun!(query_encoding_drops))
    .fun(fun!(query_drops)))
```

The [callback](https://github.com/eclipse-zenoh/zenoh-flat/blob/1a38efef52613dbedcb7c171bf266d8e921874d1/src/base/session/mod.rs#L218-L225)
receives the original query by value. Put `.field_self()` last to move it
after all borrows. The key string and [schema bytes](https://github.com/eclipse-zenoh/zenoh-flat/blob/1a38efef52613dbedcb7c171bf266d8e921874d1/src/base/bytes/encoding.rs#L19-L26)
are JVM values. Producing them creates no owning key or encoding handles.

Update the lambda in both the [Java adapter](https://github.com/eclipse-zenoh/zenoh-java/blob/6a63c3d2f3ae5b4ea634884e3c25629b5551b904/zenoh-java/src/commonMain/kotlin/io/zenoh/FlatCallbacks.kt#L59-L85)
and the [Kotlin adapter](https://github.com/eclipse-zenoh/zenoh-kotlin/blob/283422389c176fa7f0d46fbeef2fec1cf5a960ed/zenoh-kotlin/src/commonMain/kotlin/io/zenoh/FlatCallbacks.kt#L55-L81).
The eight-argument form `{ key, params, payload, id, schema, attachment, replies, query -> … }`
no longer compiles. Change it to
`{ key, params, payload, hasEncoding, id, schema, attachment, replies, query -> … }`.
Inside the existing conversion and cleanup block, pass the nullable ID and integer policy to
the SDK as in the [earlier port](https://github.com/milyin/zenoh-java/blob/4ebf2e9df72485de29498c8c84a6aff8ab08ac8e/zenoh-java/src/commonMain/kotlin/io/zenoh/FlatCallbacks.kt#L47-L60).

```kotlin
Query.fromParts(key, params, payload, if (hasEncoding) id else null,
    schema, attachment, replies.wireValue, query)
```

`ReplyKeyExpr.Any` maps to 0 and `MatchingQuery` to 1. Preserve a null
schema, an empty array and arbitrary binary bytes separately. The proxy
handles failures during argument reconstruction. Once the callback starts,
it must close or transfer the query and each non-null buffer, even if
conversion throws.

To queue just the query, call `queued = keepQuery(payload, attachment, query) {}`
inside the callback. The empty block skips both buffers. If conversion can
fail, do it inside the block before handing off the query.

<!-- migration: query-cleanup -->
```kotlin
private fun keepQuery(payload: ZBytes?, attachment: ZBytes?, query: Query, convert: () -> Unit): Query {
    query.use {
        payload.use { attachment.use { convert() } }
        return query.take()
    }
}
```

The inner scopes close both callback copies. On failure the outer scope
also closes the query and its original buffers. On success `take()` moves
the query into a new wrapper and disarms the old one. Close the queued
owner explicitly after use. The cleaner is a fallback. In Java use
try-with-resources for the same scopes.

After return, read the queued query while it is open. The example uses
`zBytesId` to read the test values.

<!-- migration: query-read -->
```kotlin
checkNotNull(queued).use { query ->
    checkNotNull(query.queryGetPayload()).use { check(zBytesId(it) == 42L) }
    checkNotNull(query.queryGetAttachment()).use { check(zBytesId(it) == 7L) }
}
```

This delivery has both buffers. For an optional attachment, use
`query.queryGetAttachment()?.use { ... }`. Each present result owns a
fresh copy. Close it separately, even if you kept the callback copy.
Either copy can outlive the query.

If you only need one metadata handle, call just that getter. Here
`receive()` returns a queued query with ID 0 and no schema. The first
`use` closes the query before the second reads the copy.

<!-- migration: query-encoding -->
```kotlin
receive().use { it.queryGetEncoding() }.use { encoding ->
    checkNotNull(encoding)
    check(encoding.encodingGetId() == 0 && encoding.encodingGetSchema() == null)
}
```

For an optional encoding, use `?.use` on the result instead. A missing
encoding returns null and costs no clone. For just the key, use
`receive().use { it.queryGetKeyExpr() }.use { key -> check(key.keyexprAsStr() == "a/b") }`.
[DelayedQueries.kt](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/DelayedQueries.kt)
checks selective reads, both release orders and recovery after failed
conversion. The fixture exercises local ownership only. The production
port still needs both SDK builds, actual replies and stream completion.

## Kotlin — move an owned sample into a callback

For an `impl Fn(Sample)` subscriber, rename the method that selects the
consuming accessor. The [Zenoh JNI declaration](https://github.com/eclipse-zenoh/zenoh-flat-jni/blob/2e655577c52a9bc7569ff206f129518a54756582/build.rs#L512-L524)
on 0.5.1 used the plural `fields_self_into` method.

```rust
.expand(expand_return!(Sample).fields_self_into(
    fields!(sample_into_struct).field("timestamp_stack", expand_return!(TimestampStack)),
))
```

On 0.6.0 the old method is gone. Use the same accessor and field override
with `fields_into` in JNI or C.

```rust
.expand(expand_return!(Sample).fields_into(
    fields!(sample_into_struct).field("timestamp_stack", expand_return!(TimestampStack)),
))
```

`sample_into_struct(Sample)` consumes the sample and moves its payload out
through the returned record. The empty override omits
[`timestamp_stack: Option<TimestampStack>`](https://github.com/eclipse-zenoh/zenoh-flat/blob/1a38efef52613dbedcb7c171bf266d8e921874d1/src/base/sample/mod.rs#L187-L217)
from the Kotlin callback. Rust drops a present stack once. An absent stack
adds no argument or cleanup. The [callback test](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/OwnedRecords.kt)
keeps the payload with `take()` and closes it separately in both cases.

Keep `.fields(fields!(getter))` for an accessor that borrows `&Sample`.
Keep the singular `.field_self_into()` for an owned projection without an accessor.

### Use the same builder for subscriber samples and query replies

A subscriber owns its sample, but a [query reply lends its sample](https://github.com/eclipse-zenoh/zenoh-flat/blob/1a38efef52613dbedcb7c171bf266d8e921874d1/src/base/query/reply.rs#L22-L26)
as `Option<&Sample>`. Adding the [original reply field](https://github.com/eclipse-zenoh/zenoh-flat-jni/blob/2e655577c52a9bc7569ff206f129518a54756582/build.rs#L695-L709)
as `.field(fun!(reply_get_sample))` applies the consuming default above to
that borrow. Generation fails with `consuming accessor cannot consume a
shared-reference occurrence`.

For a reply callback that needs just the payload, override the expansion
on that getter. Keep the subscriber default on the same JNI builder.

```rust
.expand(expand_return!(Sample).fields_into(
    fields!(sample_into_struct).field("timestamp_stack", expand_return!(TimestampStack)),
))
.expand(expand_return!(Reply).field(fun!(reply_get_sample).expand_return(
    expand_return!(Sample).field(
        fun!(sample_get_payload).expand_return(expand_return!(ZBytes).field_self_cloned()),
    ),
)))
```

In this two-field example the subscriber receives one `ZBytes` by move.
The reply callback receives one `ZBytes?`. For a present sample,
[`sample_get_payload`](https://github.com/eclipse-zenoh/zenoh-flat/blob/1a38efef52613dbedcb7c171bf266d8e921874d1/src/base/sample/mod.rs#L112-L116)
borrows the payload and `field_self_cloned()` clones it once. Constructing
[the full borrowed record](https://github.com/eclipse-zenoh/zenoh-flat/blob/1a38efef52613dbedcb7c171bf266d8e921874d1/src/base/sample/mod.rs#L246-L258)
would clone the sample. With no sample the callback still runs once with
`null` and nothing is cloned. Neither callback receives the timestamp stack.

To keep payload 42 after the reply drops, save `payload?.take()` inside the
callback and call `use` on the retained owner to read and close it later.
The [binding example](../examples/covertest-kotlin/build.rs) calls this
sample `DeliverySample` to keep the separate non-cloneable `Sample` test.
[OwnedRecords.kt](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/OwnedRecords.kt)
checks both paths with and without a stack.

### Keep a reply attachment or error payload

A successful reply can have payload 42 without an attachment. A failed
reply can carry error bytes 99 without a sample. To tell these cases apart,
replace the payload-only `Reply` expansion above with the following one.
Keep the subscriber's `fields_into` and the default
`.expand(expand_return!(ZBytes).field_self())` so owned bytes still move.

Both `.field(fun!(sample_get_attachment))` and
`.field(fun!(reply_error_get_payload))` fail with `borrowed opaque JNI output`
when left bare. The [attachment](https://github.com/eclipse-zenoh/zenoh-flat/blob/1a38efef52613dbedcb7c171bf266d8e921874d1/src/base/sample/mod.rs#L152-L158)
is an `Option<&ZBytes>` and the error payload is a `&ZBytes`. Request a
copy on each getter, just as for the sample payload.

```rust
.expand(expand_return!(Reply)
    .field(fun!(reply_is_ok))
    .field(fun!(reply_get_sample).expand_return(
        expand_return!(Sample)
            .field(fun!(sample_get_payload).expand_return(expand_return!(ZBytes).field_self_cloned()))
            .field(fun!(sample_get_attachment).expand_return(expand_return!(ZBytes).field_self_cloned())),
    ))
    .field(fun!(reply_get_err).expand_return(
        expand_return!(ReplyError)
            .field(fun!(reply_error_get_payload).expand_return(expand_return!(ZBytes).field_self_cloned())),
    )))
```

The first boolean comes from `reply_is_ok`. The second marks the presence
of the optional sample, even when its attachment is absent. The three
`ZBytes?` arguments follow in this order. Each non-null entry costs one
clone. An absent field costs none.

| Success | Sample present | Payload | Attachment | Error payload |
| --- | --- | --- | --- | --- |
| true | true | 42 | 7 | null |
| true | true | 42 | null | null |
| false | false | null | null | 99 |

With this explicit `Reply` expansion, the caller owns **every non-null
buffer** as soon as the callback starts, even if it throws. The proxy
cleans up only if it fails to reconstruct the arguments before calling
you. Taking just payload 42 and ignoring attachment 7 leaks the attachment.
Ignoring error 99 on failure also leaks an owner.

Scope all three originals inside the callback with Kotlin `use` or Java
try-with-resources. Call `take()` only for bytes you need after return.
For example, to keep just the sample payload, save the result of
`takeReplyPayload(payload, attachment, errorPayload)` inside the callback.

<!-- migration: reply-cleanup -->
```kotlin
private fun takeReplyPayload(payload: ZBytes?, attachment: ZBytes?, errorPayload: ZBytes?): ZBytes? {
    payload.use {
        attachment.use {
            errorPayload.use { return payload?.take() }
        }
    }
}
```

`take()` transfers the payload and marks its original closed. The scopes
close any attachment or error payload, including on failure. After the
reply drops, read and close the returned owner separately with `use` or
try-with-resources. To retain an attachment or error instead, take that
owner inside the same scopes and close it separately after its last read.

[OwnedRecords.kt](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/OwnedRecords.kt)
checks both selective retention and keeping all delivered bytes, then
repeats delivery after cleanup.
The [fixture](../examples/covertest-kotlin/build.rs) scopes this expansion
to `ReplyResultCallback` so the payload-only callback also runs. Check the
generated parameter order again for the wider Java and Kotlin SDK callbacks.

### Keep a sample or error from a held reply

A caller holding a `Reply` can close it before reading the sample, then close
the sample before reading payload 42 and optional attachment 7. On failure
the caller can keep error bytes 99 the same way. The callback's `.field(...)`
rules do not configure these separate `.method(...)` returns.

The [old reply methods](https://github.com/eclipse-zenoh/zenoh-flat-jni/blob/2e655577c52a9bc7569ff206f129518a54756582/build.rs#L654-L668)
use `.method(fun!(reply_get_sample).expand_return(expand_return!(Sample).field_self()))`
and the equivalent for `reply_get_err`. Both lend an optional reference.
The [sample methods](https://github.com/eclipse-zenoh/zenoh-flat-jni/blob/2e655577c52a9bc7569ff206f129518a54756582/build.rs#L486-L503)
and [error method](https://github.com/eclipse-zenoh/zenoh-flat-jni/blob/2e655577c52a9bc7569ff206f129518a54756582/build.rs#L646-L651)
use bare declarations such as `.method(fun!(sample_get_payload))`.
Each old declaration fails with `borrowed opaque JNI output`.

Keep the subscriber move, the callback expansions and
`.expand(expand_return!(ZBytes).field_self())`. Register a pointer class
for `ZBytes` once. In the same package, request copies on all five methods.

<!-- migration: held-reply-methods -->
```rust
.class(ptr_class!(Reply)
    .method(fun!(reply_get_sample).expand_return(expand_return!(Sample).field_self_cloned()))
    .method(fun!(reply_get_err).expand_return(expand_return!(ReplyError).field_self_cloned())))
.class(ptr_class!(Sample)
    .method(fun!(sample_get_payload).expand_return(expand_return!(ZBytes).field_self_cloned()))
    .method(fun!(sample_get_attachment).expand_return(expand_return!(ZBytes).field_self_cloned())))
.class(ptr_class!(ReplyError)
    .method(fun!(reply_error_get_payload).expand_return(expand_return!(ZBytes).field_self_cloned())))
```

Each present result is already an owner. Close it with Kotlin `use` or Java
try-with-resources, including repeated calls to the same getter. No `take()`
is needed. The missing arm and a missing attachment return `null` without
a copy.

The [fixture](../examples/covertest-kotlin/build.rs) prefixes these types
and functions with `Held` and `held_` to keep the non-cloneable callback
examples intact. With its generated Kotlin names, read both success shapes
and the failure like this.

<!-- migration: held-reply-client -->
```kotlin
for (attached in listOf(false, true)) {
    val sample = heldReplyNew(true, attached).use { it.heldReplyGetSample() }
    checkNotNull(sample).use { owner ->
        owner.heldSampleGetPayload().use { payload ->
            owner.heldSampleGetAttachment().use { attachment ->
                owner.close()
                check(zBytesId(payload) == 42L)
                check(attachment?.let(::zBytesId) == if (attached) 7L else null)
            }
        }
    }
}
val error = heldReplyNew(false, false).use { it.heldReplyGetErr() }
val bytes = checkNotNull(error).use { it.heldReplyErrorGetPayload() }
bytes.use { check(zBytesId(it) == 99L) }
```

The [test](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/OwnedRecords.kt)
calls each getter twice and closes one copy while keeping the other.
In this fixture, cloning a sample also clones each buffer inside it.
With attachment 7, two sample getters copy four buffers. Reading payload
and attachment twice each copies four more. Closing every owner drops
ten buffers including the two originals. Without an attachment, or on
failure, the counts are two nested copies, two byte copies and five drops.
Check the real types' `Clone` implementations and SDK calls during the port.

## Kotlin — pass values to boxed Rust inputs

Keep the [0.5.1 boxed calls](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Test.kt#L1610-L1656)
in `io.prebindgen.covertest.model` and `WrappedFields` in the base package.
Import `collections.Payload` and `enums.Priority` under `io.prebindgen.covertest`.
The [covertest](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/BoxedInputs.kt)
uses the default throwing handler, so it omits the final `boom` argument.

- Pass `Payload(7L, 1, 2.0, true)` without the old label to `boxedPayloadId`
  or `boxedOptPayloadId`. The latter also accepts `null`. Use `Priority.High`
  in place of `Priority.HIGH` for `boxedOptPriorityWeight`. Both optional
  calls return `-1L` for `null`.
- In `WrappedFields`, both `boxed` and `plain` accept `Long?`. Read the two
  required `Priority` properties as `boxed_enum` and `plain_enum` (formerly
  `boxedEnum` and `plainEnum`). For example,
  `wrappedFieldsSum(WrappedFields(1L, null, 4L, Priority.Low, Priority.Low))`
  returns `7L`.
- Pass the same `List<Payload>` to `boxedElemIdSum` and `boxedRunIdSum`.
  The [binding declarations](../examples/covertest-kotlin/build.rs) select
  `expand_param!(Payload).variant_self()` to accept records directly.
  JNI constructs a Rust box for each element of `Vec<Box<Payload>>` or one
  around the vector for `Box<Vec<Payload>>`, even when it is empty.

## Kotlin — borrow the same list as a slice and a vector

For the [0.5.1 ID sums](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Test.kt#L1632-L1639),
import `Payload`, `sliceIdSum` and `refVecIdSum` from
`io.prebindgen.covertest.collections`. Construct each row with `id`, `seq`,
`value` and `flag`, omitting the old label argument. For example, define
`val rows = listOf(Payload(1, 0, 0.5, true), Payload(2, 1, 1.5, false))`
and reuse this `List<Payload>` for both calls. `sliceIdSum(rows)` and
`refVecIdSum(rows)` each return `3L` and use the default throwing handler
for binding errors.

Compile both [Rust calls](../examples/perftest-flat/src/ext.rs) in the generated
binding. Rust can coerce `&Vec<Payload>` to `&[Payload]` but cannot reverse that
conversion. A wrapper that always passes a slice would compile for
`slice_id_sum` and fail for `ref_vec_id_sum` ([#384](https://github.com/milyin/prebindgen/issues/384)).
The [collection checks](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Collections.kt)
also verify that each call leaves all four fields unchanged.

## Kotlin — pass fixed primitive arrays

Import `Arrays` and `arraysEcho` from `io.prebindgen.covertest.bulk`. Keep the
[0.5.1 constructor arguments](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Test.kt#L986-L994)
including `longArrayOf(-1L, 0L)` for the raw unsigned bits. Call
`arraysEcho(input)` to use the default throwing handler. To recover from a
wrong length, pass `JniErrorHandler { message -> input }` from
`io.prebindgen.covertest` as the second argument. The handler receives
`"wrong fixed array length"`.

The [array checks](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/PrimitiveArrays.kt)
compare records with `==` and individual arrays with `contentEquals`. Kotlin
`copy()` shares the mutable arrays. Avoid changing their contents while using
the record as a map key.

## Kotlin — read optional fields in Annotated

To migrate the [0.5.1 Annotated caller](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Test.kt#L1514-L1535),
import `io.prebindgen.covertest.collections.Payload`,
`io.prebindgen.covertest.enums.Priority` and `io.prebindgen.covertest.model.*`.
The [covertest](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/DataClasses.kt)
uses the four-field payload and the default throwing error handler.

For a primary payload `p`, call
`annotatedNew(p.id, p.seq, p.value, p.flag, 30L, Priority.High)`.
This returns an `Annotated` with a null alternate. To supply a second payload,
construct the record directly with `Annotated(p, alternate, 0L, Priority.Low)`.
Pass either record to `annotatedPayloadValue`, `annotatedAlternateValue`,
`annotatedTtl` and `annotatedPriority` as often as needed. Each optional field
uses `null` independently. An all-zero alternate returns `0.0`, and both
`0L` and `Priority.Low` remain present.

## Kotlin — generate encoding names and IDs in a loop

A build script that imports `ConstDecl` fails with an unresolved import on
0.6. For names computed in a loop, replace `ConstDecl::named` with
`DeclJniConstant::new`. Keep both expressions and their Rust result types.
For example, the [0.5.1 factory loop](https://github.com/eclipse-zenoh/zenoh-flat-jni/blob/2e655577c52a9bc7569ff206f129518a54756582/build.rs#L90-L99)
builds two declarations per preset.

```rust
use prebindgen_jni::ConstDecl;
use syn::parse_quote as pq;

fn encoding_consts(lower: &str) -> [ConstDecl; 2] {
    let upper = lower.to_uppercase();
    let factory: syn::Ident = syn::parse_str(&format!("encoding_const_{lower}")).unwrap();
    [
        ConstDecl::named(format!("ENCODING_{upper}"))
            .expr(pq!(String), pq!(encoding_to_string(#factory()))),
        ConstDecl::named(format!("ENCODING_{upper}_ID"))
            .expr(pq!(u16), pq!(encoding_get_id(#factory()))),
    ]
}
```

In 0.6, keep `syn` with the `full` feature in `[build-dependencies]`.
The [smoke build](../examples/perftest-kotlin/build.rs) adds both properties
to the same package for each of two [local presets](../examples/perftest-flat/src/ext.rs).

<!-- migration: encoding-build -->
```rust
use prebindgen_jni::{package, DeclJniConstant, DeclJniPackage};
use syn::parse_quote as pq;

fn encoding_constants() -> DeclJniPackage {
    let mut bytes = package!("bytes");
    for lower in ["demo_bytes", "demo_text"] {
        let upper = lower.to_uppercase();
        let factory: syn::Ident = syn::parse_str(&format!("encoding_const_{lower}")).unwrap();
        bytes = bytes
            .constant(
                DeclJniConstant::new(format!("ENCODING_{upper}"))
                    .expr(pq!(String), pq!(encoding_to_string(#factory()))),
            )
            .constant(
                DeclJniConstant::new(format!("ENCODING_{upper}_ID"))
                    .expr(pq!(u16), pq!(encoding_get_id(#factory()))),
            );
    }
    bytes
}
```

Pass `.package(encoding_constants())` to the builder. With a single
`.source(perftest_flat::PREBINDGEN_OUT_DIR)`, the generated Rust expression
can use the source crate's public names directly. With multiple capture
directories, qualify both the accessor and the factory with their Rust
dependency names, for example
`pq!(perftest_flat::encoding_get_id(perftest_flat::#factory()))`.
Use `crate::` for helpers in the binding crate.

Each factory lends an `&'static Encoding` to the accessor inside the Rust
getter. Only the resulting `u16` (Kotlin `Int`) or `String` crosses JNI.
Leave the factories out of the Kotlin API. The caller has no encoding
handle to close and can use the properties directly after importing
`io.prebindgen.perftest.bytes.*`.

<!-- migration: encoding-client -->
```kotlin
private fun encodingNames(): Map<Int, String> = mapOf(
    ENCODING_DEMO_BYTES_ID to ENCODING_DEMO_BYTES,
    ENCODING_DEMO_TEXT_ID to ENCODING_DEMO_TEXT,
)
```

The [smoke test](../examples/perftest-kotlin/kotlin/io/prebindgen/perftest/Smoke.kt)
checks that 7 maps to `demo/bytes` and 40001 to `demo/text`. Each property
calls its factory on first access. Building the map again reuses all four
values. Run the [boundary suite](#run-both-checks) to exercise these calls
under `-Xcheck:jni`.

## Kotlin — set naming defaults for a project

Set hooks on `JniGen::builder()` before or after registering packages. Each
hook returns a short Kotlin identifier. For example, this policy exposes
`storage_len` as `Store.len` in `sdk.model` and names its contract `StoreView`.

```rust
let binding = JniGen::builder()
    .set_package_prefix("sdk")
    .package(package!("model").class(
        ptr_class!(Storage).interface().method(fun!(storage_len))
    ))
    .set_ptr_class_name_mangle(|pkg, name| match (pkg, name) {
        ("sdk.model", "Storage") => "Store".into(),
        _ => name.into(),
    })
    .set_interface_name_mangle(|_, class| format!("{class}View"))
    .set_method_name_mangle(|pkg, class, name| match (pkg, class, name) {
        ("sdk.model", "Store", "storageLen") => "len".into(),
        _ => name.into(),
    })
    .set_harness_name_mangle(|_| "CovNative".into());
```

Use `set_data_class_name_mangle` and `set_enum_name_mangle` with the same
package and Rust type arguments as the pointer hook. The enum hook covers
fieldless and sealed enums. Generic sealed declarations still require a
literal name. For package functions, `set_fun_name_mangle` takes the package
and camel-cased Rust name. Companion factories use the method hook.

A literal `.name(...)` skips its own hook. Members and generated contracts
receive the final class name, including a literal override. A literal
`.interface_name(...)` bypasses the contract hook. Its default is the final
class name plus `Api`. Callback interfaces and expansion labels keep their
own declaration rules.

In 0.6 the method hook applies to public members only. Internal calls and
drops have readable source labels and stable hash suffixes. If one Rust
function appears as both a package function and a member, the native
exports stay distinct when you rename the Kotlin class or either wrapper.
The [escaping probe](../examples/covertest-kotlin/build.rs) uses `Cov_Native`
in `esc_pkg`. JNI escapes both underscores as `_1` in the export prefix.
Regenerate the Rust and Kotlin files and any `proguard_rules()` output
together. Remove the old harness file when changing its name.
Custom code constructing a `KotlinContext` supplies the short `harness`
from `flat.metadata.harness`. The default remains `JNINative`.
For a hand-built `JniFunction`, use `declaration: None` or
`..Default::default()` to derive native names from its destination.

Avoid names that shadow `AutoCloseable` or replace a generated file such as
`PayloadTags.kt`. A class with member wrappers also generates a JVM class
for its file-level functions. For example, `functions.kt` and `Functions.kt`
would both contribute `FunctionsKt` in the same package. Generation rejects
that collision.

## Kotlin — extend generated interfaces in your SDK

The [covertest declarations](../examples/covertest-kotlin/build.rs) keep the
[0.5.1 SDK pattern](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/covertest-kotlin/kotlin/io/prebindgen/covertest/CovResource.kt).
For example, declare `ptr_class!(Storage).interface().implements("CovResource")`
and add `.method(fun!(storage_len).name("len"))`. Compile your
[SDK interfaces](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/CovResource.kt)
with the generated Kotlin. The compiler checks default methods against the
converted parameters, overloads and return types.

- In `io.prebindgen.covertest`, `CovResource : StorageApi` calls `len()`
  with the default throwing handler. `summary { count, total -> count to total }`
  builds a pair from the two projected fields. Both calls borrow the same
  storage. Use the `isClosed` property in place of `isClosed()` and `peek()`.
  The interface shares the owner. Calling `close()` closes it for all views,
  and `take()` transfers ownership to a new `Storage` that you must close.
- Import `collections.PayloadApi` under that root for `Timestamped`.
  Read `seq` as an `Int` from the four-field payload. A data interface
  shares all property values, including arrays and any handle owners.
- Import `enums.PriorityKind` for `Ranked`. The literal
  `.interface_name("PriorityKind")` enables generation. Compare `wireValue`
  in place of `value`, using `Priority.High` and `Priority.Low`.
- A sealed interface exposes only the common contract. For example,
  `model.LookupApi` inherits `AutoCloseable` because `Lookup.Found` holds
  an owner. Closing it releases the handle. Match on `Lookup` for variant fields.

## Kotlin — construct and borrow a Summary

Keep the three [Rust helpers](../examples/covertest-kotlin/src/lib.rs) in the
binding crate. In the [JNI builder](../examples/covertest-kotlin/build.rs),
use `fun!(crate::summary_mean).sig(sig!((s: &Summary) -> f64))` as a method.
The same syntax works for package functions and companion factories.
The signature can use captured type names such as `Summary`. The generator
resolves them during preparation and rustc checks the actual function path
and signature when compiling the binding crate. The member naming hook gets
the camel-cased final path segment, such as `summaryMean`.

The [0.5.1 caller](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Test.kt#L1194-L1223)
used `Summary.fromMean` and passed a shared error handler. Import
`SummaryValue` and `describeSummary` from `io.prebindgen.covertest.analytics`.
The trailing lambda handles the factory's Rust `String` error. Binding failures
use the default throwing handler unless you pass `onBindingError`.

```kotlin
SummaryValue.fromMean(4L, 2.5) { error(it) }.use { summary ->
    check(summary.count() == 4L && summary.total() == 10.0)
    check(describeSummary(0, 2L, 8.0, null, false) == "2/8")
    check(describeSummary(1, 0L, 0.0, summary, true) == "summary of 4 payloads totalling 10")
    check(summary.mean() == 2.5)
}
```

To retain the [0.5.1 cleanup behavior](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Test.kt#L1832-L1884),
declare `ptr_class!(Summary).gc_managed().name("SummaryValue")`. Use `use` as
above or call `close()` for immediate release. Repeated closes are harmless.
The JVM Cleaner runs asynchronously if a live owner becomes unreachable.
There is no deadline for that fallback.

Read `isClosed` as a property. After `take()`, only the returned wrapper owns
the value. Passing a live owner to `summaryTotalRaw(1, 0L, 0.0, summary)`
moves it into Rust. Both operations close the source wrapper. The
[cleanup checks](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/GcHandles.kt)
verify that collecting those wrappers causes no further native release.

The factory uses `.field_self()` to return an owner. For `describeSummary`,
declare the two alternatives on `&Summary` explicitly. Selector 0 reconstructs
a temporary from count and total. Selector 1 borrows the live owner and ignores
those two primitive arguments, which now require values even when inactive.
The [client check](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Members.kt)
also recovers from a negative count and checks the handle after `use` closes it.

## Kotlin — read Summary fields or keep the owner

The [0.5.1 caller](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Test.kt#L1134-L1159)
used three views of the same batch. In 0.6.0 the handle class is
`SummaryValue` and the default binding error handler throws. Given an open
`Storage` that you own, each call borrows it to compute a fresh summary.

```kotlin
import io.prebindgen.covertest.*
import io.prebindgen.covertest.analytics.*

fun checkBatch(storage: Storage) {
    val full = storage.use { source ->
        val fields = storageSummary(source) { count, total -> count to total }
        storageSummaryHandle(source).use { raw ->
            check(raw.count() == fields.first && raw.scaled(2.0) == fields.second * 2)
            check(summaryTotalRaw(1, 0L, 0.0, raw) == fields.second)
        }
        storageSummaryFull(source) { count, total, owner ->
            check((count to total) == fields)
            owner
        }
    }
    full.use { check(it.scaled(2.0) == it.total() * 2) }
}
```

The default builder receives only numbers. For the raw return, `.field_self()`
delivers the owner directly. Selector 1 in `summaryTotalRaw` consumes it and
ignores the count and total placeholders. Selector 0 constructs a summary
from those numbers, as in `summaryTotalRaw(0, 2L, 40.0, null)`.

For the full return, append `.field_self()` after the two getters in
`expand_return!(Summary)`. The builder receives the original owner even for
empty storage. If the builder throws, the wrapper closes the owner and
rethrows the exception. On success, close the owner or transfer it to a
consuming call. The [client check](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/SummaryReturns.kt)
verifies both batches, zero clones, retry after failure and repeated close.

## Kotlin — compare storage with a Summary

The [0.5.1 comparisons](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Test.kt#L1233-L1249)
still use the `analytics` package. In the [JNI builder](../examples/covertest-kotlin/build.rs),
`storageMatchesSummary` uses the default `Summary` expansion and
`storageExpectSummary` declares the same variants with `.expand_param("expected", …)`.
Both use `.split_on_param("expected")` to generate count/total and consuming
handle overloads alongside the public selector.

Compile [ManualOverloads.kt](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/analytics/ManualOverloads.kt)
with the generated sources as [check.py](../examples/check.py) does. In the same
package, the handwritten overload can call the generated one by widening
`count` to `Long`. It forwards the required error handler. The generated
overloads also allow omitting it to throw on binding errors.

```kotlin
val rows = listOf(Payload(1, 0, 10.0, false), Payload(2, 0, 30.0, true))
storageNew().use { storage ->
    storagePutSlice(storage, rows)
    val count: Int = rows.size
    check(storageExpectSummary(storage, count, 40.0) { error("comparison failed: $it") })
    check(storageExpectSummary(storage, count.toLong(), 40.0))
    SummaryValue.fromMean(2L, 20.0) { error(it) }.use { expected ->
        check(storageMatchesSummary(storage, 1, 0L, 0.0, expected))
        check(expected.isClosed)
    }
}
```

Use the four-field `collections.Payload` without a label. For the old
`Summary.of(2L, 40.0, …)` example, `SummaryValue.fromMean` takes the **mean**
20.0. Selector 0 takes count, total and a nullable handle. Selector 1 takes
primitive placeholders `0L, 0.0` in place of the old nulls and consumes the
handle even on a mismatch. The [client checks](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/StorageComparisons.kt)
also show that an invalid selector preserves the handle and both comparisons
leave storage reusable.

## Kotlin — keep a Summary only for nonempty storage

The [0.5.1 probe](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Test.kt#L1162-L1193)
now uses the captured `storage_summary` with a per-function projection. Keep
the predicate in the binding crate. After the captured count and total fields,
add this getter to `expand_return!(Summary)`.

```rust
.field(
    fun!(crate::summary_if_nonempty)
        .sig(sig!((s: &Summary) -> Option<&Summary>))
        .expand_return(expand_return!(Summary).field_self_cloned())
        .name("handle"),
)
```

The override replaces the usual count and total projection for this field
alone. On `None`, the native wrapper skips both the clone and the owner
allocation. On `Some`, it clones the borrowed value while the temporary
Summary is alive. Kotlin receives an independent `SummaryValue?`.

Import `storageSummaryProbe` from `io.prebindgen.covertest.analytics`.
The default handler throws on a binding failure. For example, given an open
`storage` that this caller owns, the copy can outlive it.

```kotlin
val snapshot = storage.use { source ->
    storageSummaryProbe(source) { count, total, handle ->
        Triple(count, total, handle)
    }
}
snapshot.third.use { owner ->
    if (owner == null) {
        check(snapshot.first == 0L && snapshot.second == 0.0)
    } else {
        check(owner.count() == snapshot.first && owner.total() == snapshot.second)
    }
}
```

After a successful builder call, the caller must close the delivered handle
even if it only uses the two numbers. If the builder throws, the generated
wrapper closes the handle and rethrows the original exception. The
[client check](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/ConditionalSummary.kt)
checks rollback, retry and repeated close.

## Kotlin — close nested handles

In the [0.5.1 client](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Test.kt#L637-L681),
`d.close()` on a `Dossier` also closed `d.holder.summary`. In 0.6.0 ordinary
data classes have no collective `close()`. For example, in the separate
[covertest bindings](../examples/covertest-kotlin/generated/kotlin/io/prebindgen/covertest/resources/ResourceBundle.kt),
neither `ResourceBundle` nor its nested `ResourcePair` is `AutoCloseable`.
Once `resourceBundleNew()` returns, the caller owns three `OwnedResource` handles.

Replace the outer `close()` with a `use` scope for each handle. Put the work
inside all three scopes so even an exception on the first read releases all
three. This helper belongs to the caller.

<!-- migration: cleanup -->
```kotlin
import io.prebindgen.covertest.resources.*

private fun withResourceBundle(block: (ResourceBundle) -> Unit) {
    val bundle = resourceBundleNew()
    bundle.pair.first.use {
        bundle.pair.second.use {
            bundle.tail.use { block(bundle) }
        }
    }
}
```

Inside `withResourceBundle { bundle -> ... }`, a call to
`bundle.copy(label = "shared handles")` reuses the same pair and tail.
Closing through either record changes `isClosed` in both. Keep all reads
inside the block. On return or exception, `use` closes `tail`, `pair.second`
and `pair.first` in that order. A retained copy cannot extend their lifetime.

- A sealed owner such as [WireOwnedEvent](../examples/covertest-kotlin/generated/kotlin/io/prebindgen/covertest/payloadenums/WireOwnedEvent.kt)
  still supports `use` on the event itself. Closing its `Pair` variant closes both handles.
- If the delivery callback passed to [resourceBundleViews](../examples/covertest-kotlin/generated/kotlin/io/prebindgen/covertest/resourceViews/Functions.kt)
  throws, the generated wrapper closes the delivered handles and rethrows.
  An already closed member is safe to close again. On successful delivery
  the caller must arrange cleanup, just as for `resourceBundleNew()`.

[OwnedRecords.kt](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/OwnedRecords.kt)
runs this helper with both a normal return and a thrown exception. It checks
IDs 1, 2 and 3, all three closed states through the copy, and exactly three
native drops even after closing the tail again. It tests failed callback
delivery separately. Run the stock boundary suite below and look for
`covertest-kotlin PASS`.

### Keep a Summary from a Lookup

Use `lookupOf(count, total).use { … }` for a direct result. Closing
`Lookup.Found` releases its Summary. Closing `Failed` or `Absent` does
nothing. Where 0.5.1 used `verdict.close()` or `dossier.close()`, scope
the same work inside `verdict.outcome.use { … }` or
`dossier.holder.summary.use { … }`. A shallow copy shares that owner.

For each direct `lookupEach` callback, the proxy closes the supplied
`Lookup` when the callback returns or throws. Saving `found.v0` leaves
you with a closed Summary. Call `found.v0.take()` inside the callback
and close the returned owner after its last use. The expanded `probeEach`
and `ledgerEach` callbacks transfer their outcomes to you, so you must
arrange cleanup even if you throw.

[Lookups.kt](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Lookups.kt)
checks both records through copies and reads a taken Summary after delivery
continues past a callback exception.

### Read optional Ledger reports and close their outcomes

In 0.5.1 the `ledgerNew` builder inspected nullable tags. Now both the builder
and [Ledger callback](../examples/covertest-kotlin/generated/kotlin/io/prebindgen/covertest/LedgerCallback.kt)
receive a presence flag and a typed `Lookup?` for each report. A missing
report has a false flag and all its fields are null. A present report can
have no stamp, so its stamp components alone cannot tell you whether it
exists. Match `Lookup.Absent` as a real outcome (the old tag zero).

The [declarations](../examples/covertest-kotlin/build.rs) borrow the filed
report and copy the Summary in `Found` for Kotlin. The archived report and
`reportEach` supply owned fields, so their outcomes move to Kotlin.

The [0.5.1 Ledger proxy](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/covertest-kotlin/kotlin/generated/io/prebindgen/covertest.kt#L541-L566)
closed both outcomes on return or exception. With the expanded arguments
in [Reports.kt](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Reports.kt),
the callback owns them as soon as it runs. Nest `filedOutcome.use { archivedOutcome.use { … } }`
around all reads, including the first. If you retain an outcome, close it
after its last use. Closing `Lookup.Found` closes its Summary.

A successful `ledgerNew` builder also leaves cleanup to the caller. If the
builder throws, the generated wrapper closes both rejected outcomes and
rethrows the same exception. A throwing `ledgerEach` callback must still
release its outcomes because JNI reports and clears the exception and
delivery continues.

## Kotlin — read both fields of an Observation

The [0.5.1 caller](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Test.kt#L457-L564)
used `Reading.Tagged("warm", Priority.HIGH)`. The current bindings keep the Rust
names, so use `Reading.Labeled("warm", Priority.High)` in constructors and
match `is Reading.Labeled` in a `when` expression. Import `Reading` and
`Observation` from `io.prebindgen.covertest.model` and `Priority` from
`io.prebindgen.covertest.enums`.

Only `fallback` is nullable. As [Readings.kt](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Readings.kt)
shows, `observationNew(4, true)` pairs `Reading.Companion(5L)` with a present
`Reading.Missing`. Passing `false` leaves the same required reading and sets
the fallback to `null`. Likewise, `readingMaybe(0)` returns `Reading.Missing`
and `readingMaybe(-1)` returns `null`.

## Kotlin — pass a nullable Holder

The [0.5.1 call](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Test.kt#L1658-L1666)
still takes a `Holder?`. The default record input rejects handle fields.
In the [covertest builder](../examples/covertest-kotlin/build.rs), wrap
`variant_record` in `optional` for `h` and select `variant_self()` only for
`Holder.summary`. This passes the existing `SummaryValue` by value while
other Summary inputs keep their constructor and handle alternatives.

`holderTagOr(null, -9L)` returns the fallback without reading a handle.
For a present holder, scope the handle with `use` as in
[InputContracts.kt](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/InputContracts.kt).
A successful call consumes it. Passing the same holder again invokes
`onError`. Supply a fresh handle for the next call.

## Kotlin — distinguish a missing span from a missing delay

Keep the one-day range on the captured `Duration` alias in the
[covertest binding](../examples/covertest-kotlin/build.rs). Change the
millisecond output helper from taking `Duration` by value to
`fn to_millis(value: &Duration) -> Result<u64, String>` and update its
`sig!` to match. The `span_holder_span` accessor returns `Option<&Span>`,
and the generated projection borrows the fields of `span_to_struct`.
The same helper can read the owned echo result.

Replace the 0.5.1 `.jobject_input()` declaration with
`data_class!(DurationBoundary)` and apply
`.expand_param("value", expand_param!(&DurationBoundary).reconstruct())`
to the echo. Kotlin callers still pass a record with `ULong` and `ULong?`
properties. JNI passes two primitive longs and Rust borrows the reconstructed
record for the call. Both the echo and the span projection return two primitive
longs through the generated success callback, replacing the old record
`fromParts` factory.

The [span builder](../examples/covertest-kotlin/generated/kotlin/io/prebindgen/covertest/model/Functions.kt)
now takes a presence Boolean before the two nullable values. For example,
the [covertest](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/CanonicalValues.kt)
checks a present span with no delay like this.

```kotlin
spanHolderNew(0L, 5uL, -1L) { present, required, delay ->
    check(present && required == 5uL && delay == null)
}
```

A negative sequence yields `(false, null, null)`. Zero milliseconds is valid
in both fields. Kotlin derives presence from the first result slot. The marker
`86_400_001` there means the span is absent. In a present span the same marker
in the second slot means only the delay is absent. Pass `null` for a missing
record delay. An explicit millisecond value above `86_400_000` in either
record field or either projected field reaches `onError`, even when it equals
the marker.

## Kotlin — pass optional milliseconds and receive a Duration callback

Import `durationOptional`, `durationEmit` and `durationOutOfRange` from
`io.prebindgen.covertest.model`. Omit the explicit throwing handler used in
0.5.1 to get the default `IllegalArgumentException`. Pass `null` for absence
and `0uL` for zero milliseconds.
Both the input and result of `durationOptional` are still `ULong?` in Kotlin
and primitive `long` in JNI. Only the wire representation uses `86_400_001`
for absence.

Use `durationEmit(12_345uL, DurationCallback { received += it })` with
`DurationCallback` from `io.prebindgen.covertest`. The callback receives the
whole duration as a single `ULong` in milliseconds. An invalid input skips
the callback.

To recover, pass a `JniErrorHandler` as `onError`. The optional wrapper
rejects an explicit `86_400_001uL` with `invalid option payload`. Larger
values and any value above one day passed to `durationEmit` report
`conversion representation outside valid_range`. Rust also checks present
results before encoding absence. In the [covertest](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/CanonicalValues.kt),
`durationOutOfRange(onError = JniErrorHandler { 17uL })` recovers with
`17uL` when Rust returns a duration equal to the marker.

## Kotlin — read boxed Rust returns

Import `boxedDurationEcho`, `boxedNoteEcho` and `boxedLatest` from
`io.prebindgen.covertest.model`. Omit the 0.5.1 `boom` argument to use the
default throwing handler. The boxes stay on the Rust side.

- `boxedDurationEcho` takes and returns a required `ULong` in milliseconds.
  It uses the same one-day conversion as `durationOptional`. Passing
  `86_400_001uL` reports a range error. The [duration check](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/CanonicalValues.kt)
  recovers with `onError` and immediately echoes the maximum again.
- `boxedNoteEcho` takes and returns `String?`, just like `plainNoteEcho`.
  An empty string stays distinct from `null` through both output boxes.

For the [0.5.1 archive call](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Test.kt#L1603-L1608),
register `.fun(fun!(boxed_latest))` with the existing
Summary getters. An empty archive returns `null` without calling the builder.
A present Summary supplies a required `Long` and `Double` once per read,
even when both are zero.

Import `archiveNew`, `archiveStore` and `archiveLatest` from
`io.prebindgen.covertest.analytics`. Selector 0 constructs a Summary from
the two fields. The final `null` leaves the handle alternative unused.

```kotlin
archiveNew().use { archive ->
    fun read(): Pair<Long, Double>? = boxedLatest(archive) { count, total -> count to total }
    check(read() == null)
    archiveStore(archive, 0, 5L, 100.0, null)
    check(read() == (5L to 100.0))
}
```

The [archive check](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Options.kt)
reads an owned snapshot and leaves the stored Summary in place. Only the
archive needs closing here. If you need a separate owner, `archiveLatest(archive)`
still clones the borrowed value into a `SummaryValue?`. Close each returned
owner with `use`.

## Handle failures

These Kotlin calls still accept a `JniErrorHandler` as `onError`.
Omitting it selects the new throwing default (`IllegalArgumentException`).
For [Rust Result returns](../README.md#result-returns), distinguish Kotlin
`onError` (domain error) from `onBindingError` (binding failure). In C, check
the generated success indicator and error output. For consuming `Result`
calls, the ownership count tells you which inputs Rust took even on failure.

For concurrent `storageTotalLen` calls, remove the 0.5.1 check for
`"closed native handle"`. A stale owner can fail native pointer validation,
or Kotlin can reject it before JNI when it shares an address with the owner
returned by `take()`. Both paths call `onError`. Treat the message as a
diagnostic. For example, `storageTotalLen(a, b, c) { -1L }` reserves a
negative result for any binding failure. It does not identify the cause.
Use the owner returned by `take()` for subsequent reads and
close it when finished. The [concurrent covertest](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/StorageRaces.kt)
checks both paths and reuse of the live owners.

## Run both checks

Use a full clone on x86-64 Linux, default features and Cargo target directory,
Rust (tested with 1.93 and 1.101), C and C++ compilers, Python 3, JDK 17 and
Kotlin 2.1.0 on PATH.
Run from the repository root. First build both 0.5.1 libraries in isolation
and exercise the [old Kotlin API](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-kotlin/kotlin/generated/io/prebindgen/perftest/storage.kt#L19-L53)
and C header. Both checks should exit zero.

<details>
<summary>Build and run the 0.5.1 callers</summary>

```sh
set -eu
old=$(mktemp -d)
git archive 5e149f869710dfb71162c5af854c20e3ccb44cef | tar -x -C "$old"
(
  cd "$old"
  cargo build -p example-cbindgen -p perftest-kotlin
  cc -std=c11 -Iexamples/example-cbindgen/include -x c - -Ltarget/debug \
    -lexample_cbindgen -Wl,-rpath,"$PWD/target/debug" -o check-foo <<'C'
#include "example_flat_x86_64.h"
#include <assert.h>
int main(void) { assert(foo_get_id(foo_new(UINT64_MAX)) == UINT64_MAX); }
C
  ./check-foo
  cat > Read.kt <<'KT'
import io.prebindgen.perftest.*
import io.prebindgen.perftest.storage.*
fun main() {
    val fail = JniErrorHandler<Nothing> { error("native error: $it") }
    storageNew(fail).use { s ->
        check(storageGet(s, fail) == null)
        val p = Payload(42, -1, 3.5, false, null)
        storagePutByTake(s, p, fail)
        check(storageGet(s, fail) == p)
        val next = p.copy(id = 7)
        storagePutByTake(s, next, fail)
        check(storageGet(s, fail) == next)
    }
}
KT
  k=examples/perftest-kotlin/kotlin
  kotlinc "$k/generated" "$k/io/prebindgen/perftest/NativeLibrary.kt" Read.kt \
    -include-runtime -d check.jar
  java -Xcheck:jni -Djava.library.path=target/debug -jar check.jar
)
```

</details>

For the new callers, run the following from the checkout containing this guide.
The [extractor](extract_migration.py) reads only examples marked with a
`migration` comment. It checks the cleanup helper against the stock test,
then writes the C and storage examples into a fresh copy of
[the tested revision with visible C records](https://github.com/milyin/prebindgen/tree/3b4702c0ee2f3cb368373fc87e0d507754c0e870).
The [output lookup](migration_output.py) matches each workspace package ID
from `cargo metadata` to the `out_dir` reported by this build's
`build-script-executed` message. It checks for the header and Kotlin sources
before either compiler runs.

Both runs should return zero. C checks `UINT64_MAX` and Kotlin checks absence,
then IDs 42 and 7 with the other fields unchanged.

<details>
<summary>Build and run the migrated callers</summary>

```sh
set -eu
new=$(mktemp -d)
git archive 3b4702c0ee2f3cb368373fc87e0d507754c0e870 | tar -x -C "$new"
python3 docs/extract_migration.py "$new"
lookup="$PWD/docs/migration_output.py"
(
  cd "$new"
  cargo build -p example-cbindgen -p perftest-kotlin \
    --message-format=json-render-diagnostics > build.jsonl
  include=$(python3 "$lookup" example-cbindgen < build.jsonl)
  kotlin=$(python3 "$lookup" perftest-kotlin < build.jsonl)
  cc -std=c11 -I "$include" read.c \
    -Ltarget/debug -lexample_cbindgen -Wl,-rpath,"$PWD/target/debug" -o check-foo
  ./check-foo
  kotlinc "$kotlin" \
    examples/perftest-kotlin/kotlin/io/prebindgen/perftest/NativeLibrary.kt \
    Read.kt -include-runtime -d check.jar
  java -Xcheck:jni -Djava.library.path=target/debug -jar check.jar
)
```

</details>

For the [boundary suite](../examples/check.py), run `cargo build --workspace` then
`JAVA_OPTS="-Xms128m -Xmx1g" python3 examples/check.py` for the stock callers.
Expect `example-cbindgen PASS`, `perftest-kotlin PASS` and a zero exit.
The latter also tests callback recovery and deliberately reports
`expected retained Payload callback failure`.
