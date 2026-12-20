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

```rust
use prebindgen_c::{fun, Cbindgen};
use syn::parse_quote as pq;

fn main() {
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let api = Cbindgen::builder()
        .source(example_flat::PREBINDGEN_OUT_DIR)
        .prefix("example")
        .opaque_ptr("foo", pq!(Foo))
        .function(fun!(foo_new)).panic()
        .function(fun!(foo_get_id)).panic()
        .build().unwrap();
    api.write_rust(out.join("bindings.rs")).unwrap();
    api.write_header(out.join("bindings.h")).unwrap();
}
```

Replace `foo_get_id(foo_new(UINT64_MAX))` with the [smoke client's](../examples/example-cbindgen/c/smoke.c)
prefixed calls. Compile against this build's `bindings.h` and link `example_cbindgen`.

```c
#include "bindings.h"
#include <assert.h>

int main(void) {
    example_foo *foo = example_foo_new(UINT64_MAX);
    uint64_t id = example_foo_get_id(foo);
    assert(id == UINT64_MAX);
}
```

**ABI change.** The visible `foo_t` value becomes an opaque owner. Rust still
takes `Foo` by value, so the getter consumes the pointer. Never reuse or drop
it afterwards. If you skip the getter, call `example_drop_foo(foo)` once.
This path cannot provide direct field access or preserve copies of the old struct.

`.panic()` selects abort on binding failure for the preceding non-`Result`
export. The [C contract](../examples/example-cbindgen/generated/bindings.h)
requires live, correctly typed pointers and valid tags and transfers. Validate
before calling. Invalid tags or aliased transfers that previously produced
recoverable errors can now cause undefined behavior.

## Kotlin — read the first payload and close Storage

Keep the [0.5.1 package and loader](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-kotlin/build.rs#L24-L57)
and both `ptr_class!(Storage)` and `data_class!(Payload)`. The [old single-payload caller](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-kotlin/kotlin/io/prebindgen/perftest/Bench.kt#L141-L155)
can keep calling `storagePutByTake` and reading a nullable `Payload`. Move the
`fun!` import from `prebindgen_registry` to `prebindgen_jni`. The following
build script selects just those functions and the constructor from the
[current Rust source](../examples/perftest-flat/src/lib.rs).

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
use the Rust parameter names in camelCase. The current source omits `Payload.label`, so remove the fifth argument for an unlabeled
payload. A caller that needs labels cannot use this reduced example as-is.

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
It expands `Payload` with `payload_new` and `payload_to_struct`, so
`storageGet(s) { id, seq, value, flag -> ... }` receives four nullable fields.
Its [storage_put_opt](../examples/perftest-flat/src/ext.rs) appends when present.
Keep the declarations above if the caller relies on replacement.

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

## Handle failures

These Kotlin calls still accept a `JniErrorHandler` as `onError`.
Omitting it selects the new throwing default (`IllegalArgumentException`).
For [Rust Result returns](../README.md#result-returns), distinguish Kotlin
`onError` (domain error) from `onBindingError` (binding failure). In C, check
the generated success indicator and error output. For consuming `Result`
calls, the ownership count tells you which inputs Rust took even on failure.

## Run both checks

Use a full clone on x86-64 Linux, default features and Cargo target directory,
Rust (tested with 1.93), C and C++ compilers, Python 3, JDK 17 and Kotlin 2.1.0 on PATH.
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
It checks the cleanup helper against the stock test, then extracts the C and
storage snippets into a fresh copy of
[the tested develop revision](https://github.com/milyin/prebindgen/tree/da931f3dbf041cfa6f9765da19aa9863a4a55323).
Both runs should return zero. C checks `UINT64_MAX` and Kotlin checks absence,
then IDs 42 and 7 with the other fields unchanged.

<details>
<summary>Build and run the migrated callers</summary>

```sh
set -eu
new=$(mktemp -d)
git archive da931f3dbf041cfa6f9765da19aa9863a4a55323 | tar -x -C "$new"
python3 - "$new" <<'PYTHON'
import pathlib, re, sys
guide = pathlib.Path("docs/migration-0.6.md").read_text()
files = ["examples/example-cbindgen/build.rs", "read.c",
         "examples/perftest-kotlin/build.rs", "Read.kt"]
*blocks, cleanup = re.findall(r"^```(?:rust|c|kotlin)\n(.*?)^```", guide, re.M | re.S)
test = pathlib.Path("examples/covertest-kotlin/kotlin/io/prebindgen/covertest/OwnedRecords.kt")
assert cleanup in test.read_text()
assert len(blocks) == len(files)
for name, code in zip(files, blocks):
    pathlib.Path(sys.argv[1], name).write_text(code)
PYTHON
(
  cd "$new"
  cargo build -p example-cbindgen -p perftest-kotlin
  cc -std=c11 -I target/debug/build/example-cbindgen-*/out read.c \
    -Ltarget/debug -lexample_cbindgen -Wl,-rpath,"$PWD/target/debug" -o check-foo
  ./check-foo
  kotlinc target/debug/build/perftest-kotlin-*/out/kotlin \
    examples/perftest-kotlin/kotlin/io/prebindgen/perftest/NativeLibrary.kt \
    Read.kt -include-runtime -d check.jar
  java -Xcheck:jni -Djava.library.path=target/debug -jar check.jar
)
```

</details>

The globs assume a fresh build. For an existing target directory, read each
`out_dir` from Cargo's `build-script-executed` JSON messages as in the
[boundary suite](../examples/check.py). Run `cargo build --workspace` then
`JAVA_OPTS="-Xms128m -Xmx1g" python3 examples/check.py` for the stock callers.
Expect `example-cbindgen PASS`, `perftest-kotlin PASS` and a zero exit.
The latter also tests callback recovery and deliberately reports
`expected retained Payload callback failure`.
