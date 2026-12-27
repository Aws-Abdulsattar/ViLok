# Pure Calendar Dates — Design Proposal & Isolated Prototype

> **Status:** Design proposal and isolated safe-Rust prototype only. Does not activate new public syntax or update the approved guide; adds no JS/TS, no `unsafe` Rust, no external dependencies, no system-clock access, and no filesystem/network/shell access.

## 1. Proposed English-Like Syntax (Review Only)
Strictly ISO-8601 `YYYY-MM-DD` calendar dates with whole-day arithmetic and pure calendar ordering:

    set due to date "2027-01-15"
    set next to due + 7 days
    show days between due and next

## 2. Date Model, Checked Range & Leap-Year Rules
- **Representation:** Proleptic Gregorian calendar stored as a single `i64` day count (deterministic across Windows, Linux, macOS, and WASM).
- **Checked range:** `0001-01-01` to `9999-12-31` inclusive.
- **Leap years:** Divisible by 4, except centuries unless divisible by 400 (`2000-02-29` valid; `1900-02-29` and `2100-02-29` invalid).
- **Strict parsing:** Exact 10-character `YYYY-MM-DD` ASCII format, valid month (`01`–`12`), and valid day for that month/year. No locale parsing, no local-time ambiguity, no timestamps, no time zones, and no month arithmetic.
- **Checked arithmetic & atomicity:** Adding/subtracting whole days uses checked arithmetic; overflow, underflow, or invalid updates return a readable English diagnostic and leave the previous value unchanged.
- **Deterministic formatting:** Always formats as `YYYY-MM-DD`.

## 3. Scope & Verification
- Isolated in `src/date_prototype.rs` and wired into `cargo test --locked` via `tests/date_prototype.rs` without touching the real interpreter.
- Covers the candidate rent due-date example, leap-year/century boundaries (`1900`, `2000`, `2024`, `2100`), year/month rollover, negative day offsets, malformed/impossible dates, checked overflow/underflow, and atomic failed updates.
