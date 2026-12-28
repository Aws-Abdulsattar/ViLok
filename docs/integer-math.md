# Bounded Integer-Only GCD, LCM & Divisibility (Proposal)

> **Status:** Proposal-only design document and synthetic in-memory prototype. No floats, no coercion from fractional decimals, no public grammar changes, approved guide edits, or interpreter modifications are included.

## Candidate Syntax (Discussion Only)

    set common to greatest common divisor of 24 and 36
    show least common multiple of 6 and 8

This syntax does **not** run today and remains subject to maintainer review.

## Exact Integer Rules, Signs & Zero Cases

1. **Fractional Rejection:** Only exact whole-integer values are accepted; fractional decimals fail explicitly before computation.
2. **GCD (gcd(a, b)):** Always returns a non-negative integer using the Euclidean algorithm over checked magnitudes (gcd(0, 0) = 0, gcd(a, 0) = |a|, gcd(-a, b) = gcd(a, b)).
3. **LCM (lcm(a, b)):** Always returns a non-negative integer (lcm(0, b) = 0, lcm(a, 0) = 0), computed as |a| / gcd(a, b) * |b| with checked multiplication.
4. **Divisibility (is_divisible(a, b)):** Rejects divisor 0 explicitly; returns true when a % b == 0.
5. **Minimum Integer & Checked Overflow:** Taking the magnitude of i128::MIN or overflowing lcm multiplication fails atomically.

## Bounded Work & Atomic Failures

- Enforces a host-selected step budget (max_steps) on the Euclidean loop.
- Resource-limit and overflow failures are marked uncatchable so try cannot swallow them.

## Prototype Location

- src/integer_math_prototype.rs — isolated, dependency-free, #![forbid(unsafe_code)] prototype.
- tests/integer_math_prototype.rs — deterministic Cargo integration tests.
