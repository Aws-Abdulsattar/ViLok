# Pure Wildcard Pattern Matching (Proposal)

> **Status:** Proposal-only design document and synthetic in-memory prototype. No regex engine, backtracking, file globbing, remote inputs, public grammar changes, approved guide edits, or interpreter modifications are included.

## Candidate Syntax (Discussion Only)

    if name matches pattern "A*"
        show name
    end if

This syntax does **not** run today and remains subject to maintainer review.

## Grammar, Unicode Scalar Semantics & Escape Rule

1. **Wildcards:** `*` matches zero or more Unicode scalar values (`char`); `?` matches any single Unicode scalar value.
2. **Unicode Scalar Semantics:** Matching operates strictly over `char` values, never raw UTF-8 bytes or locale-dependent rules.
3. **Explicit Escape Rule:** `\*`, `\?`, and `\\` match literal `*`, `?`, and `\`. A trailing lone `\` or unknown escape sequence (e.g. `\a`) fails before matching with a readable English diagnostic.

## Bounded Work, Bounded Memory & Deterministic Algorithm

- Uses a deterministic non-backtracking two-pointer algorithm over pre-parsed pattern tokens (O(1) extra space during matching, no exponential backtracking).
- Enforces host-selected `MatchLimits { max_pattern_chars, max_text_chars, max_steps }` before/during matching. Resource-limit failures are marked uncatchable so `try` cannot swallow them.

## Prototype Location

- `src/pattern_match_prototype.rs` — isolated, dependency-free, `#![forbid(unsafe_code)]` prototype.
- `tests/pattern_match_prototype.rs` — deterministic Cargo integration tests.
