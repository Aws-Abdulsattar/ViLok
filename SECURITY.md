# Security policy

ViLok is an actively developed preview, not a production sandbox. New language features, especially those involving host permissions, are proposals until reviewed and approved. The default branch is the current development target; older preview builds and unmerged proposals are not separate supported release lines.

## Report a vulnerability privately

Use GitHub's [Report a vulnerability](https://github.com/sazid63/ViLok/security/advisories/new) form for possible security issues. Please do not disclose suspected vulnerabilities, sensitive data, credentials, or harmful examples in public issues, discussions, or pull requests.

Include the affected version or commit, platform, expected security boundary, observed behavior, and likely impact. Keep any evidence minimal and synthetic; do not test against systems or data without authorization. Do not include secrets or personal information. If possible, describe a defensive remediation.

The maintainer will review reports, coordinate fixes, and discuss disclosure when appropriate. This policy does not establish a paid bug bounty or promise support for every historical version.

## Security boundaries

- The public interpreter does not grant arbitrary file, network, shell or secret access.
- Host-controlled resource limits, safe Rust, checked operations, and explicit review of permission changes matter.
- Prototype code is not automatically public syntax. See [the threat model](docs/design/threat-model.md), [project decisions](docs/decisions.md), and [contribution rules](CONTRIBUTING.md).
- Dependency updates and code-scanning findings receive maintainer review. Tests and scanning do not guarantee absence of vulnerabilities.
