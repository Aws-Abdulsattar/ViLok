# Pick up work on ViLok

Start with the [project board](https://github.com/users/sazid63/projects/2/views/1) or [good first issues](https://github.com/sazid63/ViLok/issues?q=is%3Aissue%20is%3Aopen%20label%3A%22good%20first%20issue%22). Anyone can propose a change through a fork and a pull request. Board editors can update status. Maintainers review and merge changes.

Please follow the [code of conduct](CODE_OF_CONDUCT.md). See [SUPPORT.md](SUPPORT.md) for questions and [SECURITY.md](SECURITY.md) for private vulnerability reporting.

## Take one issue

Read the issue, latest comments and linked pull requests. Pick an unclaimed **Ready** task. Comment with your plan and ask for assignment if needed. If someone is working on it, coordinate before starting. Move it to **In progress** if you can. **Backlog** includes decisions awaiting Sajid.

Read [state](docs/state.md), [decisions](docs/decisions.md) and [the language guide](docs/guide.md). New syntax, permissions and licensing need Sajid's decision.

## Winter of Code Social 2026

ViLok is a participating Winter of Code Social (WOCS) project. [Register for the program](https://woc.codesocial.tech/) if you want your eligible contributions to count, and use the [ViLok project forum](https://discord.com/channels/1049667734025289729/1563949381114400789/threads/1586159559808913535) for questions, coordination and feedback. Contributions outside WOCS are welcome too.

Start with the open [level 1 issues](https://github.com/sazid63/ViLok/labels/level%201) or [level 2 issues](https://github.com/sazid63/ViLok/labels/level%202). Level 1 is beginner-friendly, level 2 is intermediate, and level 3 is advanced. Read the issue and ask for assignment before starting; do not pick up someone else's work without coordinating.

For a WOCS submission, explain the actual change, link the assigned issue, and include the checks you ran. A maintainer will verify registration/eligibility and apply `wocs` and exactly one matching `level 1`, `level 2` or `level 3` label before merging an eligible PR. Labels and merges must reflect real reviewed work; do not add them to old PRs, create duplicate or trivial contributions for points, or use additional accounts to collect credit. A maintainer must review the work and make the merge decision; automated checks are not a substitute for review.

**AI assistance:** AI-assisted contributions are welcome when explicitly disclosed in the PR. Understand the entire diff, explain the reasoning and any limitations, run the appropriate tests, and respond to review feedback yourself. Do not submit unattended AI-generated changes, secrets, or content you cannot verify. New syntax, permissions and dependencies still require the project maintainer's decision. Keep discussion in the public issue, PR or project forum so beginners can learn from it.

## Run it locally

Install [Rust](https://rustup.rs/) and Git. Fork the repository on GitHub if you cannot push branches here. Clone your fork in place of the URL below. Replace 123 and the short name with your issue number and task.

```sh
git clone https://github.com/sazid63/ViLok.git
cd ViLok
git switch -c work/123-quiz
cargo run -- demo
```

For an existing checkout, check `git status -sb` first. Begin new work from up-to-date main. For ongoing work, use the linked branch or PR. Give simultaneous sessions separate clones or Git worktrees so they cannot overwrite one another.

| Where | What lives there |
| --- | --- |
| src/main.rs | Terminal commands and reading the selected script |
| src/engine/parser.rs | Checking words, values and blocks |
| src/engine.rs | Running checked programs and handling input |
| src/engine/tests.rs and tests/cli.rs | Engine and terminal tests |
| examples and docs/guide.md | Programs beginners can run |
| src/lib.rs, src/wasm.rs and src/web/ | Shared engine, WebAssembly entry points, playground content/highlighter, markdown renderer, website builder and local servers |
| src/bin/vilok-web.rs | Build, test and preview commands for playground and website |
| src/budget.rs and src/permission.rs | Host budgets, bounded reading and the simulated permission policy |
| web-ui/ | Browser editor, site interactions and worker, compiled from Rust using pinned browser bindings |
| playground/ and website/ | Styles, assets and static site shell; generated JS/WASM is not tracked |
| editors/vscode/ and scripts/ | Editor support and packaging tools |

## Check and share

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
cargo run -- check examples/shopping.vilok
```

For isolated Rust prototypes named `src/*_prototype.rs`, also add a matching Cargo integration test in `tests/*_prototype.rs` with `#![forbid(unsafe_code)]` and a `#[path = "../src/..."]` module declaration. Include meaningful tests for valid inputs, invalid inputs, and bounds. The existing three-platform CI runs these through `cargo test --locked`, and the project-policy integration test catches missing harnesses, tracked JavaScript/TypeScript and unapproved core dependency additions. Generated browser bindings remain untracked; the pinned proof and browser crates are checked separately. This is a guardrail, not a code review or coverage percentage.
Run your changed example and include the result. Commit only related files. Push your branch with `git push -u origin HEAD` and open a pull request to `sazid63/ViLok` on main. Add `Closes #123` with the real number if the PR finishes the issue. Move to **In review** when ready. Review feedback and the three platform checks before merging. Mark **Done** after the fix lands.

## Maintainer PR guardrails

New pull requests run two read-only automation checks in addition to the three-platform build. Dependency review checks GitHub's dependency graph for newly introduced moderate-or-higher known vulnerabilities across runtime, development and unknown scopes. It does not replace Dependabot, CodeQL, license review or human review. The dependency review check is not an approval of a new dependency; Sajid must still approve dependency changes.

The dependency review job runs for pull requests whose source branch belongs to the upstream repository. GitHub's dependency-review API returns 403 for pull requests from fork repositories, so the fork job is skipped; maintainers must keep the check enabled and run it for upstream pull requests and verify dependency changes before merging PRs from forks.

Only maintainers should apply or remove the neutral `do not merge`, `needs tests`, `needs docs` and `needs decision` labels. The label check reports failure while any is present; the check runs again when labels change. These labels are separate from WOCS eligibility or difficulty labels. The checks do not merge or close anything. CODEOWNERS requests Sajid's review for policy, dependency, build, grammar and permission-related files; it does not grant access or change required branch review settings. Required check enforcement is a separate repository setting, so maintainers should verify these checks before making them required.

The label policy can be tested locally with `python -B -m unittest discover -s scripts -p test_check_pr_labels.py`. The existing Rust and packaging checks still apply.

## Browser checks

For shared engine, playground or website changes, run these commands from the repository root with the Rust `wasm32-unknown-unknown` target available. No Node.js or npm is needed. The separate browser crate pins its own dependencies; the matching wasm-bindgen CLI is required. Set `WASM_BINDGEN` to the path of an official verified matching prebuilt CLI if it is not on PATH. The website includes content from Markdown, including the state and decision pages.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
cargo fmt --manifest-path web-ui/Cargo.toml --check
cargo clippy --manifest-path web-ui/Cargo.toml --target wasm32-unknown-unknown --locked -- -D warnings
cargo run --bin vilok-web -- playground-build
cargo test --locked
cargo run --bin vilok-web -- website-build
cargo run --bin vilok-web -- website-test
```

For interactive changes, use `cargo run --bin vilok-web -- website-serve` to open a local preview at [localhost](http://127.0.0.1:4174/) (or `playground-serve` for port 4173; set `PORT` to change it). Try the affected flow in a browser. For example, load the quiz, supply `15` in **Input lines**, check it without running and then run it. For an optional repeatable Chrome smoke test, install Python Playwright and run `python scripts/check-browser.py` after the website build. It uses a separate browser profile, a loopback preview, synthetic input and no external requests. Report the browser and what you saw separately from automated results. Keep generated output out of Git.

## Hand off without losing progress

Push a draft PR if you have changes. Post this on the issue or PR. If you pause, say whether someone else can take over. A local branch alone is invisible to others.

```text
Issue and current owner or available to take over
Branch or draft PR URL and latest commit
What changed and why
Checks run and results
Open questions or blockers
Next concrete step and file
```

If you cannot push, commit related files locally, including new tests and examples. Record the base with `git merge-base HEAD origin/main` if that ref is current, and the head with `git rev-parse HEAD`. Otherwise identify the exact starting commit from the checkout. Replace `BASE_SHA` below with that starting hash.

```sh
git diff --check BASE_SHA HEAD
git diff --binary --output=../vilok-change.patch BASE_SHA HEAD
```

Choose a fresh output filename. In a separate clean checkout of the base, run `git apply --check` with the patch path. Apply it there and rerun the relevant tests if possible. Share the actual patch and results with the maintainer. For combined patches, name any component patches they replace so the next contributor applies the changes only once.

## Work with an AI assistant

Use [AGENTS.md](AGENTS.md) for shared instructions. See [Claude](CLAUDE.md), [Copilot](.github/copilot-instructions.md) and [Gemini or Antigravity](GEMINI.md) for tool-specific notes. Give concurrent sessions separate worktrees. For Google AI Studio or any chat without repository access, provide the relevant public files, issue and last handoff. Paste this prompt.

> Work on ViLok issue #__ at commit __. Read AGENTS.md and the linked guides. Summarize the latest handoff, then address only that issue. If you cannot edit the checkout, return a patch and test commands. List checks actually run, remaining risks and the next step. Leave language and security decisions to Sajid.

Each operator uses their own sign-in. Instructions do not grant account access. Review patches before applying them. Never paste credentials or private data into a chat or issue.
