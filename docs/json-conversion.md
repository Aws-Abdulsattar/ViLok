# Bounded JSON Text Conversion — Design Proposal & Isolated Prototype

> **Status:** Design proposal and isolated Rust prototype only. No file/network I/O, no unapproved public grammar, and no new dependencies.

## 1. Supported JSON Subset & Type Mapping
| JSON Construct | ViLok Mapping | Notes |
| --- | --- | --- |
| Object ({...}) | Record (BTreeMap) | Unique UTF-8 keys; duplicate keys rejected |
| Array ([...]) | List | Bounded length; preserves element order |
| String ("...") | Text (UTF-8) | Supports standard escapes and Unicode |
| Number | Exact Decimal | Stored as exact decimal string; scientific notation rejected |
| Boolean (true/false) | Flag | Exact mapping |
| null | **Rejected (for now)** | Pending explicit optional/absence design (#82) |

## 2. Bounds & Stable Output Ordering
- **Max input size:** 65,536 bytes (MAX_JSON_BYTES)
- **Max nesting depth:** 16 levels (MAX_JSON_DEPTH)
- **Max collection length:** 1,000 items per list or keys per record (MAX_COLLECTION_LEN)
- **Stable output ordering:** Records emit keys in deterministic lexicographical UTF-8 order; lists preserve index order.

## 3. Unsupported & Ambiguous Input Reporting
- null returns a readable diagnostic noting coordination with #82.
- Duplicate object keys return a readable diagnostic with the key name.
- Trailing commas, unquoted keys, comments, and scientific notation (1e5) are rejected with reason/position.
- Inputs exceeding size, nesting, or length bounds fail immediately with the limit name.

## 4. Synthetic Round-Trip Examples
- **Exact decimal:** 12.340 round-trips cleanly as 12.340 without float drift.
- **Unicode text:** {"city":"München","greeting":"नमस्ते"} preserves UTF-8 and sorts keys.
- **Readable error:** {"a":1,"a":2} -> Duplicate key 'a' is not allowed.

## 5. Coordination
- **#82 (Optional Values):** null stays rejected until optional values are approved.
- **#83 (Fixed Record Schemas):** Uses dynamic ordered records without assuming fixed schemas exist.
