# Fixed-length typed arrays (original design, #101)

Use an array for twelve monthly totals, where an accidental thirteenth value would be a mistake. Use a list for a growing collection, such as an open shopping list. The Rust prototype in [fixed_array_prototype.rs](../../src/fixed_array_prototype.rs) is **not** part of ViLok's parser, runtime or public syntax.

The [approved source grammar](fixed-collections-preview.md) exercises the adopted spelling in the shared checker and CLI in ordinary builds. The original isolated Rust harness remains a reference; its implementation limits are not a second public specification.

## Approved source program

```vilok
set scores to array of 5 numbers filled with 0
replace item 3 of scores with 42
show item 3 of scores
show length of scores
```

Expected output:

```text
42
5
```

The [Rust test harness](../../tests/fixed_array_prototype.rs) exercises the equivalent operations now. Run `cargo test --locked --test fixed_array_prototype`.

## Shape and values

Evaluate the length once at construction time. It need not be a source literal, but must be a nonnegative whole number within the host's item limit. Positions start at 1; no negative-from-the-end indexing, text-to-number conversion, or fractional truncation. ViLok's existing exact decimal representation makes `2.00` and `2` the same number. Zero-length arrays are allowed, retain their declared type, and have no valid index. All slots start initialized. The fill must match the declared type even for zero slots.

This prototype supports exact numbers or UTF-8 text, not nested collections. Reads borrow text immutably. Writes make an owned copy; they cannot resize an array, alter another slot, or retain a mutable reference to caller storage. The length and kind do not change after construction.

## Bounds and failure

The host supplies one run ledger and a per-array length limit. Filling costs one operation, one unit per slot and one unit per UTF-8 byte copied across all slots. Preflight uses checked arithmetic before allocation; slot storage and text buffers use fallible reservation. The work allowance is cumulative, including across dropped arrays. These are logical units, not an allocator-byte or process-memory promise. Reading costs one unit; replacing costs one plus bytes copied. Length is constant-time metadata; a future evaluator must continue charging its normal instruction budget. Failed writes preserve the old contents but are not promised to refund work. No array operation performs I/O.

Invalid types or positions should give a plain-language diagnostic. Length-cap, work-cap and allocation failures are host stops, **not** program errors recoverable with `try`. The original reference model is separate; the approved evaluator adapter maps these failures to existing uncatchable host termination and shares the ledger across the run. The caller supplies the value; parsing or input validation remains outside the prototype.

## Lists and conversion

Existing lists retain their own syntax, mutations and budgets. No implicit conversions or shared backing storage are proposed. A future explicit list-to-array conversion would require the requested element type **and exact length** up front; reject a mismatched element, short list or long list without publishing a partial array. An explicit array-to-list conversion would copy in order and check the list's own budgets before publishing it; a zero-length array could only convert if the destination can represent a typed empty list. No padding, truncation or conversion is implemented here.
