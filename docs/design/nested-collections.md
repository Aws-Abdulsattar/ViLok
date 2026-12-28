# Typed nested collection value model

**Status: reference value model for #201; approved source grammar enabled in ordinary builds.** The [source grammar](nested-values-preview.md) integrates the immutable model with the checker, interpreter and shared run budget, without changing default list syntax.

The model lives in `src/nested_collection_prototype.rs`, with its standalone harness at `tests/nested_collection_prototype.rs`. It uses the existing exact-decimal type and adds no dependency, host capability or unsafe Rust.

## Proposed value and type shape

The conceptual type grammar has three scalar leaves and one recursive
constructor:

```text
text
number
yes/no value
list of T
```

`list of list of numbers` is therefore a list whose item type is `list of
numbers`; each inner list has the same declared item type. Nested collections
are homogeneous at every level. A typed empty collection stores its item type
even with zero items, so it remains distinguishable from an empty collection
of another kind. The prototype stores this regular recursive shape compactly as
a scalar leaf plus a checked collection depth; it avoids allocating a
recursive type-descriptor tree. It exposes constructors and read-only slices
only; it has no mutation API and does not implement `Clone` for collection
values.

Text is owned UTF-8 and numbers use ViLok's exact decimal. Derived structural
equality compares ordered contents recursively. Decimal equality follows the
existing exact-decimal value equality, so `1.0` and `1.00` compare equal.
Typed empty lists of different kinds compare unequal. Duplicates and insertion
order are preserved. No source-level indexing, mutation, iteration, display
syntax, or equality operator is proposed here.

## Resource accounting and errors

One construction validates the whole candidate tree before returning it:

- Root collection depth is one. Nested collections and nested *empty type
  descriptors* both contribute to depth, so an empty `list of list of number`
  still has depth two.
- The root counts as one value; every contained scalar and nested collection
  counts once more. Every UTF-8 text byte is counted across all leaves.
- Each collection is checked against the per-collection item cap. Validation
work is counted once for the root and once for each visited value.
- Every limit is host-configurable downward and clamped to a hard ceiling:
  depth 16, 10,000 items per collection, 50,000 values, 1 MiB of text, and
  1,000,000 validation steps. Checked arithmetic is used for counters.
- The value owns its data and exposes only shared references, preventing
  mutation through an alias after validation. Constructing a second value
  validates and accounts for its complete tree again.

A kind mismatch is a non-resource type error with a one-based path. For
example, inserting an already-valid text list into an outer list of number
lists produces `At item 1: Expected list of numbers, but found list of text.`
Inner collections are validated when created, so an outer constructor cannot
accept a previously validated number list containing an invalid text scalar.

Depth, item, aggregate-value, text-byte, work, and allocation failures are
resource errors. A tighter outer budget can still reject an otherwise valid
inner list: combining a list containing `é` (two UTF-8 bytes) with a list
containing `x` (one byte), under a two-byte total budget, produces
`At item 2, nested item 1: The value tree contains 3 UTF-8 text bytes, above the limit of 2.`
No partially validated collection is returned.

This prototype bounds the accepted value model and its own validation work;
it does not claim to bound memory used by a caller while preparing scalar
values and input `Vec`s. The opt-in interpreter integration must construct
items through the shared run budget as they are evaluated, rather than first
building unaccounted values and an input vector.

## Comparison with the current flat-list model

| Concern | Approved flat lists | Nested collection proposal |
| --- | --- | --- |
| Type | One scalar kind per list | Recursive type `list of T`, with one item type at each level |
| Empty values | Source cannot construct them; internal list operations may retain a kind | Explicit type descriptor is required, including for empty nested lists |
| Mutability | Source append/remove/replace mutate a bounded list | Values are immutable; updates would create and revalidate a new value |
| Equality | Source list equality is unavailable | Rust structural equality preserves type, order, and duplicates |
| Resource scope | Shared live item/text counters and cumulative loop steps | Per-value-tree depth, item, node, text, and validation-work bounds |
| Failure | Existing list diagnostics identify wrong item kind or index | One-based type-shape mismatch at the rejected item; nested paths locate resource-limit failures |

This tree representation is straightforward and keeps recursive types
explicit. Its main costs are repeated tree validation when rebuilding a value
and potentially expensive deep equality; type-name formatting and value walks
are bounded by the maximum depth. Any eventual source feature would need
separate decisions for syntax, mutation, aliasing, iteration, display,
comparisons, shared-budget integration, and whether to support records or
only nested lists.

## Prototype checks

```sh
cargo test --locked --test nested_collection_prototype
```

The harness covers typed empty values, recursive construction, order and
duplicates, structural equality, exact-number equality, type-path diagnostics,
empty-type depth accounting, host and hard limits, aggregate accounting, and
read-only access. Passing these tests validates only the isolated Rust model;
ordinary builds now accept the specific approved nested source constructions. See the approved source grammar for its separate CLI and budget tests.
