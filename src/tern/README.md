# Tern Subcommand

`lum tern` sets up the [Tern](https://stencil.so/tern) terminal the same way on Linux, macOS and Windows: its settings, a theme, three plugins and the font. It does not install Tern itself, and says so when `tern` is not on `PATH`.

The setup is changed in `config/`, not in Tern. `install` puts lum's version over whatever differs, without asking.

## CLI Shape

```sh
lum tern install [--dry-run]
lum tern status
lum tern uninstall
lum tern config-path
```

- `install` writes the theme and the plugins into Tern's config folder, puts lum's settings over the ones in `settings.json`, has the open windows take them over, and last installs the font as `lum fonts` does. Run again, it changes nothing.
- `--dry-run` prints what would change and writes nothing.
- `status` prints the config folder, how each part stands and the settings `install` would change. `Only here` names the settings, themes and plugins lum does not have. It leaves out the values of settings, since Tern keeps the environment of agents there, tokens included. It exits 0 whatever it finds.
- `uninstall` removes lum's settings, theme and plugins, so that Tern is as it comes. The font stays, and so does everything lum does not have.
- `config-path` prints the config folder.

There is no `update`: lum carries everything but the font, so a newer lum is the update.

## Config Folder

`$TERN_CONFIG_DIR`, else where Tern looks on each OS:

- Linux: `$XDG_CONFIG_HOME/tern`, or `~/.config/tern`
- macOS: `~/Library/Application Support/Tern`
- Windows: `%APPDATA%\Tern`

## Parts

`config/` holds the files as they lie in Tern's folder, and `PARTS` in `mod.rs` lists them. They are built into lum.

| Part | What it does |
| --- | --- |
| `theme` | GitHub Light Colorblind with Ghostty's colors, which Tern does not have. Bold text keeps the normal colors, and the cards Tern pins over the terminal when a program in another tab waits or ends are hidden. |
| `always-a-tab` | opens a new tab when the last one closes; not twice within a second, or a shell that ends as it starts would be started without end |
| `drop-into-app` | types the path of a file dropped near a pane's edge into the program running there, where Tern would open the file beside it; only in a tab with a single pane, and not for a name with control characters, which could run a command at a prompt |
| `ssh-colors` | tints a pane red while `ssh` is connected to a `PROD-` host, green for a `TEST-` one; Tern does not show the background color a shell asks for (OSC 11) |

A part is `installed`, `outdated` (a file is missing or not the same as lum's) or `not installed`. lum compares the files and keeps no record of what it installed (ADR-0048). A plugin's folder may still have a file from an older lum; it does nothing there, since Tern runs what the manifest names, and `uninstall` removes the whole folder. Where a theme or plugin is a link, lum replaces or removes the link and leaves alone what it points to.

## Font

`font_family` is `DMCA Sans Serif, Menlo, Consolas`. Tern draws with the first one it finds and has a font of its own after them, so where DMCA Sans Serif is missing, macOS gets Menlo, Windows Consolas and Linux Tern's own. `install` gets DMCA Sans Serif through `lum fonts`; when that fails it says so and goes on. Tern looks for fonts only when it starts, so a new one needs a `tern restart`.

## Settings

lum owns the keys in `config/settings.json`, the same on every OS, and leaves all others alone. Tern saves only what differs from its defaults, so these are the changes to a new Tern:

| Setting | Tern's default | lum's |
| --- | --- | --- |
| `theme`, `theme_light` | as the system, Tern's own | always light, the theme above |
| `material` | see-through | solid |
| `font_family` | Tern's own | see above |
| `font_size`, `ui_font_size` | 13 for both | 16 in the terminal, 13 around it |
| `scroll_speed` | 100 | 133 |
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
| `auto_update`, `update_tools`, `whats_new` | on | off, on every OS: Tern updates when you check for updates in it, or through the package manager |

Shortcuts stay Tern's own: `keymap` and `keybinds` are `null`, which keeps a setting at Tern's default and takes it out of Tern's file.

`install` reads the whole file, puts lum's keys over it and writes it back (ADR-0048). A file that is not a JSON object, which Tern would ignore and write over, is kept as `settings.json.damaged`.

### Open Windows

Every open window has the settings in memory and writes all of them with its next change, which would undo lum's. So `install` and `uninstall`, run in a Tern window, have every window take them over. `install` does so even when the file was right already, since a window may be older than it.

`tern ctl` reaches only the window lum runs in. That one reads the file again (`reload_config`) and then sets its material to what it already is (`style`): this makes it save, and the other windows follow a save. While it is out of sight it answers only when it is next drawn, so lum waits 3 seconds at most.

Outside Tern lum reaches no window. After a change it then names `tern restart`, which opens every window again and keeps the programs in them running. lum never runs that itself. Themes and plugins load by themselves.

## Changing the Setup

Change `config/`, run `cargo local-install`, then `lum tern install`. To learn what a setting is called, change it in Tern, and `lum tern status` names it. Whatever goes into `config/` is public.

- To stop setting something, make it `null`, which takes it off every machine. A setting that is only deleted from `config/settings.json` stays where it was installed.
- A new theme or plugin also goes into `PARTS`; a test fails when `PARTS` misses a file. One that lum no longer has stays where it was installed, until you delete it.

What stays behind shows under `Only here`.

## Left Out

lum changes nothing outside Tern's config folder but the font. Starting Tern at login, making it the default terminal, the file types it opens and the two questions of a first start (sign in, install omp) stay with the user.

## Tests

Integration tests in `tests/tern_cli.rs` run on Linux and macOS without Tern or network access. `TERN_CONFIG_DIR` and the XDG variables keep everything in a temporary folder, `LUM_FONT_TEST_ARTIFACT_DMCA_SANS_SERIF` (see `src/fonts/README.md`) names a file that does not exist, and `sh` stands in for `tern`.

What Tern makes of the files has no test. It was tried by hand on Linux with Tern 1.0.2 and 1.0.4, and not yet on macOS or Windows. That took a second Tern with `HOME`, `XDG_RUNTIME_DIR`, `TERN_CONFIG_DIR` and `TERN_DAEMON_SOCKET` in a scratch folder. Two things still reach out of it:

- A lum started from a real Tern window reloads that one, unless `TERN_PANE` is unset.
- The second Tern gives its shells the real `HOME` back, so a lum started in them installs the font for real, unless Tern's `shell` setting names a script that sets another `HOME` first.
