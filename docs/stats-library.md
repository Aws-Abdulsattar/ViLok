# Numeric statistics: candidate source integration

The [example](../examples/response-times.vilok) uses the real interpreter. These three forms are **candidates, not approved wording**. They take an existing bounded numeric list and neither allocate a new list nor reorder the original.

| Expression | Result for `list of 8, 14, 3, 5` | Rule |
| --- | --- | --- |
| `median of timings` | 6.5 | Middle item of an odd-length list; for even length, average the middle two, rounding once to the existing division precision (ties away from zero). |
| `percentile 90 of timings` | 14 | Nearest rank, counting from 1: ceiling of percentage times length divided by 100. Zero selects the minimum; 100 selects the maximum. A percentage may be a literal or a numeric name. |
| `spread of timings` | 11 | Exact maximum minus minimum. It is not a range or iterator. |

The checker rejects nonnumeric lists and nonnumeric percentile arguments before any line runs. At runtime an empty list, a fractional/out-of-range percentile or an unrepresentable numeric result is a data error that `try` can catch. The list run's exhausted iteration budget stops the script; `try` cannot swallow it.

Rank selection scans within progressively narrower exact decimal bounds. Every element visit is charged, including when two ranks are needed. It uses constant auxiliary space with at most 125 narrowing scans per rank under the current fixed decimal domain. Identical values, negatives and long fractional inputs compare as numbers, not display strings. No binary floats or sorting of caller-owned data are involved.

## Separate Rust prototype

[src/stats_prototype.rs](../src/stats_prototype.rs) and its [test harness](../tests/stats_prototype.rs) also explore returning every tied mode in ascending order. That list-producing operation has **no source form** in this slice. The prototype's locally defined decimal and limits are not how the source interpreter represents or charges values. See the [core ratification table](design/core-candidates.md) for the remaining integration sequence.
