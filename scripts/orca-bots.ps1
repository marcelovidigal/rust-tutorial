<#
.SYNOPSIS
    Transporta os bots internos do orca entre máquinas (save/restore).

.DESCRIPTION
    O orca guarda os dados de bot na pasta de dados do app (no Windows,
    %APPDATA%\orca): bot-items.sqlite, bot-work.sqlite, bot-look-around.json,
    bot-linked-skills\, etc. Este script copia esses itens (os que começam com
    "bot") para uma pasta de backup e os restaura em outra máquina.

      save:    orca-dir (itens 'bot*')  ->  backup
      restore: backup                   ->  orca-dir

    A pasta de backup padrão é "orca\bots" na raiz do projeto aberto (onde
    está a pasta .git), não no diretório onde você executou o comando. Use
    -Backup e -OrcaDir para sobrescrever.

    Feche o orca antes de rodar, para o SQLite ficar consistente.

.PARAMETER Action
    'save' para backup, 'restore' para restaurar.

.PARAMETER Backup
    Pasta de backup. Default: <raiz do projeto>\orca\bots.

.PARAMETER OrcaDir
    Pasta de dados do orca. Default: %APPDATA%\orca (Windows).

.PARAMETER Clean
    Espelho: remove o item no destino antes de copiar.

.EXAMPLE
    # Máquina A: backup dos bots para a pasta orca\bots
    .\orca-bots.ps1 save

.EXAMPLE
    # Máquina A: backup para um pendrive
    .\orca-bots.ps1 save -Backup E:\backup\orca-bots

.EXAMPLE
    # Máquina B: restaurar a partir do backup
    .\orca-bots.ps1 restore -Backup E:\backup\orca-bots

.EXAMPLE
    # Simular (sem copiar)
    .\orca-bots.ps1 restore -Backup E:\backup\orca-bots -WhatIf
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param(
    [Parameter(Mandatory = $true, Position = 0)]
    [ValidateSet('save', 'restore')]
    [string]$Action,

    [string]$Backup,

    [string]$OrcaDir,

    [switch]$Clean
)

$ErrorActionPreference = 'Stop'

function Get-DefaultOrcaDir {
    if ($env:OS -eq 'Windows_NT') {
        return (Join-Path $env:APPDATA 'orca')
    }
    elseif ($IsMacOS) {
        return (Join-Path $HOME 'Library/Application Support/orca')
    }
    else {
        if ($env:XDG_CONFIG_HOME) { return (Join-Path $env:XDG_CONFIG_HOME 'orca') }
        return (Join-Path $HOME '.config/orca')
    }
}

# Raiz do projeto aberto (onde fica a pasta .git), para que o backup caia
# sempre em "<raiz>\orca\bots" -- não na pasta onde o comando foi executado.
# Parte de $PSScriptRoot (a pasta deste script, "scripts\") e sobe até achar
# o marcador ".git".
function Find-ProjectRoot {
    $dir = Get-Item -LiteralPath $PSScriptRoot
    while ($dir) {
        if (Test-Path -LiteralPath (Join-Path $dir.FullName '.git')) {
            return $dir.FullName
        }
        $dir = $dir.Parent
    }
    throw "não foi possível localizar a raiz do projeto (pasta '.git'); use -Backup"
}

# Defaults.
if (-not $Backup)  { $Backup  = Join-Path (Find-ProjectRoot) 'orca\bots' }
if (-not $OrcaDir) { $OrcaDir = Get-DefaultOrcaDir }

$BackupFull = [System.IO.Path]::GetFullPath($Backup)
$OrcaFull   = [System.IO.Path]::GetFullPath($OrcaDir)

# Define origem/destino conforme a ação.
switch ($Action) {
    'save'    { $Source = $OrcaFull;   $Destination = $BackupFull }
    'restore' { $Source = $BackupFull; $Destination = $OrcaFull }
}

Write-Host "Ação:     $Action"
Write-Host "orca-dir: $OrcaFull"
Write-Host "backup:   $BackupFull"
if ($Clean) { Write-Host "Modo:     espelho (-Clean)" }
Write-Host "Dica: feche o orca antes de transportar, para o SQLite ficar consistente.`n"

if (-not (Test-Path -LiteralPath $Source)) {
    throw "Pasta de origem não encontrada: $Source"
}

# Seleção de itens: no save, apenas 'bot*'; no restore, tudo que há no backup.
$items = if ($Action -eq 'save') {
    @(Get-ChildItem -LiteralPath $Source -Force -Filter 'bot*')
} else {
    @(Get-ChildItem -LiteralPath $Source -Force)
}

if ($items.Count -eq 0) {
    Write-Warning "Nada a $Action em $Source."
    return
}

# Garante o destino.
if (-not (Test-Path -LiteralPath $Destination)) {
    if ($PSCmdlet.ShouldProcess($Destination, 'Criar pasta de destino')) {
        New-Item -ItemType Directory -Force -Path $Destination | Out-Null
    }
}

foreach ($item in $items) {
    $target = Join-Path $Destination $item.Name

    if ($Clean -and (Test-Path -LiteralPath $target)) {
        if ($PSCmdlet.ShouldProcess($target, 'Remover (modo espelho)')) {
            Remove-Item -LiteralPath $target -Recurse -Force
        }
    }

    if ($PSCmdlet.ShouldProcess($target, "Copiar $($item.Name)")) {
        Copy-Item -LiteralPath $item.FullName -Destination $target -Recurse -Force
        Write-Host "  $($item.Name)"
    }
}

if (-not $WhatIfPreference) {
    $fileCount = @(Get-ChildItem -LiteralPath $Destination -Recurse -File -Force).Count
    Write-Host "`nOK: $Action concluído. $fileCount arquivo(s) em $Destination" -ForegroundColor Green
}
