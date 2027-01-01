# lum

`lum` is a small opinionated CLI toolbox for setting up a new machine and its shell environment variables, installing a curated set of developer tools and desktop apps, listening to internet radio stations or letting lum pick a random one, and managing folder-based Git identities.

The most useful commands for new users are:

- `lum vscode` — give VS Code lum's own extensions. See [VS Code](#vs-code).
- `lum configuration` — keep mpv and Tern configuration exactly as lum has it. See [Configuration](#configuration).
- `lum mise` — own mise and the runtimes and tools in its global config. See [Mise](#mise).
- `lum homebrew` — own Homebrew and what is on its list. See [Homebrew](#homebrew).
- `lum font` — install Tern's DMCA Sans Serif font with Fontist, through mise.
- `lum setup` — set up zsh, K1 and macOS settings the way lum has them. See [Setup](#setup).
- `lum env` — manage API-key-style environment variables and add lum's managed tool directory to your shell `PATH`.
- `lum radio random` — play a random built-in station, never the one already playing.
- `lum yt` — download audio or video from YouTube with yt-dlp, one URL at a time or from a file of URLs.

## Install

Download the latest binary for your platform from the GitHub Releases page, then put it somewhere on your `PATH`.

### What is `PATH`?

Your `PATH` is the list of folders your terminal searches when you type a command. If the `lum` binary is inside one of those folders, you can run it from anywhere by typing:

```sh
lum --help
```

### macOS / Linux

1. Download the Linux or macOS binary from Releases.
2. Rename it to `lum` if needed.
3. Move it into `~/.local/bin`:

```sh
mkdir -p ~/.local/bin
mv ~/Downloads/lum-* ~/.local/bin/lum
chmod +x ~/.local/bin/lum
```

4. Make sure `~/.local/bin` is on your `PATH`.

For bash, add this to `~/.bashrc`:

```sh
export PATH="$HOME/.local/bin:$PATH"
```

For zsh, add this to `~/.zshrc`:

```sh
export PATH="$HOME/.local/bin:$PATH"
```

Then restart your terminal, or run:

```sh
source ~/.bashrc   # bash
# or
source ~/.zshrc    # zsh
```

Check that it works:

```sh
lum --help
```

### Windows PowerShell

1. Download the Windows binary from Releases.
2. Rename it to `lum.exe` if needed.
3. Create a tools folder, for example:

```powershell
New-Item -ItemType Directory -Force "$HOME\bin"
Move-Item "$HOME\Downloads\lum-windows-x86_64.exe" "$HOME\bin\lum.exe"
```

4. Add that folder to your user `PATH`:

```powershell
[Environment]::SetEnvironmentVariable(
  "Path",
  [Environment]::GetEnvironmentVariable("Path", "User") + ";$HOME\bin",
  "User"
)
```

Restart PowerShell, then check:

```powershell
lum --help
```

## Shell setup with `lum env`

`lum env init` prints shell code that:

- adds lum's managed binary directory to `PATH`
- exports environment variables you set with `lum env set`
- applies lum's built-in default environment variables

Run this once in your shell startup file.

### macOS / Linux

For bash, add this to `~/.bashrc`:

```sh
eval "$(lum env init --shell bash)"
```

For zsh, add this to `~/.zshrc`:

```sh
eval "$(lum env init --shell zsh)"
```

`lum setup install zsh` adds it too, with the rest of lum's [zsh configuration](#setup).

For fish, add this to `~/.config/fish/config.fish`:

```fish
lum env init --shell fish | source
```

Then restart your terminal.

### Windows PowerShell

Add this to your PowerShell profile:

```powershell
lum env init --shell powershell | Invoke-Expression
```

If you do not know where your profile is, run:

```powershell
$PROFILE
```

Create it if it does not exist:

```powershell
New-Item -ItemType File -Force $PROFILE
notepad $PROFILE
```

## Environment variables

`lum env` stores common secrets behind short aliases.

Available aliases:

| Alias | Environment variable |
| --- | --- |
| `baro` | `BARO_DB_URL` |
| `coralbricks` | `CORALBRICKS_API_KEY` |
| `deploy` | `DEPLOY_API_KEY` |
| `keenable` | `KEENABLE_API_KEY` |
| `opencode` | `OPENCODE_API_KEY` |
| `opendesign` | `OPENDESIGN_API_KEY` |
| `openrouter` | `OPENROUTER_API_KEY` |
| `terr` | `TERR_DB_URL` |

Examples:

```sh
lum env list
lum env set openrouter sk-or-...
lum env unset openrouter
lum env bin-dir
```

With the shell setup above, `lum env set` and `lum env unset` update the current shell at once. Programs that are already running keep the environment they started with.

## VS Code

`lum vscode` gives VS Code the extensions lum bundles:

| Name | What it is |
| --- | --- |
| `blood` | Syntax highlighting and bracket rules for [Blood](https://blood-lang.org), from upstream's TextMate extension (MIT) |
| `ctagapult` | Has Ctrl+click in VS Code go to definitions, and from a definition on to its implementations or uses, without a language server. It needs ripgrep and [Universal Ctags](https://ctags.io), and says so when one is missing |

```sh
lum vscode list              # what lum can give VS Code, and which are installed
lum vscode status blood      # installed version and what an install would change
lum vscode install           # both extensions
lum vscode install blood
lum vscode update            # lum's extensions, or only what you name
lum vscode uninstall blood
```

`install` without names installs both, and `update` without names updates those lum installed. `--dry-run` says what would change, and `install --force` reinstalls even when the version is current. VS Code's `code` has to be on `PATH`; without it, the extensions are `unavailable`. VS Code is the record: each extension has its real SemVer version plus build metadata naming its provenance and a hash of the bundled files (`1.0.0+sha…` for ctagapult, `0.1.0+blood.0.0.26.sha…` for blood), so a second install changes nothing and an extension removed in VS Code comes back. Open windows keep an updated extension until they are reloaded. Blood's compiler is on mise's list; see [Mise](#mise).

## Mise

`lum mise` owns [mise](https://mise.jdx.dev) itself and everything in its global config. Lum's list of runtimes and command-line tools, such as Node, Java, Go, Rust, ripgrep, Neovim, Blood and Claude Code, is `src/mise/config/config.toml`. It also installs the tools lum's own commands use: bash, ffmpeg (with ffplay), Python 3, yt-dlp and Universal Ctags on Linux and macOS. Linux takes mpv from the system package manager; on a Mac, `lum homebrew install` installs it.

```sh
lum mise list                     # the tools on lum's list
lum mise config                   # print lum's config.toml, read-only
lum mise status                   # state, and what an install would change
lum mise install --dry-run        # what would be installed and uninstalled
lum mise install                  # installs mise if missing, then matches the list
lum mise update                   # upgrades the tools on the list too, if any is outdated
lum mise uninstall                # removes lum's config and uninstalls its tools
```

`install` installs mise itself where it is missing, writes lum's config folder anew and deletes anything else in it, then runs `mise install` and `mise prune`. `update` upgrades only when something on the list is outdated. `uninstall` removes lum's config and prunes what was on it. See `src/mise/README.md`.

Fontist is a Ruby gem on that list, so `lum mise install` puts Ruby and Fontist in place. `lum font` runs `mise exec -- fontist install "DMCA Sans Serif" --location user --update-fontconfig` for Tern's font, and `lum configuration install tern` runs it too.

Blood's compiler is on that list too. It needs Clang 16 or newer; on Linux, `blood run` and `blood test` also need lld (on Arch: `sudo pacman -S clang lld`), and on macOS Clang comes with the Xcode Command Line Tools. `lum vscode install blood` gives VS Code its syntax highlighting.

## Homebrew

`lum homebrew` owns [Homebrew](https://brew.sh) and what is on lum's list, `src/homebrew/config/Brewfile`: the macOS `mpv` formula and the casks. Machine-changing commands run on macOS and Linux. Homebrew casks exist only on macOS, and `mpv` is on the Brewfile only there: on Linux the package manager provides it, since conda-forge's build has no Lua or windowing output. The Brewfile marks them `if OS.mac?`. `lum homebrew list` shows every entry on every platform and `config` prints the whole file. Other command-line tools are on [mise's list](#mise), not here.

```sh
lum homebrew list                 # formulae, casks and taps on the list, with their kind
lum homebrew config               # print lum's Brewfile, read-only
lum homebrew status               # state, and what an install would change
lum homebrew install --dry-run    # what would be installed and uninstalled
lum homebrew install              # installs Homebrew if missing, then matches the list
lum homebrew update               # upgrades the packages on the list too, if any is outdated
lum homebrew uninstall            # removes lum's Brewfile and uninstalls its packages
```

`install` installs Homebrew itself where it is missing, writes lum's config folder (`$XDG_CONFIG_HOME/homebrew/Brewfile`, or `~/.config/homebrew/Brewfile`) anew and deletes anything else in it, then runs `brew bundle install` and `brew bundle cleanup`. `update` upgrades only when something on the list is missing or outdated. `uninstall` removes lum's Brewfile and uninstalls the packages and casks that were on it; Homebrew itself and its taps stay. See `src/homebrew/README.md`.

On a Mac, mGBA (`mgba-app`) and Snes9x (`snes9x`) are casks on that list. lum no longer installs desktop apps itself; old `lum packages` installs, launchers and `apps-state.json` are left alone and can be deleted by hand. Keep ROMs in `~/ROMs` so `lum backup create roms` backs up games and saves; see `src/backup/README.md`.

## Configuration

`lum configuration` keeps the configuration of [mpv](https://mpv.io) and [Tern](https://stencil.so/tern) exactly as lum has it. Both are all lum's: an install replaces what differs and deletes whatever lum does not have in the app's config folder, whoever put it there. What the app keeps for itself, such as history and sessions, stays.

| Name | What it does | Runs on |
| --- | --- | --- |
| `mpv` | sets up mpv for video and images | Linux and macOS |
| `tern` | sets up the Tern terminal | Linux, macOS and Windows |

Every item is listed on every system; on one it does not support it is `unavailable`, and named commands fail with the reason.

```sh
lum configuration list                     # how each configuration stands
lum configuration status mpv               # fetch scripts and show what an install would change
lum configuration install mpv --dry-run    # what would be installed and uninstalled
lum configuration install mpv              # safe to repeat, and says when it is up to date
lum configuration install                  # installs both configurations
lum configuration update                   # updates what lum has configured
lum configuration update mpv               # updates what is named
lum configuration uninstall tern           # removes lum's configuration
```

`list` stays offline and counts extras and missing parts; `status <name>` fetches scripts and shows what an install would change. `install` without names goes through both; `uninstall` always takes a name. Tern's plugins are installed and removed through `tern plugin install` and `tern plugin remove`, so Tern loads and reloads them itself.

- **mpv** (Linux and macOS) gets uosc and thumbfast for video, SponsorBlock for YouTube, and for images an image mode with nsxiv's keys and a thumbnail gallery. Open an image and the folder's images are in the playlist: `n` and `p` go through them and `Enter` opens the gallery. Videos keep mpv's and uosc's keys. Image mode needs mpv 0.40 or newer, the gallery ffmpeg and SponsorBlock Python 3. The scripts come from GitHub at their newest commits, so another install updates them. See `src/dotfiles/mpv/README.md`.
- **Tern** (Linux, macOS and Windows) gets the GitHub Light Colorblind theme, four small plugins and the DMCA Sans Serif font, with most of what Tern adds to a plain terminal turned off. The font comes from Fontist through mise, so `lum mise install` must have put Fontist in place; `lum font` installs the font alone. Install it in a Tern window, and every open one takes the settings over. A newly installed font shows after `tern restart`, which keeps your programs running. See `src/dotfiles/tern/README.md`.

`lum configuration` does not install mpv or Tern; `lum mise install` installs ffmpeg and Python 3, on Linux the package manager provides mpv, and on a Mac `lum homebrew install` installs mpv and Tern. To change a configuration or a list, change `config/` in `src/homebrew/`, `src/mise/`, `src/zsh/` or the app's folder in `src/dotfiles/`, and install lum again; `lum homebrew install`, `lum mise install` and `lum configuration install` put their files in place. Each of these folders has a README.

## Setup

`lum setup` is for what lum only partly owns: zsh, K1 and macOS settings. It has the same commands, and `lum setup list` says how much of each is lum's:

| Name | Ownership | What it does | Runs on |
| --- | --- | --- | --- |
| `zsh` | partial | writes lum's block in `.zprofile` and `.zshrc`: the environment for mise's tools, VS Code as the editor, vi's keys, the [Starship](https://starship.rs) prompt and a few shortcuts | Linux and macOS |
| `disable-k1` | partial | switches K1 off, now and at every boot, so Intel e1000e ports stop damaging packets | Linux |
| `keyboard` | partial | has a key that is held down repeat, fast and after a short delay | macOS |
| `mouse` | partial | sets the speeds of the mouse, and turns pointer acceleration and natural scrolling off | macOS |
| `rosetta` | partial | installs Rosetta, which programs made for Intel Macs need | macOS on Apple Silicon |

Every setup item is listed on every system; on one it does not support it is `unavailable`, and commands fail with the reason.

- **Partial: lum leaves the rest alone.** In zsh's files only what is between `# >>> lum >>>` and `# <<< lum <<<` is lum's, and what you have after the block can change what it sets.
- **K1 (Linux).** Some Intel network ports damage the packets they receive because of K1, a power saving that puts part of the port to sleep between packets. A download at full speed hardly shows it, but games and calls lose packets. `lum setup install disable-k1` switches K1 off, now and at every boot, and `lum setup uninstall disable-k1` turns it back on. Switching asks for your sudo password, and the link drops for a few seconds. With K1 off the computer uses more power when idle. `lum setup status disable-k1` shows whether K1 is on and how many packets arrived damaged since boot. See `src/k1/README.md`.

```sh
lum setup install zsh
lum setup update                   # updates everything lum has set up
lum setup update zsh               # updates what is named
lum setup status zsh
lum setup uninstall zsh
```

`install` and `uninstall` always take a name here, since they can remove things the user added; `update` without names goes through every setup item lum has set up. `lum setup list` stays offline and counts what an install would change; `lum setup status <name>` shows the details.

Each item with changes shows its plan and asks `Apply <name>? [y/N]`, or `Uninstall <name>? [y/N]` when removing it, before doing anything. `--yes` skips the questions, and without a terminal the commands fail unless `--yes` is given; `--dry-run` shows the plan without asking.

### A new Mac

```sh
curl -fLo lum https://github.com/kitevi/lum/releases/latest/download/lum-macos-aarch64
chmod +x lum
./lum setup install zsh
./lum homebrew install   # asks for your password
./lum mise install       # installs mise itself and lum's tools
```

Then open a new terminal window for the rest. lum is in `~/.local/bin` by now, so you can delete the one you downloaded.

```sh
lum setup install keyboard mouse rosetta
lum configuration install mpv tern
```

Log out and back in for the keyboard and the mouse.

## Other commands

### Radio

List stations:

```sh
lum radio list
```

Play a station by code:

```sh
lum radio play <station>
```

Play a random station, never the one already playing:

```sh
lum radio random
```

Radio plays through `ffplay`, which comes with ffmpeg and has to be on your `PATH`; `lum mise install` installs ffmpeg.

While a station plays, a system tray icon offers a Stop/Play toggle. It needs a tray host: Windows, macOS, KDE and most Linux bars have one, and stock GNOME needs the AppIndicator extension. Without one the icon is simply absent and playback is unaffected. `lum radio status` reports `playing`, `paused` or `stopped`, and `lum radio stop` ends playback and removes the icon.

### Git identities

Manage folder-based Git author identities with SSH or declarative HTTP Basic authentication:

```sh
lum git-id init
lum git-id config-path
lum git-id sync
lum git-id status [identity]
lum git-id where
lum git-id public-key <identity>
lum git-id files
```

See `src/git_id/README.md` for config shape, plaintext-credential warnings, ownership markers, generated files, and routing behavior.

### Display (macOS)

Sharp text on monitors macOS doesn't treat as Retina, such as 27-inch 2560x1440 ones, and back to plain resolution for games. Retina screens are left alone. No helper app keeps running for HiDPI; while it is off, a tray icon of a monitor says so.

```sh
lum display on     # HiDPI at about the monitor's own size; the first time it asks for your password and a restart
lum display off    # plain resolution until you restart or log out: least GPU work, for games
lum display status # show which one is on
lum display srgb   # the sRGB color profile where none was picked; asks first
```

On Apple silicon, macOS won't do HiDPI at exactly the monitor's own size, so `on` uses the closest size under it: 2544x1431 on a 2560x1440 monitor and 1904x1071 on a 1920x1080 one. Everything looks 0.6% or 0.8% bigger than with HiDPI off, and `lum display status` shows the difference.

`lum display srgb` gives the same monitors the sRGB color profile, unless one was picked for them in System Settings > Displays > Color profile. It asks before it changes each one.

See `src/display/README.md`.

## Build from source

You need Rust installed.

```sh
git clone https://github.com/kitevi/lum.git
cd lum
cargo build --release
```

For local development installs in this repository, use:

```sh
cargo local-install   # or: make install
```

`make help` lists shortcuts for the other common cargo commands.

## License

See [`LICENSE`](LICENSE).
