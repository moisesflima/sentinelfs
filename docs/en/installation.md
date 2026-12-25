# Installation

## From source

```bash
git clone https://github.com/moisesflima/sentinelfs.git
cd sentinelfs
cargo build --release
```

The binary is produced at:

- Linux/macOS: `target/release/sentinelfs`
- Windows: `target/release/sentinelfs.exe`

## Requirements

- Rust toolchain (stable): https://rustup.rs/

### SQLite feature

The optional `sqlite` feature compiles `rusqlite` with the bundled SQLite C
amalgamation, so it requires a C toolchain:

- Linux: `build-essential` (or equivalent)
- macOS: Xcode Command Line Tools
- Windows: Visual Studio Build Tools with the C++ workload

```bash
cargo build --release --features sqlite
```

The default build uses a pure-Rust JSON snapshot backend and compiles without
a C toolchain.

## Pre-built binaries

Releases are published on GitHub with assets for Linux, Windows and macOS.
See the Releases page.
