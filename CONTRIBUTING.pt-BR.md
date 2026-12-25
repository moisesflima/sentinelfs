# Contribuindo com o SentinelFS

Obrigado por considerar contribuir com o SentinelFS! Este documento explica
como começar, como as mudanças são revisadas e como o projeto é liberado.

## Código de conduta

Seja respeitoso e inclusivo. Assédio de qualquer tipo não será tolerado.

## Começando

1. Faça um fork do repositório e crie um branch a partir de `main`.
2. Instale a toolchain Rust: https://rustup.rs/
3. Build e teste:

```bash
cargo build
cargo test
cargo fmt
cargo clippy -- -D warnings
```

> No Windows, a feature `sqlite` requer as build tools C++ do MSVC porque o
> `rusqlite` compila a amálgama C do SQLite. A build padrão (sem features)
> usa um backend JSON puro-Rust e compila em qualquer lugar.

## Fazendo mudanças

- Mantenha commits pequenos, coerentes e testáveis.
- Use [Conventional Commits](https://www.conventionalcommits.org/):
  `feat:`, `fix:`, `refactor:`, `perf:`, `test:`, `docs:`, `chore:`.
- Escreva testes de unidade para nova lógica e testes de integração em
  `tests/` para fluxos voltados ao usuário.
- Documente mudanças visíveis ao usuário em `CHANGELOG.md` e nas páginas
  relevantes de `docs/`.
- Mantenha paridade bilíngue: a documentação voltada ao usuário deve existir
  em `README.md` e `README.pt-BR.md` (e `docs/en/` / `docs/pt-BR/`).

## Testes

```bash
cargo test
cargo bench   # benchmarks criterion em benches/
```

## Pull requests

- Abra o PR contra `main`.
- Descreva o que mudou e por quê, vinculando a issue relacionada.
- Garanta que o CI passe: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`.
- Um mantenedor revisará e, se aprovado, fará squash-merge ou rebase-merge.

## Releases

As releases seguem [Versionamento Semântico](https://semver.org/). Tags
(`v0.1.0`, etc.) disparam o GitHub Actions que constrói e publica binários
para Linux, Windows e macOS.

## Licença

Ao contribuir, você concorda que suas contribuições serão licenciadas sob a
Licença MIT (`LICENSE`).
