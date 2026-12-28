# Pure Time-of-Day, Explicit Offsets & Date Rollover (Proposal)

> **Status:** Proposal-only design document and synthetic in-memory prototype (extending #108, #117, and #125). No system clock reads, implicit timezone database, DST guesswork, public grammar changes, approved guide edits, or interpreter modifications are included.

## Candidate Syntax (Discussion Only)

    set start to time 23:45:00
    set finish to start plus 30 minutes

This syntax does **not** run today and remains subject to maintainer review.

## Precision, Valid Ranges & Explicit Offsets

1. **Precision:** Exact whole seconds past midnight (0..=86_399). Sub-second/fractional units are rejected.
2. **Valid Ranges:** Hours 00..=23, minutes 00..=59, seconds 00..=59 (no leap-second 60).
3. **Explicit Fixed Offsets:** Signed whole-minute UTC offsets within -14:00 to +14:00 (-840..=840 minutes).
4. **No System Clock or Timezone DB:** Pure and deterministic across platforms.

## Arithmetic, Rollover & Atomic Failures

- Adding or subtracting signed whole-second durations wraps time-of-day into 00:00:00..=23:59:59 and emits an exact signed day carry (i64).
- Paired date-and-time rollover checks the resulting calendar date against host-selected bounds (TimeLimits); overflow fails atomically.
- Resource-limit errors are marked uncatchable so try cannot swallow them.

## Prototype Location

- src/time_prototype.rs — isolated, dependency-free, #![forbid(unsafe_code)] prototype.
- tests/time_prototype.rs — deterministic Cargo integration tests comparing against hand-calculated examples.
