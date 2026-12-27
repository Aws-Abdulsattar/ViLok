# BigDecimal: exact, host-bounded high precision

Status: isolated Rust prototype and proposed language syntax. Sajid approved pursuing a separate high-precision numeric type while preserving the existing fast Number. Exact public grammar is not activated by this change.

- Number retains the current checked, compact decimal representation, range, and arithmetic.
- BigDecimal uses exact base-ten coefficient digits and a scale with canonical equality, no dependencies, no binary floats, no I/O, and no unsafe code.
- The default prototype host allows 1,024 input/coefficient/fractional digits and 32 million conservative work units per operation. A host can configure a higher or lower budget without changing source code. Programs cannot override these host limits. Numeric scale and digit bounds are checked separately; arithmetic checks work before intermediate allocations. An excess returns an English error instead of silently truncating.
- Addition, subtraction, multiplication and comparison are exact. Division requires an explicit decimal-place count and rounds to nearest, ties away from zero. This is a proposal for BigDecimal, not a change to Number division.
- Canonical values remove redundant leading/trailing zeros and negative zero. Input follows the existing Number spelling (no leading plus, incomplete fraction, surrounding whitespace or exponents).
- Cross-type conversion, collection integration, checker/runtime integration, and accounting of total BigDecimal work across a single program run are future steps. The separate prototype cannot be invoked by a .vilok file yet.

Suggested beginner syntax, for approval:

    set amount to big decimal "123456789012345678901234567890.123456789012345678901"
    set increment to big decimal "0.000000000000000000001"
    set total to amount + increment
    show total

Expected output: 123456789012345678901234567890.123456789012345678902

    set one to big decimal "1"
    set three to big decimal "3"
    set quotient to divide one by three to 40 decimal places
    show quotient

Expected output: 0.3333333333333333333333333333333333333333

The next step is to settle exact wording, explicit Number/BigDecimal conversion, and how the existing host budget charges operations cumulatively. No existing grammar or public guide changes in this prototype.

Verification: cargo test --locked --test big_decimal_prototype, cargo test --locked --test project_policy, cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, cargo test --locked.
