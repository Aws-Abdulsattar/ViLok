# Opt-In Execution Trace — Design & Isolated Prototype

> **Status:** Design proposal and isolated Rust prototype only. Does not promise a stable `vilok run --steps` CLI, adds no new grammar, no file/network/shell access, no `unsafe` Rust, no JS/TS, and no external dependencies.

## 1. Trace Event Model
Events reuse existing execution step accounting and preserve deterministic ordering without altering program semantics or output:

| Kind | Fields | Description |
| --- | --- | --- |
| `line` | `step`, `line` | Source line entered |
| `branch` | `step`, `line`, `outcome` | Conditional decision (`then` / `else`) |
| `loop` | `step`, `line`, `outcome` | Loop decision (`continue` / `exit`) |
| `assign` | `step`, `line`, `target`, optional `value` | Variable assignment (`value` omitted unless opted in) |
| `error` | `step`, `line`, `reason` | Runtime error raised |
| `recover` | `step`, `line`, `reason` | Catchable error recovered (`try` / `otherwise`) |

## 2. Bounds, Truncation & Privacy Contract
- **Max events:** `MAX_TRACE_EVENTS = 500`
- **Max serialized bytes:** `MAX_TRACE_BYTES = 16_384` (includes the serialized `truncated=true reason=<reason>` marker when truncation occurs).
- When either bound is reached, recording stops cleanly, `truncated` is set to `true`, and `truncation_reason` records which limit triggered (`max_events` or `max_bytes`). Execution continues normally until completion or the existing step budget.
- **Privacy contract for diagnostic fields:**
  - Runtime values and sensitive inputs are never retained or printed unless `include_values` is explicitly set to `true`.
  - Diagnostic fields (`target`, `outcome`, and `reason`) must contain only static structural identifiers or error codes—never interpolated runtime values, user inputs, or secrets.

## 3. Example Trace
    step=1 line=1 kind=line
    step=2 line=1 kind=assign target=total
    step=3 line=2 kind=branch outcome=then
    step=4 line=3 kind=loop outcome=continue
    step=5 line=4 kind=error reason=division_by_zero
    step=6 line=4 kind=recover reason=try_otherwise

## 4. Limitations & Scope
- Prototype is isolated in `src/trace_prototype.rs` and tested via `tests/trace_prototype.rs` without modifying the normal interpreter path or CLI flags.
- Kept strictly separate from #70 (benchmark suite), #71 (conformance corpus), and #72 (LSP prototype).
