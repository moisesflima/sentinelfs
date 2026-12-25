# Usage

## Initialize monitoring

```bash
sentinelfs init ./documents
```

Creates `.sentinelfs/` inside `./documents` and writes the initial
configuration.

## Create a snapshot

```bash
sentinelfs scan ./documents
```

Recursively scans `./documents`, computes a SHA-256 hash for every file and
persists a snapshot in `.sentinelfs/snapshot.json`.

## Verify changes

```bash
sentinelfs verify ./documents
```

Reloads the stored snapshot, re-scans the directory and reports created,
modified and deleted files.

Exit codes:

- `0` — no changes detected
- `1` — changes detected (or error)

## Generate a report

```bash
sentinelfs report --format text
sentinelfs report --format json
```

Text example:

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

## Continuous monitoring (v0.2.0)

```bash
sentinelfs watch ./documents
```

Planned for v0.2.0: continuous monitoring with `Notify`, extension/exclusion
filters and TOML configuration.
