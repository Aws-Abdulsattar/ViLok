# Minimal Starter Template Generator (Proposal)

> **Status:** Proposal-only CLI spelling and isolated in-memory prototype. The public CLI (`src/main.rs`) and approved docs are **not** modified until the command spelling is approved.

## Proposed CLI Spelling (For Review)

- `vilok template <name>` — emits the starter program source directly to stdout.
- `vilok template --list` — lists the fixed template names and short descriptions predictably with no interactive prompts.

No files are written or overwritten, no code is executed, and no network access is used.

## Fixed Starter Templates (Approved Syntax Only)

1. `greeting` — minimal prompt and output program greeting the user.
2. `calculator` — simple checked arithmetic program using approved syntax.
3. `choice` — straightforward `if` / `otherwise` decision program.

## Prototype Location

- `src/template_prototype.rs` — isolated, dependency-free, `#![forbid(unsafe_code)]` prototype.
- `tests/template_prototype.rs` — deterministic integration tests covering valid templates, `vilok check`/engine verification, unknown names, help/list text, noninteractive output determinism, and zero file writes.
