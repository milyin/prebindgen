# Minimal public-API adapter

This independent crate uses the public conversion pipeline used by C and JNI.
It depends on the shared crates and Rust syntax tools. Root workspace commands
skip this separate workspace, so the pull request `boundaries` job runs it
explicitly through [check.py](../check.py).

## Run both modes

From the repository root, with Cargo and `rustc` available, run

```sh
manifest=examples/adapter-minimal/Cargo.toml
cargo fetch --manifest-path "$manifest"
cargo tree --offline --manifest-path "$manifest"
out=$(mktemp -d)
cargo run --offline --manifest-path "$manifest" -- "$out"
```

Inspect the tree for the shared `prebindgen-declarations`, `prebindgen-conversions`
and `prebindgen-flat` crates. Neither language adapter nor private test helpers
are required. The program writes `generated.rs` to the output directory, compiles
it with `rustc --edition=2021` and runs the executable. Expect these lines.

```text
expected rejection for maybe's optional input: function `maybe` parameter `value`: optional conversion is unsupported by this codec
generated scalar/unit assertions passed
generated optional input/output and invalid flag assertions passed
generated empty and populated collection assertions passed
```

## Follow a call in [src/main.rs](src/main.rs)

1. `Incoming` and `Outgoing` use a leaf for `i64`, a unary operation for
   `Option` and the empty node for unit. `Incoming` also supports a unary
   sequence operation. Branches and arrows are uninhabited.
2. `bridge` passes the trees in a `ResolvedCall` to `compile_call`. Both modes
   dispatch the optional operation to the shared compiler, which compiles the
   child and asks the codec for an encoding.
3. `Adapter::Scalars` rejects that request for `maybe(value)`.
   `Adapter::Flagged` supplies an `i32` presence wire in each direction so
   every `i64` remains available. Its output hook supplies zero by payload
   binding name for absence. The shared compiler validates input flags and
   runs the child conversion only for present values.
4. `finish_output` delivers unit, a scalar or a pair. `bridge` borrows the
   source signature through `PreparedCall::view`, derives the wrapper result
   type from the output wires and calls `staged::emit_call`. This example
   uses a Rust boundary with `Result<_, String>` wrappers.

## Check the two directions independently

The source function `checked` uses a separate case number to select the
expected Rust value. It asserts that the decoded argument matches and returns
the selected value. The caller checks the raw result pair directly.

| Case | Input (flag, payload) | Source value | Output (flag, payload) |
| --- | --- | --- | --- |
| 0 | `(0, 99)` | `None` | `(0, 0)` |
| 1 | `(1, 0)` | `Some(0)` | `(1, 0)` |
| 2 | `(1, i64::MIN)` | `Some(i64::MIN)` | `(1, i64::MIN)` |
| 3 | `(1, i64::MAX)` | `Some(i64::MAX)` | `(1, i64::MAX)` |

Flag `2` must produce `invalid option presence`. The same executable checks
scalar addition, a unit result and a unit argument with no boundary wires.

## Separate wrapper parameters from row fields

The source function `rows(case: i64, values: Vec<Option<i64>>, tail: i64)` takes
a collection between two scalars. The adapter passes the collection as one
borrowed slice of `(i32, i64)` tuples. Each tuple holds a presence flag and a
payload. The slice supplies its own length.

`bridge` uses `boundary_wires(view.input_nodes()?)` to build the parameter
list in source order. Traversal stops at the slice, so the caller passes
three arguments.

```rust
bridge_rows(1, &[(1, -7), (0, 99), (1, 0), (1, 23)], 42).unwrap();
```

Inside `sequence_input`, `element.boundary_wires()` describes one row.
The adapter maps its two fields to tuple positions. The shared compiler
decodes each row using the same optional conversion as `checked`.

Use `wire_definitions` when you need every definition, including the flag
and payload inside the slice. Using it to build the wrapper signature would
give the caller two extra parameters.

The slice above decodes to `[Some(-7), None, Some(0), Some(23)]` in order.
The generated program also checks an empty slice and verifies that a flag
of `2` in the second row returns `invalid option presence`.

Continue with the [adapter guide](../../docs/declaration-codec.md), especially
[richer conversions](../../docs/declaration-codec.md#progressing-to-richer-conversions)
and [root/Result migration](../../docs/declaration-codec.md#root-and-result-migration).
