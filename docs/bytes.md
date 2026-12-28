# Immutable UTF-8 Byte Sequences (Proposal)

> **Status:** Proposal-only language expansion. The public interpreter and approved guide are **not** modified by this prototype.

## Candidate Syntax (Illustrative Only)

```text
set encoded to utf8 bytes of "hello"
show byte length of encoded
set decoded to text from utf8 encoded
```

This introduces an explicit, immutable in-memory byte-sequence value distinct from ordinary text and existing lists, without altering approved text semantics or list behavior.

## Rules & Semantics

1. **Element Range & Exact Decimals:** Exact whole numbers in `0.�=255` (`u8`). The prototype uses exact decimal values (`unscaled: i128`, `scale: u32`) rather than `f64`.
   - Whole-valued decimals (such as `65.0` or `255.00`) are accepted as the exact integer byte if they lie in `0..=255`.
   - Fractional decimals (e.g. `1.5`, `65.5`) or values outside `0..=255` (e.g. `-1`, `256`) fail with a readable English diagnostic.
2. **Byte Length vs. Unicode Character Count:**
   - `byte length of <bytes>` returns the exact number of UTF-8 octets.
   - This is distinct from `length of <text>`, which counts Unicode scalar values (`char`s).
   - Example: `"hello"` has 5 bytes and 5 characters; Bengali `"বাংলা"` has 15 UTF-8 bytes and 5 characters.
3. **Deterministic 1-Based Indexing:** Read-only lookup at 1-based index (consistent with ViLok's existing list indexing). Index `0` or `index > byte length` fails cleanly without partial state changes.
4. **Strict UTF-8 Conversion:**
   - `utf8 bytes of <text>` encodes valid ViLok text into its exact immutable UTF-8 byte sequence.
   - `text from utf8 <bytes>` validates the entire sequence as strict UTF-8 and returns a text value. Invalid sequences (expected lone continuation bytes, truncated multibyte sequences, overlong encodings, surrogates) fail explicitly with a readable error -- no lossy replacement characters or silent skipping.
   - Empty data: `""` encodes to 0 bytes, and decoding 0 bytes returns `""`.
5. **Pre-Allocation Limits & Immutability:**
   - Host-selected `max_bytes` is checked **before** allocating or copying the byte buffer or decoded string.
   - Sequences are immutable: there are no mutable aliases.
   - No filesystem I/O, networking, arbitrary binary execution, or cryptographic functions.

## Prototype Location

- `src/bytes_prototype.rs` -- isolated, dependency-free, `#![forbid(unsafe_code)]` prototype.
- `tests/bytes_prototype.rs` -- deterministic integration tests wired into Cargo.

## Compatibility

- Does not modify the public interpreter, parser, evaluator, text semantics, or existing lists.
- Zero new dependencies, no JS/TS, no `unsafe` Rust, and no host I/O.
