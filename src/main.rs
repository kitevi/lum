mod apps;
mod artifact;
mod backup;
mod cli;
mod display;
mod dotfiles;
mod env;
mod fonts;
mod git_id;
mod github;
mod gitlab;
mod homebrew;
mod k1;
mod logging;
mod macos;
mod mise;
mod paths;
mod private_file;
mod radio;
mod repos;
mod tools;
mod tray;
mod vol;
mod vscode;
mod yt;
mod zsh;

use anyhow::Result;
use cli::{Cli, Commands};

fn main() {
    let cli = Cli::parse();
    if let Commands::GitCredential {
        route_id,
        operation,
    } = &cli.command
    {
        if let Err(error) = git_id::run_credential_helper(route_id, operation) {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return;
    }

    if let Err(error) = run(cli) {
        eprintln!("{error:#}");
        tracing::error!(error = ?error, "command failed");
        std::process::exit(1);
    }
}

fn run(cli: Cli) -> Result<()> {
    let _log_guard = logging::init()?;
    match cli.command {
        Commands::Completions { shell } => {
            print!("{}", Cli::completion_script(shell.into()));
            Ok(())
        }
        Commands::RadioDirectRunner { code } => radio::run_direct_runner(code),
        Commands::GitCredential { .. } => unreachable!("credential helper handled before logging"),
        Commands::Backup { command } => backup::run(command),
        Commands::Radio { command } => radio::run(command),
        Commands::Repos { command } => repos::run(command),
        Commands::Env { command } => env::run(command),
        Commands::GitId { command } => git_id::run(command),
        Commands::Tools { command } => tools::run(command),
        Commands::Apps { command } => apps::run(command),
        Commands::Yt { command } => yt::run(command),
        Commands::Fonts { command } => fonts::run(command),
        Commands::Dotfiles { command } => dotfiles::run(command),
        Commands::Homebrew { command } => homebrew::run(command),
        Commands::Mise { command } => mise::run(command),
        Commands::Zsh { command } => zsh::run(command),
        Commands::Macos { command } => macos::run(command),
        Commands::Vscode { command } => vscode::run(command),
        Commands::Vol { command } => vol::run(command),
        Commands::K1 { command } => k1::run(command),
        Commands::Display { command } => display::run(command),
        #[cfg(target_os = "macos")]
        Commands::StatusTray => tray::status::run(),
    }
}
