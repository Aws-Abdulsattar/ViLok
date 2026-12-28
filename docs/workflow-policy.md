# Workflow Definition Security Policy Audit & Local Assertions (Proposal)

> **Status:** Proposal-only design document and synthetic in-memory prototype (referencing #164). Existing `.github/workflows/*.yml` checks, public grammar, approved guides, and language behavior are **not** modified.

## Four Local Policy Constraints

1. **Minimal Token Scopes:** Every workflow/job fixture must explicitly declare least-privilege `permissions:` (no `write-all` or implicit broad scopes).
2. **Pinned Action Commits:** Every `uses:` reference must be pinned to a full 40-character hexadecimal commit SHA (mutable refs such as `@v4` or `@main` are rejected).
3. **No Persisted Checkout Credentials:** Every `actions/checkout` step must explicitly set `persist-credentials: false`.
4. **No Secrets or Write Privileges on Ordinary Contribution Checks:** Ordinary PR/CI checks must not reference `secrets.*` or grant write permissions (e.g., `contents: write`, `pull-requests: write`).

## What Is and Isn't Enforced

- **Enforced by local prototype assertions:** Explicit least-privilege `permissions`, 40-hex SHA pinning on `uses:`, `persist-credentials: false` on checkout steps, absence of `secrets.*` references, and absence of write scopes on ordinary contribution checks, all under host-selected input/step limits with atomic uncatchable failures.
- **Not enforced here:** Live GitHub Actions runtime execution, third-party marketplace auditing, repository-level branch protection settings, or real token validation. No third-party testing or real tokens are used.

## Prototype Location

- `src/workflow_policy_prototype.rs` — isolated, dependency-free, `#![forbid(unsafe_code)]` prototype.
- `tests/workflow_policy_prototype.rs` — deterministic Cargo integration tests using synthetic in-memory fixtures only.