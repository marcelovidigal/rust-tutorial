//! orca-bots — transporta os bots internos do orca entre máquinas.
//!
//! O orca guarda os dados de bot na pasta de dados do app (no Windows,
//! %APPDATA%\orca): os itens `bot-items.sqlite`, `bot-work.sqlite`,
//! `bot-look-around.json`, `bot-linked-skills\`, etc. Este CLI copia esses
//! itens para uma pasta de backup (por padrão `orca/bots` na raiz do projeto
//! aberto, não no diretório onde você executou o comando) e os restaura em
//! outra máquina.
//!
//!   save    orca-dir (itens `bot*`)  ->  backup
//!   restore backup                   ->  orca-dir
//!
//! Uso:
//!   orca-bots save    [--backup <dir>] [--orca-dir <dir>] [--clean] [--dry-run]
//!   orca-bots restore [--backup <dir>] [--orca-dir <dir>] [--clean] [--dry-run]
//!
//! Feche o orca antes de rodar, para o SQLite ficar consistente.

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Prefixo dos itens de bot na pasta do orca.
const BOT_PREFIX: &str = "bot";

struct Options {
    action: Action,
    backup: PathBuf,
    orca_dir: PathBuf,
    clean: bool,
    dry_run: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Save,
    Restore,
}

fn main() -> ExitCode {
    let opts = match parse_args() {
        Ok(Some(opts)) => opts,
        Ok(None) => return ExitCode::SUCCESS, // --help
        Err(msg) => {
            eprintln!("erro: {msg}\n");
            print_usage();
            return ExitCode::from(2);
        }
    };

    match run(&opts) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("erro: {msg}");
            ExitCode::FAILURE
        }
    }
}

fn run(opts: &Options) -> Result<(), String> {
    let action = match opts.action {
        Action::Save => "save",
        Action::Restore => "restore",
    };
    println!("Ação:     {action}");
    println!("orca-dir: {}", opts.orca_dir.display());
    println!("backup:   {}", opts.backup.display());
    if opts.clean {
        println!("Modo:     espelho (--clean)");
    }
    if opts.dry_run {
        println!("Modo:     simulação (--dry-run)");
    }
    println!("Dica: feche o orca antes de transportar, para o SQLite ficar consistente.\n");

    match opts.action {
        Action::Save => save(opts),
        Action::Restore => restore(opts),
    }
}

/// save: copia os itens `bot*` da pasta do orca para o backup.
fn save(opts: &Options) -> Result<(), String> {
    if !opts.orca_dir.is_dir() {
        return Err(format!(
            "pasta do orca não encontrada: {} (use --orca-dir para apontar)",
            opts.orca_dir.display()
        ));
    }

    let items = bot_items(&opts.orca_dir)?;
    if items.is_empty() {
        println!("Nenhum item 'bot*' encontrado em {}.", opts.orca_dir.display());
        return Ok(());
    }

    transfer(&items, &opts.backup, opts)
}

/// restore: copia tudo que está no backup para a pasta do orca.
fn restore(opts: &Options) -> Result<(), String> {
    if !opts.backup.is_dir() {
        return Err(format!(
            "pasta de backup não encontrada: {} (use --backup para apontar)",
            opts.backup.display()
        ));
    }

    let items = dir_entries(&opts.backup)?;
    if items.is_empty() {
        println!("Backup vazio em {}; nada a restaurar.", opts.backup.display());
        return Ok(());
    }

    transfer(&items, &opts.orca_dir, opts)
}

/// Copia cada item de `items` para dentro de `dest`.
fn transfer(items: &[PathBuf], dest: &Path, opts: &Options) -> Result<(), String> {
    if !opts.dry_run {
        fs::create_dir_all(dest)
            .map_err(|e| format!("não foi possível criar {}: {e}", dest.display()))?;
    }

    let mut files = 0u64;
    for item in items {
        let name = item.file_name().ok_or("item sem nome")?;
        let target = dest.join(name);

        if opts.dry_run {
            println!("  [simular] {} -> {}", item.display(), target.display());
            continue;
        }

        if opts.clean {
            remove_if_exists(&target)
                .map_err(|e| format!("não foi possível limpar {}: {e}", target.display()))?;
        }

        let n = copy_recursive(item, &target)
            .map_err(|e| format!("falha ao copiar {} -> {}: {e}", item.display(), target.display()))?;
        println!("  {} ({n} arquivo(s))", name.to_string_lossy());
        files += n;
    }

    if opts.dry_run {
        println!("\nSimulação: {} item(ns) seriam transferidos.", items.len());
    } else {
        println!("\nOK: {} arquivo(s) em {}", files, dest.display());
    }
    Ok(())
}

/// Itens do topo de `dir` cujo nome começa com `bot`.
fn bot_items(dir: &Path) -> Result<Vec<PathBuf>, String> {
    Ok(dir_entries(dir)?
        .into_iter()
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(BOT_PREFIX))
        })
        .collect())
}

/// Todas as entradas do topo de `dir`.
fn dir_entries(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut out = vec![];
    let rd = fs::read_dir(dir).map_err(|e| format!("não foi possível ler {}: {e}", dir.display()))?;
    for entry in rd {
        let entry = entry.map_err(|e| e.to_string())?;
        out.push(entry.path());
    }
    out.sort();
    Ok(out)
}

/// Copia um arquivo ou uma pasta (recursivamente). Retorna o nº de arquivos.
fn copy_recursive(src: &Path, dst: &Path) -> io::Result<u64> {
    if src.is_dir() {
        fs::create_dir_all(dst)?;
        let mut count = 0;
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            count += copy_recursive(&entry.path(), &dst.join(entry.file_name()))?;
        }
        Ok(count)
    } else {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(src, dst)?;
        Ok(1)
    }
}

fn remove_if_exists(p: &Path) -> io::Result<()> {
    if p.is_dir() {
        fs::remove_dir_all(p)
    } else if p.exists() {
        fs::remove_file(p)
    } else {
        Ok(())
    }
}

/// Raiz do projeto aberto (onde fica a pasta `.git`), para que o backup caia
/// sempre em `<raiz>/orca/bots` — não na pasta onde o comando foi executado
/// (que varia: `cd scripts/orca-bots && cargo run` vs. rodar o `.exe` direto).
///
/// Parte de `CARGO_MANIFEST_DIR` (a pasta deste crate, `scripts/orca-bots`,
/// gravada no binário em tempo de compilação) e sobe os diretórios até achar
/// um marcador `.git`. Funciona mesmo que a estrutura de pastas mude, desde
/// que o crate continue dentro do repositório.
fn project_root() -> Option<PathBuf> {
    let mut dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    loop {
        if dir.join(".git").exists() {
            return Some(dir.to_path_buf());
        }
        dir = dir.parent()?;
    }
}

/// Pasta de dados do orca por plataforma.
fn default_orca_dir() -> Option<PathBuf> {
    if cfg!(windows) {
        env::var_os("APPDATA").map(|p| PathBuf::from(p).join("orca"))
    } else if cfg!(target_os = "macos") {
        env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support/orca"))
    } else {
        env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .map(|c| c.join("orca"))
    }
}

fn parse_args() -> Result<Option<Options>, String> {
    let mut args = env::args().skip(1);
    let mut action: Option<Action> = None;
    let mut backup: Option<PathBuf> = None;
    let mut orca_dir: Option<PathBuf> = None;
    let mut clean = false;
    let mut dry_run = false;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print_usage();
                return Ok(None);
            }
            "save" => action = Some(Action::Save),
            "restore" => action = Some(Action::Restore),
            "-b" | "--backup" => {
                backup = Some(PathBuf::from(
                    args.next().ok_or("--backup requer um caminho")?,
                ));
            }
            "-o" | "--orca-dir" => {
                orca_dir = Some(PathBuf::from(
                    args.next().ok_or("--orca-dir requer um caminho")?,
                ));
            }
            "--clean" => clean = true,
            "--dry-run" => dry_run = true,
            other => return Err(format!("argumento desconhecido: {other}")),
        }
    }

    let action = action.ok_or("informe a ação: 'save' ou 'restore'")?;

    let backup = match backup {
        Some(b) => b,
        None => {
            let root = project_root().ok_or(
                "não foi possível localizar a raiz do projeto (pasta '.git'); use --backup",
            )?;
            root.join("orca").join("bots")
        }
    };

    let orca_dir = match orca_dir {
        Some(o) => o,
        None => default_orca_dir()
            .ok_or("não foi possível determinar a pasta do orca; use --orca-dir")?,
    };

    Ok(Some(Options {
        action,
        backup,
        orca_dir,
        clean,
        dry_run,
    }))
}

fn print_usage() {
    eprintln!(
        "orca-bots — transporta os bots internos do orca entre máquinas

USO:
  orca-bots save    [opções]   # orca-dir (itens 'bot*')  -> backup
  orca-bots restore [opções]   # backup                   -> orca-dir

OPÇÕES:
  -b, --backup <dir>     Pasta de backup (default: <raiz do projeto>/orca/bots)
  -o, --orca-dir <dir>   Pasta de dados do orca (default: %APPDATA%\\orca)
      --clean            Espelho: remove o item no destino antes de copiar
      --dry-run          Simula, sem copiar nada
  -h, --help             Mostra esta ajuda

EXEMPLOS:
  # Máquina A: backup dos bots para a pasta orca/bots do projeto
  orca-bots save

  # Máquina A: backup para um pendrive
  orca-bots save --backup E:\\backup\\orca-bots

  # Máquina B: restaurar a partir do backup
  orca-bots restore --backup E:\\backup\\orca-bots

Feche o orca antes de rodar, para o SQLite ficar consistente."
    );
}
