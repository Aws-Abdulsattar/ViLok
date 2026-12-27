# Local Markdown Link Checker

A zero-dependency Rust integration test (`tests/markdown_links.rs`) that checks repository-local Markdown links in `README.md`, `CONTRIBUTING.md`, and `docs/**/*.md`.

## What It Checks
- Inline Markdown links pointing to local paths outside fenced code blocks (triple backticks and `~~~`).
- Relative paths resolved from the source file's directory, with `#fragment` anchors stripped before filesystem checks.
- Percent-encoded filenames (e.g., `my%20file.md` → `my file.md`).
- Rejects links that attempt to traverse outside the repository root.
- Reports every broken link deterministically as `source/path.md:<line>: missing target '<target>'` using forward slashes across Windows, macOS, and Linux.

## Intentionally Skipped / Unsupported Forms
- External URLs (`http://`, `https://`, `mailto:`) and pure `#anchor` links (no network access).
- Reference-style links (`[text][id]`), autolinks (`<...>`), and inline HTML `<a>` tags.