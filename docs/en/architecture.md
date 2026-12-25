# Architecture

SentinelFS is a file integrity monitoring CLI built with Rust. The design
prioritises modularity, idiomatic Rust and honesty about trade-offs over
feature count.

## Module overview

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

## Data flow

1. `init <DIR>` — creates `.sentinelfs/` inside the directory and writes an
   initial JSON configuration.
2. `scan <DIR>` — walks the directory recursively (walkdir), hashes every
   regular file with SHA-256 and persists a `Snapshot`.
3. `verify <DIR>` — reloads the stored `Snapshot`, re-scans the directory and
   diffs the two, producing `Change` records (created / modified / deleted).
4. `report` — renders the verification result as plain text or JSON.

## Key design decisions

### Synchronous by default (v0.1.0)

Processing is synchronous. Concurrency (Rayon / Tokio / Notify) is added only
after tests and metrics are established, to avoid premature complexity. This
makes the v0.1.0 code easy to understand, test and reason about.

### Shared error type

All modules return `Result<T, SentinelError>` (see `src/error.rs`), which
keeps error handling centralised and gives each error a meaningful exit code.

### Pluggable storage

The `Storage` trait abstracts persistence. The default backend is
`JsonFileStorage` (pure Rust, compiles everywhere). A `SqliteStorage` backend
is available behind the `sqlite` feature for environments with a C toolchain.

### Paths as strings

File paths are stored as strings in snapshots so they serialise cleanly with
Serde and keep working across Unicode paths.

## Security boundary

SHA-256 is used for integrity fingerprints, not for secrets. Snapshots are not
encrypted by default. See `SECURITY.md`.
