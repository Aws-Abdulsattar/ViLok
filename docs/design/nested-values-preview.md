# Immutable nested values: approved source grammar

**Approved on December 29, 2026.** Ordinary builds enable the nested source grammar; ordinary scalar-only lists are unchanged. The shared engine uses the #201 reference model. The original Cargo flag remains available for explicit legacy opt-out:

```text
cargo run --locked -- check docs/design/nested-values-preview.vilok
cargo run --locked -- run docs/design/nested-values-preview.vilok
```

[Sample](nested-values-preview.vilok): the row lengths need not match. A leaf can be text, an exact number or a boolean; all leaves have the declared kind. The depth (2 through 16) is explicit even when every row is empty. Each pair of parentheses introduces one collection level. Separate items with a comma and a space; quoted commas remain text.

```vilok
set data to nested numbers depth 2 from ((1, 2.5), (), (7))
show length of data
show leaf at 1, 2 of data
```

One-based numeric positions (literals or previously set names) must match the declared depth exactly. A position outside a shorter row fails at that level; nothing gets flattened, padded or silently rounded. `length of` reports the length of the outer collection. Ordinary scalar expressions may use a selected leaf. A whole tree cannot be reassigned, mutated, passed, copied or implicitly printed. There is no alias to an input variable, no cycle, and no new host capability.

The checker validates structure, arity and scalar types before running. It bounds nesting, nodes and items per branch before extending the syntax tree. The runtime measures the checked tree first and shares the same per-run live storage and cumulative work accounts as normal lists. The reservation includes the root, every nested group, all leaves and their UTF-8 text; it is taken before allocating payloads and automatically released on errors or when the tree is dropped. Work for traversals, copying text and ancestor revalidation is not refunded. Reads charge visits and copied text. These are logical budgets, not a bound on allocator metadata.

This exact source grammar is approved; streaming construction, mutable trees, row views and implicit conversions are deliberately not included. Use a matrix instead for a fixed rectangular shape, or a flat list for ordinary resizable scalar storage.

The [combined approved example](../../examples/candidates/combined-source-preview.vilok) uses approved list iteration and median, a nested scalar read, fixed arrays/matrices, and explicit BigDecimal conversion together. Run `cargo run --locked -- run examples/candidates/combined-source-preview.vilok`; output is `3`, `3`, `7`, and `18.000000000000000000001`, each on its own line. Explicit legacy opt-out with `--no-default-features` rejects the sample. Other experimental flags do not become approved just because they are enabled.
