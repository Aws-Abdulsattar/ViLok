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

`parse_table` validates the CSV and complete schema before returning a typed
table. `format_table` serializes rows from that same bounded table model. Both
use byte, row, column, per-cell, and total-work limits; an over-limit result
returns an error without truncating data. Empty tables serialize as a header
row and parse back with their schema intact.

Integration tests use only in-memory expense data, including quoted text,
Unicode and exact decimal values. CSV parsing and serialization remain a
proposal, not a file permission or source-language feature.
