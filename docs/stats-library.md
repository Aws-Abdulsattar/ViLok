# Numeric statistics

The [example](../examples/response-times.vilok) uses the real interpreter. These four forms are approved on 2026-12-29 in [the core decision](decisions.md#core-grammar). They take an existing bounded numeric list and never reorder the original. The three scalar forms need no extra list; modes returns a new list.

| Expression | Result for `list of 8, 14, 3, 5` | Rule |
| --- | --- | --- |
| `median of timings` | 6.5 | Middle item of an odd-length list; for even length, average the middle two, rounding once to the existing division precision (ties away from zero). |
| `percentile 90 of timings` | 14 | Nearest rank, counting from 1: ceiling of percentage times length divided by 100. Zero selects the minimum; 100 selects the maximum. A percentage may be a literal or a numeric name. |
| `modes of timings` | `3, 5, 8, 14` | Returns every value tied for highest frequency in ascending numeric order. No artificial tie-break; an all-unique list returns all its values. |
| `spread of timings` | 11 | Exact maximum minus minimum. It is not a range or iterator. |

The checker rejects nonnumeric lists and nonnumeric percentile arguments before any line runs. At runtime an empty list, a fractional/out-of-range percentile or an unrepresentable numeric result is a data error that `try` can catch. The list run's exhausted iteration budget stops the script; `try` cannot swallow it.

Rank selection scans within progressively narrower exact decimal bounds. Every element visit is charged, including when two ranks are needed. It uses constant auxiliary space with at most 125 narrowing scans per rank under the current fixed decimal domain. Identical values, negatives and long fractional inputs compare as numbers, not display strings. No binary floats or sorting of caller-owned data are involved.

## Separate Rust prototype

The separate [Rust prototype](../src/stats_prototype.rs) and [harness](../tests/stats_prototype.rs) use their own decimal and limits. Source statistics instead use the interpreter's Decimal and the same run ledger as source lists. Modes copy the numeric input into a bounded scratch list, heap-sort it with metered comparisons, and visit runs of equal numbers twice to size the result logically before returning all ties in ascending order. Scratch and result both occupy live slots; failure releases both and cannot leave a partial result visible. Worst-case work is O(n log n), storage O(n). See the [core decision table](design/core-candidates.md).
