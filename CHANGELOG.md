# Changelog

All notable changes to SentinelFS are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- CLI with `init`, `scan`, `verify` and `report` commands
- Recursive directory scanning (walkdir)
- SHA-256 hashing for files (sha2)
- JSON snapshot persistence (pure-Rust backend)
- Detection of created, modified and deleted files
- Text and JSON integrity reports
- Graceful handling of inaccessible files (skip + log)
- Shared error type (`SentinelError`) with exit codes
- Bilingual documentation (English / Portuguese)
- GitHub Actions CI (fmt, clippy, tests) and release workflows
- MIT license, contributing and security guides
- Criterion benchmarks for hashing throughput

### Changed
- N/A

### Deprecated
- N/A

### Removed
- N/A

### Fixed
- N/A

### Security
- N/A

## [0.1.0] - 2026-12-25

First public release. See the "Unreleased" section for the full feature set.

[Unreleased]: https://github.com/moisesflima/sentinelfs/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/moisesflima/sentinelfs/releases/tag/v0.1.0
