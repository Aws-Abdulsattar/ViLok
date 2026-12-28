# Safe-by-Default Redacted Bounded Traces & Diagnostics (Proposal)

> **Status:** Proposal-only design and synthetic in-memory prototype for issue #156. The public interpreter, approved guide, and existing language behavior are **not** modified.

## Scope & Guarantees

1. **Safe-by-Default Redaction (Sensitive Always Redacted):** Input values and arbitrary text payloads are omitted from traces by default. Values classified as sensitive (`is_sensitive: true`) remain redacted **even when** the host enables opt-in (`include_redacted_values: true`).
2. **Retained Metadata:** Even when payloads are redacted, traces may retain strictly bounded non-sensitive metadata:
   - `step` (monotonic execution step number)
   - `code` (stable diagnostic code)
   - `field` (logical field identifier)
   - byte length placeholder (`[redacted:text:len=N]` or `[redacted:sensitive:len=N]`)
   - plain-English diagnostic `message` (never containing raw input text)
3. **Stable Diagnostic Codes:**
   - `TRC_OK` — event recorded normally.
   - `TRC_VALUE_REDACTED` — value omitted (default safe policy or always-redacted sensitive field).
   - `TRC_PAYLOAD_TRUNCATED` — non-sensitive opt-in payload truncated to fit within `max_field_bytes`.
   - `TRC_EVENT_LIMIT` — host event limit reached (uncatchable).
   - `TRC_BYTE_LIMIT` — host total trace byte limit reached (uncatchable).
4. **Field Limits Include Truncation Marker:** When an opt-in non-sensitive value is truncated, the final rendered string (including the `"..."` marker) is strictly `<= max_field_bytes`. If `max_field_bytes < 3`, only a bounded prefix of `"."` up to `max_field_bytes` is emitted.
5. **Trace-Limit Outcomes vs. Program Results:**
   - When tracing succeeds within limits, the wrapped computation returns the **exact same program result** in both default (redacted) and opt-in modes.
   - When a trace limit (`TRC_EVENT_LIMIT` or `TRC_BYTE_LIMIT`) is hit, the trace state remains **unchanged** (atomic rejection) and the wrapped call returns an uncatchable `Err(TraceError)` in both modes rather than silently returning a partial trace or letting `try` swallow resource termination.
6. **No Host Capabilities:** Uses synthetic private-looking placeholders only—no real secrets, no logging endpoints, no filesystem/network/shell access, no JS/TS, no unsafe Rust, and no new dependencies.

## Prototype Location

- `src/redacted_trace_prototype.rs` — isolated, dependency-free, `#![forbid(unsafe_code)]` prototype.
- `tests/redacted_trace_prototype.rs` — deterministic Cargo integration tests.