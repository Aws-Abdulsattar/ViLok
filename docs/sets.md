# Bounded Sets — Design Proposal & Isolated Prototype

> **Status:** Approved December 29, 2026. The source adapter uses the original contributor model; adds no JS/TS, no `unsafe` Rust, no external dependencies, and no filesystem/network/shell access.

## 1. Approved source syntax
Distinct from existing lists (lists continue to preserve duplicates and insertion order and are never silently deduplicated):

    set visited to an empty set of text
    add "Dhaka" to visited
    add "Dhaka" to visited
    show size of visited

Expected output: `1`

Use `remove "Dhaka" from visited`, `show visited` for deterministic insertion-order display, and existing membership wording (e.g. `"Dhaka" is in visited`). Set-to-list conversion and set algebra (union, intersection, difference) are documented strictly as explicit follow-ons, out of scope here.

## 2. Scalar Kinds, Identity & Deterministic Order
- **Homogeneous scalar kinds:** `text`, exact `number` (stored in canonical decimal form so `1.5` and `1.50` compare equal), or `boolean`. No mixed-kind sets, nested collections, or mutable aliases.
- **Exact equality & Unicode:** Text elements are compared as exact UTF-8 code-point sequences (case-sensitive, no implicit normalization or trimming). Numbers compare by canonical exact decimal representation (rejecting malformed or oversized values).
- **Display order:** Deterministic insertion order preserved on first insert; re-inserting an existing element is a no-op and does not reorder.

## 3. Insertion, Removal, Bounds & Atomicity
- **Insert (`add`):** Rejects mismatched element kinds, malformed/oversized numbers, and oversized text with readable English diagnostics. Re-inserting an existing value succeeds as a no-op (`Ok(false)`, size unchanged).
- **Remove (`remove`):** Defaults to a checked no-op returning `Ok(false)` when a value is missing (kind mismatches and malformed numbers still return a readable error).
- **Atomic updates:** Failed operations (kind mismatch, malformed/oversized values, zero/full item budget) leave the set completely unchanged.
- **Bounds:** Host-selected limits (`MAX_SET_ITEMS = 512`, `MAX_TEXT_LEN = 1_024`, `MAX_NUMBER_LEN = 64`) are checked before insertion. Resource-limit termination is never caught with `try`.
- **No mutable aliases:** The source language does not copy or pass whole sets; read size, membership or show directly.

## 4. Scope & Verification
- Isolated in `src/set_prototype.rs` and wired into `cargo test --locked` via `tests/set_prototype.rs` with `#![forbid(unsafe_code)]`, and reused by the source interpreter.
- Covers duplicate insertion (`visited` / `"Dhaka"`), missing deletion, Unicode exact equality (`नमस्ते`), exact decimal equality (`1.5` vs `1.50`), malformed/oversized rejection, text-length cap, mixed-kind rejection, zero and full budgets, deterministic insertion ordering, list duplicates/order unaffected, and atomic failed updates.

Source builds enable `candidate-sets` by default; explicit `--no-default-features` disables it. The interpreter uses exact Number canonical rendering, charges every comparison and claims one live collection element and text bytes per retained entry. Deletion releases the claim; duplicate addition and missing deletion are no-ops. Oversized text cannot be searched or stored. No whole-set alias/equality or set algebra.
