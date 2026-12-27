# Optional Values Prototype & Design Proposal

> **Status:** Proposal & isolated Rust prototype only — no public ViLok grammar has been added pending maintainer approval.

## Goal
Let programs represent a missing value explicitly without confusing it with 0, empty text, or a failed operation (try / otherwise).

## Proposed English-Like Syntax (Not Yet Wired Into Parser)
- **Constructing values:** present value of x / missing
- **Safe branching:** if nickname is present as name ... otherwise ... end if
- **Fallback retrieval:** nickname or default "friend" (requires fallback type to match inner type)

## Semantics & Interactions
- **No implicit coercion:** missing is distinct from 0, empty text, and false.
- **Tasks:** Tasks can return an optional result without overloading errors.
- **Lists & Records:** May store optional elements/fields of a declared inner kind.
- **Nesting bound:** Capped at MAX_OPTIONAL_DEPTH = 4.

## Beginner-Friendly Use Cases
1. **Optional Profile Nickname:** Show a user's chosen nickname when present, or fall back to "friend" without treating empty text as missing.
2. **Score Lookup in a Quiz:** Return missing when a student has not attempted a question yet, keeping it distinct from a recorded score of 0.

## Known Limitations
- Public parser/grammar support is omitted until maintainer approval.
- Prototype is isolated in src/optional_prototype.rs with unit tests only; existing runtime behavior and examples are untouched.
- Coordinates with dictionary (#93) and JSON conversion (#94) proposals.
