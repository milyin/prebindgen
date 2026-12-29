# prebindgen: source models and multi-language bindings

prebindgen generates C and JNI/Kotlin bindings from annotated Rust source.
`Flat<S>` owns the Rust source structure. `S: Schema` chooses the types of data
attached to its module, types, functions, parameters, returns, fields and variants.
Flat neither interprets those attachments nor defines conversion operations.

```text
#[prebindgen] source + build.rs declarations
        ↓ language builder selects sources and attaches configuration
Flat<CSchema> / Flat<JniSchema>: configured bindings and type defaults
        ↓ adapter::resolve(flat): choose concrete conversion operations
The same source owners with resolved binding recipes
        ↓ adapter::compile(flat): build converters
The same source owners with prepared bindings
        ↓ adapter::generate(&flat)
Rust wrappers + C header / Kotlin files
```

Each source type has one entry in `Flat.types`; its `definition` owns any captured
record, enum or opaque declaration. Each source function owns its one signature
and callable path. Language adapters attach zero or more exports to that function.
Each export has its own argument and result conversions, so two exports of one
Rust function can use different foreign representations without copying the
source function. Function-local choices replace defaults attached to source types.

Conversion trees, wire descriptions and compilation live in libraries above Flat.
Those trees describe how a value crosses a boundary; they reference source
constructors, getters and fields rather than repeating their source definitions.

## Examples

Upgrading an existing build script? Follow the [0.5.1 to 0.6.0 migration guide](docs/migration-0.6.md)
for tested C and JNI/Kotlin callers.

The generator supports source capture and source reading. Class, package, and
conversion declarations use the builder API.
Import shared declaration types and macros directly from
`prebindgen-declarations` (`prebindgen_declarations` in Rust imports).

The workspace contains eight Rust example crates. The table lists active
boundary examples. Some legacy declarations remain commented in the source
and build scripts. They describe fixture paths still to migrate, and their
comments may predate support for the same shapes in other fixtures.

Language-adapter authors can start with the separate
[minimal public-API adapter](examples/adapter-minimal/README.md). It compiles and
runs emitted Rust for scalar, unit, optional and collection calls. Scalar mode
also checks the diagnostic for unsupported optional input. Pull request CI runs
this separate workspace explicitly. The [adapter guide](docs/declaration-codec.md)
explains how to extend it.

| Example | Currently active |
|---|---|
| [example-flat](examples/example-flat) | Calculator/Error aliases, Caption, Drawing, Note, Foo and Labelled |
| [example-cbindgen](examples/example-cbindgen/build.rs) | Calculator handles, converted and direct C records, nested ownership and loans |
| [perftest-flat](examples/perftest-flat) | Payload scalar fields, Stamp, Summary, Unsigned, BlobValue and Report projections |
| [perftest-c](examples/perftest-c/build.rs) | Storage, retained per-item and batch callbacks, strings, BlobValue transfer, Report constructor selectors and label/pointer outputs, named constant getters |
| [perftest-kotlin](examples/perftest-kotlin/build.rs) | Payload construction and projection, Storage ownership, and reusable per-item and whole-batch callbacks through JNI |
| [covertest-kotlin](examples/covertest-kotlin/build.rs) | Data-class and enum conversions, optional and collection values, callback delivery and return failures, handle ownership, selectors, custom converters and lazy constants |
| [covertest-helpers](examples/covertest-helpers) | Renamed conversion helpers for the C and Kotlin seconds-to-microseconds examples |
| [emitcheck](examples/emitcheck/build.rs) | Compiles a JNI callback that projects optional keys, bytes and text through plain, boxed and Cow fields |

The [C per-item example](examples/perftest-c/c/retained_items.h) registers one
handler with `perftest_payload_handler_new`. Each `perftest_storage_callback`
call visits the stored rows in order and skips empty storage. Rust borrows each
`Payload` during delivery and `payload_to_struct` copies its four scalar fields
for C. There is no row to free. Keep the context alive until
`perftest_drop_payload_handler` calls its drop function once. Storage remains
usable until `perftest_drop_storage`.

The perftest clients register a batch handler once. Each `storage_callback_vec`
call delivers the entire stored batch, including an empty batch. Kotlin receives
a `List<Payload>`. The C declaration explicitly copies the borrowed slice with
`.field_self_cloned()`. The callback owns the resulting rows and releases each
delivery with `perftest_payload_vec_handler_new_f_arg0_free`. Dropping the
handler releases its callback context separately.

For five fields, the [labelled C example](examples/perftest-c/c/retained_labelled.h)
borrows a direct record or slice, including each optional boxed string, only
during the callback. See the [migration and cleanup rules](docs/migration-0.6.md#c--retain-callbacks-for-records-with-optional-labels).

Source selection happens before subset validation. Automatic dependency discovery
follows unqualified declared type names and `dependency::Type` paths matching a
captured crate. Other qualified paths need explicit selection by name, for example
with `ptr_class!(Foo)` or `.opaque_ptr("foo", syn::parse_quote!(Foo))`; an already
parsed `Flat` model can also include them. Unbound data-carrying enums, callbacks,
collections and functions can stay in the source crate. Both annotated flat
examples test that the entire captured surface parses. Each adapter validates
conversion support for the declarations it selects.

The C and Kotlin smoke clients exercise the active declarations. The Kotlin
perftest registers a unit callback once and verifies that the same handler
continues delivery after a reported exception. Non-unit callback failure
behavior is exercised separately in the Kotlin covertest. The smoke clients
cover fixture boundaries. Downstream compatibility and performance require
their own checks. Builds use `OUT_DIR`. The repository also commits
[review snapshots](examples/GENERATED.md).

Named flat objects must have nonzero Rust size, including opaque aliases and
records delivered as fields. The model emits compile-time size assertions for
all selected named types; adapters must emit these guards. This checks actual
Rust layout, including hidden or nested zero-sized types. Unit results remain
supported. The active `Archive` fixture stores an optional summary and exercises
a borrowed result in C and an explicit owned copy in Kotlin.

## Supported generator API

Both `Cbindgen::builder()` and `JniGen::builder()` accept the 0.5.1 source
chain. Add each crate to both `[dependencies]` and `[build-dependencies]` with
the same features and dependency name. For example, with
`cov_helpers = { package = "covertest-helpers", path = "../covertest-helpers" }`
in both sections, use the following chain on either builder.

```rust,ignore
.source(perftest_flat::PREBINDGEN_OUT_DIR)
.source_named(cov_helpers::PREBINDGEN_OUT_DIR, "cov_helpers")
```

Repeated calls now append directories. If you relied on a later `.source()`
replacing an earlier one on develop, keep only the intended call. Each crate
needs a distinct Rust name. Selected names must be unique across captures,
regardless of order. The [C](examples/perftest-c/build.rs) and
[Kotlin](examples/covertest-kotlin/build.rs) examples register the same crates
in opposite orders. Both call `perftest_flat::canonical_millis_echo` between
`cov_helpers::millis_from_seconds` and `cov_helpers::millis_to_micros`.
For manual input, use JNI `.items(...)`, JNI `.flat(...)` or C
`Cbindgen::new(flat)` without registering directories.

JniGen supports `source(...)` or `items(...)`, `package!`, `ptr_class!`, `data_class!`, `enum_class!`, `fun!`,
`.name()`, package prefix and native initialization. `build()` returns `JniGen`;
`write_rust` resolves relative paths under `OUT_DIR` and returns the written path;
`write_kotlin` returns the written paths. Settings may follow declarations.

`convert!` selects a domain type's canonical foreign value in both adapters:

```rust,ignore
.convert(convert!(Millis)
    .input(fun!(millis_from_long))
    .output(fun!(millis_value)))
.convert(convert!(Percent).input(try_from!(i32)).output(try_into!(i32)))
```

An input helper takes one representation and returns the domain value, optionally
through `Result`. An output helper takes the domain value or its shared reference
and returns the representation, optionally through `Result`. `from!`/`into!` and
`try_from!`/`try_into!` use Rust's conversion traits. Directions are independent;
using an undeclared canonical direction requires an explicit boundary override.
Kotlin data-class properties, options, collection elements and callbacks use the
same value conversion. C's native whole-vector owners retain their representation;
explicitly expanding a sequence applies the element conversions.

For a fixed-width integer representation up to 64 bits, `.valid_range(min..=max)`
declares the inclusive domain of the conversion. JNI checks incoming values before
calling the input helper and checks outgoing values after the output helper.
An optional scalar can use an excluded integer for absence. For example,
`.valid_range(0u64..=u64::MAX - 1)` leaves `u64::MAX` available for `None` in one
primitive JNI `long`. Kotlin exposes `ULong?` and routes a present value that
collides with the sentinel through the binding error handler. Trusted C retains
its existing ABI and representation preconditions.

Local overrides use the same declaration:

```rust,ignore
fun!(echo).expand_param("value", convert!(Millis).input(from!(i32)))
fun!(echo).expand_return(convert!(Millis).output(into!(i32)))
```

Local trees override type-wide boundary expansions, which override canonical
conversions. Record properties and a conversion's representation use canonical
values independently of boundary expansions. Conversion failures use the existing
binding-error policy; source-function `Result` errors retain their typed channel.
Borrowed inputs require their native representation or explicit reconstruction.
A consuming output conversion cannot convert a borrowed source; use a helper taking
`&T`. No cloning or reconstruction is implicit. See the
[conversion design and ownership rules](docs/investigations/canonical-values/README.md).

Flat supports call-scoped shared/exclusive references, optional borrows and
borrowed getter results. Placeholder reference lifetimes (`&'_ T`) normalize to
elided spelling in signatures and conversion declarations. Named lifetime
binders, lifetime-bearing records and general reference-element collections
remain outside this stage; accepting a source shape does not promise that every
adapter can represent it.

C and JNI compose a source `Box<T>` with the conversion for its sized payload.
For example, `Box<Option<Box<String>>>` exposes the same Kotlin `String?` as
`Option<String>`. Rust input construction allocates the outer box even for
`None` and the inner box only for `Some`. An owned output can move its payload
out of the box. A shared field such as `&Box<Option<Key>>` exposes a shared
optional key, so an owning handle still requires an explicit copy. A source
box alone requests neither a foreign handle nor a clone. C can expose a
writable byte view from an owned `Box<&mut [u8]>`. A shared borrow of that
box cannot grant exclusive access. Unsized box payloads
such as `Box<str>` require an explicit source conversion.

JNI can read either arm of `Cow<'_, T>` or `Cow<'static, T>` while the Cow is
alive. For example, `Cow<str>` produces a Kotlin string, `Cow<[u8]>` a byte
array, and `Cow<[i32]>` a list of integers. Sized payloads need a conversion
that accepts a shared borrow. Options, collection rows and callback arguments
preserve this rule. The source can allocate for `Cow::Owned`. Encoding text
or bytes adds no intermediate Rust owning copy.

Cow inputs require an explicitly selected source constructor or conversion.
Collection inputs cannot contain references or inferred-lifetime Cows through
`Option` or `Box` layers. The decoded elements must outlive the storage used
to construct each row. Use owned elements or an explicit constructor returning
`Cow<'static, T>` for these inputs.

C also requires an explicit owner or conversion for Cow outputs. A constructed
Cow with an inferred lifetime cannot back an escaping C loan, even inside a box.
Select an owning output copy when the source view could refer to decoded
temporary storage. Mutable Kotlin value inputs require a native handle that
preserves updates. Existing native-handle mutation and direct C loans retain
their behavior.

Public Kotlin function parameters use the Rust source names in camelCase. For
example, `gcResourceNew(id = 1uL, value = 42uL)` uses `id` and `value` rather than
internal wire identifiers. Constructor and record expansions add component names,
such as `pointX` and `pointY`; a data-class object or collection keeps its outer
parameter name. Optional expansions use `present`, with `some` for nested optional
payloads; selector expansions use `variant` and their explicit arm indices.
Names follow the effective conversion after type-wide defaults and local
overrides. Ordinary Kotlin identifiers are emitted without backticks. All Kotlin
keywords, including soft keywords, and names containing characters outside
Kotlin's identifier grammar are escaped using the same rule everywhere.
Colliding names and names reserved by generated code receive stable hash suffixes derived from their
source parameter and component path. Existing named calls using wire identifiers
must adopt these public names; positional argument order is preserved.
Naming adds no runtime statements and keeps native wire identifiers separate.

Required Kotlin input values are non-null: for example, Rust `&Session`, `&str`
and `impl Fn()` become `Session`, `String` and a non-null callback interface.
Actual optional values and reference slots belonging to inactive expansion arms
remain nullable. `Option<Vec<T>>` makes the list nullable; its elements stay
non-null unless `T` is itself optional.

Kotlin rejects required null arguments at compile time. Java can still pass null;
with standard compiler settings, Kotlin's JVM entry check throws `NullPointerException`
before the wrapper enters JNI or transfers ownership. That precondition failure
does not invoke the binding-error handler. Generic collection elements are not
checked by JVM entry assertions; Kotlin's element types enforce their contract
in source. Non-null closed handles and native conversion failures retain their
existing binding-error routing. The internal JNI reference carriers remain
nullable independently of these public declarations.

Handle inputs use one generated Kotlin preflight before entering Rust. The
wrapper snapshots handle references, groups them by their owning Rust allocation
type, and sorts each group by address for monitor acquisition. Types have stable,
collision-checked identifiers, so every wrapper takes type groups in the same
order. Shared-only groups need no alias check; groups containing moves or mutable
borrows reject overlapping accesses using the sorted addresses. Repeated shared
access to the same wrapper remains valid. Kotlin then encodes exactly those
snapshots under the locks. Native pointer, length and value validation remains.
Ordinary arguments and callback return values use the same policy, including
nested collections. Conflict rejection before JNI leaves ordinary input owners
with their caller; a later conversion failure may consume a prefix.

Native JNI decoding does not repeat handle alias validation. Custom conversion
plans must expose matching native allocation types, access modes and prepared
Kotlin handle inputs; incomplete plans fail generation. Internal JNI entry points
require the generated wrappers' preflight, locking and ownership protocol.
Regenerate and deploy the Kotlin and native bindings together. This does not add
protection for same-thread callback reentry that violates an active Rust borrow.

`ptr_class!(Query).gc_managed()` opts that handle class into automatic cleanup
of abandoned wrappers through `java.lang.ref.Cleaner` (Java 9 or newer, or a
runtime providing that API). Explicit `close()` still releases immediately;
`take()` transfers ownership to a new wrapper, and consuming native calls cancel
cleanup on the consumed wrapper. The Cleaner action retains only a separate
atomic release state and the generated native destructor, never the wrapper.
This policy also applies to handles delivered through callbacks and collections.
Registration allocates additional JVM objects per opted-in wrapper. Borrowed
calls keep the existing pointer reads and handle locks; ordinary classes do not
register Cleaner actions. Automatic cleanup is asynchronous and is not
guaranteed before JVM exit, so use explicit `close()` for timely release.
Destruction runs on a shared Cleaner thread, so a blocking destructor delays
other automatic cleanup. Callback-return constructors may move managed handles,
but cannot borrow them: the current raw callback-return protocol does not retain
the Kotlin owner while Rust constructs the result. Such configurations produce
a generation error; plain explicitly managed handles retain their existing API.

The declaration layer also supports `expand_param!` constructor/identity variants,
`expand_return!` getter/identity outputs, `.fields(fields!(...))` with per-field
output overrides, and per-function overrides. These build converters directly
in slots before generating wrappers. The migrated C and JNI examples exercise
Report constructor/handle input variants and `.fields(fields!(report_to_struct)).field_self()` output delivery.
Non-bulk collection outputs use immutable JVM row holders with primitive fields.
Rust constructs each row with one cached JNI constructor call; Kotlin reconstructs
public values after the native call. Rows exceeding the JVM constructor limit
(254 parameter slots, with `Long`/`Double` counting twice) retain array storage.
Row classes and field IDs are registered once during `JNINative` initialization,
after `set_jni_native_init(...)`; load the native library before accessing this
object when loading it externally. Registration retains classes for the native
library's lifetime, including calls from native workers.

For Android builds with R8/ProGuard, save `generated.proguard_rules()` as a `.pro`
file and include it in `consumerProguardFiles` or `proguardFiles`, alongside the
project's existing JNI rules. These generated rules preserve the raw row
constructors and fields used by native code.

Kotlin `data_class!(T)` emits a data class for a public named-field Rust record.
Supported fields include scalars, `String`, vectors, fixed arrays, other declared
data classes and declared opaque handles. Records without handle fields support owned inputs
and outputs as ordinary Kotlin values, without `close()`. Nested classes
may be declared in any order and in different packages; `.name(...)` changes the
Kotlin class name. Equality, hashing and display use array content for
primitive arrays, including those nested in lists such as `List<LongArray>`. List order
matters. Arrays remain mutable, and Kotlin's generated `copy()` is shallow.

```rust,ignore
.package(package!("model")
    .class(data_class!(Stamp))
    .class(data_class!(BlobValue))
    .fun(fun!(blob_value_echo)))
```

Explicit input/output expansions still override the default representation.
A data-class leaf inside an expansion remains one Kotlin value; an explicit
`.fields(...)` projection still delivers separate field outputs. The covertest
uses data classes for `BlobValue`, `Unsigned`, `Stamp`, and additional test records, including nested values,
selector alternatives, combined outputs, and package/class renaming.

Data classes currently require owned occurrences and at least one field.
Records containing handles require explicit input ownership declarations, as shown below.
Declare member handle types with `ptr_class!`. Kotlin callers close each handle member;
the data class has no collective `close()`, and `copy()` shares handle objects.

Named input fields configure construction of a Rust record. JNI can either expose
those fields as separate Kotlin parameters (`variant_fields`) or receive a declared
Kotlin data-class instance (`variant_record`). The latter explicitly consumes owned
handle fields; it never infers a clone. Select a copying constructor for a field
that must remain usable by the caller:

```rust,ignore
use prebindgen_jni::{expand_param, expand_return, fields, fun, param_fields, prelude::*};

.expand(expand_param!(Row).variant_record(param_fields!()
    .field("observed", expand_param!(Handle).variant(fun!(clone_handle)))))
.package(package!().fun(fun!(accept_rows).expand_param("rows",
    expand_param!(Vec<Row>).element(expand_param!(Row).default()).bulk())))
```

Here `clone_handle(&Handle) -> Handle` is an explicitly selected source helper.
Unspecified grouped fields keep their canonical Kotlin property representation;
expanded fields inherit their configured input defaults. A grouped field override
must still accept the declared property's Kotlin type. For example, a constructor
accepting `Long` cannot consume a `Handle` property. Configure nested handle-bearing
records with their own record declarations.

Constructor and getter helpers accept occurrence-local conversions. Other calls
and type defaults retain their settings:

```rust,ignore
expand_param!(Envelope).variant(fun!(envelope_new)
    .expand_param("rows", expand_param!(Vec<Row>)
        .element(expand_param!(Row).variant_record(param_fields!())).bulk()))

expand_return!(Owner).field(fun!(owner_child)
    .expand_return(expand_return!(Child).field_self_cloned()))

// Decompose this record directly, without creating an accessor function.
expand_return!(Envelope).fields_into(fields!()
    .field("rows", expand_return!(Vec<Row>).field_self()))
```

`param_fields!()` names incoming record or enum-variant fields. `fields!()` names
returned fields of the source record itself; `fields!(getter)` still selects an
accessor's returned fields. `fields_into` moves the record fields, while `fields`
observes them. A borrowed occurrence cannot satisfy `fields_into`.

JNI collection and optional declarations compose at the selected level with
`element(...)` and `optional(...)`. Output `element` preserves automatic bulk
selection; `element_objects(...)` explicitly selects ordinary object delivery.
`bulk()` packs the declaration on which it is selected. These choices apply to
function parameters/results and, with their directions reversed, callback
arguments/results. `default()` inherits an occurrence's configured conversion;
`variant_self()`/`field_self()` select its canonical value representation.

For payload enums, `enum_fields` expands tags and fields; `enum_value` selects a
declared Kotlin sealed value. Both accept named variant-field overrides, inherit
unspecified fields and validate variant/member names. Constructor alternatives
remain `.variant(fun!(...))`:

```rust,ignore
expand_param!(Event).enum_value([
    ("Packet", param_fields!().field("owner",
        expand_param!(Handle).variant(fun!(clone_handle))))
])
expand_return!(Event).enum_fields([
    ("Packet", fields!().field("timestamp", convert!(Timestamp).output(fun!(timestamp_millis))))
])
```

Output ownership is explicit in the existing expansion hierarchy:

- `.field_self_cloned()` explicitly permits owning copies while preserving the
  source. Handle fields are cloned into independent owning handles and require
  Rust `Clone`; foreign value representations copy their observed leaves.
- `.field_self_into()` moves the value and all nested fields without cloning.
- `.project_self(Projection::owned().field("details", Projection::borrowed()))`
  moves fields except the explicitly borrowed `details` subtree. Overrides can nest.

The same declaration works as a type-wide default or a per-function replacement:

```rust,ignore
.expand(expand_return!(ResourceBundle).field_self_into())
.package(package!("resources").fun(fun!(resource_bundle_new).expand_return(
    expand_return!(ResourceBundle).project_self(
        Projection::owned().field("details", Projection::borrowed())))))
```

`Projection` is available from `prebindgen_declarations` and `prebindgen_jni`.
Modes propagate recursively unless explicitly overridden; they never depend on
record contents. Unexpanded data-class outputs and `field_self()` follow the
source occurrence: owned records move their fields, while borrowed records observe
them. `field_self_into()` explicitly requires an owned occurrence;
`field_self_cloned()` explicitly requests observing/copying the fields. If a record
implements `Drop`, Rust may reject moving its fields; select an explicit copy
projection instead of relying on an implicit cloning fallback. For a nested
`Drop`-bearing field, put the borrowed override on the containing record; a child
type's default does not rewrite a data-class property. Multiple owning
views are rejected: combinations that previously copied through `field_self()`
should select `field_self_cloned()` for each intended copy alongside one owning view.
Type-wide expansions of field types do not rewrite a data class's properties.

Owned `String` and `Vec<u8>` identities also transfer their storage when combined
with getter views. Getters run before that move, regardless of output order.
Multiple independent owning identities require explicit copies with
`field_self_cloned()`; adding a getter does not authorize a hidden buffer clone.

For separate field outputs, `.fields(fields!(borrowed_getter))` remains available.
`.fields_into(fields!(consuming_accessor))` requires an accessor taking `T`
and moves its returned record fields. Both support existing per-field expansion
overrides through `fields!(getter).field("name", expand_return!(FieldType)...)`.
An empty field override, such as `.field("internal", expand_return!(Internal))`,
explicitly omits that field while keeping its Rust cleanup.
These fields use their type-wide defaults when not overridden.
See the [owned sample callback migration](docs/migration-0.6.md#kotlin--move-an-owned-sample-into-a-callback)
for a consuming accessor that omits an optional owner.

Getters used by output expansions may return shared values such as `&Child`,
`&str`, `&[Row]`, `Option<&Child>` or `&Option<Child>`. A borrowed getter result
uses the referent's output defaults, so nested getters and record projections
work without cloning the owner or an intermediate object. Text and fields are
copied as required by the foreign representation. JNI opaque handle leaves require
an explicit copy projection such as `field_self_cloned()`; that projection clones
their referents into independent owning allocations and requires `Clone`. C opaque
reference leaves are loans: a getter expansion must retain its owner as described
below, or explicitly request an independent owning copy. Borrowed
results cannot satisfy an owned projection. Each getter runs once per configured
view. Ordinary conversions finish observations before consuming the owner;
C owner-backed views first place the owner in its final allocation.
These rules also apply to output projections of callback arguments.

Plain reference returns use the adapter's direct representation unless an
expansion is selected explicitly. C returns an opaque `&Child` as a non-owning
`const child *` and an opaque `&mut Child` as a non-owning `child *`, without
cloning or allocating. Optional references use null for absence. This also works
in the success value of `Result`. The C caller must
keep the referenced storage alive at a stable address and obey Rust's aliasing
rules, including exclusive access while using a mutable borrow. Never free or
pass a borrowed pointer to a consuming function. These rules also apply to direct
shared and mutable opaque C callback arguments, whose loans last only for the
callback invocation. JNI diagnoses unconfigured borrowed opaque outputs. Select
an explicit owning copy or expand the referenced value into fields.
For example, a function returning `&Child` can
use `.expand_return(expand_return!(Child).field(fun!(child_name)))` to deliver a
name instead of a child pointer/handle. Explicit borrowed projections select
independent owning copies for opaque leaves. Mutable value/collection conversions
requiring copying or write-back remain unsupported. JNI rejects mutable reference
returns.
For direct loans, reference inputs must use persistent opaque pointers or borrowed
text, byte or compatible numeric views. A reference input reconstructed from
record fields, a collection or a constructor can own temporary storage, so
generation rejects lending from such a call unless the return is explicitly
`'static`. Select an independent copy
with `.expand_return(expand_return!(Child).field_self_cloned())` when `Child: Clone`.
This check runs during generation and adds no runtime bookkeeping.

C functions take or return `&mut [T]` and `&mut [T; N]` through writable
`<prefix>_<type>_slice_view_mut` descriptors for layout-compatible integer and
floating-point types. Mutable byte slices use `<prefix>_buffer_view_mut`.
The descriptor points to the original storage. Give a fixed-array input exactly
`N` elements. Use an integer literal for `N`, including in constructor inputs.
The header shows the decimal count (for example, Rust `010` means ten).
Generation rejects symbolic lengths and expressions for mutable array inputs.
Provide initialized, aligned, writable storage in one allocation
with a byte range that fits in Rust `isize`. Keep that storage live at a stable
address with exclusive access throughout the call and until any returned loan's
last use. Release the underlying storage only through its actual owner.
An empty input can use a null data pointer.

This changes unexpanded C opaque-reference returns from owning copies to loans.
Existing C callers must stop freeing or consuming these results and retain their
source owner, or select the explicit copy projection above. Explicit `'static`
reference lifetimes are accepted on source function returns only; inputs,
callback signatures and record fields retain their elided-lifetime requirement.
The generator preserves Rust's move/shared/exclusive access in `CPointer.access`
(`Access` is re-exported by `prebindgen_c`), replacing `CPointer.mutable`. Both
move and exclusive access use mutable C pointers, but only move outputs transfer
ownership and participate in allocation cleanup. This is generation metadata;
the emitted C pointers have no extra wrapper, ownership flag or runtime tracking.

For C, an owning identity plus getter views returns the original owner and
borrowed pointers into that owner, without cloning the children:

```rust,ignore
.function(fun!(owner_new).expand_return(expand_return!(Owner)
    .field_self_into()
    .field(fun!(owner_child))))
```

With opaque `Owner`/`Child` declarations and `owner_child(&Owner) -> &Child`, the
C signature is `owner *owner_new(..., const child **out_child)`. The generated
wrapper places the owner in its final allocation before invoking the getters.
Declaring the getter before `.field_self_into()` changes the C output order, not
that placement order. `Option` and `Result` wrappers preserve these relationships.
A mutable getter taking `&mut Owner` and returning `&mut Child` produces `child *`;
it must be the only getter view, because later owner borrows could invalidate it.
Multiple shared getter views are supported. Nested/other sibling view operations
are diagnosed rather than falling back to implicit child copies.

A borrowed opaque getter output without a retained owner is rejected unless its
source reference is `'static`. Use an explicit owning conversion such as
`.field(fun!(owner_child).expand_return(expand_return!(Child).field_self_cloned()))`
if an independent copy is intended. Direct pointer outputs of references supplied
by a Rust function keep the existing borrow contract. Expanding those references
with getters also requires an explicit owning conversion for opaque children;
this includes type-wide expansion defaults and callback argument expansions. JNI retains
its owning-handle conversion and does not implement these C owner-backed loans.

Only the owner is destroyed or consumed by C; every borrowed child becomes invalid
when its owner is destroyed, moved or otherwise invalidates that child. Mutable
loans require exclusive access. The normal owner allocation has a Rust cleanup
guard until ownership transfer; children add no allocation, clone, reference count,
runtime lifetime registry or C wrapper object. Failure before or after commit
reclaims owning allocations and never destroys borrowed children separately.

A borrowed occurrence cannot satisfy an owned projection. Unknown field overrides
and duplicate consuming views are rejected. Without a retained output allocation,
observing getters run before consuming views regardless of declaration order. Rust checks `Clone` requirements and rejects
field moves from records implementing `Drop`. Native conversion or delivery failure
drops unpublished resources; Kotlin delivery failure closes transferred handles,
including nested members. Inputs containing handles use explicit record-field declarations.

Reference fields, data-class aliases, recursive records and invalid Kotlin field
names are rejected with generation errors. Use `.method(...)` for instance calls.
Direct `jobject` input remains unsupported. Field layouts use their declared
value types; type-wide expansions apply to boundary occurrences, not to the
properties inside a data class. Borrowed projections clone strings and byte
vectors; owned projections move them. The shared helpers `record_output` and
`record_output_owned` implement the respective access modes. `Option` fields are
supported. Fixed-size array fields use the same Kotlin types and input length checks
as standalone fixed arrays. The default mapping for an owned or shared fixed
array also applies when packing the whole value with `.bulk()`.

| Rust element of `[T; N]` | Kotlin type |
| --- | --- |
| `i8`, `u8` | `ByteArray` |
| `i16`, `u16` | `ShortArray` |
| `i32`, `u32` | `IntArray` |
| `i64`, `u64` | `LongArray` |
| `f32` | `FloatArray` |
| `f64` | `DoubleArray` |
| `bool` | `BooleanArray` |

For example, pass `intArrayOf(1, 2, 3, 4)` for `[i32; 4]`. Unsigned elements
use the signed carrier's raw bits, so `longArrayOf(-1L, 0L)` represents
`[u64::MAX, 0]`. A wrong length reaches the binding error handler.
Bring array-length constants into scope where the generated Rust is included.
Other fixed arrays and explicit element conversions use lists. Vectors and
slices keep their existing representations, including `ByteArray` for bytes.

The low-level `JniCodec::raw()` ignores data-class declarations and binds
records as handles. Using it in an `on_configure(...)` callback for a type declared only as a data class
therefore fails with a missing handle-class error unless an explicit expansion
replaces that slot. Use data-class declarations for automatic value-record conversion.

C uses `Cbindgen::builder().source(...)`, `.expand(...)`, `.function(fun!(...))`,
`.prefix(...)` and `.opaque_ptr(name, type)`. Opaque declarations generate distinct
C pointer types and typed destructors. Its old naming and cbindgen postprocessing
settings remain commented out in the example manifests.

### Kotlin interfaces on generated classes

On `ptr_class!`, `data_class!`, `enum_class!` and `sealed_class!`,
`.interface()` emits an interface in the class file named after the final
class plus `Api`. Use `.interface_name("PriorityKind")` to enable it with a
literal short name. The contract contains the converted instance methods and
properties. Companion factories and variant-specific fields stay on their
declaring types. Overrides inherit default arguments from the interface.

Choose an interface name that leaves `AutoCloseable` and generated JVM file
facades available. For example, a method on `Key` adds file-level helpers to
`Key.kt`, so Kotlin uses `KeyKt` in that package. A sealed type with handle
owners already inherits `AutoCloseable`. Declaring it explicitly still emits
the close obligation once.

Add `.implements("CovResource")` for a same-package SDK interface or use a
fully qualified name. Repeat for multiple interfaces. This also works alone
for markers and independent defaults. To call generated members from SDK
defaults, extend the generated interface and compile both sources together.
See the [SDK migration and ownership examples](docs/migration-0.6.md#kotlin--extend-generated-interfaces-in-your-sdk).

## Exported constants

Mark public Rust constants with `#[prebindgen]` and select them in the binding
builder. C's `Cbindgen::constant("LIMIT")` emits a nullary getter such as
`uint64_t pb_limit(void)`. Rust evaluates the value in the source crate, so
the initializer can use private constants or const functions.

Kotlin's `package!().constant(constant!(LIMIT))` emits a typed top-level
`val`. Use `.fun(fun!(read_limit))` for a captured nullary function,
`.with(type, path)` for a binding-local nullary function, or
`.expr(type, expression)` for a binding-local Rust expression. In the last
two forms, pass the Rust type explicitly. With one directory the crate's public
names are in scope inside the expression. With multiple directories, qualify
names explicitly, for example `perftest_flat::COVER_TAG`. Kotlin
evaluates the property on first access and caches the first successful result.
The property must yield a single non-handle value. Use a function for
`Result` or handle-owning outputs.

## Preparation and generation APIs

Builders prepare one binding model, then emit from that model:

```text
Source + declarations -> builder.configure(): Flat<CSchema> or Flat<JniSchema>
       -> adapter::resolve(flat): resolved call recipes on each export
       -> adapter::compile(flat): prepared converters on each export
       -> generate(&flat): Rust and C/Kotlin
```

The language adapters own both configuration and resolved operations. C uses
`CInput`/`COutput` with `CBindings`/`CSchema`; JNI uses `JniInput`/`JniOutput`
with `JniBindings`/`JniSchema`. Prepared values use `CInputConverter`/`COutputConverter`
or `JniInputConverter`/`JniOutputConverter`. Input operation sets implement
`InputOps`; output sets implement `OutputOps`, so swapping them is a type error.
Both directions always put input operation sets before output operation sets.

Configuration uses `JniInputConfig` / `JniOutputConfig`, or `CInputConfig` /
`COutputConfig`. Final trees use `JniInput` / `JniOutput` or `CInput` / `COutput`.
All are aliases for `InputNode<InOps, OutOps>` and `OutputNode<InOps, OutOps>`.
Each adapter defines metadata for leaves, unary nodes, branches and arrows; node
fields hold those metadata types directly. An arrow's domain reverses direction,
and its codomain keeps the enclosing direction.

Configuration-only metadata variants have a `Config` prefix. Their payloads are
parameters of the adapter's enums: configuration operation sets select concrete
payloads, while final operation sets use `Infallible`. For example,
`CInputBranch<(), CVariantFields>` admits `ConfigEnumFields` and
`ConfigVariantFields`; plain `CInputBranch` cannot construct either variant.
Defaults and constructor discovery are configured leaf operations. There is no
shared `Request` variant, phase marker, or declaration dictionary to translate.

The
`expand_param!`, `expand_return!`, and `fields!` builders write those trees;
`.expand(...)` registers type defaults and function `.expand_param(name, ...)` /
`.expand_return(...)` replace them. For example:

```rust,ignore
.expand(expand_param!(KeyExpr).variant(fun!(keyexpr_new)).variant_self())
.expand(expand_return!(Error).field(fun!(error_message).name("message")))
.package(package!().fun(fun!(echo)
    .expand_param("key", expand_param!(KeyExpr).variant_self())
    .expand_return(expand_return!(KeyExpr).field_self())))
```

`DeclJniExpandParam`, `DeclJniExpandReturn`, and `DeclJniFields` (and C equivalents) are typed builders over
these same trees; there is no separate expansion tree to resolve later. They
convert into preparation trees when registered. Explicit getter names stay in the
prepared wire metadata and label Kotlin build/fold callback parameters and
domain-error callback arguments. Duplicate names are rejected during generation.
C rejects named getter views; its return packet fields remain positional. Direct `JniInputConfig` / `JniOutputConfig` trees (or C equivalents) remain available
through `.input(...)` and `.output(...)` for generator-author preparation and compiler tests.
Ordinary binding manifests use the declaration builders.
Resolution applies project choices and language representations, resolves source
constructor/getter references, and expands optional, sequence and record operations.
Resolution returns `ResolvedInput<C>` or `ResolvedOutput<C>` for each occurrence,
using the codec's operation types. The C and JNI adapters name their resolved
trees `CInput`/`COutput` or `JniInput`/`JniOutput`. All configuration-only variant
payloads are uninhabited in these types, including nested callback domains.
`compile_input` and `compile_output` accept only these final trees and return the
converter. `ConfiguredCall` stores source-ordered argument choices and the complete
result policy for one export. `resolve_call` resolves these choices into a
`ResolvedCall`; `compile_call` builds a `PreparedCall`. A supplied native converter
moves through these stages unless a local recipe explicitly replaces it.
An explicit subtree can be
embedded in a configuration tree with `.map_into()`; source-dependent
normalization still applies. Sequence returns carry an explicit
`SequenceDelivery::Value` or `Callback` choice; codecs receive that choice rather
than inferring it from generated wire names. Both stages
read source facts from the same `Flat`; the instruction trees reference declarations
rather than copying records or signatures.

`Cbindgen::configure()` and `JniGenBuilder::configure()` return the model after
source selection and declaration ingestion. It owns the complete configuration;
the builder can be dropped. Adapter `resolve(flat)` and `compile(flat)` each consume
that model, and return the same schema with binding states advanced.
`JniGenBuilder::on_configure(f)` registers a callback for editing Flat during
configuration; `configure()` executes the registered callbacks and returns Flat.
For JNI, configuration normalizes source identities, canonical value conversions
and defaults. `resolve` first determines Kotlin class properties, nested handle
ownership and enum mappings, then resolves callback and function recipes using
those declarations. `compile` builds their Rust/JNI converters. Unresolved class
declarations are rejected by compilation and emission even in a class-only model;
a resolved class itself has no converter to compile. Field metadata stays on its
source record/variant throughout these stages.
`Cbindgen::prepare()` and `JniGenBuilder::prepare()` combine these steps and return the prepared
`Flat`. The public `prebindgen_c::generate(&flat)` and
`prebindgen_jni::generate(&flat)` read all settings, type declarations, function
placement and conversions from that model. `build()` combines these steps.
Preparation attaches resolved module settings, class/enum declarations, error policies
and function placement to Flat before compiling conversions. Source-aware `Codec`
hooks receive `&Flat<Self::Schema>` and read these owners directly; C and JNI codecs
keep no parallel representation tables. Error preparation fills type metadata and
links each function to its selected error binding, returning only success or failure.
`compile_output_value` compiles an error projection directly, without inserting a
synthetic function into the source model.

Unresolved declaration recipes are owned by their corresponding configured bindings.
Type defaults, canonical conversions, standalone JNI callback declarations and
prepared C target layouts belong to type attachments. Validation sets,
recursion markers and generated wrapper-local names are temporary working data.
Emission needs no builder or separate configuration table.

`prebindgen-flat` provides source declarations and typed attachment points:

- `Flat<S>` owns source declarations and arbitrary consumer data. `Schema::Parameter`
  and `Schema::Return` are exact attachment types, without an implicit `Option`.
  C and JNI use unit source-position attachments and put each export's conversions
  on its function attachment. `Schema::Type` carries the adapter's defaults and
  foreign type declaration. `Schema::Record`, `Schema::Enum` and
  `Schema::PayloadEnum` select independent metadata types on the corresponding
  definitions; fields and variants retain their own slots. Use `()` for data an
  adapter does not need. Opaque aliases and external types carry only the common
  type metadata. The source-only unit schema is also available.
- `try_map_attachments` consumes a Flat and transforms its attachments while moving
  the original source structure. `try_map_function_data` is the narrower version
  for changing only function attachments. Consumers need no handwritten reconstruction
  of source records, enum variants or function signatures.

Source shape and foreign representation are independent. A Rust record can be a
Kotlin data class or an opaque handle. C records its choice in
`CType::representation`, with `CRepresentation::Pointer`, `Owned`, `Record`, `Enum` or
`Tagged`; only inline owners carry a prepared target layout. JNI class metadata
similarly keeps cleaner settings on handles, field-resource analysis on data/sealed
classes, and a checked mapping on enum classes. These choices stay in adapter
metadata, separate from Flat's source-definition variants.

An export is a `FunctionBinding<M, S>` with a generated identity, adapter metadata
`M` and consumer-selected call data `S`. The declaration library's `DeclBinding`
selects `BindingState::Configured`, `Resolved` or `Prepared` for its lifecycle;
consumers with completed converters can store a `PreparedCall` directly.
`binding.prepared(source)` borrows the original signature and pairs its positions
with that export's converters for emission.
A callback-return export is another binding on the same source function. Requesting
callback-only delivery does not compile an unused ordinary export.

`prebindgen-conversions` provides the conversion contracts used by the adapters:

- `Conversion::code_fragment_slot(mode, expected_type)` accepts the generator's
  own requests, including any element or branch context.
- `InputConversion::input_node()` describes one input value.
  `OutputConversion::output_outcomes()` describes success and the optional source
  error and binding failure channels. Each channel contains its own value tree.
  Neither interface prescribes ABI packing or delivery.
- `WireNode<W, Chain, Branch, Annotation, Container>` describes five shapes.
  `Leaf` exposes a terminal wire bundle. `Annotation` describes one child without
  adding wires. `Chain` adds supporting `controls` to one child's representation;
  `Branch` adds controls to an ordered child list. `Container` exposes only its
  own `wires`, interpreting its single child internally. Each shape has its own
  metadata type. Metadata never duplicates wire descriptors or child trees.
- `boundary_wires(nodes)` visits the representation visible at the selected
  boundary: annotations are transparent, chains/branches contribute controls and
  children, and containers contribute only their own wires. The mutable variant
  supports updates such as reserving optional niches without touching internals.
- `wire_definitions(nodes)` visits all definitions, including container internals
  and every alternative once. Select an output channel before traversing its tree.
  `wire_definitions_mut` edits definitions without cloning metadata.
  `wire_definitions_with_paths` includes structural `WirePath` addresses;
  `wire_at_path` resolves a definition. These operations accept filtered or
  chained root iterators. Paths are relative to that selection and must be
  rebuilt after structural edits or changing the selected roots.
- To migrate from `f.input_wire_definitions()?`, import `FunctionConversions`,
  `wire_definitions` and `boundary_wires` from `prebindgen_conversions`.
  Use `wire_definitions(f.input_nodes()?)` to keep discovering callbacks inside
  collections. Use `boundary_wires(f.input_nodes()?)` to emit parameters.
  For one argument, use `arg.input_node().boundary_wires()`. For a collection
  row, use `child.boundary_wires()` on the container's child.
  The [adapter guide](docs/declaration-codec.md#progressing-to-richer-conversions)
  shows the same choice for results and callbacks.
- Each generator defines its request enum. Requests can borrow names, settings,
  paths and currently bound elements. There is no mandatory context, phase order
  or physical per-wire request protocol in the common trait.
- Successful requests return a Rust expression, including `()` for a no-op and
  block expressions for operations with statements. `expected_type` is the
  caller's expectation; implementations may use it to configure or validate the
  request. Only compiling the generated Rust establishes type correctness.
- `bind_fragment(target, expected_type, expression)` validates expression syntax
  and emits a typed `let` binding. It rejects empty or statement-only fragments.
- `WireKind` supplies each carrier's Rust type. The generator defines its carrier
  enum and request semantics, including activity or access questions when needed.
  Flat does not interpret resource identities, access modes or activity.

`prebindgen-conversions` provides optional `InputPlan<W, C>` / `OutputPlan<W, C>`
storage, template rendering, and a staged request protocol used by C and JNI.
The staged protocol is one implementation of the minimal traits, not a requirement
on other generators. Its requests cover validation, acquisition, construction and
output delivery. Requests introducing locals accept a continuation expression so
borrowed storage and acquired owners stay alive through the call.

The C and JNI adapters opt into `staged::emit_call`, which orders those requests,
checks shared ownership acknowledgement, and returns a fallible
expression. The protocol and its assembly helper live outside Flat; generators
with different requirements can compose their own request enums directly.
C/JNI use the optional staged conversion protocol from `prebindgen-conversions`.
`InputPlan::node` stores one authoritative input tree.
`OutputPlan::outcomes` stores `Outcomes<WireNode<W, Chain, Branch, Annotation, Container>>`.
All definitions occur in terminal bundles, chain/branch `controls`, or container
`wires`. Annotations own no wires. Metadata retains encoding decisions and references to
those definitions; it owns no wire descriptors or copies of child trees.

`Flat::type_ref(&rust_type)` issues an opaque `TypeRef` only for a registered
type. Its private key supports direct `Flat::get_type` / `get_type_mut` lookup;
there is no public constructor, default or conversion from a string. References
remain usable when Flat is cloned or its attachments are mapped with table keys
preserved. Lookup fails if the referenced entry is removed.

JNI record and payload-enum occurrences retain a Flat-issued `TypeRef` and their
local binding/grouping policy. Class names, variant/field names and Kotlin
property types are read from the canonical Flat declarations during emission.
`KotlinContext::source_types` borrows that actual type table, including for custom
converters. Handle conversions use this same table; there is no separate
`KotlinClass` registry. Record and enum fields are validated against their declared
property types during emission, before activation guards can widen temporary
values to nullable types. No duplicate property tables are retained. Bulk frame
and row layouts are temporary values derived from the
wire subtree and canonical source types when preparing Rust code, emitting
Kotlin, measuring target layouts or building cleanup helpers. No layout
descriptors are retained in the wire tree.
Changing the referenced source tags or wire layout after preparation requires
preparing the conversions again; Kotlin class
and variant-name overrides are resolved from the current declarations.

`BulkFrame` on either directional JNI container establishes packed encoding for its
entire child tree during Rust preparation and Kotlin interpretation. Input
`KList` reads buffered elements. Output `KListArrayRows` materializes a Kotlin
list from object-array rows of boxed fields; `KListClassRows` uses generated
immutable row classes with typed fields. `KCallbackRows` delivers elements through
the generated Kotlin row callback. Under `BulkFrame`, lists instead use offset/count ranges and contiguous
native rows; nested collections share the enclosing frame. Callback delivery can
wrap a bulk element, but a bulk frame cannot enclose callback-delivered rows.

Custom Kotlin conversion contexts start with `KotlinContext::bulk = false` at a
call/callback boundary; the enclosing BulkFrame interpreter sets it for descendants.
Custom native sequence compilers describe ranges with
`JniWire::FrameRowRange { condition }`; stride and field offsets are derived from
the sequence child. `BulkFrame` is a unit container variant in both directions: activation follows the
enclosing optional and selector branches. Callback results cache every selected
frame before source construction and retain the existing result-level cleanup
guard, so a constructor failure also reclaims owners in later unread frames. `JniCallback::into_input(&flat, wire, target)` receives
the canonical source context when recompiling a customized callback.
Sequence transport requests and shared sequence
helpers receive the source Flat explicitly, so adapters can resolve declarations
without embedding them in each element tree. Fragment validation permits an
unattached enclosing scope; complete boundary validation requires a matching
physical encoding under the actual BulkFrame nodes.

Prepared input and output trees have different types. A function parameter uses
`JniInputWireNode` or `CInputWireNode`; its result uses `JniOutputWireNode` or
`COutputWireNode`. Retained callbacks reverse those directions: arguments use
output trees and the callback result uses an input tree. Shared wire leaves
(`JniWire` / `CWire`) still describe the same physical carrier types.

Prepared metadata describes the operation performed on its children directly.
Annotations, chains and containers each have one child; branches have ordered
child lists. Containers hide their child wires from the enclosing boundary,
while annotations preserve the child representation without adding controls.

JNI metadata uses `R` for Rust identities/types and `K` for Kotlin values/API
names. These names belong to adapter metadata; `WireNode::{Leaf, Annotation, Chain, Branch, Container}`
remains universal.

| JNI variant | Shape | Meaning |
| --- | --- | --- |
| `KValues` | Branch | Combine the children's Kotlin values in order. |
| `RFields` | Branch | Convert Rust struct or enum-variant fields in declaration order; each child is an `RField` annotation. |
| `RField { name }` | Annotation | Identify one Rust field's conversion subtree, which may produce several wires. |
| `KDataClass { .. }` | Branch | Read or reconstruct one Kotlin data-class value through its field children. |
| Input `RParam { name }` | Annotation | Preserve the identity of one Rust parameter in Kotlin parameter paths. |
| Output `KParamName { name }` | Annotation | Supply one base name for Kotlin callback/build/fold params; several results derive numbered names. |
| Input `RChoices` | Branch | Select one conversion producing a Rust value, including constructor and identity alternatives. |
| `KSealed { .. }` | Branch | Read or reconstruct one Kotlin sealed value. |
| `KEnumParams { r_type }` | Branch | Convert an enum through separate Kotlin tag/payload params. |
| `ROption { presence }` | Chain | Convert zero or one Rust value with a presence flag or payload niche. |
| Input `KList` | Container | Decode buffered Kotlin list elements. |
| Output `KListArrayRows` | Container | Materialize a Kotlin list from object-array rows of boxed fields. |
| Output `KListClassRows` | Container | Materialize a Kotlin list from generated JVM row classes with typed fields. |
| Output `KCallbackRows` | Container | Deliver elements through the generated row callback; user build/fold code runs after JNI returns. |
| `BulkFrame` | Container | Pack or unpack the child subtree in one native C-representation frame. |

Each direction has separate annotation, chain, branch and container enums. Reading a definition
shows every supported operation without capability parameters or placeholder
payloads. C retains its own `Values`, `Fields`, `Field`, `Alternatives`, `Enum`,
`Optional`, `Sequence` and `Tagged` metadata; these JNI names do not change C or
the shared structural tree.

JNI wire-operation variants use named fields for occurrence-specific metadata.
Input `KDataClass { r_type, k_name }` and `KSealed { r_type, k_name }` retain the
canonical Rust `TypeRef` and Kotlin parameter/local name. Their output variants
need only `r_type`; a `KParamName { name }` annotation names delivered params.
There are no separate data-class/sealed payload structs or shared wrappers around
these small fields. `KEnumParams { r_type }` follows the same convention.

Separate field types remain for reusable concepts with their own behavior:
`ROption { presence }` uses `JniPresence` for flag/niche encoding, and
`JniWire::KCallback { callback }` retains a `JniCallback` with its signature and
prepared conversions. Enclosing nodes supply activation during traversal.
Private algorithms borrow canonical type references and inspect the concrete
metadata without copying trees into a common representation.

`JniPresence` describes the shared flag/niche encoding of `ROption`. Its bindings
are used in both directions. List representations are direct container variants;
there is no separate row-encoding enum. Inside `BulkFrame`, both output list
variants use native packed rows without generating JVM row classes.

Each adapter has operations for actual ABI tasks: building a function's
parameters, laying out a successful result packet, defining one sequence row,
and choosing a visitor callback's arguments. Those operations inspect the tree
and their adapter's metadata. They can share private traversal code; the common
API imposes no physical parameter list or flattening policy.

`OutputPlan::values` holds `(binding_name, expression)` pairs. The adapter reads
its destination fields in ABI order and looks up each expression by name.
`match_output_fields` checks those assignments and rejects missing, extra or
duplicate bindings. Expression-list order therefore cannot silently change an
output packet or sequence row. The tree remains the source of field types and
placement; the expressions contain no second layout.

Sequence input hooks similarly provide named row reads for
one element. Shared composition substitutes those names directly, without
flattening the element tree. Output hooks provide metadata and named outer
expressions, allowing one buffer value or separate pointer and length values.
The adapter validates each prepared child before embedding it in a sequence.

Option composition asks the codec to select a `NicheReservation`, test presence,
prepare named absent outputs, and retire niches from inactive payload values.
The reservation identifies a payload binding and its excluded representation.
The adapter chooses its candidates, including tree-owned controls or container wires, while
shared composition handles conditional validation, preparation and ownership.
`prefix_input` and `prefix_output` let a codec attach source paths without exposing its physical
values to the common compiler. `validate_input` and `validate_output` check the
finished conversion before installation.

C/JNI select `success` when building normal result packets. The `source_error`
and `binding_failure` payloads remain accessible through their named fields.
Callback/context parameters, acknowledgements and error packet/status details
belong to the adapters. The base `Conversion` trait requires only the logical
tree and the generator's slot requests.

Stored plans use `TemplateContext::render`. `template_parameter(name)` marks a
binding supplied by the generator, and `source_result_expr()` marks the source
return-value binding carried by output requests. Custom converters need neither
stored plans nor template support.

`Codec::Input` and `Codec::Output` select prepared converters independently.
`CodecInputPlan<C>` derives its wire, chain and branch metadata from `C::Input`;
`CodecOutputPlan<C>` derives them from `C::Output`. There is no second set of
`Codec::Wire`, `Codec::Chain` or `Codec::Branch` declarations that could force the
two directions together. The compiler's group, selector, optional, enum and path
hooks are directional; source-error and binding-failure payloads use output trees.

`prebindgen-declarations` resolves and compiles adapter-owned call recipes.
`Codec::Input` and `Codec::Output` choose prepared converter types independently
of `Codec::Schema`, which selects the source attachments. `Codec::Context` selects
the context passed to converter emission. `Codec::finish_input` and `finish_output`
attach glue after recursive composition; the latter also runs for unit results.
`compile_output_root` returns a complete `Codec::Output`; its default uses
`Compiler::finish_output_plan` to finalize and validate an ordinary composed plan.
Nested output hooks still return plans. See the
[root/Result migration](docs/declaration-codec.md#root-and-result-migration).

`compile_input` and `compile_output` compile resolved trees against a source
position. The C/JNI `bind_input` and `bind_output` helpers first resolve their
language's configuration, then attach a native converter to the sole export of
that function. With multiple exports, select the desired binding and use
`bind_prepared_input` / `bind_prepared_output` explicitly. Preparation consumes
its Flat; on failure its converters and source data drop normally.

Core physical conversion hooks include `input_leaf(InputLeaf)`, `output_leaf(OutputLeaf)`,
`output_consumes`, and directional group and field hooks. Optional features reject unsupported
requests by default. [The operation guide](docs/declaration-codec.md) describes
the requests and migration from the former hooks. C and JNI each implement the
trait once: `CCodec::raw()` / `JniCodec::raw()` preserve manual low-level
conversion policy; `CCodec::declared()` / `JniCodec::declared()`
also apply language declarations already stored in Flat. Both `Default`
implementations select raw policy. The high-level builders select declared policy.

`prebindgen-conversions` owns reusable leaf implementations: `value`, `boxed`,
`boxed::Storage` and `boxed::BoxedWire`. It depends on flat and does not depend
on declarations. Adapters use its builders during preparation and its metadata
during generation. The declaration compiler uses these shared conversion helpers and
adapter-supplied codecs.

`prebindgen-runtime` remains the execution-time support library. It acquires no
`syn` or code-generation dependencies from this separation.

### Preparation declarations and resolved field mapping

Conversion choices are adapter-owned trees, such as
`JniInputConfig` and the corresponding output type. Resolution
checks source fields, constructor/getter signatures and type defaults against
`Flat`, producing fully resolved descriptions stored in the resolved model. Compilation then installs
the resulting converters in each function binding. Language declaration
metadata belongs to the corresponding Flat type, function, field or variant.
Compilation does not consult a separate representation registry. Custom `Codec`
implementations select the complete binding schema through `type Schema = ...`.
`PlanSchema` supplies plan-based converters and unit declaration metadata; language
adapters define schemas that also select their declaration metadata.

A `Wire` exposes only a binding name and carrier description. It does not expose
fields, constructor arguments, alternatives or ownership meaning. `ComponentPath`
and `Condition` belong to declarations. A codec can retain logical mappings in
its private preparation metadata through `prefix_input` / `prefix_output`. The final converter emits the corresponding
projections or constructions itself. Wrapper writers never interpret these paths.
`BoundFunction::input_conversions()` preserves argument grouping; the adapters match named prepared output expressions to their destination fields.

The optional plans describe resource access using emitted Rust conditions.
C inputs are trusted; Kotlin wrappers validate and lock their handle arguments
before entering JNI. Native code does not repeat alias validation. The shared
protocol uses resource metadata to account for ownership transfers. JNI slots
also emit Kotlin conversion, conditional locking, ownership updates and output
rollback through `KotlinInputConversion` and `KotlinOutputConversion`. The Kotlin
writer routes carriers and orders these operations without inspecting their meaning.

Emission reads only the prepared Flat. Unexported source functions have no
bindings; every selected export must be prepared, including unit results. Emitters
reject unfinished bindings and arity mismatches. A source with multiple exports
must be projected through the selected binding rather than treated as one call.

A leaf is a source type the adapter converts itself rather than composing it
from parts. Recipes mark where the leaves are (`CInput::Leaf` / `JniInput::Leaf`, and their output equivalents);
the codec chooses each leaf's conversion from its type. The leaf operations are `input_leaf`, `output_leaf` and `output_consumes`. `prebindgen-conversions` provides two
helpers for leaves:

- `prebindgen_conversions::value` copies values across the boundary. `Value::of`
  classifies primitives, text (`String`, `&String`, `&str`) and bytes
  (`Vec<u8>`, `&Vec<u8>`, `&[u8]`). The adapter supplies only the decode and
  encode expressions; the helper adapts them to owned and borrowed targets, so a
  `&str` target can borrow the caller's buffer without copying.
- `prebindgen_conversions::boxed` keeps objects in Rust-owned allocations.

Both adapters treat values as copies and every other leaf type as a boxed object,
so a type alias such as `type Key = String` crosses as an object.

A wire is one generated boundary parameter or result component. `Wire<W>`
stores the adapter's description of that individual wire in `kind`. `Wire<W>` requires
`W: WireKind`, whose `rust_type()` returns a `syn::Type` for the boundary carrier.
Both writers use this API to declare Rust parameters and result fields. A plain
`syn::Type` implements `WireKind` when no additional metadata is needed.
C and JNI each use a single wire enum: `CWire` for scalars, enums, buffers and
pointers; `JniWire` for scalars, enums, handles, text, bytes and selectors.
Scalar and enum variants store `next_integer_niche`, as do JNI selectors.
C pointers and JNI handles, text and bytes store `null_niche_available`.
`CWire::{scalar, enumeration, pointer}` and
`JniWire::{scalar, handle, text, bytes, selector}` initialize that state;
`CWire::Buffer` is constructed directly. `available_niche()` reads the stored
state, `set_niche(...)` checks updates for variant compatibility, and
`clear_niche()` disables availability. Callers must not restore a consumed niche.
C buffers have no niche: a null data pointer with zero length is a valid empty
value. Reserved representations remain separate `CNiche` or `JniNiche` values on
optional-node metadata. Each adapter derives boundary types from its wire
variant; JNI also derives Kotlin types and JVM parameter width.
`JniWire` also exposes `jvm_descriptor()`, `is_reference()` and
`kotlin_default()` for its raw JVM representation. Its code-generation methods
`read_array_element()`, `output_object()` and `output_argument()` let ordinary
returns, collection rows and callback delivery share the same field conversion.
Reads produce native input values; output methods take prepared
`OutputPlan::values` (for example `JObject` for text/bytes, encoded
wide-integer bytes, or an allocation pointer), rather than JNI input references.
The methods use the `environment` template parameter and leave local-reference
lifetimes and ownership commit to their caller. `output_argument()` returns
`JniArgument`: emit its preparation statements before using its `jvalue`
expression, in the same local-reference frame.

Text and byte outputs are copied directly into JVM objects during preparation,
while their Rust source is alive. Borrowed `str`/`String` and byte slice/vector
outputs need no intermediate owned Rust buffer. Owned Rust buffers are moved,
encoded and dropped; getters run before an owning move. This also handles
optional payloads, record fields, collection rows and source callback arguments
without keeping references to temporary owners. JVM storage and text encoding
still have their normal marshalling costs. Independent text/byte output views
create independent JVM objects without cloning the Rust buffer first.

Custom JNI output plans using text/byte wires must now prepare
`JObject` in the caller's local-reference frame; null means absent and a present
value is a non-null object of the matching JVM type. `output_object()` and
`output_argument()` consume that prepared value without allocating another
object. Ordinary wrappers reserve local-reference capacity for wide fixed
buffer outputs; small outputs need no additional capacity call.

All leaf information is accessible through
`wire.kind`; there is no second leaf-metadata type. C and JNI retain distinct
carrier types.

`Codec::Input` and `Codec::Output` select the prepared converter implementations. After
composition and finalization, preparation converts its plans into these types;
JNI keeps the logical specification and selected native plan in
`JniInputConverter`/`JniOutputConverter`; Rust and Kotlin emission share the native plan.
Simple codecs may use `InputPlan`/`OutputPlan` directly. Declaration trees compose leaves, fields, constructors,
input selectors and combined outputs. The composition model requires neither
handles nor boxed storage. It has no object registry or universal `Send`
requirement.

The adapter declares whether a leaf output consumes its value; values do not.
Declaration trees run observations before that move and reject double consumption. For
pointer/handle output from borrowed record fields, these adapters make
independent owned copies using Rust `Clone`. A standalone owned text/byte result
moves its buffer; an observed field is copied.

## Primitive conversions

All stable scalar types supported by Rust 1.85 have value converters, selected
by default in build-script declarations. Unit continues to use no wire values.
Field and constructor composition use the same converters as direct parameters
and results. The source model still stores `syn::Type`; primitive classification
only identifies the scalar leaf and leaves its representation to the adapter.

| Rust | C carrier | Kotlin surface / JNI carrier |
|---|---|---|
| `i8`, `i16`, `i32`, `i64` | matching `intN_t` | `Byte`, `Short`, `Int`, `Long` |
| `u8`, `u16` | matching `uintN_t` | `Int` / `jint`, checked on input |
| `u32` | `uint32_t` | `Long` / `jlong`, checked on input |
| `u64` | `uint64_t` | `ULong` / `jlong` bit pattern |
| `isize`, `usize` | `intptr_t`, `uintptr_t` | `Long`, `ULong` / `jlong`, checked against the native target width |
| `f32`, `f64` | `float`, `double` | `Float`, `Double` |
| `bool` | `uint8_t` | `Boolean` / `jboolean` |
| `char` | `uint32_t` Unicode scalar | `Int` Unicode scalar / `jint` |
| `i128`, `u128` | `<prefix>_int128 { uint64_t hi, lo; }` | `java.math.BigInteger` / `ByteArray` |

Boolean inputs normalize zero to false and any nonzero carrier to true; outputs
are 0 or 1. JNI character inputs reject surrogates and values outside Unicode's
scalar range. C callers supply valid Unicode scalars, including supplementary
characters. Floats retain infinities,
NaNs and signed zero. JNI unsigned mappings match the established JniGen API.

The C 128-bit pair carries the high and low halves of the value's bit pattern;
signed values use two's complement. JNI 128-bit inputs use BigInteger's big-endian
two's-complement bytes with range checks inside the selected converter. Outputs
use exactly 16 big-endian bytes; Kotlin reconstructs signed or unsigned BigInteger
values accordingly. No C compiler extension or narrowing to 64 bits is needed.
Native methods remain unmangled by Kotlin unsigned types because their carriers
use signed JVM types. Scalar `Long`/`Double` carriers count as two JVM parameter
slots when checking the method-size limit.

## Boundary contracts and limits

The call data flow has an explicit ownership boundary:

```text
select active alternatives
    → decode active values using the adapter's input contract
    → acquire and construct
    → invoke the source function
    → prepare outputs under Rust ownership
    → publish foreign outputs and transfer their ownership
```

Kotlin validates inputs before use. C requires callers to provide valid inputs
and obey Rust ownership, borrowing and lifetime rules. Inactive selector arms
are not read or acquired. If conversion or source construction fails, Rust drops
initialized values and unpublished outputs. Earlier owned inputs remain consumed;
constructor side effects are not rolled back.

Low-level stored inputs use `InputPlan::code` to bind the target and evaluate the
remaining call through a continuation exactly once. `InputPlan::storage` contains
only inert backing-storage declarations that can enclose optional/selector
branches. Compose children with `InputPlan::new` / `bind` so borrowed backing owners
remain alive through later arguments and the source call. The former `Resource`,
`records_consumption` and `registered` preparation fields are removed. Ownership
takes still report completed transfers before later failures/unwinds; wire access
metadata and the language's handle/consumption contract describe those transfers.

Low-level JNI adapters read class settings from `KotlinContext::source_types`,
the canonical Flat declarations, and provide `KotlinInput::handle_inputs`.
Allocation IDs and destructor names derive from canonical source types, with no
separate class registry. Resource-bearing inputs must expose
all retained handles with their allocation types, access modes and individual or
collection grouping. Missing or inconsistent metadata fails generation. Inputs
without resources or handle locks may leave `handle_inputs` absent. Normal
binding declarations provide this metadata automatically.

Consuming C Result calls return an ownership count through `size_t *ownership`.
The count identifies the consumed prefix of active owned wire values in argument,
row and field order, including on failure. A callback context counts as one value.
Callers must not reuse or destroy consumed allocations. JNI uses a private
one-element `LongArray`: a nonnegative count means completed input preparation;
a negative value encodes a failed call's count as `-1 - count`. Generated Kotlin
invalidates consumed wrappers and their aliases before running user error handlers.
Failure may consume inputs; unread owners remain with their caller, except
that every alias of a consumed allocation is also invalid.

**C owns pointer semantics.** Each declared opaque type has its own incomplete
C struct and `T *` / `const T *` inputs. The caller must supply live pointers of
the declared type, valid for the whole call, and serialize conflicting access.
Consumed pointers become invalid. Destruction accepts null, but destroying a
non-null pointer twice or using a consumed pointer is undefined behavior, as
with ordinary owned C pointers. There is no runtime type/liveness registry.
C imposes no `Send` bound: the LocalCounter example wraps `Rc<Cell<u64>>`.
Opaque pointer declarations use `prebindgen_conversions::boxed`, which shares
pointer validation, borrow/move acquisition, cloned observations and output commit.
C stores these objects directly in `Box<T>`; its header exposes typed opaque pointers.
Inline C owners, described below, store the Rust value inside the C value instead.
Other adapters can choose different storage in their leaf conversions; there is
no universal `Object` operation or required allocation policy.
Thread-affine source values retain their source-side restrictions.

C functions without `Result` return their first boundary value directly; any
additional values use output pointers. Unit functions and destructors return
`void`. Text and byte inputs use pointer/length buffers by default; `&str` and
`&[u8]` borrow that memory, while owned inputs copy it. Owned `String` and `Vec<T>`
returns use inline opaque owners. Borrowed `&str` and `&[u8]` returns use a distinct
`buffer_view` type: keep the source alive and never free the view.
An input or returned `&mut [u8]` uses `buffer_view_mut` with a writable `uint8_t *data`
and `size_t len`. C writes change the original bytes directly, without allocation,
copying or write-back. Keep the source alive and preserve exclusive access until
the view's last use: do not read, mutate, move, consume or drop the owner, or use
other views of overlapping storage during that borrow. End the borrow before
calling other functions on the owner. The mutable view has no destructor and
cannot be passed to the owning buffer destructor. `Option` preserves a separate
presence flag, including for present empty slices; `Result` uses its normal error
channel. Loans from reconstructed temporary inputs remain rejected.

A non-Result function with a fallible binding conversion must be explicitly
declared with `.function(fun!(name)).panic()`. Without that declaration, generation
fails. Invalid inputs or conversion failures then abort at the C boundary; source
and destructor panics also abort. Use `Result<T, E>` when the caller needs to
recover from an error. Error messages use the explicit Result error output.

**JNI owns handle semantics.** A Kotlin object owns a boxed Rust
allocation whose address travels in a `Long`. A low pointer bit records closed
or consumed state. A JNI-specific wrapper guarantees the alignment needed for
that bit. Native objects require `Send` because Kotlin can transfer them between
threads; this restriction belongs to JNI.
Generated wrappers lock all active handle objects in a stable address order,
including handles nested in selected constructor arguments. Close uses the same
handle lock. Repeated close and close after consumption are harmless.

For calls with consuming inputs, a one-element boolean array acknowledges when
native validation has succeeded and ownership transfers. Kotlin marks the
selected objects consumed in `finally` only after this acknowledgement, including
on a caught native panic. This keeps preflight failures from closing caller
objects. It adds one allocation to those calls; it is not a performance claim.
Native entry points are internal Kotlin plumbing and require the generated
wrappers' pointer provenance and locking contract; arbitrary `Long` values are
not safe native inputs.

Rust panics are caught when unwinding is enabled. JNI still boxes outputs into
an object array. Multi-output delivery uses a builder lambda, outside input
locks; a throwing builder closes output handles, including escaped references.
Further JNI object-array ABI optimization remains separate work.

Data-carrying enums, maps/sets, mutable text views, methods,
`convert!`, field renaming, local function declarations, split
overloads and shared selector argument storage remain outside this subset.

## Visible C records

Declare the record on the C builder. Each declaration produces one public C
struct with fields in source order. Tuple fields use `v0`, `v1` and so on.
The [example builder](examples/example-cbindgen/build.rs) and its
[C client](examples/example-cbindgen/c/smoke.c) exercise both forms.

```rust,ignore
let api = Cbindgen::builder()
    .source(example_flat::PREBINDGEN_OUT_DIR)
    .opaque_ptr("string", syn::parse_quote!(String))
    .data_struct("caption", syn::parse_quote!(Caption))
    .repr_c_struct("foo", syn::parse_quote!(Foo));
```

- `data_struct` converts each field using its canonical input and output
  conversions. Each direction must use the same single C value. Scalars,
  declared enums and pointers, automatic inline String/Vec owners, nested
  records and tagged unions can compose. For example, the C byte in
  `Caption.emphatic` decodes to a Rust boolean. A converted record cannot
  supply a direct reference or slice of the source type.
- `repr_c_struct` requires a plain `#[repr(C)]` source. Supported fields are
  C-compatible numeric primitives, bool, declared `#[repr(i32)]` enums,
  direct mirrors and `Box<T>` or `Option<Box<T>>` with a declared opaque
  pointee. The generated Rust checks size, alignment and every offset against
  the target source. Keep target and features identical for C and Rust.
  Supply only valid flags (0 or 1) and declared enum values. A bare box
  requires a live, unique Rust allocation. Null represents an absent optional
  box. Never free a pointee while its record owns it.
- Shared and mutable mirror pointers address the original storage. A shared
  slice carries a const data pointer and element count, with native record
  stride. Keep all storage including pointees live and stable, respect
  exclusivity and end callback loans when the callback returns.

Plain records pass by value. For an owning record, a consuming function takes
a mutable pointer and empties its slot. A returned record transfers ownership
by value. Use the generated `take` to move it or `drop` to release it, including
nested active union payloads. An emptied slot can be dropped again or
overwritten. Reinitialize it before any other use. An owning record counts
as one transfer even if decoding a later field fails. Source types with a
custom destructor are unsuitable for field-wise ownership transfer.

## Inline C owners

`opaque_ptr("name", T)` declares a typed pointer to a Rust `Box<T>` and generates
its destructor. It can also override the ordinary representation of a built-in
or vector type. `opaque_owned_struct("name", T, layout)` declares a C value that
contains the Rust value itself. Moving a vector or string into this storage
preserves its data pointer, length and capacity. The wrapper neither compacts its
allocation nor allocates a box for its descriptor.

```rust,ignore
use prebindgen_c::{Cbindgen, OpaqueLayout};
use prebindgen_c::{expand_return, fun};
use syn::parse_quote;

let bindings = Cbindgen::builder()
    .source(flat::PREBINDGEN_OUT_DIR)
    .opaque_owned_struct("bytes", parse_quote!(Vec<u8>), OpaqueLayout::auto::<Vec<u8>>())
    .function(fun!(make_bytes).expand_return(
        expand_return!(Vec<u8>)
            .field_self_into()
            .field(Cbindgen::owned_view("bytes"))
            .field(Cbindgen::owned_len("bytes"))))
    .build()?;
```

This exports `pb_bytes pb_make_bytes(pb_buffer_view *out1, uintptr_t *out2)`.
The returned owner and the extra view describe the same allocation:

```c
pb_buffer_view view;
uintptr_t length;
pb_bytes bytes = pb_make_bytes(&view, &length);
/* Read view.data[0..length], or obtain pb_bytes_view(&bytes) later. */
pb_drop_bytes(&bytes);
/* All previous views are now invalid. bytes contains an empty Vec. */
```

String and vector owners get a generated `*_len` accessor. String and byte-vector
owners also get `*_view`, returning a borrowed `{ data, len }` byte view; strings
contain UTF-8 without an added terminator. Byte-vector owners also get
`*_view_mut(owner)`, returning an exclusive `buffer_view_mut` into the existing
allocation. Obtaining a mutable view invalidates earlier views, even if no bytes
are changed; obtain a fresh read-only view after ending the mutable borrow.
String owners have no mutable byte accessor, preserving their UTF-8
invariant. A mutable view can accompany a newly returned byte-vector owner:

```rust,ignore
fun!(make_bytes).expand_return(
    expand_return!(Vec<u8>)
        .field_self_into()
        .field(Cbindgen::owned_view_mut("bytes")))
```

The mutable getter must be the only getter in that owner expansion. Its view
points into the vector's heap allocation, so returning the inline owner does not
relocate the bytes. The C caller ends the exclusive borrow before using or
dropping the returned owner.

Other vectors get `*_get(owner, index)`,
which returns a borrowed element pointer. The caller guarantees that the index
is smaller than the vector length.
Direct record elements support typed `*_get` and `*_view` loans.
Primitive elements use their C scalar type; opaque elements use a declared
`opaque_ptr` type; other elements use `const void *`. No element conversion or
copy is performed by these accessors. Source getters remain usable in expansions
for arbitrary owner types.

Owned `String` and `Vec<T>` outputs select this storage automatically, with stable,
readable generated type names. Explicit declarations give the types predictable
names and also select native ownership for inputs: `T` consumes an owner through
a mutable pointer, while `&T`/`&mut T` borrow its storage. Without an explicit
storage declaration, input buffers and input element conversions retain their
ordinary forms. Explicit element expansions and `JniOutputUnary::Sequence` still request
row conversion; they take precedence over native collection defaults.

`OpaqueLayout::auto::<T>()` measures the real Rust type available to the build
script only for a native build. A cross build must supply an external layout
artifact; it never falls back to host measurements. `OpaqueLayout::external()`
requires an artifact even natively and allows types unavailable on the host.
Custom owners use their declaration name as the artifact key; `.key("other")`
selects a shared key. Use qualified keys when several binding modules share an
artifact and reuse short C declaration names. Standard `Vec<T>` owners use `std.vec`, and `String` uses
its independently measured `std.string` entry. Generic vector ownership does not
require `Clone` or a C representation for each element. It preserves the original
allocation and drops elements through Rust; converted element rows remain explicit.

```rust,ignore
let bindings = Cbindgen::builder()
    .source(flat::PREBINDGEN_OUT_DIR)
    .opaque_layouts_file("abi/layouts.json")
    .opaque_owned_struct("packet", parse_quote!(Packet),
        OpaqueLayout::auto::<flat::Packet>())
    .build()?;
```

The external artifact is ordinary JSON:

```json
{
  "format_version": 1,
  "target": "i686-unknown-linux-gnu",
  "sources": { "flat": { "features": ["feature_a"] } },
  "layouts": {
    "packet": { "size": 32, "alignment": 4 },
    "std.vec": { "size": 12, "alignment": 4 },
    "std.string": { "size": 12, "alignment": 4 }
  }
}
```

Probe generation, execution, object-file extraction and caching remain external.
The producer records the actual source features, not just requested Cargo flags.
Only required layouts need entries; an opaque pointer alone needs no layout.
Supplying an artifact makes lookup strict on native builds too. Missing files,
entries, source features, duplicate keys, invalid layouts and target mismatches
are errors. No incomplete artifact falls back to native measurements. Watch the
artifact in `build.rs` with `cargo:rerun-if-changed`.

Cargo's `TARGET` selects the binding platform; outside Cargo it defaults to the
generator's compiled platform. `.target("triple")` overrides it. A different
platform always requires external inline-layout data. `.source(...)` registers
its source for feature verification. With a pre-parsed Flat model, register each
captured source through `.layout_source(source)`. Source keys use the name from
`Source::crate_name()`, including dependency aliases. Unused artifact sources are
allowed. Register sources contributing only types too; function origins are
checked automatically, but external type paths alone cannot identify captured
source metadata. `Source::require_features`
checks probe features against captured declarations and retains the compile-time
check against the target library's exported `FEATURES` constant. This is not a
fingerprint of the entire dependency graph or compiler configuration.

The generated Rust checks its compilation target against the selected binding
target and independently asserts actual size and alignment for every
owner, including every concrete vector type. Matching feature lists do not bypass
these checks: a stale layout from different dependency settings still fails if
its dimensions differ. Rust storage uses `MaybeUninit` byte arrays so padding is
not interpreted as initialized values and embedded pointers retain provenance.
C headers use the same measured size and alignment, with C11/C++11 declarations.
The header records its target in `{prefix}_TARGET` and rejects a different
pointer width at compile time. This does not distinguish every ABI or feature
combination: distribute the header matching the Rust library's target and features.
The header and Rust glue must be regenerated and rebuilt together.

See the example [external layout artifacts](examples/perftest-c/layouts) and
`python3 examples/check-opaque-layouts.py --target aarch64-unknown-linux-gnu
--target i686-unknown-linux-gnu` for native, cross, feature-mismatch and stale-data
checks. These are checked example measurements, not an integrated probe tool.

The default empty value is `T::default()`.
`opaque_owned_struct_with_empty(..., fun!(empty_factory))` instead selects a
nullary source factory returning `T`, allowing non-Default types. Consuming inputs
replace the caller's value with this empty value after validation. Typed drops
also replace before dropping, so dropping an already emptied owner is valid.
The empty value must own no resources: the caller may discard it after a drop
or consuming call. If `T::default()` owns resources, supply a resource-free empty
factory instead. Types without such an empty state should use `opaque_ptr`.
Vec and String defaults satisfy this contract and allocate nothing.
Never fabricate or zero-initialize a live owner. Assigning a C struct transfers
ownership only if its old copy is never used or dropped again. Failed Result
calls leave success output storage untouched, so it must not be dropped unless
it already held a live owner.

A C parameter for Rust's `&mut MaybeUninit<T>` is a writable pointer to caller
storage. Use a directly compatible numeric scalar or declare `T` with
`repr_c_struct` or `opaque_owned_struct`. Rust receives that storage at the caller's address. Keep
the pointer nonnull, aligned, and exclusive throughout the call. The source
function specifies whether the slot needs a live value on entry and whether it
holds one on return. An initializer may leave the slot untouched, even when
the call returns normally. Drop or consume an inline owner only when the slot
holds a live value. A slot passed as a source parameter can change before a
`Result` returns an error.

Loans into an inline object's own storage cannot accompany a newly returned owner:
C may move that owner at any time. Such getter expansions are diagnosed. The
generated String/Vec views point into heap allocations and may accompany
`field_self_into()`. Borrowing an owner already stored by C is also supported;
keep that storage alive and at a stable address for the duration of its loans.
Explicit native-owner declarations also select by-value callback results.
Owned callback arguments use their output representation; automatically selected
owners keep the ordinary callback input buffer/row conversion for returns. They must not return a pointer to a local owner.

## Shared C input storage

Shared C inputs borrow compatible storage instead of creating an owned Rust
wrapper. A declared function such as `inspect(values: &[i64])` accepts a typed
pointer/length view:

```c
const int64_t values[] = {7, 8, 9};
pb_i64_slice_view input = {values, 3};
int64_t result = pb_inspect(input);
```

Compatible numeric slices and shared fixed-array references point into the
caller's original memory. The caller guarantees pointer alignment, range and
fixed array length. Conversion neither allocates nor visits individual elements. This includes
optional slices and slices used by configured source constructors. A view returned
by a Rust owner accessor can also be passed back to Rust while that owner remains
alive and shared. Native `String`/`Vec` owner references retain their ordinary
pointer-based borrowing path. Existing `&str`/`&[u8]` buffer inputs also borrow;
empty views normalize a null pointer to an aligned dangling
pointer. An aligned nonnull numeric empty view preserves its pointer. Optional
slice presence uses a separate tag, distinguishing None from Some(empty).

C must provide initialized elements with valid provenance for the entire slice.
Keep storage alive and unchanged until the native call returns, including source
constructor and callback invocations. Do not move, consume or obtain overlapping
exclusive access to an owner whose allocation backs that slice during the call.
The generator does not prove these buffer/owner relationships or add locks.
Returned loans depend on the original input storage and remain subject to the
same lifetime and exclusivity obligations after the call.

A C buffer does not contain a native Rust `Vec` or `String` descriptor. Therefore
`&Vec<T>` and `&String` require a declared native owner or explicit reconstruction;
the generator never fabricates an owning descriptor over borrowed foreign memory.
Borrowed collections whose elements need conversion (records, enums, handles,
bool, char, 128-bit integers, nested collections or overridden primitive
representations) likewise reject implicit reconstruction. An element constructor
alone does not permit allocation of its enclosing borrowed collection.

Use `.reconstruct()` to build an owned temporary and lend it to the source
call. For each C slice reconstructed row by row, `CInputUnary::Temporary`
reserves 1 KiB of stack scratch space. If the rows do not fit in the aligned
portion, all rows go into a `Vec`'s spare capacity instead. Simultaneous
slice temporaries each have their own budget. Reconstructing `&str` builds
a `String`, and reconstructing a reference to a sized type builds its referent.

The child still describes the **owned** value. Each element keeps its usual
constructor, allocation and ownership rules even when the rows fit on the
stack. A constructor may copy a buffer or acquire an owned handle. Acquired
values are dropped on failure or after use, and consumed-input receipts still
apply. Reconstruction does not clone opaque objects whose ordinary input
conversion consumes them.

```rust,ignore
// Generator-wide, also applies to &String inside Option or constructor arguments.
.expand(expand_param!(&String).reconstruct())
// Local override: permit allocation/copying for this parameter only.
.function(fun!(inspect).expand_param(
    "values", expand_param!(&[i64]).reconstruct()))
// Explicit element constructors inside an explicitly reconstructed collection.
.function(fun!(inspect_rows).input("values",
    CInput::sequence(CInput::call("clone_row")).reconstruct()))
```

With no alternatives, `expand_param!(...).reconstruct()` selects the owned
value's default input conversion. Alternatives selected on that declaration must
return the owned referent; builder modifier order does not matter. For explicit
declaration trees use `CInput::auto().reconstruct()` or `child.reconstruct()`.
Apply reconstruction to the reference payload, not its surrounding Option.
Mutable and static-reference reconstruction are unsupported. Views into these
temporaries cannot escape through returned references. Direct numeric input
views can back returned loans because their storage belongs to the C caller.

Migration: ordinary numeric borrowed collection inputs now take a typed
`*_slice_view` rather than converted row arrays. Regenerate the header and native
library together. Existing intentional reconstruction must opt in; generated row
names may change. Owned collection construction still allocates its required
final Rust collection. JNI retains its necessary JVM marshalling; the default
JNI path is unchanged, and explicit reconstruction can also describe JNI inputs.
Custom declaration-tree traversals must handle `CInputUnary::Temporary` operations.

## Borrowed C collection outputs

A shared slice or fixed-array reference with an unchanged numeric element
representation returns a borrowed view of the original storage:

```rust,ignore
pub fn values(owner: &Owner) -> &[i64] { &owner.values }
```

```c
pb_i64_slice_view view = pb_values(owner);
int64_t first = view.data[0]; /* only when view.len > 0 */
/* No destructor: owner owns view.data. */
```

This path performs no allocation, element conversion or copying. It also applies
to borrowed vector expansions, getters, optional/results and callback arguments.
Numeric `Vec<T>` native owners provide `*_view` and
`Cbindgen::owned_view("owner_name")` for use in owner expansions. Supported
native elements are the C-compatible integer and floating-point primitives,
including `usize`/`isize`; bool, char, 128-bit integers, enums, converted records,
nested collections and configured opaque elements require a different output
contract. Explicit callback sequence delivery can visit individual elements
without allocating an enclosing row buffer.

Keep the original owner alive and its storage stable until the view's last use.
Do not mutate that storage or obtain overlapping exclusive/mutable access during
the loan. Callback argument views last only for the callback invocation. An empty
view may have a dangling non-null pointer, which must not be dereferenced.
`None` clears its view to null/zero; a failed `Result` leaves success outputs
untouched. Views into a temporary owner are rejected, including observations of
owned records. Heap views can accompany the returned native Vec owner, since
moving its descriptor does not move its elements. Borrowing a reconstructed
collection input for an escaping return is rejected too.

If conversion really needs an owning copy, authorize it at the collection:
`expand_return!(&[T]).field_self_cloned()`, globally or on the function's
`.expand_return(...)`. A resolved adapter sequence operation with
`mode: Some(ProjectionMode::Borrowed)` expresses the same explicit copy choice.
An element-only expansion does not authorize copying its enclosing collection.
Explicit copy permission on an enclosing record or collection applies to its
children. Non-copyable borrowed collections fail generation rather than gaining
an implicit owning wrapper. A borrowed projection of an opaque value remains an
explicit request to clone that value.

Migration: numeric borrowed outputs previously used owning row buffers. Regenerate
and rebuild the C header and native library together; replace `.data[i].v0` with
`.data[i]` and remove the old `*_rows_free` call for borrowed views. Callback type
hashes can change with the argument representation. New `*_view` accessor names
participate in the usual symbol-collision diagnostics. Standard byte spellings
(`&[u8]`, `Vec<u8>`) retain their existing byte-view types; qualified primitive
spellings can select the numeric view type because declarations use syntactic
type identity.

The audit also covered scalar/enum snapshots (no allocation), byte/text views
(original storage), explicit copies (owning results), nested output loans and
callback-only view definitions. Borrowed `String`/`Vec<u8>` field observations without a native-owner
representation require an explicit copy or a getter returning `&str`/`&[u8]`.
Shared C inputs follow the borrowing and explicit reconstruction rules above.
JNI object/array marshalling is unchanged.

## Collections

JNI collections, default C collection inputs, and explicit C element expansions
use the element type's ordinary input and output declarations. They can contain scalars, strings, byte arrays, fieldless
enums, options, records and owned handles; owned vectors can be nested. Options
around a collection distinguish absence from an empty collection, and
`Result<Vec<T>, E>` uses the declared typed error projection or message mapper.
C native vector returns retain their original allocation through inline owners.
Byte inputs and JNI byte collections retain their byte-buffer transport.

Owned vector inputs reserve their row count and construct elements directly
in the final Rust vector in one traversal. [Shared C inputs](#shared-c-input-storage)
can borrow compatible numeric slices directly. Explicit row-by-row slice
reconstruction uses 1 KiB of stack space per temporary with vector fallback
when the aligned rows do not fit. Element ownership and allocation rules
stay the same. Row-local borrows and temporaries live through their constructor
call. JNI releases each row's local references afterward. No address history,
alias-validation pass, row replay or intermediate vector of construction
closures is generated.

C trusts all arguments and callback results. The caller guarantees valid pointers,
readable ranges, UTF-8, character and enum values, option/selector tags, fixed-array
lengths, ownership, lifetimes and Rust-compatible aliasing. Required output pointers
must be writable and disjoint from inputs and each other. Explicitly optional
values retain their documented null/absent representations. Invalid input is
undefined behavior. There is no C runtime-validation setting; the former global
and per-function alias-check and threshold settings have been removed.

C rows and descriptors must remain live and unchanged throughout conversion,
source construction and cleanup. Moved input values are counted individually in
ownership receipts. If a constructor or inline owner's empty factory fails,
Rust drops initialized values; unread ordinary function inputs remain with C.
An empty-factory failure excludes the owner whose move did not complete.
Native String/Vec owners preserve their allocation, address and capacity.

For callback results, Rust owns the returned resources. Successful decoding needs
no cleanup table or ownership pre-scan. A stack guard walks unread owners only on
failure, skips the consumed prefix, and continues cleanup if a destructor panics.
The C callback's `release_result` hook runs after decoding and cleanup; it releases
row storage, while Rust handles the transferred owners. Source-library Result
errors, panic routing and output rollback retain their normal behavior.

Kotlin collection inputs snapshot their lists once. Ordinary inputs prepare the
actual JNI row arrays directly, retaining handle wrappers in collection-level
state until address encoding under the existing locks. Bulk handle inputs pack
primitive and buffer fields into their byte frame, retaining handle wrappers.
Generated schema-specific methods recompute pointer positions from measured field
offsets, row strides and packed nested-row ranges, then fill addresses under the
locks. Null slots use zero and non-null slots use a temporary nonzero marker, so
absent optional fields do not consume a handle entry. No per-handle offset table
is stored. Neither path creates per-element Triple or
BulkInputRow callback helpers. Prepared state belongs to one invocation and is
encoded once; callback returns prepare fresh state for every invocation.
Partial-consumption receipts use the retained owners, including nested owners in
native acquisition order. Exceptions from user-provided lists propagate unchanged.

Kotlin collection outputs create no per-row cleanup closures. Collections without
native owners need no cleanup state. Handle-bearing collection trees share one
list retaining the wrappers already constructed, including wrappers inside nested
or optional rows. If reconstruction fails, cleanup closes those wrappers and scans
the original wire values to reclaim only the unwrapped suffix. A completed
collection needs no wire scan. A wrapper consumed by user code stays consumed;
cleanup does not reclaim the new owner produced by `take()`. Ordinary JNI output
lists reserve the known row count rather than growing their storage repeatedly.

Low-level `KotlinInput` converters can provide `prepared_arguments` for collection
preparation: use handle objects instead of their addresses and retain nested
prepared inputs. Nonempty metadata must match the wire argument count.
Resource-free converters can omit it and reuse `arguments`; handle-bearing custom
converters must provide the prepared form and receive a generation diagnostic if
it is absent. This does not change the declaration-level expansion API.

Ownership remains explicit. An owned vector return moves its elements; a
borrowed vector or slice return uses borrowed element projections. An explicit
`expand_param!(Element)` or `expand_return!(Element)` on a collection occurrence
configures each element using the same constructor/getter rules as a scalar
occurrence. Borrowed collection inputs cannot consume handles: declare a
constructor taking borrowed inputs when the source elements need cloning.
Row conversions reject reference elements, mutable collection views, zero-wire
elements, boxed slices, maps, sets and nested `Result` values. Direct writable C
views of compatible numeric slices and arrays bypass row conversion.

For an explicit element expansion, C receives one typed `{ data, len }` carrier. Each row contains the element's
ordinary boundary fields, with generated row definitions and option/field
comments in the header. Input storage remains caller-owned and must be readable
for the call. Output row storage belongs to the caller after success. The
matching `..._rows_free` releases **only the row allocation**: first free or
transfer owned handles, text buffers and nested row buffers using their matching
destructors. Do not pass stack storage or a different row schema to that function.
This permits moving element handles back into Rust before freeing their old row
storage. Failed output preparation reclaims unpublished elements automatically.
A structured error's generated destructor releases its collection fields recursively,
including owned elements and nested row allocations.

JNI exposes `List<T>` (nullable for optional collections) and transports rows
through object arrays. Each element
must expose exactly one Kotlin input/output value; declare a data class to wrap
multiple fields. General collection fields inside data classes are not yet
supported. Inputs snapshot list structure once before choosing locks, then read
handle addresses while all active handles are locked. Handle locking uses
reentrant monitor acquisition in address order. JNI
validates row shapes and active field types, using local reference frames per
row. Native failure before input ownership acknowledgement leaves input handles live;
after acknowledgement Kotlin marks every selected handle consumed. Prepared
outputs are reclaimed on failure. These row arrays and boxed JVM scalars are a
correctness-oriented transport, with no zero-copy or throughput claim.

C/JNI use a `Chain` for optional presence controls and a `Container` for
collections. Both have one child description, irrespective of runtime element
count. A collection's child describes one element; only the container's carrier
wires appear at the enclosing boundary. For example:

```text
Chain(meta: Optional, controls: presence flag if needed)
  child:
    Container(meta: Sequence, wires: collection carrier)
      child:
        Chain(meta: Optional, controls: element presence if needed)
          child: Leaf(integer)
```

`wire_definitions(nodes)` visits every definition above once. `boundary_wires(nodes)`
visits only the outer presence flag and collection carrier. Traversing the
container's child separately gives one row's boundary. C/JNI use these structural
rules for function signatures, result packets, sequence rows and callback arguments.
Element schemas retain structural paths; runtime elements are not separate tree
nodes. Metadata selects row-buffer or callback delivery without changing this rule.
Custom codecs can implement `sequence_input` and `sequence_output` to reuse the
shared validation, acquisition, construction and output-ownership phases.

### Bulk C-representation expansions

JNI packs materialized collection **outputs** by default. This includes vectors,
slices and fixed arrays with rows containing text, bytes or handles. Nested
collections share one enclosing frame. The same default applies to Rust-to-Kotlin
callback arguments and automatic collection components of expanded results.
Explicit ordinary collection expansions keep nested automatic rows ordinary.
Callback/fold delivery retains its own behavior.

JNI also packs top-level **input** lists automatically when they meet three
conditions. This applies to vectors, shared slices, shared vectors and fixed
arrays exposed as Kotlin lists.

- The parameter uses the default list conversion, with no input override for
  the parameter, collection type or element type.
- Each element is a declared data class whose fields are direct scalar or text
  values. A field may wrap the value in one `Box` and may have an outer
  `Option`, as in `Option<Box<String>>`. Rust constructs the box after decoding.
  Handles, nested collections and custom field conversions do not qualify.
- The function has at most 125 parameters and each resolves to a single leaf,
  a sequence or a bulk frame. This leaves room for the frame length and hidden
  arguments within the JVM parameter limit.

The public Kotlin type stays `List<Row>`. Kotlin snapshots the list once.
For a packed shared slice, native code can use two independent 1 KiB stack
buffers per argument, one for frame bytes and one for reconstructed rows.
Each spills to the heap when needed. Individual fields such as boxed text
can still allocate. The temporary slice lives through the Rust call.

The packed rows and text must fit in one JVM byte array. Malformed UTF-16
reaches the input error handler. To keep ordinary object rows for one input,
declare its representation explicitly without `.bulk()`. For a `Vec<Row>`
parameter named `values`, use this expansion.

```rust,ignore
.fun(fun!(rows_echo).expand_param("values", expand_param!(Vec<Row>).variant_self()))
```

Other inputs and scalar returns use ordinary transport unless an expansion
selects bulk. Direct byte buffers keep their byte-array representation.

To expose a byte sequence as a `List<Int>` at a function boundary, explicitly
expand its elements. The same declarations work with `[u8; N]` in place of
`Vec<u8>`. The fixed width and the `u8` input range are still checked.

```rust,ignore
fun!(echo)
    .expand_param("value", expand_param!(Vec<u8>).element(expand_param!(u8).variant_self()))
    .expand_return(expand_return!(Vec<u8>).element_objects(expand_return!(u8).field_self()))
```

`JniGen::builder().set_bulk_collection_outputs(false)` disables automatic
packing for **outputs only**. Input selection is independent. Explicit type-wide
expansions and local overrides take precedence. To keep one result ordinary,
use the following declaration.

```rust,ignore
.fun(fun!(rows).expand_return(expand_return!(Vec<Row>).field_self()))
```

Register the same expansion through `.expand(...)` to keep that collection type
ordinary project-wide. Explicit `.bulk()` continues to work with automatic
selection disabled. Generated public Kotlin types remain the same, but the native
carrier signatures change; regenerate Kotlin and native bindings together.

Import `prebindgen_jni::prelude::*` to enable JNI-specific declaration methods
such as `.bulk()`. Add `.bulk()` to an existing expansion to select bulk transport
explicitly:

```rust,ignore
JniGen::builder()
    .expand(expand_param!(Packet).variant(fun!(packet_from)).bulk())
    .expand(expand_return!(Packet)
        .field(fun!(packet_sequence))
        .field(fun!(packet_payload))
        .bulk());
```

The constructors, getters, conversions and ownership rules remain those of the
expansion. Kotlin packs the resulting primitive fields and buffer descriptors
into one byte frame; Rust decodes that frame without inspecting Java objects per
field or row. Return values use the same frame format in the other direction.
An ordinary value retains its existing public Kotlin parameters and result build
lambda. `Vec<T>`, shared slices, shared vectors and fixed-size arrays pack rows
contiguously; nested sequences and optional values are supported. A bulk element
default lifts the enclosing collection into the same frame. Fixed arrays reject
a wrong length before acquiring or consuming any handles.

A per-function expansion replaces the type default, including its bulk setting:

```rust,ignore
.fun(fun!(send_packet)
    .expand_param("packet", expand_param!(Packet).variant_self()))
```

Callback declarations use the same modifier on their argument/result expansions.
Nested bulk scopes merge into their enclosing frame. Collection elements retain
their existing public Kotlin type. As with ordinary collection transport, each
element must expose one Kotlin value. Use a declared data class and a direct
representation override for collection occurrences when a type-wide expansion
exposes multiple values.
Individual multi-value argument/result expansions retain their flattened public
parameters and result build lambda. `.callback_return()` and
`.callback_return_only()` remain available: their fold variants use the existing
per-row callback protocol even when the ordinary materialized return selects bulk
by default. Explicitly combining `.bulk()` and per-row callback delivery in one
return recipe is still diagnosed. Callback
objects themselves cannot be stored in a bulk record.

`prebindgen-reprc` supplies shared generated `Record` schemas and strict external
`LayoutArtifact` JSON for opaque storage dimensions. C uses these records directly
for its collection rows, structured errors and result carriers, and shares the
layout artifact parser. JNI consumes the target-evaluated wire-record measurements.
C's existing transport is retained; `.bulk()` currently selects the JNI transport.

Every generated native library evaluates `size_of`, `align_of` and `offset_of!`
for its target. On first use, Kotlin fetches all required layouts with one native
query and caches them in `BulkLayouts`. Protocol/schema identity, dimensions and
field extents are checked at initialization. No host offsets are baked into
Kotlin, so the same Kotlin artifact can accompany different target libraries.
The measured layout describes the expanded wire fields, independently of the
source record's Rust representation. Rust constructs source values through the
existing conversion plans.

External opaque C layouts retain their version 1 JSON format for size/alignment.
Target and captured source-feature guards remain enforced by the C adapter.
Probe execution remains external to prebindgen.

Frames contain offsets and lengths rather than process pointers to strings or
nested rows. Rust accesses individual padding-free carriers with checked,
unaligned reads and writes; padding in generated frames is initialized to zero.
No arbitrary bytes are cast into a source struct. Existing primitive/enum/UTF-8
validation and handle ownership phases still run. Failed input validation leaves
owned Kotlin handles live; failed output delivery reclaims native allocations.

Bulk text uses UTF-8 and rejects malformed UTF-16 input rather than replacing it.
128-bit integers use an explicit 16-byte big-endian wire field, preserving the
existing BigInteger conversion. Other scalar carriers use target byte order.

Kotlin snapshots bulk input collections, allocates a frame,
and encodes its payloads; the JNI boundary copies the initialized bytes once per
frame. Rust still constructs the requested source values. Native results allocate
a frame and one Java byte array; Kotlin constructs the requested result objects.
The native transport creates no per-element Java object arrays or boxed primitive
objects and makes no per-element JNI calls. Kotlin public lists still box
primitive elements when their declared collection type requires it.
Handles retain the existing locking/acknowledgement policy and require Kotlin
ownership bookkeeping. Buffer growth, UTF-8 encoding and ordinary source value
allocation can still allocate; this is not a zero-copy source-vector conversion.
For a small scalar, ordinary JNI parameters can be cheaper than a bulk frame.

Bulk and ordinary transport benchmarks, including small-call and byte-payload
counterexamples, are in [the JNI comparison fixture](examples/bench-bulk/README.md).

### Callback delivery of sequence returns

Select `.callback_return()` on a function to keep its ordinary return and add
callback delivery. C emits `<function>_each`; Kotlin emits `<name>Fold`.
Use `.callback_return_only()` to expose only the callback variant. That explicit
choice also supports decomposed Kotlin elements with several values, without
requiring a data class. Both variants use the same declared element projections, including getters that
project a sequence from another source type. Presence follows the output tree. Callback variants are
compiled from declarations: a manually prebound output slot needs an explicit
`expand_return` override. Return projections that also expose unrelated values
outside the sequence are rejected.

```rust
// C: the caller supplies a valid nonnull visitor.
.function(fun!(numbers).callback_return())
// JNI package declaration:
.fun(fun!(numbers).callback_return())
```

For `fn numbers() -> Vec<i64>`, C receives:

```c
uintptr_t pb_numbers_each(void (*callback)(void *context, int64_t v0), void *context);
```

The visitor runs once per element; the return value is the delivered count.
Each invocation transfers its owned element fields to the visitor. Free or
retain those fields explicitly. Earlier deliveries remain caller-owned if a
later conversion fails. Result functions still use explicit error outputs and
leave success-output storage unchanged on failure; consuming inputs retain their
ownership acknowledgement. During a C visitor, that acknowledgement output has
not yet been written: moved inputs already belong to Rust and must not be used.
The caller supplies a valid nonnull visitor. Borrowed inputs remain live throughout the
call, and C visitors must not unwind or longjmp.

Kotlin can fold into any accumulator:

```kotlin
val sum = numbersFold(0L) { acc, number -> acc + number }
```

Rust calls a generated JNI bridge once per element, passing primitive fields as
JVM primitives and object fields as references. The method is resolved once per
native invocation. The bridge retains raw rows in Kotlin and takes ownership of
each accepted row. If a later row fails, Rust reclaims the rejected row and Kotlin
reclaims the previously accepted rows. Ordinary JNI object-array returns instead
retain native ownership through a guard that can walk their completed rows on
failure. Both paths avoid retaining native commit closures per row. Callback
delivery does not allocate a JNI array containing all element rows or box
primitive callback arguments in Rust. User folders run
after JNI returns, input ownership is acknowledged and handle locks are released.
This prevents user re-entry while Rust borrows are live. It deliberately buffers
the result before running user code; it does not provide constant-memory streaming
or early termination. The existing list-return variant remains available.

For collections of at least 64 rows, Rust sends the known length to the internal Kotlin
collector before delivering rows. The collector reserves backing-array capacity
once, avoiding growth and repeated reference-array copies. Smaller collections skip
this hint to avoid additional JNI setup calls. Reservation failure transfers no
rows; Rust releases the still-owned output values. Public fold signatures and
per-row delivery remain unchanged.

A folder receives the accumulator followed by each element's projected Kotlin
values. It owns handles from successfully completed steps. If a folder throws,
the current element and all remaining undelivered elements are cleaned up, and
the same exception is rethrown. Handles retained from earlier successful steps
remain caller-owned; `take()` can retain a handle from the failing step.
`Option<Vec<T>>` returns null without invoking the folder for None; Some(empty)
returns the initial accumulator. With a nullable accumulator type, a null final
accumulator and None both return null. Result errors use callbacks returning the same
accumulator type, and do not invoke the folder.

Retained source callbacks, including buffered sequence arguments, are described
below. Byte-buffer returns keep their existing transport and are not selected as
element-wise sequences by these declarations.

## JNI function returns

Ordinary JNI functions return a single wire directly in its JVM primitive or
reference type; zero-wire results return `void`. Multiple wires travel as typed
arguments to a synchronous generated success callback. Binding failures and typed
source errors use separate methods on the same generated capture. There is no
intermediate `Object[]` result packet or primitive boxing at this transport
boundary. Collection row arrays remain part of their selected representation.

Kotlin reconstructs public results and invokes `build`, domain-error handlers and
binding-error handlers after JNI returns and handle locks are released. Native
output ownership commits only after callback delivery succeeds. If later Rust
cleanup panics, Kotlin reclaims committed success outputs before invoking the
binding-error handler. Typed errors retain their scoped handle cleanup and
`take()` ownership rules.

Captures are shared by their JVM argument signatures and pooled per calling
thread and nesting depth. First use of a signature or a deeper nested call can
allocate a capture; warmed calls reuse it. `finally` releases each frame and
clears reference fields. Nested calls from source callbacks, destructors and user
handlers retain independent results. No native-thrown exception is used as the
ordinary error channel; pending JVM exceptions preserve their original identity.

Very wide callback payloads split into JVM-valid chunks before ownership commits.
A native signature already using all 255 parameter slots keeps its packet
transport, as do custom delivery plans that declare their own protocol. The
internal native signatures change with this transport: regenerate and rebuild
Rust and Kotlin together.

The public generic `build` function type can still box its logical arguments.
Handle wrappers, collection snapshots/rows, input ownership acknowledgements and
representation-required string/byte encoding retain their existing costs. This
optimization does not make every binding allocation-free.

For a release-library comparison with a checkout of an earlier generator, run:

```sh
KOTLINC=/path/to/kotlinc python3 examples/bench-jni-returns.py \
  --baseline /path/to/baseline-checkout --target-dir /tmp/jni-return-bench
```

The benchmark uses separate Cargo outputs and JVM processes, measures warmed
scalar, unit, expanded and handle-return calls, and reports JVM bytes/call with
HotSpot's `ThreadMXBean` alongside median latency. It excludes native Rust
allocations from the byte count. Scalar/unit probes assert negligible JVM
allocation after warmup; latency is a local microbenchmark, not packet throughput.

## Retained JNI source callbacks

JNI binds direct function parameters of the form
`impl Fn(...) -> R + Send + Sync + 'static`. Omitting `-> R` means `()`.
`Send`, `Sync`, and `'static` bounds may be omitted. The generated
Kotlin parameter uses a typed `fun interface`; ordinary `.fun(fun!(...))` declarations
select these functions without extra callback configuration.

Callbacks also work in source constructors selected by input expansions. For a
constructor `handler_new(callback: impl Fn(Sample)) -> Handler`, declaring
`expand_param!(Handler).variant(fun!(handler_new))` lets a bound function taking
`Handler` receive the generated callback interface instead. The constructor does
not need its own `.fun(...)` declaration. Nested constructors, selector alternatives,
optional inputs and collections reuse the same callback conversion. Inactive
alternatives do not register callbacks; a later argument validation failure releases
any callback captures already retained while preparing that input.

```rust,ignore
#[prebindgen]
pub fn subscribe(callback: impl Fn(Sample) + Send + Sync + 'static) -> Subscription { /* ... */ }
```

Callback arguments use their type-wide output expansions and declared data/enum
representations. Public interfaces retain source type names (`SampleCallback`),
even when a Kotlin class is renamed, and live in the first argument type's package.
Zero-argument callbacks share `VoidCallback` in the root package. Identical public
signatures share an interface; conflicting signatures or handle ownership contracts
with the same name are diagnosed.

Declare callback defaults with `callback!`, placed alongside other classes:

```rust,ignore
.package(package!("handlers")
    .class(callback!(impl Fn(Packet, i64) -> Decision)
        .name("PacketHandler")
        .expand_param(0, expand_return!(Packet)
            .field(fun!(packet_payload).name("payload")))
        .expand_return(expand_param!(Decision)
            .variant(fun!(decision_from_flag)))))
```

Callback arguments leave Rust, so `.expand_param(index, ...)` accepts output
conversions such as `expand_return!`. The callback's result enters Rust, so
`.expand_return(...)` accepts input conversions such as `expand_param!`.
Argument indices start at zero: `Fn` signatures have no parameter names.
The declaration above emits `handlers.PacketHandler` in the configured package
prefix, including when no exported function uses the interface. Its callback
signature must occur in a parameter of a supplied nongeneric source function; a
declaration with no matching occurrence is a generation error. Unexported source functions
and constructor helpers count as occurrences. Matching uses the same normalized
argument and return types as callback defaults.

Override a particular callback through the ordinary function parameter API:

```rust,ignore
.fun(fun!(register_special).expand_param("callback",
    callback!(impl Fn(Packet, i64) -> Decision)
        .name("SpecialPacketHandler")
        .expand_param(0, expand_return!(Packet)
            .field(fun!(packet_priority)))))
```

This changes argument zero while inheriting the declared callback's result
conversion, other arguments and package. A selected argument or result conversion
replaces that whole conversion tree. Unspecified settings inherit callback
signature defaults, followed by ordinary value-type defaults. Callback settings
do not change ordinary functions' conversions. Unit callbacks retain an empty unit
return representation; an input expansion requiring a returned value is rejected. Signature matching resolves Rust
type names and ignores `Send`, `Sync`, `'static`, and an omitted `-> ()`.
Use a distinct `.name(...)` when an override changes the Kotlin signature or
handle ownership contract of an existing interface.

Constructor arguments accept the same local declarations through input trees:

```rust,ignore
JniInput::constructor("handler_new", [
    callback!(impl Fn(Packet, i64) -> Decision)
        .name("ConstructedPacketHandler")
        .expand_return(expand_param!(Decision)
            .variant(fun!(decision_from_number)))
        .into(),
])
```

These overrides also apply when that constructor is used inside optional or
collection inputs. Callback configuration is resolved during generation and adds
no runtime tracking or Kotlin grouping objects. Explicit callback argument
expansions transfer produced handles to the callback author, like explicit
type-wide output expansions. The configured callback API is supported by JniGen;
the C adapter retains its existing automatically configured callbacks and rejects
callback-specific names or conversion overrides.

Registration retains a JVM global reference and caches the bridge method. Rust
closures can retain that reference beyond registration and invoke it concurrently
from native worker threads. Each invocation attaches its thread as needed. Void
callbacks using built-in conversions with only primitive JNI arguments, including
handle addresses, create no local references. If the only reference argument
is a built-in string, the void callback guards its local reference from
creation through the upcall and deletes it on exit, including on failure.
An absent string needs no local or frame. Multiple strings, other reference
arguments, custom converters and non-void returns keep a local-reference
frame around the whole call. Dropping the last Rust closure releases its JVM
capture.
User callbacks run synchronously on the invoking thread, including during an
outer native call. Generated handles use reentrant JVM
monitors: native calls, `close()` and `take()` serialize between threads, and the
same thread can reenter a monitor. There is no callback-depth tracking, active-borrow
reservation or callback-specific lock timeout. Callers must respect Rust borrows:
a callback must not close or consume a value still used by its caller, or create
conflicting mutable/shared references. Applications must avoid lock cycles when a
native caller waits for a callback on another thread. Source interior locks can
also deadlock or panic on reentry.

Borrowed arguments are observed through their output conversions. Unexpanded opaque
handle arguments are closed after `run`, including when it throws; `take()` retains
a separate owning Kotlin wrapper. Explicit output expansions of the callback argument type (or its optional payload)
transfer their handles to the user. Field-type defaults do not rewrite a data
class's properties; the containing argument's expansion controls that record. Once reconstruction succeeds, those handles stay user-owned even if
`run` throws. Reconstruction failure reclaims all unpublished argument handles.
Native output ownership commits immediately before the upcall and transfers to the
Kotlin bridge without a per-invocation acknowledgement array or native rollback
registry. If invocation fails before bridge entry (for example,
JVM stack exhaustion), committed handles may leak.

Callback conversion, upcall and returned-value failures produce `tracing` ERROR
events on the `prebindgen::callback` target. Generated callbacks attach the Kotlin
interface name and JVM method descriptor as `callback` and `signature` fields;
the `error` field contains the failure message. Applications choose a tracing
subscriber to collect, filter or format these events. C callbacks record their
generated callback name and Rust signature in the same fields. Successful invocations
perform no diagnostic formatting or logging. JNI still describes and clears
callback-created JVM exceptions on failure so subsequent invocations remain usable.
Callback-result cleanup failures also use this tracing target. A panicking
subscriber is contained on the failure path. Without a tracing subscriber,
failures retain a stderr fallback. Subscriber filters control structured events;
JVM exception descriptions still go to `System.err` independently of those filters.

Callbacks returning `()` report failures and let Rust continue.
Callbacks returning a value raise a Rust panic on failure, as described below.
In both cases callback-created JVM exceptions are described and cleared, so later
invocations can run. The invocation uses the
checked JNI call without additional exception probes on the successful path. The
invoking thread must have no pending JVM exception before entering the callback.
Registration errors use the function's ordinary binding-error callback.

Callbacks support scalar, string, byte, record, optional, enum and buffered
sequence argument conversions, including declared projections. Vectors and borrowed
slices can contain records with handles, including nested records, optional fields
and nested collections.

For a callback taking `Vec<Row>`, where `Row` contains native handles:

| Output declaration | How handle fields reach Kotlin | Who closes the Kotlin handles |
| --- | --- | --- |
| No output expansion for `Row` or `Vec<Row>` | Clone the fields; their types must implement `Clone`. | The generated bridge closes them after `run`, including when it throws. |
| `expand_return!(Row).field_self_into()` | Move the fields out of each owned row; `Clone` is unnecessary. | The generated bridge still closes them after `run`. |
| `expand_return!(Vec<Row>).field_self_into()` | Move the fields out of the owned rows. | The callback implementation must close them, even if `run` throws. |

When the bridge closes handles automatically, call `handle.take()` during the
callback to keep one. Use the owning wrapper returned by `take()` and close it
when finished. These output declarations apply to every matching callback in the
generator, as well as ordinary function returns.

A callback taking `&[Row]` borrows the Rust rows, so their fields cannot be moved
out. The default conversion clones handle fields and the bridge closes those
clones after `run`; the original Rust rows remain untouched. A declaration for
`Vec<Row>` does not change this behavior. The moving `Row` conversion in the table
requires owned rows and cannot also serve borrowed slices of that row type.

If Rust cannot finish converting the arguments, it drops the allocations prepared
so far and skips that callback invocation. If Kotlin cannot construct the complete
argument list, it closes the delivered handles without calling user code.

Mutable arguments, `Result` arguments, callbacks taking callable-signature arguments,
explicit higher-ranked bounds, and `FnMut`/`FnOnce` are rejected. Callbacks are accepted
as direct parameters of exported source functions or input constructors. The covertest
exercises retained and concurrent callbacks, output ownership, reentry, exception
containment, and release of JVM captures under `-Xcheck:jni`.

### Values returned by callbacks

A callback can return a value to its Rust caller:

```rust,ignore
#[prebindgen]
pub fn evaluate(callback: impl Fn(i64) -> i64 + Send + Sync + 'static) -> i64 {
    callback(21)
}
```

The generated Kotlin call is `evaluate({ value -> value * 2 })`, which returns `42`.
Its callback interface has `run(value: Long): Long`; the generated parameter name
may differ. Interfaces for callbacks returning values include the return type in
their names, such as `i64Toi64Callback`.

The returned value uses the same conversion as an argument passed from Kotlin to
Rust. Type-wide `expand_param!(R)` declarations therefore also apply to callback
results of type `R`. Scalars, strings, bytes, enums, optionals, collections, owned
handles and data classes without handle fields are supported. The conversion must
expose one Kotlin value. Borrowed results and `Result` values are unsupported by
the adapters; Flat can still represent those signatures for other consumers.

Returning an owning handle gives Rust ownership of its value and marks the Kotlin
wrapper consumed. Kotlin must not close or use that wrapper afterward. To return
a handle that the bridge would otherwise close after the callback, return
`handle.take()`. Handle addresses collected before validation are reclaimed if
return validation or construction fails. A VM failure while completing the JNI handoff or reading
its raw result can strand handles that Rust has not yet received, just as failure
to enter a callback can lose its arguments.

Values with a JVM primitive representation return directly in that type. Multiple
native fields travel in an object array. Unit callbacks keep their existing invocation path.
If a callback returning a value throws, or conversion fails, the trampoline raises
a Rust panic after leaving its JNI frame and clearing the JVM exception. The
synchronous generated JNI boundary catches the panic and uses its binding-error
handler. A retained callback invoked on a Rust worker thread unwinds that thread
unless Rust catches the panic; `panic=abort` terminates the process. No substitute
return value or `Default` implementation is required.

## Retained C source callbacks

The C adapter also accepts `impl Fn(...) -> R` parameters, including callbacks
selected through input constructors. Declare their source functions with
`.function(fun!(evaluate))`. The C caller supplies a valid nonnull `run` function
and keeps the callback context live for its declared lifetime.

For the Rust parameter `evaluate(callback: ...)`, the header provides a
`pb_evaluate_callback` type (`pb` is the configured prefix):

```c
static int64_t twice(void *context, int64_t value) {
    (void)context;
    return value * 2;
}
int64_t answer = pb_evaluate((pb_evaluate_callback){ .run = twice });
```

The callback value contains `run`, `context` and an optional `drop(context)`.
Rust retains the context with the closure and calls `drop` once when the last
owner of that closure is released. Input ownership transfers only after validation;
`Result` wrappers report acceptance through their existing `ownership` flag.
The context must stay live until then, and callback functions and context access
must support the threads permitted by the Rust signature.

Rust-to-C callback arguments use ordinary output conversions. The C callback owns
any delivered owning handles, inline owners and row allocations, and releases them
with the generated typed destructors and row-storage freer. Borrowed views and
opaque pointers are valid only during `run`. A direct `&mut T` for an opaque type
gives C exclusive access to the original value. A callback can pass that pointer
to a borrowing operation, and Rust observes the changes when `run` returns.
Never retain, free or consume the loan, or access the same value through an alias.
Mutable collection arguments to callbacks remain unsupported.

Values returned from C use ordinary input conversions. C returns one native field
directly and uses a generated result structure for multiple fields. The header also provides
`pb_evaluate_callback_return` and collection argument aliases where applicable.
Owned handles and inline owners move into Rust; inline callback results travel
by value, including when ordinary function inputs use owner pointers. Returned
input byte buffers and row storage are borrowed while Rust copies or converts them.

A constructor that decodes the callback result can borrow a mutable fixed array.
The header gives the required `len` next to `run` or the field that supplies the
view, including row and tagged payload fields. Use an integer literal for the
array length so the generator can state the exact element count. Keep the
descriptor unchanged and give Rust exclusive access to the writable elements
until decoding finishes. A buffer local to `run` would expire too early.

For callbacks returning buffers or rows, an optional `release_result(context,
result)` function runs after decoding, including on conversion failure. It can free
storage allocated by the C callback. It must not drop handles or inline owners
moved into Rust, including owners whose old descriptors remain in returned rows.
Without this function, returned storage must remain valid throughout decoding;
concurrent invocations must not overwrite storage another invocation is using.
C callback return-conversion failures raise a Rust panic on the invoking thread.
A synchronous `Result` export reports the failure through its C error output; a
non-`Result` export configured with `.panic()` aborts. Rust may catch the panic
before either boundary is reached. An uncaught worker-thread panic unwinds the
worker; `panic=abort` terminates the process.

## Result returns

Declare how to project source errors explicitly, using typed output expansions
or a message mapper. A mapper takes exactly `E` or `&E` and returns `String`;
ownership follows that signature. No error fields or `Display` implementation
are inferred. For example, for a source function
`open_session(...) -> Result<Session, Error>` and helper
`error_message(error: &Error) -> String`:

```rust,ignore
// C builder: return a caller-owned message through char **error.
.opaque_error(syn::parse_quote!(Error), "error_message")
.function(fun!(open_session))

// JNI builder: project typed error fields, just as for ordinary outputs.
.expand(expand_return!(Error).fields_into(fields!(error_into_parts)))
.package(package!().fun(fun!(open_session)))
```

A function's `.on_error("another_message")` overrides the type-wide mapper.
Mapper helpers are captured automatically but are not exported unless separately
declared. Return expansions and their defaults apply to `T`, the success type.
The success value can be an optional value, enum, record, or owned handle, using
the same conversions as an ordinary return. `Err` skips all success-output
preparation and delivery. Source errors and unpublished success values are
released through ordinary Rust ownership.

C follows the explicit error-output convention. `.opaque_error(type, mapper)`
(or `.error_mapper(type, mapper)`) delivers an allocated C string through
`char **error`; release it with `<prefix>_free_error`. Alternatively,
`.error("error_name", type)` declares a record error, whose fields use ordinary
output declarations. C receives `<prefix>_error_name *error`; release its owned
fields with `<prefix>_drop_error_name`. Structured source errors preserve their
fields, and binding failures construct the same error type through `From<String>`.
If converting a source error fails before delivery, C reports that failure through
`From<String>`. If constructing or converting this replacement also fails, C
initializes the error record to zero, with no owned allocations, so its generated
destructor remains safe. An error output can be NULL to discard details.
Success leaves error storage unchanged; release any prior error before reusing
that storage.

For Result calls, a success wire with an unused niche is returned directly, with
that niche indicating failure (for example NULL for a handle). If no success
wire has a niche, the function returns `bool` and writes success values through
output parameters. Those outputs remain unchanged on failure. For example:

```c
int64_t value;
char *error = NULL;
if (!demo_read(&value, &error)) {
    fprintf(stderr, "%s\n", error);
    demo_free_error(error);
}
```

Calls that consume owned values additionally require `size_t *ownership`.
It reports the number consumed in active argument, row and field order, even
when a later input, source call or output conversion fails. This consumed prefix
belongs to Rust; unread inputs remain caller-owned. All success, ownership and
error output storage must be pairwise disjoint. Non-Result calls need no receipt
because failures abort the process.

JNI converts `Err(E)` through the ordinary output declarations for `E`, including
`expand_return!`, data/enum classes and explicit borrowed/owned projections. The generated
`<Error>Handler<R>.run(...)` receives these typed values. A message mapper is an
explicit alternative that generates `<Error>MessageHandler<R>` with one String
parameter. Neither representation is selected from the error's field contents.

A fallible Kotlin function takes `onError` for domain errors and
`onBindingError: JniErrorHandler<ReturnType>` for conversion failures, closed
handles and caught Rust panics. An infallible function has just the binding
callback, named `onError`. A handler may return a fallback value of the function's
return type or throw. Both handlers execute after the native call returns and
after handle locks are released. Owned handles passed to a domain handler are
closed after it finishes, including when it throws; use `handle.take()` to retain
an owning handle beyond the callback. Native input ownership acknowledgements
are applied before invoking a handler.

Binding handlers default to throwing `IllegalArgumentException` in Kotlin.
Domain handlers are required unless `.error_class(E, "java.io.IOException")`
explicitly supplies a throwing default for a message-mapped error. That convenience
also emits `@Throws` for Java callers; it does not throw the source exception
inside JNI. Callers can replace either default with their own callback. Existing
pending JVM exceptions, such as allocation failures, propagate unchanged.
An error projection or mapper that fails is a binding failure.

`Result<(), E>` returns a C boolean without a dummy success output and Kotlin
`Unit`. Error routing supports only an outermost owned
`Result<T, E>` return. Result inputs, Result-valued fields, borrowed Results,
nested Results inside the success value, and fallible helpers used as expansion constructors or getters are
not yet supported. Spell both generic arguments explicitly using `Result`,
`std::result::Result`, or `core::result::Result`; one-argument aliases such as
`io::Result<T>` are not resolved. Named opaque aliases remain opaque.

Adapter authors use their own result operation through the corresponding binding
helper. C keeps `COutputUnary::Result`; its shared `Codec::source_error` path
returns a `SourceErrorPlan` pairing the payload tree with propagation. The default
requires an explicit mapper and delegates to `mapped_error`.

JNI configuration uses `JniOutputUnary::ConfigResult`; the resolved
`JniOutputBranch::Result` owns ordinary Ok/Err conversion children. The compiled
return converter owns both payload converters, replacing the separate error-binding
lifecycle and generated error helpers. Custom Kotlin output wrappers forward
`domain_error()` and `with_domain_error()` along with outcomes, native fragments,
delivery and Kotlin projections. An explicit mapper still accepts E or &E, even
when E itself is a reference: `&str` and `&&str` remain distinct mapper arguments.
Typed outputs, explicit mapped messages and the separate binding-failure handler
retain their behavior. See the [migration guide](docs/declaration-codec.md#root-and-result-migration)
and [complete custom wrapper](examples/covertest-kotlin/build_support/output_contracts.rs).

## Fieldless enums

Declare an enum explicitly in each adapter:

```rust,ignore
// JNI/Kotlin
.package(package!("model").class(enum_class!(Priority)))
// C
.enum_type("priority", syn::parse_quote!(Priority))
```

Both adapters currently use a signed 32-bit integer representation. They preserve
Rust discriminants, including negative values, gaps and implicit successors.
Kotlin emits an `enum class` with a `wireValue` property and checked `fromWire`
factory; ordinal positions never define the binding. Infrastructure members are
renamed with leading underscores if a source variant uses the same name.
Kotlin's built-in entry names `name`, `ordinal`, `entries`, and the generated
code's package reference `kotlin` require an explicit
override, for example `enum_class!(Code).variant_name("name", "Name")`.
Unknown overrides, duplicate overrides and duplicate foreign entry names fail
at generation time. Source variants are never renamed implicitly.
C emits an `int32_t` typedef and named constants, for example
`pb_priority_High`. The C compiler's native enum layout is not part of the ABI.

`prebindgen-flat` retains variant names and source discriminant expressions.
`prebindgen-declarations::EnumMapping` resolves the integer mapping and generates
exhaustive output matches. JNI checks input tags; C assumes valid tags. Generated
Rust assertions compare the mapping with the actual source discriminants. No
integer is transmuted into an enum. Rust `repr` attributes do not determine the
foreign carrier. No `Copy` or `Clone` implementation is required, and shared
references are converted by value. Mutable enum references are unsupported.

Enums work as parameters, results, fields of Kotlin data classes, and fields in
explicit C constructor/projection expansions. `Option<Enum>` and nested options
reserve unused integer representations, starting below zero and skipping actual
variant values. For an enum with variants `-2`, `-1` and `0`, the first two
absence representations are `-3` and `-4`. JNI rejects unknown active inputs;
C callers supply valid tags. In both adapters,
reserved values are accepted only by the corresponding optional layers.

This increment supports exhaustive, nongeneric enums with unconditional
fieldless variants. Discriminants must be integer literals (optionally negative
or parenthesized) or implicit successors, all within `i32`; expressions involving
constants or arithmetic are diagnosed during generation. Enums with payloads,
`cfg`/`cfg_attr`-decorated enums or variants and `#[non_exhaustive]` remain unsupported. The existing
nonzero-size rule still applies; a single-variant enum can use `#[repr(i32)]`.
Enums implementing `Drop` are unsupported: Rust rejects the generated source
checks that cast variant discriminants to integers.

## Optional values and niches

Both adapters compose `Option<T>` around the existing conversions for `T`,
including type-wide expansions and explicit borrowed/owned output projections.
Occurrence overrides may name either the whole `Option<T>` or its payload `T`;
payload overrides are lifted through the optional layers.
Absent inputs skip payload validation, resource checks, acquisition and construction.
Absent outputs skip payload conversion. Prepared output allocations remain owned
by Rust until delivery succeeds, and Kotlin rollback closes only present handles.
Borrowed text, byte slices and handle inputs are supported inside `Option`;
shared-reference outputs preserve the adapter's borrow policy. C opaque references
remain loans; JNI opaque references require an explicit owning-copy projection
or field expansion. Optional wrapping does not authorize copying.

A **niche** is a wire representation unavailable to a present payload. The shared
compiler uses an eligible niche instead of adding a presence wire:

| Payload | C absence | JNI absence |
|---|---|---|
| Opaque pointer / handle | Null pointer | Zero handle |
| `char` | `0x110000` | `-1` |
| Fieldless enum | Unused integer | Unused integer |
| `u8`, `u16`, `u32` | Separate presence flag | `-1` in the wider signed carrier |
| Text, bytes | Separate presence flag | Null Java reference |
| Selector tag | Separate presence flag | `-1` (valid arm indices are nonnegative) |
| Other scalars | Separate presence flag | Separate presence flag |

A presence flag is an `i32` with exactly `0` (absent) or `1` (present). Other
active flags are errors. C callers supply the documented sentinel for absence;
Kotlin callers supply `null`, and scalar sentinel values supplied as non-null
arguments are rejected. C buffers have no null niche: a null pointer with zero
length is a valid empty buffer. JNI strings and byte arrays use null for absence;
empty strings and arrays remain non-null present values. No valid scalar value
is reserved as a sentinel.

Only unconditional payload wires can donate a niche. Selector-arm wires cannot
supply niches. Optional plans can retain unused representations for outer layers:
C encodes `Option<Option<char>>` in one `uint32_t` (`0x110001` for outer `None`,
`0x110000` for `Some(None)`). JNI uses `-2` and `-1` for nested optional chars and
widened unsigned scalars. Once a domain is exhausted, additional layers use flags.
A JNI handle, string or byte array offers null once. Once an inner option uses
it, an enclosing option adds a flag. JNI selector tags and newly added presence
flags offer negative values in sequence, so further enclosing options can reuse
the tag instead of adding more flags. For example, `Option<Option<Option<String>>>`
uses one string reference and one tag: tag `-1` means outer `None`, tag `0` means
`Some(None)`, and tag `1` allows the reference to distinguish `Some(Some(None))`
from `Some(Some(Some(text)))`. Selector-arm payload wires remain ineligible;
the selector tag itself is unconditional. Other wires in an optional payload
cannot supply another niche, because an absent payload fills them with defaults.
C headers document the exact discriminator argument or result field for each
optional value, including enclosing optional values.

Adapters implement `Codec::input_optional` and `Codec::output_optional`. Each
receives its directional payload tree and presence binding, then returns
`OptionalEncoding`: adapter metadata, a separate flag or niche presence test,
and inactive output expressions. A niche is an adapter-private concept rather
than a required associated type. The shared compiler validates flag names,
input/output test direction and inactive expression bindings.

`prepare_optional_payload` is an opt-in helper for adapters that reserve excluded
representations. The adapter supplies native-scope wires and operations to read,
reserve and retire their offers, test presence and prepare absent values. It can
use arbitrary domain metadata. `Codec::alternatives` retires inactive offers in
its arms after the compiler prefixes the selector and arm source paths.

Each logical `Wire<W>` defines one typed value. The shared wire tree has five
shapes, with independent metadata types for each parent:

- `Leaf` owns a bundle of wires.
- `Annotation` has one child and metadata, with no controls or wires of its own.
- `Chain` has one child and supporting controls at the same boundary.
- `Branch` has ordered children and supporting controls at the same boundary.
- `Container` has one internal child and a `wires` bundle. Only that bundle appears
  at the enclosing boundary; the adapter interprets the internal child separately.

C and JNI provide separate metadata enums for each direction and shape. Field
and parameter naming use annotations; optional presence uses chains; fields and
alternative arms use branches; collections, JNI bulk frames and C tagged carriers
use containers. An empty leaf carries no wires. An empty branch can retain an
empty field collection; adapters reject empty constructor alternatives. An empty
container wire bundle still hides its internal child from the enclosing boundary.
`Outcomes` surrounds output value trees and cannot be nested inside them:

```text
Outcomes — exactly one channel is selected
  success:
    Chain(meta: Optional)
      child:
        Container(meta: Sequence, wires: collection carrier)
          child: Leaf(integer, text)
  source_error:
    Leaf(code, details)
  binding_failure:
    Leaf(message)
```

The `source_error` field contains the declared projection of `E` in
`Result<T, E>`. Converting the error into a diagnostic message requires an
explicit mapper; string-valued fields retain their ordinary conversions.
`binding_failure` is a separate conversion/invocation failure channel. C and JNI
declare their diagnostic payload through `Codec::binding_failure_layout`.
Adapters choose how to deliver each channel: native outputs/status, typed error
callbacks, or another policy. JNI always uses a binding-error callback and requires
that channel in manually supplied schemas. C requires it for recoverable `Result`
wrappers; other C functions abort on binding failures and may omit the channel
in manual schemas. Standard C codec plans describe the diagnostic message in both
cases; the C writer chooses whether to deliver it or abort. Empty channels retain their identity, including
`Result<(), E>` and `Result<T, ()>`.

`Outcomes<N>` has a required `success: N` and two optional fields,
`source_error: Option<N>` and `binding_failure: Option<N>`. Here `N` is a
`WireNode<W, Chain, Branch, Annotation, Container>`. Read or update the channel fields directly.
`None` omits an error channel; `Some(WireNode::Leaf(vec![]))` declares an error
with no payload. The type cannot omit success, duplicate a channel or insert
completion channels into an input, sequence element or record field.

Choose a channel before traversing:
`wire_definitions_with_paths(std::iter::once(&output.output_outcomes().success))`.
Paths describe only the chosen value tree, including the terminal bundle index;
they contain no outcome discriminator. Equal wire names in different alternatives
are allowed. Runtime sequence elements and the selected output channel are
context supplied by the adapter.

Each converter selects `Wire`, `Chain`, `Branch`, `Annotation` and `Container`
types independently. Use `()` for metadata a generator does not need. The shared
compiler creates metadata through codec operations without interpreting it.
`input_group(GroupKind)` and `output_group(GroupKind)` describe ordered lists.
`input_field(name)` / `output_field(name)` return annotation metadata for one
field subtree; `output_named(name)` does the same for one output projection.
JNI's input `RParam` annotation retains a Rust parameter's name. Constructor
arguments and output combinations retain branches even with one or zero children.
The directional optional hooks prepare chain metadata; `alternatives` prepares
branch metadata. Their controls remain outside the payload or selected arms.

Sequence operations return `SequenceInput<W, Container>` or
`SequenceOutput<W, Container>`, with separate `wires` and metadata fields.
The shared compiler installs those as a Container around the element description.

- C `Sequence(CSequence)` selects buffered or callback delivery. JNI inputs use
  `KList`; outputs use `KListArrayRows`, `KListClassRows` or `KCallbackRows`.
  The container's wires declare the buffer, count or presence marker visible at
  this boundary.
- `COptional` / `JniPresence` describe a flag or niche. A flag references one
  chain control; a niche reserves an absent representation in an exposed payload
  wire. A niche hidden inside a container cannot represent an outer option.
- C `Alternatives` / JNI `RChoices` select one conversion arm. JNI `KSealed` and
  `KEnumParams` select Rust enum variants. Their branch controls carry the selector.

`wire_definitions` and its mutable variant visit every wire, including container
internals, all arms and one schema per repeated element. `boundary_wires` and its
mutable variant stop at containers. Wrapper infrastructure such as JNI environment
and class parameters is supplied by the wrapper writer.

`WirePath` starts with a root index. At a chain, branch or container, `[0, i]`
selects a control or container wire and `[1, i]` selects child `i`. An annotation
has only the child route `[1, 0]`; single-child nodes have no other child indices.
One final index selects a wire in a leaf bundle. All-definition paths also address
container internals. Rebuild paths after structural edits.

Function sequence callbacks remain supported only for successful returns,
including supported optional wrapping. Parameters, error channels and nested
rows use buffered sequences. JNI's native callback fills an internal sink; user
folds run after native return and handle-lock release.

Optional and alternative operations return `Result`; errors leave installed
conversions unchanged. Other adapters can expose several container wires, such as separate
pointer and length values, and choose their own metadata types and policies.

The optional operation receives the normalized presence binding used by payload
conditions; it can be a computed local rather than a physical wire. The leaf's
`W` records the niche still available to an enclosing option. After C reserves
`0x110000` for `None` in `Option<char>`, that leaf can offer `0x110001` to the
next option. The adapter updates this state while preparing the optional payload.

Record helpers check source field names while constructing input and
borrowed or owned output conversions. Native-plan finalization checks physical
wire names and success-expression counts. Adapter validation checks semantic
requirements such as nonempty alternatives, presence references, field grouping
and Kotlin binding names. The shared shapes enforce wire visibility; adapters
validate their metadata-specific constraints. Completion
channels returned prematurely by a nested leaf conversion are rejected.

Custom converters implement `Conversion` for code emission and the applicable
`InputConversion` or `OutputConversion` interface for their description.
Custom codecs return `CodecInputPlan<Self>` and `CodecOutputPlan<Self>` and
implement directional hooks. Shared `InputPlan`, `OutputPlan` and `PlanBindings`
use the parameter order `<Wire, Context, Chain, Branch, Annotation, Container>`;
all parameters after `Wire` default to `()`. `WireNode` omits `Context` and keeps
the same metadata order. Shared value and boxed helpers create terminal bundles
without inventing parent metadata.

Niche metadata may describe enum tags, full-width unsigned values, bit patterns,
or structured predicates. A custom float domain may explicitly exclude a NaN
payload (test raw bits) or all NaNs (test `is_nan`); unrestricted `f32`/`f64` retain
all valid values and use flags. The C and JNI adapters currently advertise only
the representations in the table above. Foreign-language predicate rendering and
transport stability remain adapter responsibilities.

Kotlin exposes a single converted value as `T?`, including nullable data classes
and their optional fields. Expanded optional inputs with multiple parameters
retain an explicit Boolean presence parameter. For an optional return whose
payload expands to multiple Kotlin values, the wrapper returns `R?`. It skips
the builder for `None` and calls it once for `Some` with each field's own type.
For example, [`storageGet(s, build = ::Payload)`](examples/covertest-kotlin/kotlin/io/prebindgen/covertest/OptionalBuilder.kt)
returns `Payload?` and the constructor takes four required arguments.
Required results keep returning `R`.

Nested options and unit retain explicit presence where Kotlin nullability
alone would lose states. For example, `Option<Option<i64>>` returns
`(present: Boolean, value: Long?)`: `(false, null)`, `(true, null)` and `(true, n)`
are distinct. Data-class declarations reject directly nested options; expose
those through explicit field expansions instead. Recursive records and
handle-containing data-class inputs remain unsupported. The C ABI exposes all selected wires directly.

## API documentation

Run `cargo doc --workspace --no-deps --open` to browse the API. Start with
`prebindgen_flat::Flat` for source owners and typed attachments, `prebindgen_c::CSourceResolver` / `prebindgen_jni::JniSourceResolver`
for build-script expansions, and `prebindgen_declarations::Codec` for adapter authors.
The conversion traits describe expression requests; the optional staged protocol in
`prebindgen-conversions` explains validation, ownership acquisition and output delivery; `Cbindgen` and `JniGen` document configuration and writing files.

Runnable rustdoc examples cover occurrence configuration, selector/combined-output
declarations, a codec with Rust types as its wire data, C and JNI generation, boxed borrows,
and JNI allocation release. `cargo test --workspace --doc` builds and runs them.
The existing C and Kotlin smoke clients exercise the generated foreign boundaries.
New pipeline crates enable `missing_docs` warnings so the warnings-as-errors
Clippy check also detects undocumented public additions.

## Build and verify

Rust 1.85+, a C compiler, JDK 11+ and a Kotlin compiler are needed for all checks.
Build the root workspace once online to fetch its dependencies. The boundary
script fetches the separate adapter example’s dependencies before running it
offline.

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
python3 examples/check.py
```

The script runs the standalone Rust adapter, then both C and both JNI smoke clients,
including every primitive at boundary values, JNI invalid unsigned/Unicode/128-bit
inputs, restored Payload fields, string round trips, byte-vector constructors, consumed handles,
selector arms, field projections, builder rollback, output preservation and
concurrent close. Ownership coverage also exercises mutable/shared Storage
borrows, repeated shared arguments, opposite lock order, close/borrow/consume
races, JNI later-selector/text failures and duplicate consumption, native panic after
transfer, C pointer type checking and a non-`Send` C object. `KOTLINC` and `CC` select the compilers.
`SANITIZE=1` instruments the C callers with AddressSanitizer and
UndefinedBehaviorSanitizer; JNI always runs with `-Xcheck:jni`.

The native Rust benchmark is commented out because it depends on disabled
optional-field and callback APIs. Its driver reports that limitation.

Adapter API migration for the logical schema:

- `WireNode<W, Chain, Branch, Annotation, Container>` separates structure from
  adapter operations. Naming wraps a single subtree in `Annotation`; option
  controls use `Chain`; grouped fields and alternatives use `Branch`; row and
  packed carriers use `Container`. Each shape has independent metadata. Only a
  container's own `wires` appear at its enclosing boundary. Other supporting
  values remain in chain/branch `controls`.
- `Conversion` selects all four parent metadata types; `Codec` derives them
  separately from its input and output converters. Field/name hooks return
  annotation metadata, optional hooks return chain metadata, group/alternative
  hooks return branch metadata, and sequence hooks return container metadata.
  Use `boundary_wires` for one boundary and `wire_definitions` for all definitions,
  including container internals. Adapters validate their operation-specific rules.
- `Conversion` provides generator-defined emission requests. Inputs implement
  `InputConversion::input_node`; outputs implement
  `OutputConversion::output_outcomes`. The separate `Outcomes<N>` describes
  completion channels and cannot be a child node.
- Use explicit `wire_definitions` / `wire_definitions_mut` traversal over root
  iterators. Select a completion channel first. Paths include terminal bundle
  indices. `[0, i]` addresses a control or container wire; `[1, i]` addresses a
  child. Annotations have only `[1, 0]`; all single-child shapes have only child zero. Rebuild paths after structural edits.
- Stored plans expose `InputPlan::node` and `OutputPlan::outcomes`.
  `OutputPlan::values` and sequence-hook reads remain keyed by binding name.
  `match_output_fields` matches expressions to selected destination fields.
- Codecs implement complete `input_optional`, `output_optional` and
  `alternatives` operations as needed. Selector and group/field hooks also keep
  input and output metadata independent.
  Niche helpers take native-scope wires and adapter-supplied wire operations;
  `Codec::Niche` and the separate mandatory niche/metadata hooks are removed.
- `SequenceInput<W, Container>` / `SequenceOutput<W, Container>` return container
  wires separately from metadata. Callback variant
  eligibility and sequence callback signatures belong to the adapters.
- `staged::emit_call` receives the generated function's parameter names for
  reserving locals; it never derives a parameter list from the logical tree.
- The shared `source_error` path pairs layout and propagation; `mapped_error`
  retains the explicit String-mapper convenience. JNI Result roots instead own
  ordinary Ok/Err converters, and custom output wrappers preserve that ownership
  through `domain_error` / `with_domain_error`. `binding_failure_layout` describes
  the separate binding-failure channel. See the
  [root migration](docs/declaration-codec.md#root-and-result-migration).

## Comparison to other solutions

Several tools solve adjacent parts of the Rust FFI problem:

- **Language-specific generators** such as [`cbindgen`](https://github.com/mozilla/cbindgen) and `csbindgen` are mature and integrate well with their target ecosystems. Their drawback in a multi-language project is that each generator expects a slightly different Rust FFI surface, so a single hand-written `extern "C"` crate either becomes a compromise or has to be duplicated per language.
- **[`UniFFI`](https://github.com/mozilla/uniffi-rs)** is production-ready and widely used, especially for Kotlin, Swift, and Python bindings. It supports both UDL files and proc-macros, generates Rust scaffolding plus foreign bindings, and has a strong object model with records, interfaces, errors, callbacks/foreign traits, and async functions. Its trade-off is that it owns the binding model: APIs must fit UniFFI's supported type/object model, proc-macro binding generation discovers metadata from a compiled library, complex values go through UniFFI's lifting/lowering layer, and it generates UniFFI bindings rather than source tailored for existing tools or C/C++ header generators.
- **[`Diplomat`](https://github.com/rust-diplomat/diplomat)** provides a mature bridge-crate model and generates idiomatic bindings for several languages from one Rust-defined API. Its trade-off is the shared generated C ABI hub: all targets are shaped by the same bridge surface, which is not always ideal when different languages need different ownership, performance, or API projections.
- **[`BoltFFI`](https://github.com/boltffi/boltffi)** is an end-to-end SDK/package generator with strong built-in support for Swift, Kotlin, Java, C#, TypeScript/WASM, async functions, streams, and platform packaging. Its trade-off is that it is a complete toolchain: it owns build, generation, and packaging, while some projects need a smaller layer that composes with existing generators and custom build logic.

What makes `prebindgen` different:

- **No separate tooling step**: the destination crate generates bindings from its `build.rs` by pulling the marked pieces of the source crate, then includes the generated Rust with `include!()`.
- **Works with existing binding generators**: `prebindgen` is not intended to replace tools such as `cbindgen` or `csbindgen`; it prepares Rust source adapted and tweaked for the chosen generator when needed.
- **Per-language ABI freedom**: destination crates choose their own adapter and wire representation instead of sharing one generated ABI for every language.
- **Opt-in consumers**: each language-specific crate declares exactly which annotated functions and types it exports, so C, JNI, and other targets can expose different subsets of the same source crate.
- **Cross-compilation-aware generation**: `prebindgen` has been proven in cross-compilation scenarios where the generated source depends on the destination platform.
- **Performance-oriented projections**: adapters can specialize ownership and value passing for a target language, such as inline C value types or JNI bulk and handle projections, without constraining other backends.
