# Proposal: fixed tuples for task results

**Status:** isolated prototype for [#122](https://github.com/sazid63/ViLok/issues/122), not ViLok syntax you can run today. No new commands or reserved words have been added to the interpreter.

A measurement and its unit belong together. A tuple keeps them in a fixed order without inventing field names. Use a record when the names matter, or a list when you need to add/remove many values of the same kind.

## Proposed source

```vilok
task weigh using amount as number
    give back tuple of amount, "kg"
end task

set result to weigh using 12.50
set weight to 0
set unit to ""
set weight, unit from result
show position 2 of result
```

The last line would show `kg`. Unpacking changes `weight` to the exact number `12.5` and `unit` to the text `kg`. It does not change `result`. A normal task with `give back amount` would still return one number, not a one-field collection.

One spelling per operation (names, literals and tasks otherwise retain their existing syntax):

```text
tuple-expression = "tuple of " scalar-atom ", " scalar-atom { ", " scalar-atom }
position-read    = "position " positive-whole-literal " of " tuple-name
unpack-statement = "set " target-name ", " target-name { ", " target-name } " from " tuple-name
scalar-atom      = scalar-literal | scalar-name
```

Use a tuple expression as the right-hand side of a set or after `give back`. The construction grammar treats commas *inside* a quoted scalar as text, not separators. A pair uses the same wording as every other tuple; there is no `pair of` synonym. A position is one-based; an out-of-range or nonintegral position never wraps or rounds. The prototype can check a dynamic numeric position defensively, but the proposed syntax takes a literal so the checker knows the result kind.

## Semantics and boundaries

- Scalar positions may contain text, exact ViLok numbers or booleans. There are no nested collections, empty tuples, singleton tuples, appends or writes to an individual field.
- The tuple's type is its ordered sequence of scalar kinds. A future checker would infer the shape of the first reachable return in a task and require each other return to match. Single and tuple returns never convert implicitly. The prototype compares expected and actual shapes; it does not walk source or infer reachability.
- Destructuring is assignment, not declaration: every target must already be a distinct writable scalar of the correct kind. Unknown names, constants, repeated targets, wrong kinds and wrong target counts leave the whole frame unchanged. The prototype operates on resolved frame indices; a missing name is an unresolved index, and two names resolving to one slot are a duplicate. The normal parser/checker would first validate identifiers and resolve names.
- Equality compares kinds, values, arity and order. Numbers use existing exact base-ten equality, so `1.00` and `1` are equal; text `"1"` and number `1` are not. Diagnostic display uses parentheses, comma-space separators and quoted, escaped text. It is not a serialization format.
- Prototype ceilings are eight fields and 1,024 UTF-8 text bytes summed across all fields. A host may choose lower limits. Arity and text budgets are checked before copying the bounded field descriptors; text is immutably borrowed. Access does not copy text. Unpack validates everything before writing, uses fixed scratch space, and requires no allocation. Hosts integrating this later must also charge their normal step, frame-memory and output budgets and preserve text lifetimes.
- No public grammar, interpreter, exporter, checker, permission or resource policy changes are included. Source wording, thresholds, type inference and error classification are design decisions for the maintainer, not approved language behavior.

The Rust example and boundary cases run with `cargo test --locked --test tuple_prototype`. In particular, the return-and-unpack test exercises the mixed types and reordered caller slots; the failure tests check the original values after rejection.
