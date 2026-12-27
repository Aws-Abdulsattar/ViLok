# Native CLI vs WASM Playground Parity Testing

This suite verifies that the same deterministic ViLok programs behave consistently across the native CLI (ilok) and the actual WASM playground worker (ilok-web via Playwright).

## Files
- 	ests/parity/fixtures.json: 14 deterministic fixtures covering exact decimals, Unicode literals, HTML escaping, bounded lists, loops (continue/reak), nested conditionals, records, 	ry recovery, stdin answers, check-only cases, and ordinary invalid inputs.
- scripts/check-parity.py: Runs every fixture through both backends, compares semantic success/failure and expected output substrings, and exits non-zero with a JSON mismatch report (ixture, expected, 
ative, wasm) on any mismatch.

## Intentional Host Presentation Differences
- The WASM playground terminal appends UI status banners (e.g., Program finished.) and escapes HTML text in the DOM, whereas the native CLI prints plain stdout/stderr with process exit codes.
- Check-only mode ignores stdin on both backends and reports Check passed. No steps ran..

## How to Run Locally
1. Build the native CLI and web server:
       cargo build
2. Run normal Rust unit tests separately:
       cargo test
3. Run the native vs WASM browser parity verification (requires Python Playwright and Chrome):
       python scripts/check-parity.py
