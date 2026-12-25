# SentinelFS

Uma ferramenta de linha de comando para monitoramento de integridade de arquivos, desenvolvida em Rust.

[English](README.md) | [Português (Brasil)](README.pt-BR.md)

O SentinelFS detecta alterações em diretórios calculando hashes SHA-256, persistindo snapshots e gerando relatórios de integridade. Foi projetado para ser uma ferramenta open-source realista e com aparência de produto — não apenas mais uma API CRUD.

## Funcionalidades

- Varredura recursiva de diretórios
- Verificação de integridade com SHA-256
- Armazenamento de snapshots (SQLite via feature opcional `sqlite`; JSON por padrão)
- Relatórios em JSON e texto simples
- Detecção de arquivos criados, modificados e excluídos
- Tratamento gracioso de arquivos inacessíveis
- Logs estruturados com Tracing
- Suporte multiplataforma (Linux, Windows, macOS)

## Instalação

```bash
git clone https://github.com/moisesflima/sentinelfs.git
cd sentinelfs
cargo build --release
```

O binário ficará em `target/release/sentinelfs` (ou `sentinelfs.exe` no Windows).

> **Nota:** a feature `sqlite` requer uma toolchain C (MSVC no Windows), pois o `rusqlite` compila a amálgama C do SQLite. A build padrão usa um backend JSON puro-Rust e compila em qualquer lugar.

## Início rápido

```bash
# Inicializar monitoramento
sentinelfs init ./documentos

# Criar um snapshot
sentinelfs scan ./documentos

# Verificar alterações em relação ao snapshot
sentinelfs verify ./documentos

# Gerar relatório de integridade (texto ou JSON)
sentinelfs report --format json
```

Exemplo ilustrativo de saída:

```
SentinelFS Integrity Report

Directory: ./documentos

Files scanned: 142
Unchanged:     139
Modified:        2
Deleted:         1
Created:         0

Integrity status: CHANGES DETECTED

Changes:
  - Modified: ./documentos/notas.txt
  - Deleted:  ./documentos/antigo.txt
```

## Referência da CLI

| Comando | Propósito |
|---------|-----------|
| `sentinelfs init <DIR>` | Inicializa monitoramento (cria `.sentinelfs/` e config) |
| `sentinelfs scan <DIR>` | Varredura recursiva e persiste snapshot SHA-256 |
| `sentinelfs verify <DIR>` | Compara estado atual com o snapshot |
| `sentinelfs report --format json\|text` | Gera relatório de integridade |
| `sentinelfs watch <DIR>` | Monitoramento contínuo (planejado para v0.2.0) |

Códigos de saída: `0` sucesso, `1` erro, `3` funcionalidade ainda não implementada.

## Arquitetura

O SentinelFS é organizado em módulos pequenos e focados:

```
src/
  cli.rs          # Parsing da CLI (clap) e despacho de comandos
  config.rs       # Configuração (.sentinelfs/config.json)
  error.rs        # Tipo de erro compartilhado (SentinelError)
  scanner/        # Varredura recursiva + hash SHA-256
  storage/        # Persistência de snapshots (JSON por padrão, SQLite opcional)
  report/         # Relatórios de integridade em texto e JSON
  monitor/        # Monitoramento contínuo (planejado para v0.2.0)
```

A decisão arquitetural da v0.1.0 é **processamento síncrono**: a concorrência
(Rayon/Tokio/Notify) é adicionada somente após testes e métricas estarem
estabelecidos, evitando complexidade prematura. Veja `docs/pt-BR/architecture.md`.

## Configuração

A configuração é armazenada em `.sentinelfs/config.json` dentro do diretório
monitorado. Configuração via TOML e filtros de exclusão estão planejados para a v0.2.0.

## Considerações de segurança

- SHA-256 é usado para impressões de integridade, não para segredos.
- Arquivos de snapshot contêm caminhos e hashes; trate-os como sensíveis se
  os caminhos revelarem estrutura privada.
- O SentinelFS não criptografa arquivos de snapshot por padrão. Criptografe o
  diretório `.sentinelfs` se ele contiver informações de caminho sensíveis.
- Veja `SECURITY.md` para a política de segurança.

## Testes e benchmarks

```bash
cargo test                 # testes de unidade e integração
cargo bench                # benchmarks Criterion (taxa de hash)
```

Testes de unidade cobrem o scanner (diretórios vazios, arquivos aninhados,
arquivos de zero bytes), round-trip de armazenamento, detecção de diferenças
e serialização de relatórios. Testes de integração ficam em `tests/`.

Benchmarks reproduzíveis com Criterion ficam em `benches/`.

## Roadmap

- **v0.1.0** (MVP): `init`, `scan`, `verify`, `report`; SHA-256; snapshot JSON; CLI + saída JSON.
- **v0.2.0**: `watch` contínuo (Notify), filtros de extensão/exclusão, configuração TOML, logs estruturados, processamento concorrente.
- **v1.0.0**: benchmarks reproduzíveis, CI, releases multiplataforma, documentação completa bilíngue, guias de contribuição e segurança.

## Contribuição

Veja `CONTRIBUTING.md` e `CONTRIBUTING.pt-BR.md`. Contribuições são bem-vindas!

## Licença

MIT. Veja `LICENSE`.
