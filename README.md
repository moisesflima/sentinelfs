# SentinelFS

A fast, secure and observable file integrity monitoring CLI built with Rust.

[English](README.md) | [Português (Brasil)](README.pt-BR.md)

SentinelFS detects changes in directories by computing SHA-256 hashes,
persisting snapshots and generating integrity reports. It is designed to be
a realistic, production-like open-source tool — not just another CRUD API.

## Features

- Recursive directory scanning
- SHA-256 integrity verification
- SQLite snapshot storage (optional `sqlite` feature; JSON by default)
- JSON and plain-text reporting
- Detection of created, modified and deleted files
- Graceful handling of inaccessible files
- Structured logging with Tracing
- Cross-platform support (Linux, Windows, macOS)

## Installation

```bash
git clone https://github.com/moisesflima/sentinelfs.git
cd sentinelfs
cargo build --release
```

The binary will be at `target/release/sentinelfs` (or `sentinelfs.exe` on Windows).

> **Note:** The `sqlite` feature requires a C toolchain (MSVC on Windows) because
> `rusqlite` compiles the SQLite C amalgamation. The default build uses a
> pure-Rust JSON snapshot backend and compiles everywhere.

## Quick start

```bash
# Initialize monitoring for a directory
sentinelfs init ./documents

# Create a snapshot
sentinelfs scan ./documents

# Verify changes against the snapshot
sentinelfs verify ./documents

# Generate an integrity report (text or JSON)
sentinelfs report --format json
```

Example output:

```
SentinelFS Integrity Report

Directory: ./documents

Files scanned: 142
Unchanged:     139
Modified:        2
Deleted:         1
Created:         0

Integrity status: CHANGES DETECTED

Changes:
  - Modified: ./documents/notes.txt
  - Deleted:  ./documents/old.txt
```

## CLI reference

| Command | Purpose |
|---------|---------|
| `sentinelfs init <DIR>` | Initialize monitoring (creates `.sentinelfs/` and config) |
| `sentinelfs scan <DIR>` | Recursively scan and persist a SHA-256 snapshot |
| `sentinelfs verify <DIR>` | Compare current state against the snapshot |
| `sentinelfs report --format json\|text` | Generate an integrity report |
| `sentinelfs watch <DIR>` | Continuous monitoring (planned for v0.2.0) |

Exit codes: `0` success, `1` error, `3` not-yet-implemented feature.

## Architecture

SentinelFS is organised into small, focused modules:

```
src/
  cli.rs          # CLI parsing (clap) and command dispatch
  config.rs       # Configuration (.sentinelfs/config.json)
  error.rs        # Shared error type (SentinelError)
  scanner/        # Recursive scanning + SHA-256 hashing
  storage/        # Snapshot persistence (JSON by default, SQLite optional)
  report/         # Text and JSON integrity reports
  monitor/        # Continuous monitoring (planned for v0.2.0)
```

The architectural decision for v0.1.0 is **synchronous processing**: concurrency
(Rayon/Tokio/Notify) is added only after tests and metrics are established,
avoiding premature complexity. See `docs/en/architecture.md`.

## Configuration

Configuration is stored in `.sentinelfs/config.json` inside the monitored
directory. TOML-based configuration and exclusion filters are planned for v0.2.0.

## Security considerations

- SHA-256 is used for integrity fingerprints, not for secrets.
- Snapshot files contain file paths and hashes; treat them as sensitive if
  paths reveal private structure.
- SentinelFS does not encrypt snapshot files by default. Encrypt the
  `.sentinelfs` directory if it contains sensitive path information.
- See `SECURITY.md` for the security policy.

## Testing and benchmarks

```bash
cargo test                 # unit + integration tests
cargo bench                # criterion benchmarks (hashing throughput)
```

Unit tests cover the scanner (empty dirs, nested files, zero-byte files),
storage round-trips, diff detection and report serialization. Integration
tests live in `tests/`.

Benchmarks are reproducible with Criterion and live in `benches/`.

## Roadmap

- **v0.1.0** (MVP): `init`, `scan`, `verify`, `report`; SHA-256; JSON snapshot; CLI + JSON output.
- **v0.2.0**: Continuous `watch` (Notify), extension/exclusion filters, TOML config, structured logs, concurrent processing.
- **v1.0.0**: Reproducible benchmarks, CI, cross-platform releases, full bilingual docs, contribution and security guides.

## Contributing

See `CONTRIBUTING.md` and `CONTRIBUTING.pt-BR.md`. We welcome contributions!

## License

MIT. See `LICENSE`.
