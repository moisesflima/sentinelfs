# Security Policy

## Supported versions

| Version | Supported |
|---------|-----------|
| 0.1.x   | ✅        |
| < 0.1.0 | ❌        |

## Reporting a vulnerability

Please do **not** open a public issue for security vulnerabilities.

Send a report to the maintainer (or use GitHub's private vulnerability
reporting if available) with:

- A description of the vulnerability.
- Steps to reproduce.
- The affected version(s).
- Possible impact and mitigations.

We will acknowledge receipt within 5 business days and keep you informed of
the remediation timeline.

## Security considerations for users

- SentinelFS uses SHA-256 for integrity fingerprints, not for secrets.
- Snapshot files contain file paths and hashes. If paths reveal sensitive
  directory structure, treat the `.sentinelfs` directory as sensitive.
- Snapshots are not encrypted by default. Encrypt the `.sentinelfs`
  directory if it contains sensitive path information.
- SentinelFS only reads files; it never modifies or deletes monitored files.

## Disclosure

We follow coordinated disclosure. Public disclosure will be made after a fix
is released or after 90 days, whichever comes first.
