# Derived Table Queries — Design Proposal & Isolated Prototype

> **Status:** Design proposal and isolated safe-Rust prototype only. Does not activate new public syntax or update the approved guide; adds no JS/TS, no `unsafe` Rust, no external dependencies, and no filesystem/network/shell access.

## 1. Proposed English-Like Syntax (Review Only)
Pure, non-mutating operations over typed in-memory tables (coordinated with typed table schema proposals and distinct from existing list sort/filter candidates):

    set large to rows of expenses where amount is more than 100
    set ordered to large sorted by amount
    set report to columns item, amount of ordered

Each operation (`where` filter, `sorted by`, and `columns` projection) returns a **new derived table** and leaves the source table completely unchanged.

## 2. Scoped Column Environment & Type Rules
- **Scoped column expressions:** `where` predicates resolve only the current table's declared column names and literal values—no hidden mutation, no outer-scope variable shadowing surprises, and no task execution inside `where`.
- **Strict scalar comparisons:**
  - `number` / exact decimal: numeric comparison with exact precision, including negative numbers (`-10.5 < 0 < 1.5 == 1.50`).
  - `text`: deterministic UTF-8 code-point order (exact, case-sensitive).
  - `flag`: equality/inequality only (`is` / `is not`). Ordering comparisons (`<`, `>`, `<=`, `>=`) on `flag` are rejected with a readable English diagnostic.
- **Missing columns & type mismatches:** Rejected with readable English diagnostics before allocating any derived rows.

## 3. Stable Sorting, Empty Results & Projection Order
- **Stable sorting & tie policy:** `sorted by` uses Rust's stable sort so rows with equal sort keys deterministically preserve their original relative row order.
- **No-match & empty results:** An empty input table or a `where` filter matching zero rows returns an empty derived table that still retains the full declared schema and column order.
- **Column projection:** `columns ... of ...` preserves the exact requested column order and rejects unknown or duplicate column names.

## 4. Bounds, Atomicity & Follow-Ons
- **Pre-allocation resource budgets:** Host-selected limits (`MAX_TABLE_ROWS`, `MAX_TABLE_COLUMNS`, `MAX_DERIVED_BYTES`) are checked with checked arithmetic **before** allocating derived row copies.
- **Never caught with `try`:** Resource-limit termination is never caught by `try`.
- **Atomic failed operations:** Any error leaves the original table and existing bindings untouched.
- **Follow-ons (out of scope here):** Typed table joins (#120) and multi-key sorting.

## 5. Verification
Isolated in `src/table_query_prototype.rs` and wired into Cargo via `tests/table_query_prototype.rs` with `#![forbid(unsafe_code)]`. Tests cover filter matches/non-matches (retaining schema), empty inputs, invalid/missing columns, type mismatches, stable sorting with duplicate keys and negative exact decimals, column projection validation and ordering, immutability of the source table, pre-allocation resource budgets, and the worked `expenses` example.
