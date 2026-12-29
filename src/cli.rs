mod complete;

use crate::repos::scanner::ScanArgs;

/// Full version string including commit hash and build timestamp.
const LONG_VERSION: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    " (",
    env!("LUM_GIT_COMMIT_HASH_SHORT"),
    ") built ",
    env!("LUM_BUILD_TIME_UTC")
);

#[derive(Debug, usage_rs::Cli)]
#[usage(
    bin = "lum",
    version = LONG_VERSION,
    about = "Opinionated CLI toolbox",
    arg_required_else_help,
    completion,
    unknown_flags = "error"
)]
pub struct Cli {
    #[usage(subcommand)]
    pub command: Commands,
}

#[derive(Debug, usage_rs::Subcommands)]
pub enum Commands {
    /// Generate shell completions.
    #[usage(name = "__completions", hide, effect = "read")]
    Completions {
        #[usage(value_enum)]
        shell: CompletionShell,
    },
    /// Internal radio station loop runner.
    #[usage(name = "__radio_direct_runner", hide, effect = "write")]
    RadioDirectRunner { code: String },
    /// Internal status tray, shown while `lum display off` is in force.
    #[cfg(target_os = "macos")]
    #[usage(name = "__status_tray", hide, effect = "read")]
    StatusTray,
    /// Internal Git credential helper.
    #[usage(name = "__git_credential", hide, effect = "read")]
    GitCredential { route_id: String, operation: String },
    /// Listen to internet radio stations.
    Radio {
        #[usage(subcommand)]
        command: RadioCommand,
    },
    /// Back up and restore directories.
    Backup {
        #[usage(subcommand)]
        command: BackupCommand,
    },
    /// Manage shell environment variables and lum's bin path.
    Env {
        #[usage(subcommand)]
        command: EnvCommand,
    },
    /// Scan directory trees for Git repositories, and mirror configured ones.
    Repos {
        #[usage(subcommand)]
        command: ReposCommand,
    },
    /// Manage folder-based Git identities.
    #[usage(name = "git-id")]
    GitId {
        #[usage(subcommand)]
        command: GitIdCommand,
    },
    /// Manage curated developer tools installed into lum's bin path.
    Tools {
        #[usage(subcommand)]
        command: ToolsCommand,
    },
    /// Install desktop apps per-user and keep their settings.
    Apps {
        #[usage(subcommand)]
        command: AppsCommand,
    },
    /// Download audio, video, or albums from YouTube using yt-dlp, and print channel RSS feeds.
    Yt {
        #[usage(subcommand)]
        command: YtCommand,
    },
    /// Install and manage fonts.
    Fonts {
        #[usage(subcommand)]
        command: FontsCommand,
    },
    /// Keep the configuration of mpv and Tern exactly as lum has it.
    Dotfiles {
        #[usage(subcommand)]
        command: DotfilesCommand,
    },
    /// Make Homebrew match lum's list of apps and tools for a Mac. (macOS)
    Homebrew {
        #[usage(subcommand)]
        command: HomebrewCommand,
    },
    /// Make mise match lum's list of runtimes and command-line tools.
    Mise {
        #[usage(subcommand)]
        command: MiseCommand,
    },
    /// Add lum's environment, editor, prompt and shortcuts to zsh. (Linux and macOS)
    Zsh {
        #[usage(subcommand)]
        command: ZshCommand,
    },
    /// Set the keyboard and the mouse the way lum has them, and install Rosetta. (macOS)
    Macos {
        #[usage(subcommand)]
        command: MacosCommand,
    },
    /// Give VS Code Ctrl+click to definitions without a language server.
    Vscode {
        #[usage(subcommand)]
        command: VscodeCommand,
    },
    /// Show, set or reset the system volume.
    Vol {
        #[usage(subcommand)]
        command: VolCommand,
    },
    /// Switch K1, a power saving that makes some Intel network ports damage packets. (Linux)
    K1 {
        #[usage(subcommand)]
        command: K1Command,
    },
    /// Turn HiDPI on and off, and set sRGB color, for monitors that aren't Retina. (macOS)
    Display {
        #[usage(subcommand)]
        command: DisplayCommand,
    },
}

/// Shells accepted by the hidden `__completions` command.
#[derive(Debug, Clone, Copy, usage_rs::ValueEnum)]
pub enum CompletionShell {
    Bash,
    Elvish,
    Fish,
    Powershell,
    Zsh,
}

impl From<CompletionShell> for usage_rs::complete::Shell {
    fn from(shell: CompletionShell) -> Self {
        match shell {
            CompletionShell::Bash => Self::Bash,
            CompletionShell::Elvish => Self::Elvish,
            CompletionShell::Fish => Self::Fish,
            CompletionShell::Powershell => Self::PowerShell,
            CompletionShell::Zsh => Self::Zsh,
        }
    }
}

#[derive(Debug, usage_rs::Subcommands)]
pub enum RadioCommand {
    /// List the stations.
    #[usage(effect = "read")]
    List,
    /// Play a station in the background, in place of the one playing.
    #[usage(effect = "write")]
    Play {
        /// Station code, as `lum radio list` shows it.
        #[usage(complete = complete::stations)]
        station: String,
    },
    /// Play a random station, never the one playing.
    #[usage(effect = "write")]
    Random,
    /// Show whether a station is playing, paused or stopped.
    #[usage(effect = "read")]
    Status,
    /// Stop playback and remove the tray icon.
    #[usage(effect = "write")]
    Stop,
}

#[derive(Debug, usage_rs::Subcommands)]
pub enum BackupCommand {
    /// Archive a target, upload it and print the code that restores it.
    #[usage(effect = "write")]
    Create {
        /// What to back up.
        #[usage(value_enum)]
        target: BackupTargetName,
    },
    /// Download a backup and put it in place of the target, keeping the old one aside.
    #[usage(effect = "destructive")]
    Restore {
        /// What to restore.
        #[usage(value_enum)]
        target: BackupTargetName,
        /// Code that `lum backup create` printed, such as jtPb.gz.
        #[usage(value_hint = usage_rs::ValueHint::Other)]
        code: String,
    },
}

/// What `lum backup` backs up and restores.
#[derive(Debug, Clone, Copy, usage_rs::ValueEnum)]
pub enum BackupTargetName {
    /// ~/ROMs: ROMs and the saves mGBA keeps beside them.
    Roms,
}

#[derive(Debug, Clone, Copy, usage_rs::ValueEnum)]
pub enum EnvShell {
    /// POSIX code, the same as for zsh.
    Bash,
    /// POSIX code, the same as for bash.
    Zsh,
    /// Code for fish.
    Fish,
    /// Code for PowerShell.
    Powershell,
}

#[derive(Debug, usage_rs::Subcommands)]
pub enum EnvCommand {
    /// Print shell integration code for eval in shell startup.
    #[usage(effect = "read")]
    Init {
        /// Shell to write code for. Defaults to powershell on Windows and bash elsewhere.
        #[usage(long, value_enum)]
        shell: Option<EnvShell>,
    },
    /// Set a managed environment variable alias.
    #[usage(effect = "write")]
    Set {
        /// Shell to write code for. Defaults to powershell on Windows and bash elsewhere.
        #[usage(long, value_enum)]
        shell: Option<EnvShell>,
        /// Alias of the variable, as `lum env list` shows it.
        #[usage(complete = complete::env_aliases)]
        alias: String,
        /// Value to store and export.
        #[usage(value_hint = usage_rs::ValueHint::Other)]
        value: String,
    },
    /// Unset a managed environment variable alias.
    #[usage(effect = "destructive")]
    Unset {
        /// Shell to write code for. Defaults to powershell on Windows and bash elsewhere.
        #[usage(long, value_enum)]
        shell: Option<EnvShell>,
        /// Alias of the variable, as `lum env list` shows it.
        #[usage(complete = complete::env_aliases)]
        alias: String,
    },
    /// Show managed aliases and forced defaults.
    #[usage(effect = "read")]
    List,
    /// Print the directory lum installs tools into, which `init` puts on PATH.
    #[usage(effect = "read")]
    BinDir,
}

#[derive(Debug, usage_rs::Subcommands)]
pub enum ToolsCommand {
    /// Install a managed tool.
    #[usage(effect = "write")]
    Install {
        /// Tool name, as `lum tools list` shows it.
        #[usage(complete = complete::tools)]
        tool: String,
        /// Overwrite a binary lum does not manage, or reinstall one it does.
        #[usage(long)]
        force: bool,
    },
    /// List managed tools and local state.
    #[usage(effect = "read")]
    List,
    /// Show install details and the latest version for one tool.
    #[usage(effect = "read")]
    Status {
        /// Tool name, as `lum tools list` shows it.
        #[usage(complete = complete::tools)]
        tool: String,
    },
    /// Install missing tools and update outdated tools.
    #[usage(effect = "write")]
    Sync {
        /// Show what would change without changing anything.
        #[usage(long)]
        dry_run: bool,
    },
    /// Update one managed tool.
    #[usage(effect = "write")]
    Update {
        /// Tool name, as `lum tools list` shows it.
        #[usage(complete = complete::tools)]
        tool: String,
        /// Reinstall even when the installed version is current.
        #[usage(long)]
        force: bool,
    },
    /// Remove a tool lum installed.
    #[usage(effect = "destructive")]
    Uninstall {
        /// Tool name, as `lum tools list` shows it.
        #[usage(complete = complete::tools)]
        tool: String,
    },
}

#[derive(Debug, usage_rs::Subcommands)]
pub enum AppsCommand {
    /// Install an app and apply its settings.
    #[usage(effect = "write")]
    Install {
        /// App name, as `lum apps list` shows it.
        #[usage(complete = complete::apps)]
        app: String,
        /// Replace an app lum did not install, or reinstall one it did.
        #[usage(long)]
        force: bool,
    },
    /// List apps, their install state and settings.
    #[usage(effect = "read")]
    List,
    /// Show install details, the latest version and settings for one app.
    #[usage(effect = "read")]
    Status {
        /// App name, as `lum apps list` shows it.
        #[usage(complete = complete::apps)]
        app: String,
    },
    /// Update one app and reapply its settings.
    #[usage(effect = "write")]
    Update {
        /// App name, as `lum apps list` shows it.
        #[usage(complete = complete::apps)]
        app: String,
        /// Reinstall even when the installed version is current.
        #[usage(long)]
        force: bool,
    },
    /// Install missing apps, update outdated ones and reapply drifted settings.
    #[usage(effect = "write")]
    Sync {
        /// Show what would change without changing anything.
        #[usage(long)]
        dry_run: bool,
    },
    /// Remove an app and its launcher; its settings and saves stay.
    #[usage(effect = "destructive")]
    Uninstall {
        /// App name, as `lum apps list` shows it.
        #[usage(complete = complete::apps)]
        app: String,
    },
}

#[derive(Debug, usage_rs::Subcommands)]
pub enum ReposCommand {
    /// Scan a directory tree for Git repositories, fetch their upstreams, and report branch and sync status.
    Scan(ScanArgs),
    /// Clone, update, and inspect configured mirror repositories.
    Mirror {
        #[usage(subcommand)]
        command: MirrorCommand,
    },
}

#[derive(Debug, usage_rs::Subcommands)]
pub enum GitIdCommand {
    /// Print the path to the git identity config file.
    #[usage(effect = "read")]
    ConfigPath,
    /// Create a sample git identity config file if none exists.
    #[usage(effect = "write")]
    Init,
    /// Synchronize the machine with the git identity config.
    #[usage(effect = "destructive")]
    Sync,
    /// Show whether each git identity is in sync, or the details of one.
    #[usage(effect = "read")]
    Status {
        /// Identity to show in detail, by its name in the git-id config.
        #[usage(complete = complete::identities)]
        identity: Option<String>,
    },
    /// Show which git identity applies to the current directory.
    #[usage(effect = "read")]
    Where,
    /// Print an identity's public key to stdout.
    #[usage(effect = "read")]
    PublicKey {
        /// Identity name from the git-id config.
        #[usage(complete = complete::identities)]
        identity: String,
    },
    /// Show files and folders managed by git-id.
    #[usage(effect = "read")]
    Files,
}

#[derive(Debug, usage_rs::Subcommands)]
pub enum MirrorCommand {
    /// Print the path to the mirror config file.
    #[usage(effect = "read")]
    ConfigPath,
    /// Print the path to the mirror directory.
    #[usage(effect = "read")]
    Dir,
    /// Create a sample mirror config file if none exists.
    #[usage(effect = "write")]
    Init,
    /// List configured mirror repositories.
    #[usage(effect = "read")]
    List,
    /// Clone or update all configured mirror repositories.
    #[usage(effect = "write")]
    Sync {
        /// Maximum concurrent git operations.
        #[usage(short = 'j', long, default = "4", value_hint = usage_rs::ValueHint::Other)]
        jobs: InRange<1>,
    },
    /// Check if local mirrors are up to date with their remotes.
    #[usage(effect = "read")]
    Status {
        /// Maximum concurrent git operations.
        #[usage(short = 'j', long, default = "4", value_hint = usage_rs::ValueHint::Other)]
        jobs: InRange<1>,
        /// Compare against cached remote refs instead of contacting remotes.
        #[usage(long)]
        offline: bool,
    },
    /// Watch mirror repos for upstream changes and send desktop notifications.
    #[usage(effect = "read")]
    Watch {
        /// Tag of the repos to watch, as `lum repos mirror list` shows it.
        #[usage(complete = complete::mirror_tags)]
        tag: String,
        /// Number of poll cycles to run. Test/support plumbing; omit for infinite (Ctrl+C to stop).
        #[usage(long, hide)]
        cycles: Option<usize>,
    },
}
#[derive(Debug, usage_rs::Subcommands)]
pub enum YtCommand {
    /// Download audio from YouTube URL(s).
    #[usage(effect = "write")]
    Audio {
        /// YouTube URL(s), or file(s) with one URL per line, to download.
        #[usage(required = true, value_hint = usage_rs::ValueHint::AnyPath)]
        urls: Vec<String>,
    },
    /// Download video from YouTube URL(s).
    #[usage(effect = "write")]
    Video {
        /// Maximum video height in pixels.
        #[usage(long, default = "1440", value_hint = usage_rs::ValueHint::Other)]
        height: u32,
        /// YouTube URL(s), or file(s) with one URL per line, to download.
        #[usage(required = true, value_hint = usage_rs::ValueHint::AnyPath)]
        urls: Vec<String>,
    },
    /// Download an album or playlist from YouTube URL(s).
    #[usage(effect = "write")]
    Album {
        /// YouTube URL(s) to download.
        #[usage(required = true, value_hint = usage_rs::ValueHint::Url)]
        urls: Vec<String>,
    },
    /// Print channel RSS feed URL(s) for YouTube video or channel URL(s).
    #[usage(effect = "read")]
    Rss {
        /// Print bare ID(s) instead of feed URL(s).
        ///
        /// With --videos-only, prints the playlist ID instead.
        #[usage(long)]
        id_only: bool,
        /// Print the long-form-videos-only feed (excludes shorts and live).
        #[usage(long)]
        videos_only: bool,
        /// YouTube video or channel URL(s). Playlists rejected.
        #[usage(required = true, value_hint = usage_rs::ValueHint::Url)]
        urls: Vec<String>,
    },
}

#[derive(Debug, usage_rs::Subcommands)]
pub enum K1Command {
    /// Switch K1 off, now and at every boot. The link drops for a few seconds.
    #[usage(effect = "write")]
    Off,
    /// Switch K1 back on, and stop switching it off at boot.
    #[usage(effect = "write")]
    On,
    /// Show whether K1 is on, and how many packets arrived damaged since boot.
    #[usage(effect = "read")]
    Status,
}

#[derive(Debug, usage_rs::Subcommands)]
pub enum FontsCommand {
    /// List managed fonts and local state.
    #[usage(effect = "read")]
    List,
    /// Install a managed font.
    #[usage(effect = "write")]
    Install {
        /// Font name, as `lum fonts list` shows it.
        #[usage(complete = complete::fonts)]
        font: String,
        /// Reinstall a font that is already installed.
        #[usage(long)]
        force: bool,
    },
    /// Show where a font installs and whether it is installed.
    #[usage(effect = "read")]
    Status {
        /// Font name, as `lum fonts list` shows it.
        #[usage(complete = complete::fonts)]
        font: String,
    },
    /// Uninstall a managed font.
    #[usage(effect = "destructive")]
    Uninstall {
        /// Font name, as `lum fonts list` shows it.
        #[usage(complete = complete::fonts)]
        font: String,
    },
}

#[derive(Debug, usage_rs::Subcommands)]
pub enum DotfilesCommand {
    /// Make an app's configuration lum's, with the newest scripts: replace what differs and delete
    /// what lum does not have.
    #[usage(effect = "destructive")]
    Install {
        /// App name, as `lum dotfiles status` shows it.
        #[usage(complete = complete::dotfiles)]
        app: String,
        /// Show what would change without changing anything.
        #[usage(long)]
        dry_run: bool,
    },
    /// Show whether each app's configuration is lum's, or what differs in one.
    #[usage(effect = "read")]
    Status {
        /// App name; every app when left out.
        #[usage(complete = complete::dotfiles)]
        app: Option<String>,
    },
    /// Delete an app's configuration, lum's and any other, for the app's defaults.
    #[usage(effect = "destructive")]
    Uninstall {
        /// App name, as `lum dotfiles status` shows it.
        #[usage(complete = complete::dotfiles)]
        app: String,
    },
    /// Print the path to an app's config folder.
    #[usage(effect = "read")]
    ConfigPath {
        /// App name, as `lum dotfiles status` shows it.
        #[usage(complete = complete::dotfiles)]
        app: String,
    },
}

#[derive(Debug, usage_rs::Subcommands)]
pub enum HomebrewCommand {
    /// Install what is missing, Homebrew included, and uninstall what is not on the list.
    #[usage(effect = "destructive")]
    Install {
        /// Show what would change without changing anything.
        #[usage(long)]
        dry_run: bool,
    },
}

#[derive(Debug, usage_rs::Subcommands)]
pub enum MiseCommand {
    /// Install what is missing, and uninstall what is not on the list.
    #[usage(effect = "destructive")]
    Install {
        /// Show what would change without changing anything.
        #[usage(long)]
        dry_run: bool,
    },
}

#[derive(Debug, usage_rs::Subcommands)]
pub enum ZshCommand {
    /// Write lum's block in .zprofile and .zshrc. The rest of both files stays as it is.
    #[usage(effect = "write")]
    Install {
        /// Show what would change without changing anything.
        #[usage(long)]
        dry_run: bool,
    },
}

#[derive(Debug, usage_rs::Subcommands)]
pub enum MacosCommand {
    /// Have a key that is held down repeat, fast and after a short delay.
    #[usage(effect = "write")]
    Keyboard {
        /// Show what would change without changing anything.
        #[usage(long)]
        dry_run: bool,
    },
    /// Set the speeds of the mouse, and turn pointer acceleration and natural scrolling off.
    #[usage(effect = "write")]
    Mouse {
        /// Show what would change without changing anything.
        #[usage(long)]
        dry_run: bool,
    },
    /// Install Rosetta, which programs made for Intel Macs need on Apple silicon.
    #[usage(effect = "write")]
    Rosetta {
        /// Show what would change without changing anything.
        #[usage(long)]
        dry_run: bool,
    },
}

#[derive(Debug, usage_rs::Subcommands)]
pub enum VscodeCommand {
    /// Install Ctagapult, lum's extension that finds definitions with ripgrep and ctags.
    #[usage(effect = "write")]
    Install {
        /// Show what would change without changing anything.
        #[usage(long)]
        dry_run: bool,
    },
}

#[derive(Debug, usage_rs::Subcommands)]
pub enum VolCommand {
    /// Set the volume back to lum's default: 17 on macOS, 25 elsewhere.
    #[usage(effect = "write")]
    Reset,
    /// Set the volume to a level from 0 to 100.
    #[usage(effect = "write")]
    Set {
        /// Volume level, 0–100.
        #[usage(value_hint = usage_rs::ValueHint::Other)]
        level: InRange<0, 100>,
    },
    /// Show the current volume.
    #[usage(effect = "read")]
    Status,
}

// Only the macOS build reads the command; elsewhere `lum display` refuses to run.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
#[derive(Debug, usage_rs::Subcommands)]
pub enum DisplayCommand {
    /// Turn on sharp HiDPI at about the monitor's own size.
    #[usage(effect = "write")]
    On,
    /// Switch to the monitor's plain resolution until you restart or log out: least GPU work, for games.
    #[usage(effect = "write")]
    Off,
    /// Switch to the sRGB color profile, for monitors still on the one macOS made for them. Asks first.
    #[usage(effect = "write")]
    Srgb,
    /// Show whether HiDPI is on for each monitor.
    #[usage(effect = "read")]
    Status,
}

/// A whole number from `MIN` to `MAX`, or of at least `MIN` when `MAX` is left out.
/// Parsing checks the range, so a number outside it is a usage error, like a word that is
/// not a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InRange<const MIN: u64, const MAX: u64 = { u64::MAX }>(pub u64);

impl<const MIN: u64, const MAX: u64> std::str::FromStr for InRange<MIN, MAX> {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse::<u64>()
            .ok()
            .filter(|number| (MIN..=MAX).contains(number))
            .map(Self)
            .ok_or_else(|| {
                if MAX == u64::MAX {
                    format!("expected a whole number of at least {MIN}")
                } else {
                    format!("expected a whole number from {MIN} to {MAX}")
                }
            })
    }
}

/// The error for a name that is none of `names`. It lists them, so the next try can
/// pick one.
pub(crate) fn unknown_name(
    kind: &str,
    name: &str,
    names: impl IntoIterator<Item = impl AsRef<str>>,
) -> anyhow::Error {
    let names: Vec<String> = names
        .into_iter()
        .map(|known| known.as_ref().to_owned())
        .collect();
    if names.is_empty() {
        anyhow::anyhow!("unknown {kind} {name:?} (none available)")
    } else {
        anyhow::anyhow!("unknown {kind} {name:?} (available: {})", names.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;

    fn parse(args: &[&str]) -> Cli {
        let argv: Vec<&OsStr> = args.iter().map(OsStr::new).collect();
        Cli::parse_from(&argv).unwrap()
    }

    #[test]
    fn parses_radio_play() {
        let cli = parse(&["radio", "play", "dron"]);
        match cli.command {
            Commands::Radio {
                command: RadioCommand::Play { station },
            } => assert_eq!(station, "dron"),
            _ => panic!("expected radio play"),
        }
    }

    #[test]
    fn parses_radio_random() {
        let cli = parse(&["radio", "random"]);
        assert!(matches!(
            cli.command,
            Commands::Radio {
                command: RadioCommand::Random
            }
        ));
    }

    #[test]
    fn yt_video_height_defaults_to_1440() {
        let cli = parse(&["yt", "video", "https://www.youtube.com/watch?v=x"]);
        match cli.command {
            Commands::Yt {
                command: YtCommand::Video { height, .. },
            } => assert_eq!(height, 1440),
            _ => panic!("expected yt video"),
        }
    }

    #[test]
    fn yt_video_height_accepts_a_limit() {
        let cli = parse(&["yt", "video", "--height", "720", "https://x.com/v"]);
        match cli.command {
            Commands::Yt {
                command: YtCommand::Video { height, .. },
            } => assert_eq!(height, 720),
            _ => panic!("expected yt video"),
        }
    }

    #[test]
    fn yt_urls_and_files_share_one_positional_list() {
        let cli = parse(&["yt", "video", "urls.txt", "https://x.com/v"]);
        match cli.command {
            Commands::Yt {
                command: YtCommand::Video { urls, .. },
            } => assert_eq!(urls, ["urls.txt", "https://x.com/v"]),
            _ => panic!("expected yt video"),
        }
    }

    #[test]
    fn parses_apps_list() {
        let cli = parse(&["apps", "list"]);
        assert!(matches!(
            cli.command,
            Commands::Apps {
                command: AppsCommand::List
            }
        ));
    }

    #[test]
    fn parses_dotfiles_install() {
        let cli = parse(&["dotfiles", "install", "mpv", "--dry-run"]);
        match cli.command {
            Commands::Dotfiles {
                command: DotfilesCommand::Install { app, dry_run: true },
            } => assert_eq!(app, "mpv"),
            _ => panic!("expected dotfiles install"),
        }
    }

    #[test]
    fn parses_k1_off() {
        let cli = parse(&["k1", "off"]);
        assert!(matches!(
            cli.command,
            Commands::K1 {
                command: K1Command::Off
            }
        ));
    }

    #[test]
    fn parses_display_on() {
        let cli = parse(&["display", "on"]);
        assert!(matches!(
            cli.command,
            Commands::Display {
                command: DisplayCommand::On
            }
        ));
    }

    #[test]
    fn parses_display_srgb() {
        let cli = parse(&["display", "srgb"]);
        assert!(matches!(
            cli.command,
            Commands::Display {
                command: DisplayCommand::Srgb
            }
        ));
    }

    #[test]
    fn parses_display_status() {
        let cli = parse(&["display", "status"]);
        assert!(matches!(
            cli.command,
            Commands::Display {
                command: DisplayCommand::Status
            }
        ));
    }

    #[test]
    fn spec_is_valid() {
        let spec: usage_parser::Spec = Cli::to_kdl().parse().unwrap();
        let _ = spec;
    }
}
