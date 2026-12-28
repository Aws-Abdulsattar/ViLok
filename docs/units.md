# Dimensional Numbers (Proposal)

> **Status:** Proposal-only language expansion. The public interpreter and approved guide are **not** modified by this prototype.

## Candidate Syntax (Illustrative Only)

```text
set length to 250 centimetres
show length in metres
```

Ordinary dimensionless numbers remain unchanged and cannot be silently coerced into dimensional values.

## Reviewed Unit Set (Exact Decimal Factors)

- **Length:** `millimetres` (`0.001 m`), `centimetres` (`0.01 m`), `metres` (`1 m`), `kilometres` (`1000 m`).
- **Area:** `square centimetres` (`0.0001 m² ), `square metres` (`1 m²`), `square kilometres` (`1000000 m²`).
- **Mass:** `grams` (`0.001 kg`), `kilograms` (`1 kg`), `tonnes` (`1000 kg`).

## Arithmetic & Error Semantics

1. **Addition / Subtraction:** Allowed only between values of the same dimension (converted to a common base unit using exact decimal math). Cross-dimension addition (e.g. length + mass) fails cleanly.
2. **Scaling & Area:** Multiplying or dividing by a dimensionless exact scalar preserves the dimension. Multiplying two length values yields area. Other unsupported combinations fail.
3. **Exact Conversion & No Silent Rounding:** All conversions use exact decimal scaling with bounded precision. Results requiring silent rounding or exceeding magnitude/precision bounds fail atomically.
4. **Unknown Units:** Unknown or cross-dimension units are rejected with readable English diagnostics.

## Prototype Location

- `src/units_prototype.rs` -- isolated, dependency-free, `#![forbid(unsafe_code)]` prototype.
- `tests/units_prototype.rs` -- deterministic integration tests wired into Cargo.
