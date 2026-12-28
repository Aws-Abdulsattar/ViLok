# Safe-by-Default Redacted Bounded Traces & Diagnostics (Proposal)

> **Status:** Proposal-only design and synthetic in-memory prototype. The public interpreter, approved guide, and existing language behavior are **not** modified.

## Scope & Guarantees

1. **Safe-by-Default Redaction:** Input values and arbitrary text payloads are omitted from traces unless the host explicitly sets `include_redacted_values: true`. Default traces emit only bounded placeholders such as `[redacted:input]` and `[redacted:text:len=N]`.
2. **Stable Diagnostic Codes:** Every trace/diagnostic event uses a deterministic code paired with a plain-English message:
   - `TRC_OK` — event recorded normally.
   - `TRC_VALUE_REDACTED` — value omitted under default safe redaction.
   - `TRC_PAYLOAD_TRUNCATED` — opt-in payload truncated to `max_field_bytes`.
   - `TRC_EVENT_LIMIT` — host event limit reached (uncatchable).
   - `TRC_BYTE_LIMIT` — host total trace byte limit reached (uncatchable).
3. **Host-Selected Limits & Atomic Failures:** `TraceLimits { max_events, max_field_bytes, max_total_bytes }` are supplied by the host. Budgets are checked with checked arithmetic before recording; failures leave prior trace state unchanged and return an uncatchable `TraceError`.
4. **Unchanged Program Result:** The wrapped computation returns the exact same result whether tracing is enabled, redacted, or opted in.
5. **No Host Capabilities:** Uses synthetic private-looking placeholders only—no real secrets, no logging endpoints, no filesystem/network/shell access, no JS/TS, no unsafe Rust, and no new dependencies.

## Prototype Location

- `src/redacted_trace_prototype.rs` — isolated, dependency-free, `#![forbid(unsafe_code)]` prototype.
- `tests/redacted_trace_prototype.rs` — deterministic Cargo integration tests.