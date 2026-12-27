# Bounded CSV Text Conversion — Design Proposal & Isolated Prototype

> **Status:** Design proposal and isolated safe-Rust prototype only. Does not activate new public syntax or update the approved guide; adds no JS/TS, no `unsafe` Rust, no external dependencies, no filesystem/network/shell access, and no spreadsheet integrations.

## 1. Proposed English-Like Syntax (Review Only)
In-memory conversion between CSV text and schema-checked table rows:

    set expenses to table from csv text using expense_schema
    set exported to csv text of expenses
    show exported

Coordinated with typed tables (`#103`) and bounded JSON conversion (`#94` / `#110`) without assuming those types exist yet.

## 2. Strict CSV Rules & Exact Conversion
- **Header required:** The first row must match the declared schema column names in exact order; mismatches report a readable English diagnostic with row/column positions.
- **Delimiter & quoting:** Fixed comma (`,`) delimiter only. Fields containing commas, double quotes (`"`), or line breaks are wrapped in double quotes with internal quotes doubled (`""`).
- **Line endings & Unicode:** Accepts both CRLF (`\r\n`) and LF (`\n`) on input; normalizes deterministically to LF (`\n`) on output. Preserves valid UTF-8 Unicode text verbatim.
- **Exact decimals & no type inference:** Cells are converted strictly according to declared schema column kinds (`text`, exact `decimal`/`number`, `flag`). Empty cells are allowed only for `text` columns and rejected for `decimal` and `flag` columns (never guessed).
- **Safe plain text:** Values starting with formula-like characters (`=`, `+`, `-`, `@`) are treated strictly as plain text and are never evaluated.

## 3. Bounds, Atomicity & Diagnostics
- Limits checked before allocation: `MAX_CSV_BYTES = 65_536`, `MAX_CSV_ROWS = 512`, `MAX_CSV_COLUMNS = 32`, `MAX_CELL_LEN = 1_024`.
- Resource-limit errors are never caught with `try`.
- Readable English diagnostics include exact 1-based row and column positions for malformed quotes, wrong row lengths, header mismatches, and type mismatches.
- Atomic failed conversions: any error leaves existing variables unchanged.

## 4. Scope & Verification
- Standalone codec in `src/csv_prototype.rs` wired into `cargo test --locked` via `tests/csv_prototype.rs`, separate from the parser and using synthetic fixtures only.
- Covers round-tripping commas/quotes/embedded newlines/Unicode, header mismatches, empty cells, malformed quotes, wrong row lengths, exact decimal round-tripping, pre-allocation limits, deterministic serialization, and safe plain-text handling.
