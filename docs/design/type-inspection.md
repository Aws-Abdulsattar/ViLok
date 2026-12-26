# Type inspection and checks: candidate

**Status: implemented proposal, not maintainer-approved.** These forms run in
the shared Rust interpreter but are not stable language syntax. Approval and
compatibility decisions belong in `decisions.md`.

## Candidate syntax

```vilok
show type of age

if age is a number
    show "Age is numeric"
end if
```

`type of` accepts one already-known value or literal. It displays `number`,
`text`, `boolean`, `record`, `list of text`, `list of numbers`, or
`list of booleans`. The check forms are `is a number`, `is text`,
`is a boolean`, `is a list`, and `is a record`.

The checker currently fixes each name's kind before execution. As a result,
type inspection produces the declared/inferred kind and a type check is a
compile-time-known yes/no condition; these features do not discover a value
whose kind changes at runtime. A list check accepts any supported list element
kind.

An unknown name is reported by the usual unset-value diagnostic. `type of`
without a value and unsupported `is a ...` checks receive focused syntax
messages. The feature adds no conversions and does not change assignment
compatibility.

## Open questions

- Is showing type names useful when inference already fixes a name's kind?
- Should checks be retained if the language keeps static kinds, or removed as
  redundant?
- Should the displayed labels and candidate wording be approved?
- Should inspection later accept compound expressions, or remain limited to a
  single value?

## Validation scope

The candidate tests cover scalar, list, record and literal inspection,
positive and negative checks, conjunction, missing values, and unsupported
type wording. Native and WebAssembly execution use the same engine.
