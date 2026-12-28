# Pure List Pairing (zip) & One-Based Enumeration (enumerate) (Proposal)

> **Status:** Proposal-only design document and synthetic in-memory prototype for #153. No general nested mutable collections, no public grammar changes, approved guide edits, or interpreter modifications are included.

## Candidate Syntax (Discussion Only)

    set pairs to zip names with scores
    set numbered to enumerate scores

This syntax does **not** run today and remains subject to maintainer review.

## Rules & Semantics

1. **Strict Mismatch Policy (No Silent Truncation):** zip requires both input lists to have equal length. Different lengths fail atomically with both lengths reported. Empty-with-empty yields an empty list.
2. **Output Pair Kinds & Kind Preservation:** zip(List<A>, List<B>) -> List<(A, B)> produces immutable typed 2-tuples preserving the exact element kinds without coercion.
3. **One-Based Enumeration:** enumerate(List<T>) -> List<(Int, T)> emits deterministic immutable pairs (1, item_0), (2, item_1), ... starting at 1. Empty input yields an empty list.
4. **Immutable Inputs & Deterministic Order:** Inputs are never mutated; output order always matches input index order.
5. **Checked Preallocation & Host Limits:** Enforces max_items and max_steps with checked index arithmetic and try_reserve_exact preallocation. Overflow and resource-limit failures are atomic and marked uncatchable so try cannot swallow them.

## Prototype Location

- src/list_pair_prototype.rs — isolated, dependency-free, #![forbid(unsafe_code)] prototype.
- tests/list_pair_prototype.rs — deterministic Cargo integration tests.
