# Offline Archive Manifest Fixture Suite (Proposal)

> **Status:** Proposal-only test-only design and synthetic in-memory prototype (builds on #46). No release publication, downloads, real filesystem/network/shell access, public grammar changes, or approved guide edits are included.

## Validation Contract

Every disposable synthetic archive fixture is validated against an explicit host-supplied allowlist and `ManifestLimits { max_entries, max_total_bytes }`:

1. **Allowlisted Paths Only:** Extra or unintended entries outside the allowlist are rejected.
2. **No Duplicate Paths:** Duplicate manifest paths are rejected atomically.
3. **Required `LICENSE` Bytes:** Missing or mismatched `LICENSE` bytes are rejected.
4. **Checksum Verification:** Missing or mismatched deterministic checksum (FNV-1a 64-bit hex in this dependency-free prototype) is rejected.
5. **Supported Platforms Only:** Only `"windows"`, `"linux"`, and `"macos"` (case-sensitive canonical names) are accepted; any other platform name is rejected.
6. **Host-Selected Limits & Atomic Failures:** Entry count and total byte size are checked with checked arithmetic before accepting the manifest. Resource-limit errors are marked uncatchable so `try` cannot swallow them.

## Per-Platform Reproducibility Meaning

- **Linux:** Identical normalized forward-slash archive paths, deterministic sorted entry order, exact `LICENSE` bytes, and identical manifest checksum across repeated runs.
- **macOS:** Same normalized paths, sorted entry order, exact `LICENSE` bytes, and matching checksum, ignoring OS metadata files (such as `.DS_Store`—which must never appear in the allowlist and are rejected if present).
- **Windows:** Same normalized forward-slash paths (no backslashes), sorted entry order, exact `LICENSE` bytes (no unintended CRLF drift), and matching checksum across runs.

## Prototype Location

- `src/archive_manifest_prototype.rs` — isolated, dependency-free, `#![forbid(unsafe_code)]` prototype.
- `tests/archive-manifest-prototype.rs` (registered as `tests/archive_manifest_prototype.rs`) — deterministic Cargo integration tests for Windows, Linux, and macOS CI.