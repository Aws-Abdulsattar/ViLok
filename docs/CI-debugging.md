# Contributor Walkthrough: Reading a Failed CI Check

When a CI check fails, follow these steps to locate the problem, reproduce it locally, and report the result.

## 1. Locate the failing job

Open the [Actions tab](https://github.com/sazid63/ViLok/actions) on GitHub. The latest workflow run shows jobs for Ubuntu, macOS, and Windows. Each job name corresponds to a platform (e.g., `test (ubuntu-latest)`). Click the job to expand and see individual step results. A red ❌ indicates failure; a green ✅ indicates success.

## 2. Read the actual failure

Within the failed job, scroll to the step that produced the error. Click the step to expand it and view the full log. The log shows:

- The command that ran (e.g., `cargo clippy --locked --all-targets -- -D warnings`)
- The output from the compiler, clippy, or test framework
- Any panics, type errors, or test failures

Read from top to bottom; the first error or non-zero exit code is usually the root cause.

## 3. Distinguish an unrun check from a passing check

- **Unrun check**: A job may appear **skipped** (grayed out) or show "No tests to run" when the workflow conditions aren't met (e.g., `if: runner.os == 'Windows'` on a macOS runner). The step never executed.
- **Passing check**: The job completed with exit code 0 and all steps show ✅. The log contains no errors or warnings that cause a failure.

If you are unsure whether a check ran, look for a `run:` step that ran to completion versus one that was conditionally omitted.

## 4. Reproduce the relevant Rust check locally

Choose the check that failed and run it on your machine:

| Check | Command |
| --- | --- |
| `cargo fmt --check` | `cargo fmt --check` |
| `cargo clippy` | `cargo clippy --locked --all-targets -- -D warnings` |
| `cargo test` | `cargo test --locked` |
| `cargo test (project_policy)` | `cargo test --locked --test project_policy` |
| `cargo build --release` | `cargo build --locked --release` |
| `cargo fmt (web-ui)` | `cargo fmt --manifest-path web-ui/Cargo.toml --check` |
| `cargo clippy (web-ui)` | `cargo clippy --manifest-path web-ui/Cargo.toml --target wasm32-unknown-unknown --locked -- -D warnings` |
| `cargo build (web-ui)` | `cargo build --manifest-path web-ui/Cargo.toml --target wasm32-unknown-unknown --release --locked` |

Run the command at the repository root. Fix any errors reported, then re-run to confirm the issue is resolved.

## 5. Report the result

Return to the failing CI job and add a comment to the pull request with:

1. The exact command you ran locally
2. The output (truncated if long, but include the exit status and any error messages)
3. Whether the check passes locally now
4. Your platform (Ubuntu, macOS, or Windows)

Maintainers will review your report and decide if the fix is complete.
