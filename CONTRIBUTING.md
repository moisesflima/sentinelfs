# Contributing to SentinelFS

Thank you for considering contributing to SentinelFS! This document explains
how to get started, how changes are reviewed and how the project is released.

## Code of conduct

Be respectful and inclusive. Harassment of any kind will not be tolerated.

## Getting started

1. Fork the repository and create a branch from `main`.
2. Install the Rust toolchain: https://rustup.rs/
3. Build and test:

```bash
cargo build
cargo test
cargo fmt
cargo clippy -- -D warnings
```

> On Windows, the `sqlite` feature requires the MSVC C++ build tools because
> `rusqlite` compiles the SQLite C amalgamation. The default build (no
> features) uses a pure-Rust JSON backend and compiles everywhere.

## Making changes

- Keep commits small, coherent and testable.
- Use [Conventional Commits](https://www.conventionalcommits.org/):
  `feat:`, `fix:`, `refactor:`, `perf:`, `test:`, `docs:`, `chore:`.
- Write unit tests for new logic and integration tests in `tests/` for user-facing flows.
- Document user-visible changes in `CHANGELOG.md` and the relevant `docs/` pages.
- Keep bilingual parity: user-facing docs should exist in `README.md` and
  `README.pt-BR.md` (and `docs/en/` / `docs/pt-BR/`).

## Testing

```bash
cargo test
cargo bench   # criterion benchmarks in benches/
```

## Pull requests

- Open the PR against `main`.
- Describe what changed and why, linking any related issue.
- Ensure CI passes: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`.
- A maintainer will review and, if approved, squash-merge or rebase-merge.

## Releases

Releases follow [Semantic Versioning](https://semver.org/). Tags (`v0.1.0`,
etc.) trigger GitHub Actions that build and publish binaries for Linux,
Windows and macOS.

## License

By contributing, you agree that your contributions will be licensed under the
MIT License (`LICENSE`).
