# Whole-Day Durations & Signed Date Differences (Proposal)

> **Status:** Proposal-only language expansion for issue #125. The public interpreter and approved guide are **not** modified by this prototype.

## Candidate Syntax (Illustrative Only)

```text
set span to 14 days
set deadline to due_date plus span
set diff to deadline minus due_date
```

## Rules & Semantics

1. **Reuses `CalendarDate`:** Date arithmetic and bounds (`0001-01-01..=9999-12-31`) delegate directly to `CalendarDate` in `src/date_prototype.rs` instead of introducing a second epoch/date type.
2. **Explicit Host-Selected Bounds:** Every duration construction and arithmetic operation accepts an explicit `DurationLimits { min_days, max_days }` provided by the host (validated so `min_days <= max_days`).
3. **Whole-Day / Whole-Week Units Only:** Supports `day`/`days` and `week`/`weeks` (exact `* 7` with checked arithmetic). Sub-day or calendar-variable units (`hours`, `months`, `years`) are rejected.
4. **Checked Arithmetic & Atomicity:** `add`, `sub`, `plus_duration`, `minus_duration`, and `duration_between` use checked integer math and fail atomically on overflow or out-of-bounds results.

## Prototype Location

- `src/duration_prototype.rs` -- isolated, dependency-free, `#![forbid(unsafe_code)]` prototype reusing `src/date_prototype.rs`.
- `tests/duration_prototype.rs` -- deterministic integration tests covering round-trips, duration `add`/`sub`, host-selected bounds, and both calendar endpoints (`0001-01-01` and `9999-12-31`).
