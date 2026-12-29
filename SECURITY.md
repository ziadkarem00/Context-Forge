# Security Policy

## Supported Versions
| Version | Supported |
| --- | --- |
| 0.1.x | Yes |

## Security Boundaries & Design
- **Explicit folder boundary**: Reads are strictly confined to the folder explicitly selected by the user. `..` traversal, absolute paths, and symlink/junction/reparse points are rejected by default.
- **Narrow Tauri IPC**: No unrestricted filesystem, shell execution, or HTTP client capabilities are enabled.
- **Read-only Git**: Git commands run directly without a shell, with `core.fsmonitor=false`, `core.hooksPath=`, and `--no-optional-locks`.
- **Offline by default**: No telemetry, cloud uploads, or remote fonts.
- **Secret redaction**: Common credential files (`.env`, private keys, etc.) are excluded by default and content redaction is enabled by default. Automated detection is best-effort and cannot guarantee catching every secret — always review bundles before sharing them.

## Reporting a Vulnerability
Please report security issues privately through GitHub Security Advisories (or directly to the repository maintainers) rather than opening a public issue. Include:
1. Affected version and OS.
2. Minimal synthetic reproduction steps.
3. Expected vs. actual behavior.

Please do not attach real secrets, tokens, or private repository files.
