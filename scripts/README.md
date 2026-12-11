# scripts

Ferramentas para **transportar os bots internos do orca** entre máquinas.

O orca guarda os dados de bot na pasta de dados do app (no Windows,
`%APPDATA%\orca`): `bot-items.sqlite`, `bot-work.sqlite`, `bot-look-around.json`,
`bot-linked-skills\`, etc. Estes scripts copiam esses itens (os que começam com
`bot`) para uma pasta de backup e os restauram em outra máquina.

```
save:    orca-dir (itens 'bot*')  ->  backup
restore: backup                   ->  orca-dir
```

A pasta de backup padrão é `orca/bots` na raiz do projeto aberto (onde está a
pasta `.git`), não no diretório onde você executou o comando. Feche o orca
antes de rodar, para o SQLite ficar consistente.

## Duas versões (mesma funcionalidade)

### PowerShell — `orca-bots.ps1`

```powershell
# backup para a pasta orca\bots
.\orca-bots.ps1 save

# backup para um pendrive
.\orca-bots.ps1 save -Backup E:\backup\orca-bots

# restaurar em outra máquina
.\orca-bots.ps1 restore -Backup E:\backup\orca-bots

# simular / espelhar
.\orca-bots.ps1 restore -Backup E:\backup\orca-bots -WhatIf
.\orca-bots.ps1 save -Backup \\nas\orca-bots -Clean
```

Ajuda completa: `Get-Help .\orca-bots.ps1 -Full`.

### Rust — `orca-bots/`

CLI sem dependências externas; gera um binário único fácil de carregar.

```sh
cd orca-bots
cargo build --release          # -> target/release/orca-bots(.exe)

./target/release/orca-bots save
./target/release/orca-bots save    --backup E:\backup\orca-bots
./target/release/orca-bots restore --backup E:\backup\orca-bots
./target/release/orca-bots restore --backup E:\backup\orca-bots --dry-run
```

Ajuda: `orca-bots --help`.

## Opções equivalentes

| PowerShell | Rust | Significado |
|---|---|---|
| `-Backup <dir>` | `--backup, -b <dir>` | Pasta de backup (default `./orca/bots`) |
| `-OrcaDir <dir>` | `--orca-dir, -o <dir>` | Pasta de dados do orca (default `%APPDATA%\orca`) |
| `-Clean` | `--clean` | Espelho: remove o item no destino antes de copiar |
| `-WhatIf` | `--dry-run` | Simula, sem copiar |

No save, apenas itens `bot*` são copiados; no restore, tudo que está no backup
é copiado para a pasta do orca.
