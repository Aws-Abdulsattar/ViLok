# Bounded Text Formatting with Named Values (Proposal)

> **Status:** Proposal-only language expansion for issue #128. The public interpreter and approved guide are **not** modified by this prototype.

## Candidate Syntax (Illustrative Only)

```text
set report to format "Total: {total}" with total as amount
```

Multiple bindings use comma-separated `name as value` pairs:

```text
set line to format "{item}: {total}" with item as name, total as amount
```

This extends approved text operations without replacing or altering `with`.

## Rules & Semantics

1. **Lowercase Identifiers:** Placeholder names and binding names follow ViLok's lowercase identifier rule: `[a-z][a-z0-9_]*`.
2. **Escaping:** Literal braces are escaped by doubling (`{{` -> `{` and `}}` -> `}`). Lone unmatched braces (`{`, `}`), empty placeholders (`{}`), or malformed identifiers (`{Total}`, `{123}`) are rejected with readable diagnostics.
3. **Strict Binding Policy:**
   - Every `{name}` in the template must have a matching binding.
   - Every supplied binding must be used in the template (no silently ignored extra names).
   - Duplicate binding names are rejected.
   - Repeated placeholders (e.g., `"{x} and {x}"`) are allowed and receive the same formatted value.
4. **No Template Re-Evaluation:** Inserted text values containing `{...}` are copied verbatim as UTF-8 and are never re-scanned or evaluated as ViLok source.
5. **Safe Scalar Formatting:**
   - `decimal` / `number`: formatted canonically from exact integer/scale parts without floating-poing conversion.
   - `text`: inserted verbatim (Unicode preserved).
   - `flag`: formatted as `yes` or `no`.
   - Non-scalars (lists, records, sets) are rejected.
6. **Pre-Allocation Output Budget & Atomicity:** The exact resulting UTF-8 byte length is computed with checked arithmetic **before** allocating the output `String`. If it exceeds `max_bytes`, formatting fails cleanly without partial output.

## Prototype Location

- `data/format_prototype.rs` / `src/format_prototype.rs` -- isolated, dependency-free, `#![forbid(unsafe_code)]` prototype.
- `tests/format_prototype.rs` -- deterministic integration tests.

## Compatibility

- Does not modify the public interpreter, parser, evaluator, or `with` semantics.
- Zero new dependencies, no JS/TS, no `unsafe` Rust, and no host I/O.
