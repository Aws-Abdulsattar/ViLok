# Typed dictionary source design (#93)

Status: **approved December 29, 2026**, by Sajid. Normal builds enable these forms in the shared native and WebAssembly interpreter. The existing feature name `candidate-dictionaries` remains available for explicit compatibility builds; `--no-default-features` opts out. Scripts cannot enable features.

## Approved words

```vilok
set prices to an empty dictionary of number
set key "Coffee" of prices to 250
set key "Tea" of prices to 120
set key "Coffee" of prices to 275
set coffee to value of key "Coffee" in prices
show coffee
set names to keys of prices
for each menu_item in names
    show menu_item
end for
remove key "Tea" from prices
set count to number of keys in prices
show count
```

Expected output:

```text
275
Coffee
Tea
1
```

A dictionary has text keys and one declared scalar value kind: text, ordinary exact number, or yes/no (boolean). Key expressions in this first slice are a quoted literal or a text variable. Values in an update are checked ordinary scalar expressions. Keys compare by exact UTF-8 contents; case and Unicode normalization are not implicitly transformed. Empty keys are allowed. Setting an existing key replaces its value without moving it; deleting and later reinserting a key moves it to the end. Key snapshots are ordinary independent text lists in insertion order. Reading or deleting a missing key is a data failure, recoverable with the existing `try` form; failed reading leaves an existing destination untouched. Count is an ordinary Number. Whole dictionary display, equality, aliasing, cloning, nested values, BigDecimal fields and task dictionary parameters are excluded. Compare selected scalar values instead.

## Resource accounting

Storage is a checked, insertion-ordered vector of immutable text references and scalar values. Both key and text value bytes count against the 256 KiB per-collection text budget, and all entries count against the 10,000 per-collection element budget; shared run limits also apply, including ordinary lists and other collections. Every retained entry carries a live reservation. An update preflights the exact byte delta before changing the value. Removal and drop release reservations. Key scans count worst-case compared bytes and element visits, and removal charges shifting work; a key-list snapshot claims its own list storage and is not an alias. Failed limits and allocation failures terminate, rather than taking a `try` recovery branch. No external capabilities or dependencies are added.

## Try

```sh
cargo run --locked -- check docs/design/dictionary-preview.vilok
cargo run --locked -- run docs/design/dictionary-preview.vilok
cargo test --locked --no-default-features --features candidate-dictionaries --test dictionary_source
cargo test --locked --all-features
```

The source checker and runtime are shared with the playground. The ordinary playground includes the ledger example. Tables and additional dictionary operations remain separate.
