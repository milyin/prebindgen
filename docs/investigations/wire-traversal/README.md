# Selecting wires for a conversion

Design for [#1161](https://github.com/milyin/prebindgen/issues/1161).
**Use methods on one `WireNode` and the existing free functions on iterators of
roots.** Add `FunctionConversions::input_nodes()` to select inputs in source
order. Make the caller choose the traversal every time.

For example, the C conversion of `Option<Vec<i64>>` has three definitions.
The caller supplies the presence flag and the collection carrier. The element
belongs to the row. A callback in that position would still need registration.
These two queries on the same export answer different questions.

```rust
let parameters = boundary_wires(f.input_nodes()?);
let candidates = wire_definitions(f.input_nodes()?);
```

## Two compiled designs

| Selection | A · Methods and root iterators | B · Borrowed view |
| --- | --- | --- |
| One argument | `arg.boundary_wires()` | `Roots([arg]).boundary_wires()` |
| Ordered inputs | `boundary_wires(f.input_nodes()?)` | `Roots(f.input_nodes()?).boundary_wires()` |
| Find nested callbacks | `wire_definitions(f.input_nodes()?)` | `Roots(f.input_nodes()?).wire_definitions()` |
| Success packet | `success.boundary_wires()` | `Roots([success]).boundary_wires()` |
| One row | `row.boundary_wires()` | `Roots([row]).boundary_wires()` |
| Callback argument | `domain.boundary_wires()` | `Roots([domain]).boundary_wires()` |
| Edit exposed wires | `boundary_wires_mut(nodes)` | `Roots(nodes).boundary_wires_mut()` |

B stores an `R: IntoIterator` of borrowed nodes. Its methods consume the
selection. It gives the same method syntax everywhere and needs no root
allocation of its own. A shared `Roots([arg])` can be cloned for another pass
without cloning the node. The opaque iterator returned by `input_nodes()`
promises no such operation. To repeat a query, reselect the roots or retain
references. A mutable pass needs a fresh exclusive borrow.

A makes a single node directly usable, accepts filtered or chained roots
unchanged and keeps the existing path functions usable on the same selection.
B adds a public wrapper and still needs the same selection and walker logic.
There was no difference in traversal results. Choose A for the smaller API.

## Proposed signatures

Add this method to `FunctionConversions<I, O>`. The prototype used the existing
fallible selection as its default implementation.

```rust
fn input_nodes<'a>(&'a self) -> Result<impl Iterator<Item =
    &'a WireNode<I::Wire, I::Chain, I::Branch, I::Annotation, I::Container>> + 'a>
where
    I: InputConversion + 'a,
{
    Ok(self.input_conversions()?.into_iter().map(InputConversion::input_node))
}
```

Add four public inherent methods on `WireNode<W, C, B, A, T>` for `W: WireKind`.
Each forwards `[self]` to the same-named [walker](../../../prebindgen-conversions/src/wire_tree.rs).

```rust
fn wire_definitions(&self) -> impl FusedIterator<Item = &Wire<W>>;
fn boundary_wires(&self) -> impl FusedIterator<Item = &Wire<W>>;
fn wire_definitions_mut(&mut self) -> impl FusedIterator<Item = &mut Wire<W>>;
fn boundary_wires_mut(&mut self) -> impl FusedIterator<Item = &mut Wire<W>>;
```

The four free walkers take `impl IntoIterator<Item = &'a WireNode<W, C, B, A, T>>`
and yield `impl FusedIterator<Item = &'a Wire<W>>`. Both references are mutable
for `_mut`. All five type parameters outlive `'a`. Each selection has one node
type. Incoming and outgoing kinds and metadata can be completely unrelated.
Neither cloning nor a static lifetime is required.

- Borrow the function or bound view for the iterator's lifetime. Keep a named
  view alive. Conversion traits expose shared roots. Mutate owned trees during
  preparation, e.g. `boundary_wires_mut(plans.iter_mut().map(|p| &mut p.node))`.
  Finish using the iterator and its yielded references before reborrowing.
- Visit roots and branch children in order, controls first, annotations
  transparent, leaf bundles in order. Visit each alternative once. After a
  container's carriers, definitions descend once and boundary traversal stops,
  even with zero carriers. An empty selection yields nothing.
- Paths enumerate **definitions**. Pass fresh, identically ordered selections
  to `wire_definitions_with_paths` and `wire_at_path`. The first index is the
  selected root index. A row selected alone starts at root zero. A path
  records neither channel nor export. Rebuild after filtering, reordering,
  changing scope or structural edits. An invalid route returns `None`.
  Another selection could resolve the same indices to a different wire.

## Which callers change

| Purpose and current call | Replacement or preserved responsibility |
| --- | --- |
| [Raw slots](../../../prebindgen-conversions/src/contract.rs) and [bound or single-export functions](../../../prebindgen-conversions/src/binding.rs) repeat `input_wire_definitions()` | Use `wire_definitions(f.input_nodes()?)` for the same semantics. Keep grouped converters for [staged emission](../../../prebindgen-conversions/src/staged.rs), which composes arguments in reverse. |
| [Declaration sequence validation](../../../prebindgen-declarations/src/sequence.rs) searches `wire_definitions(once(&child.node))` | Search `child.node.wire_definitions()` for validation names. Pass `payload.boundary_wires_mut()` to [optional niche preparation](../../../prebindgen-declarations/src/optional.rs) so a row cannot donate a niche to the outer scope. |
| [Independent bridge](../../../examples/adapter-minimal/src/main.rs) uses `view.input_wire_definitions()?` as parameters | **Correct the scope** with `boundary_wires(view.input_nodes()?)`. Use `success.boundary_wires()` for the existing result query and the payload boundary for absent defaults. Also audit [generation test helpers](../../../prebindgen-conversions/src/generation_tests.rs) and [callback test parameters](../../../prebindgen-declarations/src/extension_tests.rs) that use definitions as fields. |
| [JNI](../../../prebindgen-jni/src/group.rs) and [C](../../../prebindgen-c/src/group.rs) validate names, then kinds and shape | Use `node.wire_definitions()` for all names, `node.boundary_wires()` for exposed kinds. Retain structural validation, including child scopes. |
| [JNI signature](../../../prebindgen-jni/src/lib.rs) and [C signature](../../../prebindgen-c/src/lib.rs) use `argument_parameters(slot.input_node())` or `function_parameters(f)?` | Use `slot.input_node().boundary_wires()` or `boundary_wires(f.input_nodes()?)`. Keep hidden arguments, slot counts, ownership, packing and cleanup local. |
| Both generators use `result_packet_fields(node)` and `row_fields(element)` | Use `node.boundary_wires()` on the selected channel and `element.boundary_wires()` on the container child. Keep `match_output_fields` for ordered name matching and duplicate, missing and extra binding errors. |
| [JNI files](../../../prebindgen-jni/src/callback.rs) and [C registration](../../../prebindgen-c/src/lib.rs) use `f.input_wire_definitions()?` | Use `wire_definitions(f.input_nodes()?)`. Keep JNI standalone declarations, handle and bulk discovery, C layout discovery and per-argument callback aliases on **all definitions**. |
| [JNI invocation](../../../prebindgen-jni/src/callback.rs) and [C invocation](../../../prebindgen-c/src/callback.rs) use `callback_parameters(domain)` and `argument_parameters(ret.input_node())` | Use `domain.boundary_wires()` on each argument's **output** success and `ret.input_node().boundary_wires()` for a callback return. A sequence visitor selects the element first. |

Select each output channel independently.

```rust
let channels = f.output_conversion()?.output_outcomes();
let success = &channels.success;
let source_fields = channels.source_error.as_ref().map(|n| n.boundary_wires());
let failure_fields = channels.binding_failure.as_ref().map(|n| n.boundary_wires());
```

Preserve `Some(empty)` as a declared channel with zero fields. Inspect the
option before iteration.
Status, error transport and delivery remain adapter decisions.

## Errors and cost

Selection must fail **before** returning an iterator, even if the caller only
takes the first wire. Preserve the raw function and parameter names for missing
inputs and the separate missing-result error. The implicit binding route
requires exactly one prepared export and checks input arity on input selection.
For zero or multiple bindings keep the explicit-selection diagnostic.
Use `binding.prepared(source)?` for one chosen export. Preserve preparation
and `PreparedCall::view` count errors. Walkers perform no validation or emission.

The default selector retains one vector of converter references per query.
The bound view already owns a parameter vector. Override selection there to map
`self.params.iter()` directly. A prepared export can iterate `call.inputs`
after the same checks. Raw optional slots can keep the eager fallible collection.
One walker shares a heap-backed frame stack across roots, using space
proportional to tree depth. No flattened wire vector is required. Path enumeration separately materializes entries and
copies each path.

A fused iterator need not support `.len()`, reversal or `.as_slice()`.
Stream single passes, use `.count()` for a single count and collect once for
JNI's reused parameter slice or indexed row access. In C, returning opaque walkers
directly from the two `Element::fields` arms would produce distinct types
for input and output metadata. Consume within each arm or keep a local
collection. Preserve validation in
`JniOutputConverter::result_packet_fields` when changing its return type or callers.

## Buildable sequence

1. [Shared contract](https://github.com/milyin/prebindgen/issues/1162) — Add
   the selector and methods with tests. Keep the existing definition query
   working for unmigrated consumers. Switch shared tests to explicit scopes.
2. [Independent adapter](https://github.com/milyin/prebindgen/issues/1163) —
   Record the collection mismatch before switching the parameter query.
   Check ordered arguments and row fields separately.
3. [Generators](https://github.com/milyin/prebindgen/issues/1164) — Migrate JNI,
   then C, including tests. Change concrete iterator assumptions with their
   callers. Once both consumer changes are present, remove
   `input_wire_definitions` from the trait and all three implementations in
   one revision with any remaining callers and documentation. Remove redundant
   helpers and leave no compatibility alias.
4. [Integrated checks](https://github.com/milyin/prebindgen/issues/1165) —
   Compare generated artifacts, runtime checks and generation costs.

## Evidence

Tested [e69ef424d2d61471de0342c613c023be1e0f19bc](https://github.com/milyin/prebindgen/commit/e69ef424d2d61471de0342c613c023be1e0f19bc)
with Rust and Cargo 1.93.1. Run `python3 replay.py` from the repository root
using the [replay script](https://github.com/milyin/prebindgen/issues/1161#issuecomment-8121904085).
It uses isolated archives
of that revision. It substitutes each API in the independent bridge, both
generators' boundary helpers, input assembly and callback discovery. It retains
their concrete vector returns to isolate the traversal choice.

```sh
cargo run --manifest-path examples/adapter-minimal/Cargo.toml -- out
cargo test -p prebindgen-conversions -p prebindgen-declarations -p prebindgen-jni -p prebindgen-c
```

- Baseline and both prototypes passed the adapter's contextual rejection,
  scalar, unit, optional and invalid flag checks. Generated Rust matched byte
  for byte across the three runs.
- The four suites including doctests passed 718 enabled tests on the baseline
  and 719 per prototype, including both generators' logical outcome and sequence
  tests. The C naming test remained ignored.
- The extra test used independent non-cloneable converters. Input definitions
  were `flag, rows, callback, tail`, parameters `flag, rows, tail`, and the row
  `callback`. The success carrier hid `inner`. Both designs passed shared and
  mutable access, isolation, path lookup and reversed callback directions.

The custom fixture uses a wire named `callback` to check scope. The generators
exercise callback emission in their own suites. This comparison does not establish generated C/JNI byte
parity, runtime performance or collection support in the independent example.
