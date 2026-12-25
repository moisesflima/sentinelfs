# Instalação

## A partir do código-fonte

```bash
git clone https://github.com/moisesflima/sentinelfs.git
cd sentinelfs
cargo build --release
```

O binário é produzido em:

- Linux/macOS: `target/release/sentinelfs`
- Windows: `target/release/sentinelfs.exe`

## Requisitos

- Toolchain Rust (estável): https://rustup.rs/

### Feature SQLite

A feature opcional `sqlite` compila o `rusqlite` com a amálgama C do SQLite embarcada, então requer uma toolchain C:

- Linux: `build-essential` (ou equivalente)
- macOS: Xcode Command Line Tools
- Windows: Visual Studio Build Tools com a carga de trabalho C++

```bash
cargo build --release --features sqlite
```

A build padrão usa um backend JSON puro-Rust e compila sem uma toolchain C.

## Binários pré-compilados

Releases são publicadas no GitHub com assets para Linux, Windows e macOS. Veja a página de Releases.
