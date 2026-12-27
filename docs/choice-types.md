# Choice Types — Design Proposal & Isolated Prototype

> **Status:** Design proposal and isolated safe-Rust prototype. Does not activate new public syntax or update the approved guide; adds no JS/TS, no `unsafe` Rust, no external dependencies, and no I/O capabilities.

## 1. Proposed English-Like Syntax (Review Only)
Flat, explicit choice types with no pattern matching, no free-form enum integers, and no class inheritance:

    choice payment_status is unpaid, paid, overdue
    set status as payment_status to unpaid
    if status is unpaid
        show "Payment is due"
    end if

## 2. Declaration, Name Resolution & Bounds
- **Bounds:** `MAX_CHOICES = 32`, `MAX_CHOICE_LABELS = 16`, `MAX_LABEL_LEN = 32`.
- **Validation:** Rejects empty choices, duplicate labels within a choice, and collisions with reserved words or existing variables.
- **Qualification:** Qualified literals (`payment_status.unpaid`) always resolve unambiguously. Unqualified literals (`unpaid`) resolve when unambiguous in the expected choice type context.

## 3. Type Checking, Atomicity & Display
- **Strict type checking:** Assignments and comparisons reject mismatched choice types, unknown/misspelled labels, and plain `text` or `number` values with readable English diagnostics.
- **Atomic updates:** Any failed assignment leaves the previous choice value completely unchanged.
- **Deterministic display:** Displays the declared label name (`unpaid`, `paid`, `overdue`).

## 4. Compatibility Notes
- Designed to fit cleanly as a scalar kind in proposed fixed record schemas (`#83` / `#114`) and typed table columns (`#103`) without activating public syntax or assuming those types exist yet.
