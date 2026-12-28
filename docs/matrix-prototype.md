# Rectangular Numeric Matrix - Design Proposal

> **Status:** Isolated Rust prototype for issue #100. It does not approve public syntax or change the current language guide. It adds no I/O, unsafe code, external dependency or numerical library.

A separate [default-off source preview](design/fixed-collections-preview.md) connects rectangular numeric cells to the normal checker and runner. The reference model below is still isolated; it is not a promise of approved syntax.

## Why a matrix is distinct

Ordinary ViLok lists are homogeneous one-dimensional collections and cannot contain lists. A matrix is a separate rectangular numeric collection: every value is an exact decimal, every row has the same column count, and allocation is bounded before values are copied.

## Candidate model

```text
set grid to matrix of 3 rows and 4 columns filled with 0
set cell 2, 3 of grid to 17
show cell 2, 3 of grid
show rows of grid
```

The isolated Rust prototype uses row-major storage. Row and column indexes are one-based. The first cell is `(1, 1)` and the last in a 3-by-4 matrix is `(3, 4)`.

## Semantics and bounds

- Rows and columns must both be greater than zero.
- The row and column limits are checked separately.
- `rows * columns` uses checked arithmetic and must not exceed the element limit.
- A rectangular input rejects empty dimensions and ragged rows before allocation.
- Allocation reserves the complete element vector before copying values.
- Index zero and indexes beyond either bound are rejected with readable English diagnostics.
- A cell write first checks its row, column and the new value, then changes one element. A failed write leaves the matrix unchanged.
- Reading a whole row returns a cloned vector, not a mutable alias into matrix storage.
- Display is deterministic: rows are shown in one-based row order, with exact decimal values.
- The matrix is not a fixed array: fixed arrays retain one declared scalar kind, while matrices deliberately require exact numeric elements and use two dimensions.

## Worked example

A 2-by-2 matrix initialized with `1.25` can update `(1, 2)` to `-17.500`. The stored value is canonical `-17.5`, while `(2, 2)` remains `1.25`. A read of row 1 produces `[1.25, -17.5]`; changing that returned row does not change the matrix.
