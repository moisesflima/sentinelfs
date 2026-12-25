# Uso

## Inicializar o monitoramento

```bash
sentinelfs init ./documentos
```

Cria `.sentinelfs/` dentro de `./documentos` e grava a configuração inicial.

## Criar um snapshot

```bash
sentinelfs scan ./documentos
```

Percorre `./documentos` recursivamente, calcula um hash SHA-256 para cada arquivo e persiste um snapshot em `.sentinelfs/snapshot.json`.

## Verificar alterações

```bash
sentinelfs verify ./documentos
```

Recarrega o snapshot armazenado, re-varre o diretório e reporta arquivos criados, modificados e excluídos.

Códigos de saída:

- `0` — nenhuma alteração detectada
- `1` — alterações detectadas (ou erro)

## Gerar um relatório

```bash
sentinelfs report --format text
sentinelfs report --format json
```

Exemplo em texto:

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

## Monitoramento contínuo (v0.2.0)

```bash
sentinelfs watch ./documentos
```

Planejado para a v0.2.0: monitoramento contínuo com `Notify`, filtros de extensão/exclusão e configuração TOML.
