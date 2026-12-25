# Arquitetura

O SentinelFS é um CLI de monitoramento de integridade de arquivos construído em Rust. O design prioriza modularidade, Rust idiomático e honestidade sobre trade-offs em detrimento da quantidade de funcionalidades.

## Visão geral dos módulos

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

## Fluxo de dados

1. `init <DIR>` — cria `.sentinelfs/` dentro do diretório e grava uma configuração JSON inicial.
2. `scan <DIR>` — percorre o diretório recursivamente (walkdir), hasheia cada arquivo regular com SHA-256 e persiste um `Snapshot`.
3. `verify <DIR>` — recarrega o `Snapshot` armazenado, re-varre o diretório e faz o diff dos dois, produzindo registros de `Change` (criado / modificado / excluído).
4. `report` — renderiza o resultado da verificação como texto simples ou JSON.

## Decisões de design importantes

### Processamento síncrono por padrão (v0.1.0)

O processamento é síncrono. A concorrência (Rayon / Tokio / Notify) é adicionada somente após testes e métricas estarem estabelecidos, evitando complexidade prematura. Isso torna o código da v0.1.0 fácil de entender, testar e raciocinar.

### Tipo de erro compartilhado

Todos os módulos retornam `Result<T, SentinelError>` (veja `src/error.rs`), o que mantém o tratamento de erros centralizado e dá a cada erro um código de saída significativo.

### Armazenamento plugável

A trait `Storage` abstrai a persistência. O backend padrão é `JsonFileStorage` (puro-Rust, compila em qualquer lugar). Um backend `SqliteStorage` está disponível atrás da feature `sqlite` para ambientes com toolchain C.

### Caminhos como strings

Caminhos de arquivo são armazenados como strings nos snapshots para serializar limpo com Serde e continuar funcionando com caminhos Unicode.

## Limite de segurança

SHA-256 é usado para impressões de integridade, não para segredos. Snapshots não são criptografados por padrão. Veja `SECURITY.md`.
