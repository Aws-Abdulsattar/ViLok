# Fixed typed tables preview

This is an isolated Rust prototype for review, not approved ViLok syntax. It
does not change the parser, runner, guide, or host permissions.

The prototype uses a fixed schema of uniquely named `text`, `number`, or
`flag` columns. Column names follow the existing lowercase `snake_case` rule.
An empty schema is rejected; a table with a schema and no rows is allowed.
Rows retain insertion order and positions start at 1. A row must contain one
value of the declared kind for every column. Text and exact-number spellings
are kept as supplied; numbers are checked for plain decimal spelling without
floating-point conversion or scientific notation.

`Table::empty` creates an empty table. `add_row` appends a complete row,
`cell` reads a cell by one-based row and column name, `update_cell` replaces a
cell, and `delete_row` removes and returns a row. Failed row insertion and cell
updates are atomic. Unknown columns, wrong row widths or kinds, malformed
numbers, duplicate schema names and invalid positions return an error.

The host supplies a `TableBudget` for maximum rows, columns, total stored
bytes, and bytes per cell. The table checks a proposed change before mutating
its data. Defaults are 512 rows, 32 columns, 64 KiB of stored text, and 1 KiB
per cell. Column names and cell contents count toward the stored-byte limit.
These prototype values and type choices are candidates for review, not a
language-wide resource policy.

The integration test exercises an expense ledger with ordered rows, typed
reads, an update, and deletion. It runs as part of Cargo's normal test suite.
