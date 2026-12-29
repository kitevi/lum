# Tern's Configuration

`lum configuration install tern` sets up the [Tern](https://stencil.so/tern) terminal the same way on Linux, macOS and Windows: its settings, a theme, four plugins and the font. How the command works is in [`../README.md`](../README.md).

The configuration is changed in `config/`, not in Tern. Tern itself comes from `lum homebrew install` on a Mac, and from the package manager or its own installer elsewhere. Without `tern` on `PATH`, `install` and `update` fail before changing anything and `list` says `unavailable`.

## Config Folder

`$TERN_CONFIG_DIR`, else where Tern looks on each OS:

- Linux: `$XDG_CONFIG_HOME/tern`, or `~/.config/tern`
- macOS: `~/Library/Application Support/Tern`
- Windows: `%APPDATA%\Tern`

Configuration is what Tern reads there: `settings.json`, `themes/`, `plugins/` and `syntaxes/`. Everything else stays, since on macOS, and with `$TERN_CONFIG_DIR`, Tern keeps its own state in the same folder. lum's mark is a `Written by lum` comment in the theme; an older install's plugin manifest mark still counts.

An install also deletes what Tern saves in `settings.json` beside its options, such as agents you added and their environment, tokens included. `lum configuration status tern` names it beforehand.

## Files

| Part | What it does |
| --- | --- |
| `theme` | GitHub Light Colorblind with Ghostty's colors, which Tern does not have. Bold text keeps the normal colors, and the cards Tern pins over the terminal when a program in another tab waits or ends are hidden. |
| `settings` | see below |

## Plugins

| Plugin | What it does |
| --- | --- |
| `always-a-tab` | opens a new tab when the last one closes; not twice within a second, or a shell that ends as it starts would be started without end |
| `drop-into-app` | types the path of a file dropped near a pane's edge into the program running there, where Tern would open the file beside it; only in a tab with a single pane, and not for a name with control characters, which could run a command at a prompt |
| `ssh-colors` | tints a pane red while `ssh` is connected to a `PROD-` host, green for a `TEST-` one; Tern does not show the background color a shell asks for (OSC 11) |
| `open-in-vscode` | opens Ctrl-clicked file links in VS Code at the linked line instead of Tern's editor; other opens stay in Tern, and a machine without `code` on `PATH` falls back to Tern's editor |

Each plugin's files are in `config/plugins/<id>/` as a package with a `plugin.toml`. Tern must be new enough to have `tern plugin list`, `install` and `remove`. lum does not write them into the config folder directly: it stages the package in a temporary folder and runs `tern plugin install <dir> --force`, which copies it to `plugins/<id>` and reloads Tern. `tern plugin list --json` tells which plugins Tern has, and lum compares the installed files with its own to find missing or changed plugins. Extra plugins are removed with `tern plugin remove <id>`; stray files and links in the plugins folder are deleted directly. Tern loads, orders and reloads the plugins itself.

## Font

`font_family` is `DMCA Sans Serif, Menlo, Consolas`. Tern draws with the first one it finds and has a font of its own after them, so where DMCA Sans Serif is missing, macOS gets Menlo, Windows Consolas and Linux Tern's own.

`install` gets DMCA Sans Serif with Fontist, through mise:

```sh
mise exec -- fontist install "DMCA Sans Serif" --location user --update-fontconfig
```

Fontist is the Ruby gem `gem:fontist` on lum's mise list, so `lum mise install` must have installed Ruby and Fontist first. `lum font` runs the same command on its own. lum sets `MISE_AUTO_INSTALL=false`, so a missing Fontist fails instead of being installed behind `lum mise`'s back. When the font does not install, `install` says so and goes on. Tern looks for fonts only when it starts, so a new one needs a `tern restart`.

## Settings

Tern saves only what differs from its defaults, so `config/settings.json` is the changes to a new Tern, the same on every OS:

| Setting | Tern's default | lum's |
| --- | --- | --- |
| `theme`, `theme_light` | as the system, Tern's own | always light, the theme above |
| `material` | see-through | solid |
| `font_family` | Tern's own | see above |
| `font_size`, `ui_font_size` | 13 for both | 16 in the terminal, 13 around it |
| `scroll_speed` | 100 | 133 |
| `smooth_scroll` | on | off: a wheel step draws one frame, not a glide of them |
| `reduce_motion` | as the system | on: Tern's animations for a working agent (progress line, tab icon and title) redraw the window 60 times a second |
| `link_click`, `link_target` | a click opens a link in Tern | Ctrl-click (`⌘` on macOS) opens it in the browser |
| `github_links` | pull requests, issues and Actions runs open as Tern's own blocks | off |
| `new_tabs` | start in the current folder | start in the home folder |
| `native_prompt` | the shell's prompt becomes a bar of Tern's | off |
| `command_lenses`, `native_surfaces` | output of `git`, `ls` and others is drawn as Tern's own views | off, plain text |
| `agents.auto_acp` | asks once | off: `claude`, `codex` and others keep their own interface |
| `agents.notify_turn_finished` | off | on: a notification when one ends its turn |
| `carly.heartbeat` | every 30 minutes | off |
| `lsp.enabled`, `files.online` | on | off: no language servers, no online lookups for data files |
| `git.auto_fetch_minutes` | 5 | off |
| `share_sessions`, `crash_reports` | on | off |
| `tray_icon` | on | off: the icon is a process of its own, of about 58 MB |
| `auto_update`, `update_tools`, `whats_new` | on | off, on every OS: Tern updates when you check for updates in it, or through the package manager |

Shortcuts are Tern's own.

A `settings.json` that is damaged or holds no settings counts as an empty one, as it does for Tern.

To learn what a setting is called, change it in Tern, and `lum configuration status tern` names it. The next install deletes it unless it is in `config/settings.json` by then.

### Open Windows

Every open window has the settings in memory and writes all of them with its next change, which would undo lum's. So `install` and `uninstall`, run in a Tern window, have every window take them over. `install` does so even when the file was right already, since a window may be older than it.

`tern ctl` reaches only the window lum runs in. That one reads the file again (`reload_config`) and then sets its material to what it already is (`style`): this makes it save, and the other windows follow a save. While it is out of sight it answers only when it is next drawn, so lum waits 3 seconds at most.

Outside Tern lum reaches no window. After a change it then names `tern restart`, which opens every window again and keeps the programs in them running. lum never runs that itself. Themes load by themselves, and `tern plugin install` and `tern plugin remove` reload the plugins through Tern.

## Left Out

lum changes nothing outside Tern's config folder but the font. Starting Tern at login, making it the default terminal, the file types it opens and the two questions of a first start (sign in, install omp) stay with the user.

## Tests

What Tern makes of the files has no test. It was tried by hand on Linux with Tern 1.0.2 and 1.0.4, and not yet on macOS or Windows. That took a second Tern with `HOME`, `XDG_RUNTIME_DIR`, `TERN_CONFIG_DIR` and `TERN_DAEMON_SOCKET` in a scratch folder. The tests use a `tern` stand-in for `plugin list`, `install` and `remove`. Two things still reach out of a real Tern:

- A lum started from a real Tern window reloads that one, unless `TERN_PANE` is unset.
- The second Tern gives its shells the real `HOME` back, so a lum started in them installs the font for real, unless Tern's `shell` setting names a script that sets another `HOME` first.
