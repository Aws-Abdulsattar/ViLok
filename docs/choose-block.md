# Multi-Branch `choose` Block for Choice Values (Proposal)

> **Status:** Proposal-only language expansion. The public interpreter and approved guide are **not** modified by this prototype.

## Candidate Syntax (Illustrative Only)

```text
choose status
    when paid
        show "Received"
    when unpaid
        show "Due"
end choose
```

This follows the fixed-choice proposal (#109) with one explicit, readable multi-branch block solely for validated choice values. It is not arbitrary pattern matching and does not replace `if`/`otherwise`.

## Rules & Semantics

1. **Reuses Validated Fixed-Choice Type:** Uses `ChoiceRegistry`, `ChoiceDef`, and `ChoiceValue` from `src/choice_prototype.rs`. Invalid choice declarations (empty names/labels, duplicate labels, reserved words, or exceeding limits) are rejected by `ChoiceRegistry::define`.
2. **Declared Cases Only:** Every `when <case>` must match a declared label on the target `ChoiceDef`. Unknown or mismatched identifiers fail at check time with a readable English diagnostic.
3. **No Duplicate Cases:** Repeating the same `when <case>` branch in one `choose` block is rejected at check time.
4. **Exhaustiveness & Optional `otherwise`:** Without an `otherwise` branch, every declared label must be covered. Missing cases fail check time listing the missing label(s). If all declared labels are already covered, an unreachable `otherwise` branch is rejected.
5. **Strict Runtime Validation:** At evaluation time, the runtime `ChoiceValue` must match the target choice type name **and** be one of its declared labels. Unknown runtime cases or values from a different choice type fail with an error **even when an `otherwise` branch is present**.
6. **Current Prototype Scope:** The isolated prototype models single-block validation and deterministic branch selection over `ChoiceValue` returning string outputs. Nested `choose` block execution, scoping, and block-depth enforcement are part of the proposed design and are **not** yet implemented in this prototype.

## Prototype Location

- `src/choose_block_prototype.rs` -- isolated, dependency-free, `#![forbid(unsafe_code)]` prototype reusing `src/choice_prototype.rs`.
- `tests/choose_block_prototype.rs` -- deterministic integration tests wired into Cargo.
