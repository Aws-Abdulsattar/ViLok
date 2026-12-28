# Unified Resource-Accounting Contract (Proposal)

> **Status:** Proposal-only architecture and synthetic in-memory prototype. The public interpreter and approved guide are **not** modified.

## Scope

One unified accounting contract for managed ViLok tasks and derived collections that tracks:

- **Live bytes:** currently retained bytes across active task frames and derived collections (accurately released on clear/drop, delta-accounted on replacement).
- **Allocations:** count of allocation/entry events checked before allocation occurs.
- **Cumulative operation work:** monotonic step/work units charged across nested task calls and derived collection operations (never released on pop/drop).

## Rules & Invariants

1. **Explicit Host-Selected Limits:** Requires `ResourceLimits { max_live_bytes, max_allocations, max_work }` provided by the host.
2. **Pre-Allocation Checked Arithmetic:** All updates use `checked_add` / `checked_sub` and validate against limits before committing any allocation or state mutation.
3. **Atomic Failed Updates:** If an update or nested operation exceeds any limit, live bytes, allocations, and collection state remain unchanged.
4. **Release & Reuse:** Clearing or popping a frame/collection releases its live bytes and allocation share so capacity can be reused. Replacing an entry charges only the delta.
5. **Uncatchable Resource Termination:** Budget exhaustion or arithmetic overflow returns `ResourceError` with `is.uncatchable() == true` so `try` blocks cannot catch or swallow resource termination.
6. **Cross-Platform Determinism:** Synthetic counters use fixed-idth `u64` arithmetic with zero host I/O, zero unsafe code, and zero new dependencies.

## Prototype Location

- `src/resource_accounting_prototype.rs` -- isolated, dependency-free, `#![forbid(unsafe_code)]` prototype.
- `tests/resource_accounting_prototype.rs` -- deterministic Cargo integration tests.
