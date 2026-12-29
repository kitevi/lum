# lum

`lum` is a small opinionated CLI toolbox for setting up a new machine and its shell environment variables, installing a curated set of developer tools and desktop apps, listening to internet radio stations or letting lum pick a random one, checking local Git repositories, and managing folder-based Git identities.

The most useful commands for new users are:

- `lum homebrew`, `lum mise` and `lum zsh` — give a Mac lum's apps, command-line tools and shell. Linux and Windows have some of them too. See [Setting up a machine](#setting-up-a-machine).
- `lum env` — manage API-key-style environment variables and add lum's managed tool directory to your shell `PATH`.
- `lum apps` — install and update desktop apps like mGBA on Linux, macOS and Windows, and keep their settings.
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

`lum zsh install` adds it too, with the rest of lum's [zsh configuration](#setting-up-a-machine).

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
| `deeprelay` | `DEEPRELAY_API_KEY` |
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

## Managed tools

`lum tools` installs developer tools from their GitHub releases into lum's managed binary directory. If you ran `lum env init` from your shell startup file, that directory is automatically on your `PATH`.

Available tools:

| Tool | Description | Runs on |
| --- | --- | --- |
| `blood` | Compiler for [Blood](https://blood-lang.org), a systems programming language in early pre-alpha | Linux on x86-64 and arm64, macOS 15 or newer on Apple Silicon |

Common commands:

```sh
lum tools list
lum tools install blood
lum tools status blood        # installed and latest version
lum tools update blood
lum tools sync                # install missing tools, update outdated ones
lum tools sync --dry-run
lum tools uninstall blood
```

Notes:

- A tool shows up only on the systems it is built for, so on Windows the list is empty.
- lum installs Blood's prebuilt release, a 125 MB download that takes 240 MB on disk. On x86-64 it needs a CPU with AVX2: Intel Haswell, AMD Zen or newer.
- Blood compiles your programs with Clang 16 or newer, which has to be on the system. On Linux, `blood run` and `blood test` need lld too, because GNU ld cannot link their debug builds ([blood#59](https://github.com/anomalyco/blood/issues/59)); on Arch, `sudo pacman -S clang lld`. On macOS, install the Xcode Command Line Tools.
- Update Blood with lum: `blood update` refuses a copy that its own installer did not put there. If a project pins another compiler version, Blood downloads that one itself, into `~/.blood`.
- Blood brings its own documentation for coding agents, most of which have never seen the language. `blood guide` is a short introduction, `blood guide std` covers the standard library and `blood guide list` shows every topic. The agent skill for the installed version is in `~/.local/share/lum/tools/blood/share/skill`, or `~/Library/Application Support/dev.ppowo.lum/tools/blood/share/skill` on macOS.
- Where VS Code's `code` command is on your `PATH`, Blood brings its VS Code extension too, for syntax highlighting. Blood's makers have not put it on the Marketplace; the Blood extensions there are other people's. lum installs, updates and removes it with the compiler and gives it the compiler's version. After an update, reload the VS Code windows that are open. On macOS, **Shell Command: Install 'code' command in PATH** in VS Code sets the command up.

## Desktop apps

`lum apps` installs desktop apps from their upstream releases on Linux, macOS and Windows, per user and without admin rights, and keeps a few of their settings at lum's values.

Available apps:

| App | Description | Settings lum keeps |
| --- | --- | --- |
| `mgba` | Game Boy Advance emulator | `updateAutoCheck=0`, since lum does the updating |
| `octomac` | OctoWoW launcher (OctoMacLauncher), macOS on Apple Silicon only | None: its settings live in user defaults |
| `snes9x` | Super Nintendo emulator | On Windows, saves go to `~\ROMs` instead of the program folder |

Where things go:

| | Linux | macOS | Windows |
| --- | --- | --- | --- |
| App | `~/.local/share/lum/apps/<app>` | `~/Applications/lum/<App>.app` | `%LOCALAPPDATA%\Programs\lum\<app>` |
| Launcher | `~/.local/share/applications/lum-<app>.desktop` | Launchpad and Spotlight | Start Menu, `lum` folder |

Common commands:

```sh
lum apps list
lum apps install mgba
lum apps status snes9x        # installed and latest version, settings
lum apps update mgba
lum apps sync
lum apps sync --dry-run
lum apps uninstall snes9x
```

Notes:

- lum sets only the settings it lists, and touches only those lines of the config file. Everything else (controls, BIOS paths, recent games) stays yours. `lum apps sync` puts a changed lum setting back.
- lum does not update an app, or change its settings, while it is running. Quit it first.
- On Linux the AppImage is unpacked, so it runs without FUSE. Snes9x's AppImage still needs glibmm 2.4 from the system; on Arch, `sudo pacman -S glibmm`.
- An app shows up only on the systems it is built for: `octomac` is not listed, synced or completed on Linux and Windows. lum's copy of OctoMacLauncher opens without the Gatekeeper steps its release notes describe. If you update it from its own Play page instead, lum's recorded version lags until the next `lum apps sync`.
- `lum apps uninstall` removes the app and its launcher, and keeps its saves. Its settings stay too, except snes9x's on Windows, which live in its program folder.
- Keep ROMs in `~/ROMs`: `lum backup create roms` backs them up with their saves, and `lum backup restore roms <code>` restores them on another machine. mGBA saves beside each ROM everywhere, and so does snes9x on Linux; on Windows lum points snes9x's saves at `~\ROMs`. Snes9x on macOS always saves to `~/Library/Application Support/Snes9x`, which that backup does not cover. Quit the emulator first.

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

Radio plays through `ffplay`, which comes with ffmpeg and has to be on your `PATH`.

While a station plays, a system tray icon offers a Stop/Play toggle. It needs a tray host: Windows, macOS, KDE and most Linux bars have one, and stock GNOME needs the AppIndicator extension. Without one the icon is simply absent and playback is unaffected. `lum radio status` reports `playing`, `paused` or `stopped`, and `lum radio stop` ends playback and removes the icon.

### Repositories

Scan a directory tree (the current one by default) for Git repository status:

```sh
lum repos scan [path]
```

By default this fetches each current branch's upstream remote before reporting ahead/behind status. Use `--offline` to compare against cached remote refs only.

Mirror configured repositories:

```sh
lum repos mirror init
lum repos mirror config-path
lum repos mirror sync
lum repos mirror status
```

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

### K1 (Linux)

Some Intel network ports damage the packets they receive because of K1, a power saving that puts part of the port to sleep between packets. A download at full speed hardly shows it, but games and calls lose packets. `lum k1` switches K1 off, at every boot too:

```sh
lum k1 status   # K1 now and at boot, and how many packets arrived damaged
lum k1 off      # off, now and at every boot
lum k1 on       # back on, and no longer switched off at boot
```

Switching asks for your sudo password, and the link drops for a few seconds. With K1 off the computer uses more power when idle. See `src/k1/README.md`.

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

### Setting up a machine

These set a machine up with lum's apps, command-line tools, zsh configuration, VS Code extension and macOS settings. Take the ones you want:

| Command | What it does | Runs on |
| --- | --- | --- |
| `lum homebrew install` | makes [Homebrew](https://brew.sh) match lum's list of apps and tools, and installs Homebrew first where there is none | macOS |
| `lum mise install` | makes [mise](https://mise.jdx.dev) match lum's list of runtimes and command-line tools, such as Node, Java, Go, Rust, ripgrep, Neovim and Claude Code | Linux, macOS and Windows |
| `lum zsh install` | writes lum's block in `.zprofile` and `.zshrc`: the environment for those tools, VS Code as the editor, vi's keys, the [Starship](https://starship.rs) prompt and a few shortcuts | Linux and macOS |
| `lum vscode install` | has Ctrl+click in VS Code go to definitions without a language server. It needs ripgrep and [Universal Ctags](https://ctags.io), and says so when one is missing | Linux, macOS and Windows |
| `lum macos keyboard` | has a key that is held down repeat, fast and after a short delay | macOS |
| `lum macos mouse` | sets the speeds of the mouse, and turns pointer acceleration and natural scrolling off | macOS |
| `lum macos rosetta` | installs Rosetta, which programs made for Intel Macs need on Apple silicon | macOS |

**`lum homebrew install` and `lum mise install` uninstall everything that is not on lum's list**, without asking. `--dry-run`, which all of them have, says beforehand what would change:

```sh
lum homebrew install --dry-run
```

A second run of any of them changes nothing. In zsh's files only what is between `# >>> lum >>>` and `# <<< lum <<<` is lum's. The rest is yours, and what you have after the block can change what it sets.

To change what lum has, change `config/` in `src/homebrew/`, `src/mise/` or `src/zsh/` and install lum again. Each of these folders, `src/vscode/` and `src/macos/` has a README.

#### A new Mac

```sh
curl -fLo lum https://github.com/kitevi/lum/releases/latest/download/lum-macos-aarch64
chmod +x lum
./lum zsh install
./lum homebrew install   # asks for your password
./lum mise install
```

Then open a new terminal window for the rest. lum is in `~/.local/bin` by now, so you can delete the one you downloaded.

```sh
lum macos keyboard
lum macos mouse
lum macos rosetta
lum dotfiles install mpv
lum dotfiles install tern
```

Log out and back in for the keyboard and the mouse.

### Dotfiles

`lum dotfiles` keeps the configuration of [mpv](https://mpv.io) and the [Tern](https://stencil.so/tern) terminal exactly as lum has it, whatever was there before. It does not install the apps; on a Mac `lum homebrew install` does.

**An install replaces the whole configuration.** Settings, keys, scripts, themes and plugins that lum does not have are deleted, without asking and without a copy. `--dry-run` lists them first. What an app keeps for itself, such as history and sessions, stays.

```sh
lum dotfiles install mpv --dry-run   # what would be deleted, installed and updated
lum dotfiles install mpv             # safe to repeat, and brings the newest scripts
lum dotfiles status                  # whether each app has lum's configuration
lum dotfiles status mpv              # what differs
lum dotfiles uninstall mpv           # deletes the configuration, back to mpv's defaults
lum dotfiles config-path mpv
```

- **mpv** (Linux and macOS) gets uosc and thumbfast for video, SponsorBlock for YouTube, and for images an image mode with nsxiv's keys and a thumbnail gallery. Open an image and the folder's images are in the playlist: `n` and `p` go through them and `Enter` opens the gallery. Videos keep mpv's and uosc's keys. Image mode needs mpv 0.40 or newer, the gallery ffmpeg and SponsorBlock Python 3. The scripts come from GitHub at their newest commits, so another install updates them. See `src/dotfiles/mpv/README.md`.
- **Tern** (Linux, macOS and Windows) gets the GitHub Light Colorblind theme, three small plugins and the DMCA Sans Serif font, with most of what Tern adds to a plain terminal turned off. Install it in a Tern window, and every open one takes the settings over. A newly installed font shows after `tern restart`, which keeps your programs running. See `src/dotfiles/tern/README.md`.

To change a setup, change the app's `config/` in `src/dotfiles/` and install lum again. See `src/dotfiles/README.md`.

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
