# Benchmarking ViLok

This benchmark harness is opt-in, stdlib-only, and independent of the existing ignored decimal timing and list layout measurements. It adds no dependencies, makes no changes to the interpreter, and enforces no CI timing thresholds.

## Run (tabular summary)
    cargo run --release --example vilok_bench

## Run (JSON summary)
    cargo run --release --example vilok_bench -- --json

Optional environment variables:
- VILOK_BENCH_WARMUP (default: 5)
- VILOK_BENCH_SAMPLES (default: 30)

Each workload validates its output before recording any sample timing and measures check and run separately using vilok::engine::check_with_budgets and run_with_budgets.

## Measure native executable size separately
Build the main binary in release mode and inspect its size on disk:
- Windows (PowerShell):
    cargo build --release
    (Get-Item target\release\vilok.exe).Length
- Linux / macOS:
    cargo build --release
    wc -c target/release/vilok
