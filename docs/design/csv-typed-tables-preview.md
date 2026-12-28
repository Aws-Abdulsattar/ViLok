# CSV conversion for typed tables preview

This is a candidate-only, in-memory Rust API. Callers provide CSV text and a
typed column schema; the code does not read or write files and does not add
ViLok commands.

The first row is a required header. Header names and order must exactly match
the supplied schema. Every data row must have the same number of fields and
each field must match its column type. Text values may be empty; empty numbers
and flags are errors. Numbers retain their exact decimal spelling and are
never parsed through floating point.

Quoted commas, doubled quotes, embedded LF/CRLF, CRLF row endings, and Unicode
are supported. Embedded CRLF inside a quoted value is normalized to LF;
serialization uses LF row endings. Fields are quoted only when required, with
quotes doubled. Values, including text that resembles spreadsheet formulas,
are preserved as text rather than altered.

`parse_table` checks the table schema limits before copying column names,
decodes the CSV and converts complete rows with one shared work counter, then
validates and appends the rows as one atomic batch. `format_table` validates
row, column, cell and total-byte limits before copying any table values, and
charges the copies and serialization to the same work budget. Both use
byte, row, column, per-cell, and total-work limits; an over-limit result
returns an error without truncating data or partially changing a table. Empty
tables serialize as a header row and parse back with their schema intact.

Dedicated integration tests compile the bridge in Cargo's normal test suite
and use only in-memory expense data, including quoted text, Unicode and exact
decimal values. They exercise schema/type errors, row/column/cell/byte/work
limits, and the pre-copy serialization checks. CSV parsing and serialization
remain a proposal, not a file permission or source-language feature.
