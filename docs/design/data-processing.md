# Candidate list data processing

**Status:** Map, filter and inclusive sublists were approved on 2026-12-29 in [the core decision](../decisions.md#core-grammar). The other data-processing forms below remain proposals unless separately recorded.

## Expressions

```text
set chosen to items 2 through 4 of scores
show first item of scores
show last item of scores
set location to position of 90 in scores
set matches to count 90 in scores
set copied to copy of scores
set backwards to reverse scores
set combined to combine scores with bonus_scores
set in_order to sorted scores
set no_duplicates to unique scores
show sum of scores
show minimum of scores
show maximum of scores
show average of scores
```

| Form | Result |
| --- | --- |
| `copy of list` | A separate bounded list with the same items |
| `first item of list` / `last item of list` | The first or last item; an empty list produces a clear runtime error |
| `map list using task` | The task result for each item, in original order; an empty input produces an empty list of the same kind |
| `filter list using task` | Items whose task result is yes, in original order; no matches produce an empty list |
| `reverse list` | Items in reverse insertion order |
| `combine left with right` | Both lists; both kinds must match |
| `sorted list` | Text or numbers in ascending order |
| `unique list` | First occurrence order; later duplicates removed |
| `items A through B of list` | One-based inclusive slice |
| `position of value in list` | One-based first position, or `0` when absent |
| `count value in list` | Number of exact matches |
| `sum of list` | Checked numeric sum |
| `minimum of list` | Smallest numeric item |
| `maximum of list` | Largest numeric item |
| `average of list` | Checked division of the sum by item count |
Text sorting is exact Unicode scalar lexicographic order. Numeric sorting uses
the exact decimal value. Duplicate removal retains the first item. Derived
lists keep insertion order unless the operation explicitly sorts or reverses.
Filtering a list whose items all fail the check produces an empty list. Its
length is zero, it displays as an empty line, and numeric summaries on it
report the usual empty-list diagnostic, except `sum`, which returns zero.
Searching an empty list returns position `0` and count `0`; membership is no.
Joining an empty list produces empty text. Reading its first or last item
fails with a clear runtime message.
Empty derived lists retain their element kind, so they can be copied, combined,
mapped, sorted where the kind permits, passed to typed tasks, and returned from
tasks without losing type information. Clearing a list empties its items but
does not change the list's declared kind.

Each operation receives a snapshot of its source list. It charges the existing
shared list and step budgets and creates a separate list without sharing an
alias. A source list near a host cap can reject a derived copy instead of
growing past it. Out-of-range slices and incompatible kinds are plain-English
check-time or run-time errors. Numeric summaries on text or boolean lists fail
at check time; an empty list is not currently constructible directly by source
syntax. A filter can produce one when no items match.

For this candidate, a search result of `0` means no matching item. It is not a
one-based item position and cannot select an item. The later optional-value
proposal would give this result a distinct missing state.

## Collection task inputs

```text
set result to average_scores using scores

task average_scores using values as list of number
    give back average of values
end task
```

Collection parameters are checked and copied into the private task frame.
Changing or mutating the parameter does not change the caller's list. Recursion
and cyclic task calls remain rejected. Acyclic tasks can call other tasks as
described in [control composition](control-composition.md). Task collection
return values are the only collection values returned; scalar task behavior is
unchanged.

## Optional values candidate

The proposed absence form is `nothing`. It would be a distinct kind, not `0`,
empty text or `no`. A search could return a number only in a present case:

```text
set location to position of 30 in prices
if location is nothing
    show "No matching price"
otherwise
    show "Position:" with location
end if
```

The safe default form could be `location otherwise 0`. These forms remain
proposals until Sajid approves the spelling and runtime representation.

## Records and modules: later proposals

Fixed records should gain declared schemas, strict field type checks, separate
copies and equality only after maintainer approval. Lists of records need a
dedicated kind and bounded nested accounting. Modules should start with
explicit in-memory sources or same-project text supplied by the host. Public
tasks and private declarations need distinct syntax. Imports must reject
duplicates and cycles; no filesystem lookup, package fetching or network import
is in scope.
