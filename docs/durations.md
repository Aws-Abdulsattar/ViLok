# Whole-Day Durations & Signed Date Differences (Proposal)

> **Status:** Proposal-only language expansion. The public interpreter and approved guide are **not** modified by this prototype.

## Candidate Syntax (Illustrative Only)

```text
set delay to duration of 14 days
set deadline to due plus delay
show duration between due and deadline
```

This extends the pure calendar date proposal (#108/#117) with explicit whole-day duration values, keeping them distinct from ordinary numbers. No clock reads, system time calls, time zones, months, years, or timestamps.

## Rules & Semantics

1. **Canonical Unit:** Whole signed days (`i64` within host-selected `min..=max` bounds).
2. **Accepted Units:** `day`/`days` and `week`/`weeks` (exact `1 week = 7 days`). Fractional values, months, years, hours/minutes/seconds, and unknown units fail cleanly.
3. **Equality & Ordering:** Compare by exact signed day count (`2weeks == 14 days`, `-5 days < 0 days < 14 days`).
4. **Arithmetic:**
   - `date plus duration` / `date minus duration` returns a checked calendar date.
   - `duration between d1 and d2` returns a signed whole-day duration (`d2 - d1`).
   - `duration plus duration` / `duration minus duration` returns a checked duration.
   - Mixing dates or durations with ordinary numbers fails with a readable English diagnostic.
5. **Deterministic Display:** Plain-English output across platforms (e.g. `14 days`, `0 days`, `-3 days`, `1 week` is displayed as `7 days`).

## Prototype Location

- `src/duration_prototype.rs` -- isolated, dependency-free, `#![forbid(unsafe_code)]` prototype.
- ``tests/duration_prototype.rs` -- deterministic integration tests wired into Cargo.
