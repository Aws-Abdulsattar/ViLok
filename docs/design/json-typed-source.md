# Typed JSON text conversion (#218)

This adapter extends the original isolated JSON prototype with checked parsing,
serialization and homogeneous typed source conversions. The library dispatcher
is responsible for exposing the following names; JSON does not enable any host
I/O or implicit dynamic types.

## Functions

All functions are unary; use the library call convention. The input to a parse
function is text and the result of a format function is text.

| Value | Parse | Format |
| --- | --- | --- |
| Text | `json.parse_text` | `json.format_text` |
| Number | `json.parse_number` | `json.format_number` |
| Boolean | `json.parse_boolean` | `json.format_boolean` |
| Typed list | `json.parse_number_list` | `json.format_number_list` |
| Typed dictionary | `json.parse_number_dictionary` | `json.format_number_dictionary` |
| Typed nested array | `json.parse_number_nested_2` | `json.format_number_nested_2` |

For lists, dictionaries and nested arrays, replace `number` with `text` or
`boolean` as needed. An explicit nested depth suffix from 2 through 16 gives
the checker the exact result shape, including an empty root or ragged groups.
Dictionary and nested conversions are available only when those engine
features are enabled. No dynamic mixed-kind arrays/objects, null, arbitrary
record schemas, implicit numeric coercion or host permissions are added.

## Exact behavior and limits

- JSON numbers require strict decimal JSON lexical rules; exponent notation
  is unsupported, and conversion uses the existing exact ordinary Number
  parser. The isolated parser preserves a decimal lexeme; typed conversion
  formats canonical Number text (e.g. 1.200 becomes 1.2).
- Standard JSON escapes, including valid UTF-16 surrogate pairs, decode
  correctly. Invalid escapes, lone surrogates, raw C0 controls, malformed
  numbers, duplicates (including escaped-equivalent keys), trailing commas,
  trailing content and null are data failures. Scalar text round-trips LF, CR and tab escapes, consistent with existing line-oriented text operations. Other control characters are rejected at the ViLok type boundary. Text within lists, dictionaries (including keys), and nested arrays rejects all controls in both directions, preserving the list/key-snapshot invariant.
- Objects decode into homogeneous dictionaries in lexicographic UTF-8 key
  order; output always sorts object keys without mutating an input dictionary.
  Lists and nested arrays preserve order. All returned collections are fresh
  values, with no mutable aliases.
- The original prototype's limits apply: 65,536 UTF-8 input/output bytes,
  16 array/object nesting levels, and 1,000 items per array or object.
  The trusted result text limit and shared run work/storage allowances also
  apply. A conversion may hit shared work earlier than a local size limit.
  Every parse charges bounded per-byte work plus key comparisons; typed
  storage claims use the existing collection budgets. Formatting preflights
  an intermediate tree, charges visits/copies/key sorting, and checks every
  escaped output append. Parsing and formatting scratch is limited to one
  bounded in-memory conversion and is discarded on any failure.
- Wrong type, malformed JSON, unsupported value and ordinary numeric range
  failures are recoverable data errors. Resource/byte/depth/work/allocation
  failures stop execution and cannot be caught by `try`.

Example using a supplied line of JSON (so quotes and escape spelling do not
rely on ViLok source-string escaping):

```vilok
ask for text as source
set amounts to library json.parse_number_list using source
show item 1 of amounts
set encoded to library json.format_number_list using amounts
show encoded
```

Input `[1.250,-2,3]` produces `1.25` and `[1.25,-2,3]`, with the usual
input prompt. Malformed JSON fails before a result is published.
