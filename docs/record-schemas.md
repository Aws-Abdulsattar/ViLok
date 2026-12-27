# Fixed Record Schemas — Design Proposal & Isolated Prototype

> **Status:** Design proposal and isolated safe-Rust prototype for **#83**. Does not enable new public syntax, adds no JS/TS, no `unsafe` Rust, no external dependencies, and no I/O capabilities.

## 1. Proposed English-Like Syntax (Review Only)
Flat, named schemas with deterministic declared field order and explicit scalar kinds (no inheritance, no dynamic typing):

    record schema Contact has
        name as text
        phone as text
        age as number
    end schema

## 2. Semantics & Bounds
- **Scalar kinds:** `text`, `number`, and `flag` (boolean).
- **Field bounds:** `MAX_SCHEMA_FIELDS = 16`, `MAX_FIELD_NAME_LEN = 32`, `MAX_TEXT_LEN = 256`.
- **Checked construction:** Rejects missing required fields, unknown/extra fields, duplicate field names (in either schema or input), and field type mismatches.
- **Deterministic order:** Constructed records store fields in the exact order declared by the schema.
- **Atomic checked updates:** Updating a field verifies existence, scalar kind, and text bounds first; invalid updates return a readable diagnostic and leave the previous record completely unchanged.

## 3. Worked Example — Contact Record
- **Schema:** `Contact` with fields `name: text`, `phone: text`, `age: number`.
- **Valid construction:** `{ name: "Asha", phone: "9876543210", age: 24 }` -> succeeds in declaration order `[name, phone, age]`.
- **Invalid construction (type mismatch):** `age: "twenty-four"` -> rejected with `type mismatch for field age: expected number, got text`.
- **Invalid update (atomic):** updating `age` to `"bad"` leaves `age` at `24`.

## 4. Compatibility Notes
- Existing experimental bounded records remain untouched until a future opt-in syntax decision.
- Designed to stay compatible with bounded dictionaries (**#93**), bounded JSON conversion (**#94** / **#110**), and typed in-memory tables (**#103**) without assuming those types already exist.
