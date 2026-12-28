# ViLok feature inventory

This inventory is checked against the shared Rust interpreter on 2026-12-26.
It distinguishes approved behavior, implemented proposals, and work that is
not implemented. Approval lives only in [decisions.md](decisions.md).

## Approved and implemented

| Area | Implemented syntax |
| --- | --- |
| Values | `set`, exact numbers, text, decimal arithmetic, `with` |
| Input and output | `ask for text`, `ask for a number`, `show`, `note` |
| Conditions | `if`, `otherwise`, `is`, `is not`, ordering words, `and`, `or` |
| Repetition | `repeat N times`, nested blocks, step and output budgets |
| Lists | literals, length, one-based item access, add, remove, replace |
| Text | length, case, contains, starts, ends, trim, replace, split, join, letters |
| Failures | `try ... otherwise ... end try` |
| Arithmetic | exact decimal `+`, `-`, `*`, `/`, `round` |

## Implemented but not approved

| Area | Syntax or behavior |
| --- | --- |
| Records | record blocks, field reads and updates |
| Yes/no values | `yes`, `no`, boolean expressions and container values |
| Explicit types | `set name as text/number/boolean to value` |
| Numeric helpers | remainder, absolute value, smaller/larger, numeric and text conversion |
| Range and membership | `repeat each`, `break`, `continue`, `value is in collection` |
| Repeat while | `repeat while <condition>` |
| Constants and tasks | `keep`, task inputs and returns, private task frames |
| List processing | copy, reverse, combine, sort, unique, position, count, sublists, summaries |
| List insert and clear | `insert value at position N of list`, `clear list`, natural `list contains value` |
| First and last text letters | `first letter of text`, `last letter of text` |
| Caught error text | `error message` inside candidate `try` / `otherwise` |
| User-defined failures | `fail with text`, catchable by `try` |
| Numeric helpers | `to the power of`, `square root of`, `percent of`, `round ... up/down` |
| Text helpers | repeated text, remove text, text before/after separators |
| Text search | `position of text in text`, `count text in text` (Unicode character positions; non-overlapping counts) |
| Record equality | structural `is` / `is not` comparison for fixed records |
| List map/filter | `map list using task`, `filter list using boolean_task` (empty results retain element kind) |
| Numeric statistics | Candidate median, nearest-rank percentile, spread and all tied modes on typed numeric lists ([semantics](stats-library.md)) |
| List endpoints | `first item of list`, `last item of list` |
| Record copy/fields/clear | `copy of record`, `fields of record`, `clear record` |
| Boolean/text conversion | `text from yes/no value`; candidate `boolean from text` accepts exactly lowercase `yes` or `no` |
| Text padding | `padded left/right text to width` |
| Diagnostics JSON | `vilok diagnostics file.vilok` |
| Condition candidates | `otherwise if`, `repeat until`, `is between`, `is empty` |
| Count candidates | `count from ... to ... as place`, stop and skip aliases |
| Type inspection | `type of value`; static checks `is a number`, `is text`, `is a boolean/list/record` |

The forms in this table run in the shared interpreter, but they must remain
proposal-only until [decisions.md](decisions.md) records explicit approval.

## Not implemented or disabled

| Area | Status |
| --- | --- |
| File commands | Disabled; permission design and isolated proof only |
| Networking | Disabled |
| Shell execution | Disabled |
| Secret access | Disabled |
| Windows and buttons | Design only |
| Modules | Proposal only |
| Recursion | Rejected |
| Cyclic task calls | Rejected |
| Arbitrary host extensions | Disabled |
