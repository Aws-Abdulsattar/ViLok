# Bounded Integer Range Value (Proposal)

> **Status:** Proposal-only design document and synthetic in-memory prototype. Distinct from lists and existing repeat loops; no implicit unbounded materialization, no public grammar changes, approved guide edits, or interpreter modifications are included.

## Candidate Syntax (Discussion Only)

    set months to range from 1 to 12 by 1
    show item 6 of months

This syntax does **not** run today and remains subject to maintainer review.

## Rules & Semantics

1. **Signed Whole-Number Bounds:** Accepts signed whole-integer start, stop, and step (no floats or fractional coercion).
2. **Zero Step:** step == 0 fails deterministically before constructing the range.
3. **Explicit Inclusive / Exclusive Policy:** BoundKind::Inclusive includes stop when aligned with step; BoundKind::Exclusive excludes stop.
4. **Ascending & Descending:** Mismatched direction yields an empty range cleanly without looping or panicking.
5. **Constant-Space Length (O(1)):** Computed via checked unsigned distance arithmetic so i128::MIN..=i128::MAX never overflows subtraction.
6. **One-Based Indexed Access (O(1)):** item(i) computes start + (i - 1) * step with checked arithmetic; 0, negative, or out-of-bounds indices fail atomically.
7. **Constant-Space Slicing:** slice(from_1based, count) returns another bounded Range descriptor without heap allocation.
8. **Host Resource Limits & Atomic Failures:** Enforces max_range_len and max_steps; limit and overflow failures are marked uncatchable so try cannot swallow them.

## Compatibility with repeat

Existing repeat loop behavior is completely unchanged and unaffected.

## Prototype Location

- src/range_prototype.rs — isolated, dependency-free, #![forbid(unsafe_code)] prototype.
- tests/range_prototype.rs — deterministic Cargo integration tests.
