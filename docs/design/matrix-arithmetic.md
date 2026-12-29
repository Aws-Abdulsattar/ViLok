# Matrix arithmetic

Approved December 29, 2026. Matrix arithmetic uses the existing fixed numeric matrix and exact Number values, never a second representation.

```vilok
set rotated to transpose of grid
set totals to left matrix added to right matrix
set scaled to grid matrix scaled by 2
set product to left matrix multiplied by right matrix
```

Each result is a fresh named numeric matrix, independent of its operands. The scale factor is an ordinary Number literal or a previously defined numeric name. Transpose reverses the dimensions; addition requires equal dimensions; multiplication requires the left column count to equal the right row count and returns left rows by right columns. Products and sums are computed with existing exact checked Decimal arithmetic, in increasing inner-coordinate order. Any intermediate Number overflow fails rather than silently rounding, widening or skipping.

Matrix shape mismatch and numeric overflow are ordinary recoverable data failures. Per-axis and 10,000-entry limits, cumulative work and shared live storage exhaustion are host-limit failures and cannot be caught by `try`. For each output cell, the interpreter charges the same shared ledger for one output and each exact arithmetic operation (one for addition/scaling and two per inner-coordinate term for matrix multiplication). All work is charged before evaluating the result; any partially constructed result is discarded and live reservations released on failure. Operands remain unchanged.

The existing fixed-collections feature enables this syntax in normal builds; explicit `--no-default-features` disables it. No I/O, new dependencies, implicit conversion, whole-matrix display, or mutable alias is introduced.

Run the [complete example](matrix-arithmetic.vilok) with `cargo run --locked -- run docs/design/matrix-arithmetic.vilok`. Expected output (one per line): 7.5, 1, 3, 2, -2, 3.75, -6, 1.25.
