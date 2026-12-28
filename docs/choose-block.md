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

This follows the fixed-choice proposal (#109) with one explicit, readable multi-branch block solely for choice values. It is not arbitrary pattern matching and does not replace if/otherwise.

## Rules & Semantics

1. **Declared Cases Only:** Every `when <case>` must match a declared identifier on the target choice type. Unknown or mismatched choice identifiers fail at check time with a readable English diagnostic.
2. **No Duplicate Cases:** Repeating the same `when <case>` branch in one `choose` block is rejected at check time.
3. **Exhaustiveness:** Without an `otherwise` branch, every declared case of the choice type must be covered. Missing cases fail check time listing the exact missing case name(s).
4. **Optional `otherwise` Branch:** Allowed as a single final fallback branch covering remaining declared cases. If all declared cases are already explicitly covered, an unreachable `otherwise` branch is rejected at check time.
5. **Deterministic Evaluation & Scoping:** The target expression is evaluated once before matching; exactly one matching branch executes. Nested `choose` blocks maintain independent branch scopes and count toward the block-depth limit.

## Prototype Location

- `src/choose_block_prototype.rs`` -- isolated, dependency-free, `#![forbid(unsafe_code)]` prototype.
- `tests/choose_block_prototype.rs`` -- deterministic integration tests wired into Cargo.
