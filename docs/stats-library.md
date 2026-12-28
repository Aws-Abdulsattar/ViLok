# Pure Statistical Library: Median, Mode, Range & Percentile (Proposal)

> **Status:** Proposal-only design document and synthetic in-memory prototype. Reuses Decimal and list semantics without duplicating list sum/count helpers. No public grammar changes, approved guide edits, or interpreter modifications are included.

## Candidate Syntax (Discussion Only)

    set middle to median of scores
    show percentile 90 of scores

This syntax does **not** run today and remains subject to maintainer review.

## Exact Rules, Tie Ordering, Empty Inputs & Rounding

1. **Empty Inputs:** Fail deterministically with a readable English diagnostic (no implicit 0).
2. **Median:** Odd n returns the middle element of a bounded sorted copy; even n returns the exact arithmetic mean of the two middle elements using checked Decimal addition and division by 2 (with explicit half-away-from-zero rounding if needed).
3. **Mode:** Normalizes trailing zeros (1.0 == 1.00) and returns all values tied at the maximum frequency in deterministic ascending numeric order.
4. **Range:** Exact max - min via checked Decimal subtraction (overflow fails atomically).
5. **Percentile:** Nearest-rank method ceil(p / 100 * n) for p in 0..=100 (p == 0 returns the minimum, p == 100 returns the maximum).

## Bounded Work & Atomic Failures

- Operates on a bounded sorted copy; caller inputs are never mutated.
- Enforces host-selected limits (max_items, max_steps) with checked arithmetic.
- Resource-limit and overflow errors are marked uncatchable so try cannot swallow them.

## Prototype Location

- src/stats_prototype.rs — isolated, dependency-free, #![forbid(unsafe_code)] prototype.
- tests/stats_prototype.rs — deterministic Cargo integration tests.
