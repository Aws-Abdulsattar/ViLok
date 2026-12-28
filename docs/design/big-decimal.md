# BigDecimal: exact, host-bounded high precision

Status: approved source grammar on December 29, 2026. The default CLI and shared playground enable the separate BigDecimal kind; the legacy Cargo feature name is retained. No dependency, host I/O, unsafe code or implicit change to existing Number programs.

Try the bundled program in an ordinary build:

```sh
cargo run --locked -- check examples/candidates/big-decimal.vilok
cargo run --locked -- run examples/candidates/big-decimal.vilok
```

- Number retains the current checked, compact decimal representation, range, and arithmetic.
- BigDecimal uses exact base-ten coefficient digits and a scale with canonical equality, no dependencies, no binary floats, no I/O, and no unsafe code.
- The default prototype host allows 1,024 input/coefficient/fractional digits and 32 million conservative work units per operation. A host can configure a higher or lower budget without changing source code. Programs cannot override these host limits. Numeric scale and digit bounds are checked separately; arithmetic checks work before intermediate allocations. An excess returns an English error instead of silently truncating.
- Addition, subtraction, multiplication and comparison are exact. Division requires an explicit decimal-place count and rounds to nearest, ties away from zero. This is the approved BigDecimal rule, not a change to Number division.
- Canonical values remove redundant leading/trailing zeros and negative zero. Input follows the existing Number spelling (no leading plus, incomplete fraction, surrounding whitespace or exponents).
- The source checker distinguishes BigDecimal from Number before execution. Use numeric operators only between matching kinds. A bare slash on BigDecimal is rejected; specify a decimal-place count. Range endpoints, indexes, ordinary numeric functions and ordinary number inputs still require Number.
- Convert deliberately via text: given an ordinary Number named `small`, use `big decimal (text from small)`. To narrow a BigDecimal named `large`, use `number from (text from large)`. Narrowing uses the ordinary Number reader's range, scale and input-size checks; never truncate or round implicitly. `type of amount` prints `big decimal`.
- Every run starts a fresh arithmetic-work counter (32 million by default). Parsing and formatting charge the input and output byte counts, respectively; add/subtract and comparisons charge digit alignment; multiply charges coefficient lengths and their product; divide charges a conservative long-division bound at the requested precision. These checks run before allocating arithmetic intermediates. The cumulative counter spans loops, tasks and caught failures. Trusted Rust hosts may lower the run quota without changing other budgets via `run_with_big_decimal_work`. Invalid decimal text and division by zero can be caught; digit, precision and work limits stop the run even inside `try`.
- BigDecimal lists, record fields, tasks with typed BigDecimal parameters/results, and new editor hints are not included. No new identifier is reserved; the parser recognizes contextual phrases only.

Approved syntax:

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

Future work: collection/annotation support for BigDecimal and empirical host-budget tuning remain separate decisions. The approval does not announce or publish a new release.

Verification: run `cargo test --locked` for the ordinary source-level regressions and `cargo test --locked --no-default-features --test big_decimal_source` for the explicit legacy opt-out. The same program runs through the CLI, engine and shared web adapter.
