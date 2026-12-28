# Fail-Closed Pure Standard-Library Registry Validation (Proposal)

> **Status:** Proposal-only design document and synthetic in-memory prototype for issue #159 (builds on #145). No dynamic loading, user-supplied binaries, public grammar changes, approved guide edits, or interpreter modifications are included.

## Closed Allowlist Schema

Every synthetic host-provided registration record must declare:

1. **Name:** Non-empty valid identifier (ASCII letters/digits/`_`/`.`, starting with a letter). Duplicate names are rejected.
2. **Exact Version:** Canonical `major.minor.patch` matching the allowlist's required version exactly.
3. **Signature:** Checked non-empty parameter kinds and return kind (`ValueKind`).
4. **Pure Capability Class:** Must explicitly declare `CapabilityClass::Pure`. Missing or impure capability declarations are rejected.
5. **Declared Work Budget:** Explicit work budget `> 0` and `<= limits.max_work_per_entry`, plus aggregate registry entry/work checks using checked arithmetic.

## Fail-Closed & Atomic Semantics

- **Deny Unknown Entries:** Any entry name not present in the closed allowlist is rejected before execution.
- **Preserve Approved Registry:** Registration validates all fields and limits first; on any error, the previously approved in-memory registry remains unchanged.
- **Uncatchable Resource Limits:** Limit violations (`EntryLimitExceeded`, `WorkBudgetExceeded`) are marked uncatchable so `try` cannot swallow resource termination.
- **No Dynamic Loading:** Strictly synthetic in-memory records—no filesystem/network/shell/secret access, no JS/TS, no unsafe Rust, and no new dependencies.

## Prototype Location

- `src/stdlib_registry_prototype.rs` — isolated, dependency-free, `#![forbid(unsafe_code)]` prototype.
- `tests/stdlib_registry_prototype.rs` — deterministic Cargo integration tests.