# Implementing a language conversion compiler

A language adapter owns its conversion operations and deferred choices. There is
no shared declaration operation vocabulary and no translation into adapter operations.
The shared crate provides tree structure, typed configuration containers, source-aware
resolution helpers and compilation helpers.

## Start with a runnable adapter

The [minimal adapter](../examples/adapter-minimal/README.md) is an independent
crate using only public APIs. Run it from the repository root with Cargo and
`rustc` available.

```sh
manifest=examples/adapter-minimal/Cargo.toml
cargo fetch --manifest-path "$manifest"
cargo tree --offline --manifest-path "$manifest"
cargo run --offline --manifest-path "$manifest" -- "$(mktemp -d)"
```

The example compiles scalar, unit, optional and collection calls through
`ResolvedCall` → `compile_call` → `PreparedCall::view` → `staged::emit_call`.
It invokes `rustc` and runs the emitted wrappers. Pull request CI runs this
separate workspace explicitly. It has no C/JNI or private test dependencies.

In [src/main.rs](../examples/adapter-minimal/src/main.rs), compare the two
modes of the same codec. Scalar mode rejects optional input and checks that
the diagnostic identifies `maybe` and its parameter `value`. Flagged mode
supplies a separate `i32` presence wire and a zero for the inactive output
payload. The shared compiler checks the flag and composes the payload
conversion. The adapter returns the two wires as a Rust tuple.

Unit is `InputNode::None` / `OutputNode::None`. Unsupported branch and arrow
operations use `Infallible`. The example permits empty unit groups and rejects
source fields. See [richer conversions](#progressing-to-richer-conversions)
for the contracts involved in expanding this subset.

## Trees and names

`InputNode<InOps, OutOps>` describes foreign-to-Rust
conversion; `OutputNode` describes Rust-to-foreign conversion. `InputOps` and
`OutputOps` are separate traits. Both node directions keep the same parameter
order, including inside callable domains.

The structural variants are `None`, `Leaf`, `Unary`, `Branch` and
`Arrow`. Each adapter selects the operation types carried by the four latter
variants. An arrow's domain uses the opposite conversion direction; its
codomain uses the enclosing direction. Its argument and result conversions are
ordinary visible subtrees.

A Rust `Box<T>` adds a unary `SourceBox` operation to the C and JNI trees.
The child owns the wire metadata. The shared compiler constructs the box
inside the successful input continuation and preserves the child's backing
storage. Output compilation moves the payload or dereferences a shared box
according to the access mode. JNI's `CowView` output operation passes a shared
view to its child. The byte Cow leaf also supports direct byte encoding.

| Role | C | JNI |
| --- | --- | --- |
| Final trees | `CInput` / `COutput` | `JniInput` / `JniOutput` |
| Configuration trees | `CInputConfig` / `COutputConfig` | `JniInputConfig` / `JniOutputConfig` |
| Operation sets | `CInputOps` / `COutputOps` | `JniInputOps` / `JniOutputOps` |
| Configuration operation sets | `CInputConfigOps` / `COutputConfigOps` | `JniInputConfigOps` / `JniOutputConfigOps` |
| Function declaration | `DeclCFunction` | `DeclJniFunction` |
| Callback declaration | `DeclCCallback` | `DeclJniCallback` |
| Prepared converters | `CInputConverter` / `COutputConverter` | `JniInputConverter` / `JniOutputConverter` |
| Binding model | `CBindings` / `CSchema` | `JniBindings` / `JniSchema` |

Unary, branch and arrow fields hold `InOps::Unary`, `InOps::Branch` and
`InOps::Arrow` directly (and the corresponding output associated types).
Each adapter defines its complete metadata enums. Configuration-only variants
have a `Config` prefix and a generic payload, whose default is `Infallible`.
The configuration operation sets select concrete payloads; final operation sets
use the uninhabited defaults. This applies to leaf choices as well as structural
operations. The shared tree has no `Request` variant or request parameters.

For example, the same branch enum serves both phases:

```rust,ignore
pub enum CInputBranch<EnumExpansion = Infallible, VariantExpansion = Infallible> {
    ConfigEnumFields(EnumExpansion),
    ConfigVariantFields(VariantExpansion),
    Fields,
    Selector,
    Constructor { function: String },
    Enum { value: bool },
    Variant,
}
// Only configuration can construct the first two variants.
pub type CInputConfigBranch = CInputBranch<(), CVariantFields>;
```

`ConfigDefault(())`, `ConfigValue(...)` and `ConfigConstructor(name)` are leaf
operations. Type scoping, partial fields and callback configuration use their
corresponding unary, branch and arrow types. Their final payloads are directly
`Infallible`, not an optional wrapper that could still contain `None`.

Explicit recipes always use `child`, `children`, `domain` and `codomain`.
Configuration metadata contains names, indices, types and settings, never nested
conversion trees. For example, a type-specific override is a unary node:

```rust,ignore
CInputConfig::Unary {
    operation: CInputUnary::ConfigForType { ty },
    child: Box::new(recipe),
}
```

Record fields are branch children with parallel field keys in metadata.
Partial enums contain variant branches, each naming its explicit field children.
A pending callback is already an arrow: its domain contains explicit argument
recipes and its codomain contains the result recipe. Argument indices and an
explicit-result flag describe which source defaults these children override.
Callback declarations and field builders can keep maps while being configured;
they place their recipes on structural edges when converted into a tree.

The shared child walkers traverse every supplied conversion, including the
children of configuration-only operations. Adapters inspect their own metadata
during source resolution and source-reference discovery.

Resolution interprets configuration payloads, fills missing source defaults and
returns the final operation sets. Compilation takes only these final types, so
configuration-only operations cannot reach it, including inside nested fields
or opposite-direction callback domains. C and JNI share their complete-operation
helper implementations between phases; metadata definitions are not duplicated.

```rust,ignore
// Configuration:
JniInputConfig   // InputNode<JniInputConfigOps, JniOutputConfigOps>
JniOutputConfig  // OutputNode<JniInputConfigOps, JniOutputConfigOps>

// After resolution:
JniInput         // InputNode<JniInputOps, JniOutputOps>
JniOutput        // OutputNode<JniInputOps, JniOutputOps>
```

`map_into()` converts each metadata value with `From`, preserving every child
and both arrow directions. C and JNI provide widening conversions from final
metadata to configuration metadata, allowing explicit resolved trees to be
embedded in configuration. The opposite direction requires source resolution;
there is no infallible conversion that could discard incomplete configuration.

C follows the same scheme. C has no bulk or JVM-record operation variants and
its builders do not expose `.bulk()`. Import a language adapter's macros for
configuration (`fun!`, `callback!`, `expand_param!`, `expand_return!`, `fields!`).
Direct tree construction uses its `prelude` extension traits, for example
`use prebindgen_jni::prelude::*`.

## Configuration uses concrete adapter trees

`DeclFunction<InTree, OutTree>`, `DeclCallback<InTree, OutTree>` and
`DeclTypeDefaults<InTree, OutTree>` are generic data containers. They do not select
an operation vocabulary. `DeclJniFunction`, for example, fixes its tree types to
JNI configuration input/output nodes. Callbacks store output trees for
their arguments and input trees for their results.

Defaults and function-local overrides remain order-independent. Resolution
checks source signatures and applies local choices over type-wide defaults.
Callback overrides replace the corresponding argument/result tree and retain
the existing scoped-versus-transferred ownership rules.

## Shared helpers require only their operation's dependencies

Each adapter matches its own operation enums and calls shared
source-aware helpers. Helpers take concrete trees, source metadata and small
callbacks instead of a trait describing every supported operation.

| Helper | Shared responsibility | Adapter supplies |
| --- | --- | --- |
| `ConfiguredCall::from_declaration` / `resolve_call` | Attach local overrides by source position and preserve supplied converters | Parameter/result resolution |
| `resolve_constructor` | Check constructor signature and resolve arguments | Child resolution and constructor operation |
| `resolve_getter` | Check borrowed or consuming receiver and select result type | Child resolution |
| `resolve_record_fields` / `resolve_named_fields` | Check fields and select local/default recipes | Field resolution |
| `resolve_enum_fields` / `resolve_enum_variants` | Check variant/member names and counts, preserve source order | Field resolution |
| `resolve_type_default` | Look up defaults and reject recursion | Resolution of the selected recipe |
| `resolve_typed_expansion` | Apply a typed override through Option/collection layers | Resolution and container construction |
| `resolve_conversion` | Follow canonical representations and reject cycles | Representation resolution |
| `resolve_callback` | Merge callback overrides, determine ownership and reverse directions | Argument and result resolution |
| `input_children` / `output_children` | Traverse structural children across arrow directions | Adapter-specific source-reference handling |

The declaration family is generic over the adapter's tree types and extension
settings. `DeclExpandParam<In, FunctionDecl, Extension>`,
`DeclExpandReturn<Out, FunctionDecl, Extension>` and `DeclFields<Recipe, Extension>` own
the complete fluent API. `DeclExpand<ParamDecl, ReturnDecl, ErrorDecl>` is their common
registration enum. C and JNI provide aliases and small factory functions that
supply node constructors. An adapter should also expose its own `fun!` macro
using its concrete function alias, including that alias's extension type, as C
and JNI already do. The shared `fun!` starts with no extension type;
`with_extension(options)` can attach settings explicitly. Expansion factories
are also available as `expand_param`, `expand_return` and `fields`, alongside the familiar macros of the same names.
An adapter's aliases cannot add inherent methods to shared Rust types; JNI adds
`bulk()` with `JniBulkExpansion` and record/enum/container policies with
`JniInputExpansion` and `JniOutputExpansion`, all exported by its `prelude`.
`DeclFields` stores field recipes and an optional accessor. `param_fields!()`
selects incoming source fields; `fields!()` selects outgoing source fields and
`fields!(getter)` selects accessor-result fields. `variant_fields` shares the
field builder with C; JNI's `variant_record` selects its grouped Kotlin
representation and explicit owned-field consumption.

For a captured tuple struct such as `pub struct Pair(pub i64, pub i64);`,
field overrides use zero-based decimal keys. For example,
`param_fields!().field("1", recipe)` overrides the second field and leaves the
first at its default. The same keys apply to `fields!()` and `Projection::field`.
Flat stores each Rust name or index in `Field.member` as a `syn::Member`.
Use `field.key()` for overrides and `field.property()` for generated properties
(`v0`, `v1` for the pair). Construction and projection follow declaration order.
A one-field tuple struct can instead use `convert!` with scalar input and output
helpers, as in the `Millis` examples. Neither approach requires a foreign handle
or a particular Rust memory layout.

Each declaration carries an optional adapter-defined `extension`. The default
extension type is `Infallible`, so adapters without additional settings have no
extension values to configure. The same extension mechanism exists on
`DeclFunction<In, Out, Extension>`, `DeclCallback<In, Out, Extension>`,
`DeclError<FunctionDecl, Extension>` and `DeclConvert<Extension>`. Common fluent
methods retain these options. An adapter adds its own fluent methods through a
local extension trait and interprets the settings when resolving or constructing
its tree. It can put the resulting policy in its own operations or Flat metadata;
compilation still reads the complete resolved Flat.

Callback defaults inherit the whole extension value unless an occurrence supplies
one. `resolve_callback` retains that value in `CallbackOperation<Extension>`, so
it survives in the resolved arrow. `resolve_callback_arrow` shares signature and
arity validation and resolves arguments outward and the result inward.
`CallbackInput` is the purpose-specific construction bridge for converting a
shared `DeclCallback` into an adapter's complete input tree. The adapter delegates
to `callback_input`, supplying its typed-scope, argument-group and arrow
constructors. It does not return metadata containing the declaration's trees.
`resolve_callback_tree` borrows the arrow's structural children; declaration
objects and structural arrows use one default/ownership resolution algorithm.
`callback_variant` preserves a function's extension settings. The compiler's
`InputArrow::operation` uses the adapter's `InputOps::Arrow` type, so callback
settings can reach its compilation hook. Constructor helpers accept named parameter overrides, placed on structural branch
children; missing parameters inherit their defaults during source resolution.
Getter helpers accept a result override, placed on their structural unary child.
`constructor_input` and `getter_view` share this lowering between C and JNI.
Export-only settings and overrides in unsupported positions remain rejected;
binding options must not silently disappear from a getter, constructor or error mapper.

`LocalConversion` is the corresponding construction bridge for `DeclConvert`: it
keeps a local conversion inside a structural type-scope node, so appended
selectors and getters still apply to the declared type inside containers.

`prepare_value_conversions` borrows declarations. Its shared job is Rust
conversion validation and registration; the adapter can still read its extension
settings and apply them to its own metadata. `DeclTypeDefaults` stores only error
mapper names. An adapter must apply error extensions to its own Flat metadata
before registering these mapper defaults.
Canonical conversion declarations may select opposite directions for one source
type; the adapter defines compatibility checks for their extension settings.
Extension data is not interpreted by the shared compiler. The independent
adapter tests extend input, return, field,
function, callback, error and conversion declarations without C/JNI operations.

`resolve_container` shares Option/sequence fallback where payloads and elements
use the same child rule; adapters choose whether a collection is a native leaf
and construct their own wrappers. The direct-value paths that select different
payload/element defaults or check collection projections keep that logic local.
`input_value_conversion` and `output_value_conversion` share canonical conversion
lookup and direction checks. `override_output_field` edits named fields through
adapter-identified wrappers in place, without cloning the tree or substituting a
placeholder node.

Small enum constructors, configuration dispatch and source-reference matching stay in
each adapter.
C ownership decisions and JNI record/bulk policies stay there as well. Sharing
those matches would require another common operation dictionary or a set of
callbacks larger than the local operation itself. The shared helpers instead own
the multi-step behavior that must remain consistent between adapters.

For example, constructor resolution does not require a complete `Codec` or
support for optionals, collections, callbacks or bulk transport:

```rust,ignore
resolve_constructor(
    flat,
    expected_type,
    "make_item",
    arguments,
    |ty, child| resolve_jni_input(ty, child),
    |function| JniInputBranch::Constructor { function },
)
```

The executable tests in `prebindgen-declarations/src/source.rs` exercise this
helper with an input vocabulary containing only scalar leaves and constructor
branches, and an uninhabited output vocabulary. No codec is implemented there.
The compiler conformance fixture has its own test-only operation vocabulary and
uses the same source helpers as C and JNI.

## Resolved Flat and compilation

The language builder's `configure()` method returns `Flat<CSchema>` or
`Flat<JniSchema>`. Every configured export belongs to its original source function;
type defaults and canonical conversions belong to their source types. No external
declaration list, builder or defaults inventory is needed after that boundary.

Adapter `resolve(flat)` resolves each `ConfiguredCall` to `ResolvedCall`.
JNI also resolves class properties, nested handle ownership and enum mappings
at the start of this stage: callback and function recipes depend on them.
`configure()` retains class declarations and normalizes source identities and
canonical value conversions; it does not derive Kotlin properties or enum wires.
Class/property errors therefore occur during `resolve`, while the combined
`prepare`/`build` entry points retain the same diagnostics.
Adapter `compile(flat)` compiles shared declarations, then each resolved call to
`PreparedCall`. Both consume Flat and keep its original source owners. The
binding's state changes; Flat does not interpret it. `prepare(flat)` combines these
stages. Builder `prepare()` first runs `configure()` and uses the same stages.
JNI compilation and generation reject unresolved class declarations, including
models with no exported functions. Resolved classes need no additional compilation
state; their fields/variants already own the complete public representation.

The adapter implements `Codec::compile_input_tree` and `compile_output_tree` to
interpret its own operations. `compile_call` passes the original source signature
to these operations; `PreparedCall::view` borrows that signature for emission.
`Codec::Input` / `Output` select compiled converters independently of the schema's
parameter and return attachments. Multiple exports never require cloned source
functions. Callback-only delivery compiles only the requested callback export.

Shared `compile_input` / `compile_output` accept resolved adapter trees. The C/JNI
`bind_input` and `bind_output` conveniences accept their configuration trees.
For an explicit export, `bind_prepared_input` / `bind_prepared_output` install a
converter in its configured, resolved or prepared state. Existing converters move
through resolution and compilation unless explicitly replaced.

`Codec` still selects compiled converter types, physical representations and
compilation hooks. Narrowing that compilation interface is separate from removing
the declaration vocabulary. Generation and all helper dispatch happen at build
time; generated calls gain no dispatch or allocations from this refactoring.

## Leaf and wire helpers

Besides its operation vocabularies and compilation state, a codec selects
`Schema`, `Context`, `Extra` and prepared converters. Those converters select
`Wire`, `Chain`, `Branch`, `Annotation` and `Container`. `Schema` fixes the
source attachments and declaration metadata, independently of `Codec::Input` and
`Codec::Output`; it does not select those prepared converter implementations.
`Wire` describes one boundary value.
`Context` supplies Rust emission bindings, and `Extra` supplies occurrence
settings. Parent metadata describes children without duplicating their trees.
Annotations preserve a child boundary, chains/branches add controls, and containers
replace the child boundary with their own `wires`.

The existing physical-conversion hooks remain available to the reusable helpers:

| Operation | Purpose |
| --- | --- |
| `input_leaf(InputLeaf)` | Construct one Rust input from boundary values. |
| `output_leaf(OutputLeaf)` | Prepare boundary values from a Rust source expression. |
| `output_consumes(flat, ty, extra)` | Report whether the leaf moves its source. |
| `input_group(GroupKind)` / `output_group(GroupKind)` | Describe an ordered child list: values or source fields. |
| `input_field(name)` / `output_field(name)` | Return annotation metadata labeling one source field's conversion subtree. |
| `output_named(name)` | Return annotation metadata naming one output projection subtree; unsupported by default. |

Optional features reject unsupported work by default. All interpretation and
composition happens during generation, not during an FFI call.

## Requests describe the actual conversion

`InputLeaf` carries `flat`, `ty`, `extra`, `wire`, `target`, `active`, and two
independent decisions made by the adapter:

- `representation`: `Ordinary` or native fields inside a `Bulk` frame.
- `role`: a function `Parameter`, a retained source callback's `CallbackResult`,
  or an ordinary enum carrier's `EnumField`. The role propagates through nested
  fields and constructors.

`InputLeaf::new(...)` requests an ordinary enclosing parameter conversion.
Set the public fields when manually preparing another context. These request
values replace four old leaf hooks; they add no runtime dispatch.

`OutputLeaf` carries `flat`, `ty`, `extra`, `wire`, `value`, `access`, and
`representation`. `ValueAccess::Owned` means the expression has the declared
Rust type `T`; `Shared` means it observes `T` through `&T`. If `T` itself is a
reference, `Owned` does not grant ownership of its pointee.

`output_projected(request, projection)` remains separate. An explicit borrowed
projection can authorize a copy; an ordinary shared observation cannot. The
default rejects field overrides and owned projections of reference payloads,
including references inside options. C and JNI keep their existing specialized
projection checks. Source-return references, owner-backed getters and borrowed
sequences retain their separate operations and ownership rules.

`supports_bulk(Direction)` defaults to false. JNI checks it before bulk leaves and carriers; the sequence helpers check it
before using bulk transport. An implementation may support only one direction and
must still reject unsupported types. Whole-expansion packing (`bulk_input` /
`bulk_output`) remains distinct from element transport.

## Complete optional, alternative and sequence operations

`input_optional(InputOptional)` and `output_optional(OutputOptional)` each
receive their directional mutable payload tree, requested normalized presence
binding and occurrence settings. The method selects the direction; the request
has no direction field. Each returns one `OptionalEncoding` containing:

- a flag wire named by that presence binding, or a niche with an input test;
- chain metadata describing that encoding;
- expressions for all inactive output values, keyed by binding name.

Input niches require a total, side-effect-free boolean test; output niches have
no input test. Input has no absent output expressions. Output's donor expression
must produce its reserved representation. The shared compiler validates flag
names, test direction and expression bindings; the codec validates its flag
representation and private niche metadata.

Niches are optional adapter implementation details. `Codec::Niche` is removed.
`prepare_optional_payload` and the smaller reservation helpers accept explicit
native-scope wires and supplied wire operations. C and JNI use these helpers;
the domain conformance tests use structured predicates unrelated to either ABI.
An adapter must select its own scope: a sequence carrier and its element fields
belong to different native scopes.

`input_selector(extra)` and `output_selector(extra)` return their directional
wire kind in a `Result`, so unsupported tags can be rejected. For input
alternatives, the shared helper names and prefixes the input selector, compiles
and prefixes each arm, then calls `alternatives(Alternatives)`. That operation
validates the selector and retires inactive arm offers. Runtime invalid-selector
handling remains the compiler's policy. All wires remain owned by the tree.

`sequence_input(SequenceInputRequest)` and
`sequence_output(SequenceOutputRequest)` choose ordinary or bulk transport using
`representation`. The requests retain element schema, length/index bindings,
input activation or output values and delivery. Transport results retain their
existing construction, cleanup and commit protocol. Callback delivery and bulk
packing within each callback element remain separate choices.

## Kotlin callback argument ownership

A scoped handle is valid for one callback invocation. The generated bridge
closes its wrapper when the callback returns or throws. For an owned scoped
argument such as the `CallbackOwned` passed to `callbackOwnedFire`, this drops
the Rust value unless the callback has moved ownership with `take()`. Saving the
original wrapper leaves a closed handle. A scoped borrowed argument leaves the
original Rust owner intact. Use `take()` only on an owned scoped argument when
you need to keep it beyond the callback. It consumes the scoped wrapper and
returns a new owner that you must close.

```kotlin
var retained: CallbackOwned? = null
callbackOwnedFire({ handle -> retained = handle.take() })
checkNotNull(retained).use { handle ->
    check(callbackOwnedId(handle) == 42L)
}
```

With `callbackTransferredFire`, Kotlin owns each non-null handle as soon as the
callback receives it. The handles can outlive the invocation without a call to
`take()`. The recipient must close each handle it owns, even if the callback
throws. Use `use` or `try`/`finally` for handles used within the callback, or
pass responsibility for closing them to the code that retains them.

```kotlin
callbackTransferredFire({ first, second ->
    first.use { a ->
        second.use { b ->
            check(callbackTransferredId(a) == 7L)
            if (b != null) check(callbackTransferredId(b) == 8L)
        }
    }
}, true)
```

The [source callback fixture](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/SourceCallbacks.kt)
checks `isClosed` and native drop counts for scoped, retained and transferred
handles, including exceptions.

## Source errors

The shared `source_error(SourceError)` operation receives the original error
type, owned value and optional explicit message-mapper expression. It returns a `SourceErrorPlan`
containing both the payload tree and its propagation expression. Layout and
routing are prepared together rather than selected by two independent hooks.

The default requires an explicit mapper and calls `mapped_error`; a codec that
only supports mapped String errors can override that convenience operation.
`prepare_mapped_source_error` provides the same fallback to codecs that also
handle typed errors. No implicit stringification is introduced. C keeps its
structured error outputs through this operation. JNI's Result root instead owns
ordinary converters for both payloads, as described below. It keeps typed
domain-error callbacks and the separate binding-error callback, with user
handlers invoked after native return and after handle locks are released.

## Root and Result migration

`Codec::compile_output_root(...) -> Result<Self::Output>` returns a complete
converter for a function result or callback argument. Nested
`compile_output_tree` and `compile_output_return` still return
`CodecOutputPlan<Self>`. When the default root implementation fits, leave it in
place: it composes the plan and calls `Compiler::finish_output_plan` to add the
binding-failure layout, run `finish_output` (including unit), validate and convert
the plan. A custom root that returns a plan-based converter should call that
helper once; a composite root must finalize its ordinary child converters and
preserve their outcomes and delivery. Do not finalize the same plan twice.

JNI configuration uses `JniOutputUnary::ConfigResult`; resolution produces
`JniOutputBranch::Result` with two visible children, Ok and Err. A compiled return
converter owns both ordinary payload converters. The old `ErrorBinding`
recipe/output stages, error registry, generated error helper and reference-repair
scan are removed. `.result_as_value()` continues to select enum data instead of
an error channel; C retains `COutputUnary::Result` and its structured error path.

An explicit error mapper accepts E or &E and returns String. Reference-valued E
does not itself mean the mapper borrows E: for `Result<T, &str>`, a mapper taking
`&str` receives E, while one taking `&&str` receives &E. Both local `.on_error(...)`
and type-wide mapper defaults preserve this distinction. Mapping remains before
a replaceable error payload projection, so a custom message projection does not
discard or repeat the mapper. There is no implicit stringification.

A custom `KotlinOutputConversion` wrapping a JNI Result converter must now forward
`domain_error(&self) -> Option<&JniDomainError>` and
`with_domain_error(&self, error: JniDomainError) -> Result<Self>`. The latter
rebuilds the wrapper around the replaced inner converter, retaining the wrapper's
own settings. Forward these alongside `output_outcomes`, native fragments,
`delivery_policy`, `prepare_return_delivery`, `callback_arguments` and the relevant
Kotlin projections (`kotlin`, `kotlin_return`, `kotlin_sequence_element`). Returning
the default `None` loses the Result error branch. See the complete
[Duration wrapper](../examples/covertest-kotlin/build_support/output_contracts.rs)
and [custom-output contract tests](../prebindgen-jni/src/output_contract_tests.rs).
Neither Kotlin forwarding nor JNI error carriers are obligations of a different
language adapter such as the minimal example.

## Progressing to richer conversions

When replacing `f.input_wire_definitions()?`, first decide what will consume
the wires. Both walkers borrow the selected roots in source order. Select
them again for each pass. For a function with several exports, first obtain
`f` with `binding.prepared(source)?` for the intended export.

```rust
use prebindgen_conversions::{
    boundary_wires, wire_definitions, FunctionConversions, OutputConversion,
};

let parameters = boundary_wires(f.input_nodes()?);
let definitions = wire_definitions(f.input_nodes()?);
let channels = f.output_conversion()?.output_outcomes();
let success = channels.success.boundary_wires();
let source_error = channels.source_error.as_ref().map(|n| n.boundary_wires());
let failure = channels.binding_failure.as_ref().map(|n| n.boundary_wires());
```

The [minimal adapter](../examples/adapter-minimal/src/main.rs) passes a scalar,
a slice and another scalar. The slice carries rows of `Option<i64>`. Selecting
the container's child with `child.boundary_wires()` gives the presence flag
and integer, in that order. The three parameters plus those two fields make
five definitions. A container with no carriers still hides its child.

Use all definitions for name checks and callback discovery, including
`arg.input_node().wire_definitions()` for a single source argument. A retained
callback reverses direction. Select `arg.output_outcomes().success.boundary_wires()`
for each argument sent to the foreign caller and `ret.input_node().boundary_wires()`
for its reply. Match expressions by name with
`match_output_fields(success, &bindings)?`. Keep an absent error channel
distinct from a present channel with zero fields.

Walkers stream borrowed wires. Collect once where the adapter needs indexed
access or multiple passes, such as JNI frame offsets or the fields shared by a
C declaration and its ownership comments. The adapter still chooses the physical
parameters, packing, hidden arguments, lifetime and cleanup rules.

Add operations only for representations the adapter can implement. Optional
feature defaults reject unsupported work; a custom interpreter must also enforce
its own representation choices, including bulk opt-in. Source helpers resolve
constructors/getters/fields without requiring support for every other feature.

| Next contract | Read before adding support | Existing executable coverage / limits |
| --- | --- | --- |
| Optional values and input alternatives | [Complete encodings](#complete-optional-alternative-and-sequence-operations), [README option rules](../README.md#optional-values-and-niches) | [Independent niche domains](../prebindgen-declarations/src/niche_tests.rs), [Kotlin option assertions](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Options.kt). Reserve distinct nested states and keep inactive arm wires inert. |
| Collection rows and delivery | [Sequence transport contracts](../prebindgen-declarations/src/sequence.rs), [README collections](../README.md#collections) | [Sequence delivery assertions](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/SequenceDelivery.kt). Keep row backing storage alive through construction; separate element packing, whole-collection storage and callback delivery. |
| Callbacks | [Arrow resolution](../prebindgen-declarations/src/source.rs), [README callbacks](../README.md#retained-jni-source-callbacks) | [Independent callback extension](../prebindgen-declarations/src/extension_tests.rs), [source callback assertions](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/SourceCallbacks.kt). Reverse argument direction and preserve scoped/transferred ownership. |
| Borrowed values and explicit copies | [Reference/owner hooks](../prebindgen-declarations/src/codec.rs), [README boundary limits](../README.md#boundary-contracts-and-limits) | [C loan tests](../prebindgen-c/src/borrowing_tests.rs), [explicit JNI copy assertions](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/ExplicitBorrowCopies.kt). Reject escaping temporary views; do not infer permission to clone from a shared observation. |
| Independent custom converters | [README converter contracts](../README.md#preparation-and-generation-apis), [generator-defined requests](../prebindgen-conversions/src/contract.rs) | [Independent input fixture](../examples/covertest-kotlin/build_support/input_contracts.rs), [Duration output fixture](../examples/covertest-kotlin/build_support/output_contracts.rs). A converter can own its storage/protocol without a stored plan. |
| Typed errors and binding failures | [Root/Result migration](#root-and-result-migration), [README Result rules](../README.md#result-returns) | [Reference-mapper tests](../prebindgen-jni/src/result_output.rs), [Kotlin result assertions](../examples/covertest-kotlin/kotlin/io/prebindgen/covertest/Results.kt). Keep typed domain payloads separate from conversion/panic failures and run user handlers after JNI/locks. |

These links identify coverage sources, not a promise that every shape works in
every position or language. The minimal example exercises a Rust boundary for
scalars, unit, optional integers and collections of optional integers.
Check C and JNI changes with the generated foreign clients.
Reference-valued collection elements and
full lifetime-bearing records remain outside the documented supported subset.

## Migration

The adapter factories replace direct expansion-builder constructors:

| Previous call | Replacement |
| --- | --- |
| `DeclCExpandParam::new(ty)` / JNI equivalent | `prebindgen_c::expand_param(ty)` / JNI equivalent |
| `DeclCExpandReturn::new(ty)` / JNI equivalent | `prebindgen_c::expand_return(ty)` / JNI equivalent |
| `DeclCFields::new(function)` / JNI equivalent | `prebindgen_c::fields(function)` / JNI equivalent |

Literal unary, branch and arrow constructors take their metadata directly:
`operation: CInputUnary::Optional`. Patterns use the same adapter variant without
an extra wrapper. A type-scoping operation is `CInputUnary::ConfigForType`; named output fields
belong to `COutputBranch`; enum field groups belong to `CInputBranch` or
`COutputBranch` according to direction; callbacks use `CInputArrow` (JNI
uses the corresponding `Jni*` names). Leaf metadata includes childless `Config*` choices with uninhabited final payloads.

The declaration macros retain their spelling. JNI expansion `.bulk()` now
requires `use prebindgen_jni::prelude::*` (or `JniBulkExpansion` directly).
`prepare_value_conversions` now accepts a borrowed declaration slice. Data-only
function/callback/error/conversion declarations can use `with_extension` to select
a new extension type; expansion factories fix their extension type because their
node constructors interpret it. `with_extension` replaces the whole previous
option value, including any options already selected by adapter methods.


| Former API | Replacement |
| --- | --- |
| `input_leaf`, `input_row_leaf`, `input_bulk_leaf`, `input_bulk_row_leaf` | `input_leaf(InputLeaf)` with representation and role; complete input scopes use continuations and backing storage. |
| `output_leaf`, `output_bulk_leaf` | `output_leaf(OutputLeaf)`. |
| `output_projected`, `output_bulk_projected` | `output_projected(OutputLeaf, Projection)`. |
| `consumes` | `output_consumes`. |
| `group_metadata`, `fields_group` | `input_group(GroupKind)` / `output_group(GroupKind)` for ordered child lists. |
| `field_group` | `input_field(name)` / `output_field(name)` for single-child field annotations. |
| `named_output_group` | `output_named(name)` for a single-child output annotation. |
| Required optional metadata/reservation hooks | Directional `input_optional(InputOptional)` / `output_optional(OutputOptional)`; opt-in wire helpers. |
| `selector(extra)` | `input_selector(extra)` / `output_selector(extra)` with independent wire kinds. |
| `prefix_layout` | `prefix_input` / `prefix_output` with independent tree metadata. |
| `alternatives_metadata` plus niche retirement | `alternatives` receives the prefixed selector and mutable arms. |
| `sequence_*` and `sequence_*_bulk` | Request-based `sequence_input` / `sequence_output`. |
| `result_error_value` plus `source_error_layout` | Shared `source_error` returns both parts; JNI Result roots now compose ordinary Ok/Err converters. |
| `result_error` | `mapped_error`. |
| Unit values `CCodec` / `JniCodec` | `CCodec::raw()` / `JniCodec::raw()` (also `Default`). |

Each language now implements `Codec` once. `CCodec::declared()` and
`JniCodec::declared()` apply enum, record, error and callback
metadata from Flat; builders choose this policy. Callback argument ownership
is stored on each argument's output subtree. `input_arrow(InputArrow)` receives
the callback metadata, opposite-direction domain and same-direction codomain;
no external callback output set is needed. Raw policy
preserves the former low-level conversion behavior; it still respects existing
C opaque-pointer and inline-owner declarations. There is no legacy forwarding
codec or second declaration implementation.

For stored inputs, replace the former resource-registration/staging fields with
`InputPlan::code` and `storage`. `code` constructs/binds the target and evaluates
its continuation exactly once; `storage` holds only inert declarations needed
outside optional/selector branches. Use `InputPlan::new` and `bind` to compose
scopes, keeping backing owners alive through the remaining call. Native ownership
takes must report completed transfers before later failures; the language's wire
access and Kotlin handle/consumption contracts still apply. See
[InputPlan](../prebindgen-conversions/src/plan.rs) and the
[README boundary contract](../README.md#boundary-contracts-and-limits).

The historical [#902 proposal](https://github.com/milyin/prebindgen/pull/902)
informed the codec-operation reduction merged in #903. Later directional metadata,
adapter-owned operation trees, continuation-based inputs and composed JNI Result
outputs superseded parts of that sketch. Keep its [overview](https://github.com/milyin/prebindgen/blob/14a9256bff9571868753844f8cecd444948e5e02/docs/investigations/declaration-codec-api/README.md),
[API sketch](https://github.com/milyin/prebindgen/blob/14a9256bff9571868753844f8cecd444948e5e02/docs/investigations/declaration-codec-api/api.md)
and [hook audit](https://github.com/milyin/prebindgen/blob/14a9256bff9571868753844f8cecd444948e5e02/docs/investigations/declaration-codec-api/audit.md)
as exact-revision history. Their method inventory and signatures are not the
current authoring contract; use this guide and the runnable example instead.
