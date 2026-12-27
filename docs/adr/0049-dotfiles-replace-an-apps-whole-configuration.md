# lum dotfiles Replaces an App's Whole Configuration

## Status

Accepted. Replaces `lum mpv` and `lum tern`, whose ADR-0039 and ADR-0048 are gone. Builds on ADR-0034, which shapes the commands. ADR-0026 and ADR-0027, which own single settings and leave the rest of an app's files to the user, go on for `lum apps` and do not hold here. mise's config folder goes by the same rule under `lum mise`, and zsh's files, which the user has a part of, do not (ADR-0051).

## Context

mpv and Tern each had a command, and both worked around what they found. `lum mpv` set single lines in mpv's files, kept a record of the files it had installed and asked for `--force` before it replaced others. `lum tern` merged its settings into Tern's.

So what a machine ended up with depended on its past. A line or script from before lum stayed, and so did what lum had stopped having. And telling lum's part from the user's took much of the code: two dialects in the settings editor of `lum apps`, the record, the merge, and states to describe it all.

There is no user's part. Both setups are only ever changed in lum, and are meant to be the same on every machine.

## Decision

- **All configuration in the app's folder is lum's.** `install` replaces what differs and deletes the rest, whoever put it there, without asking or keeping a copy; `status` and `--dry-run` name it beforehand. What was there makes no difference to what is there after, and a second install changes nothing but scripts that have a newer commit.
- **What the app keeps there for itself is not configuration**, and lum never touches it: sessions, histories, the ID SponsorBlock submits under. Some of it cannot be made again. Each app says what is what. mpv writes next to nothing there, so all but a few names are configuration. Tern keeps its state in the same folder on macOS, so only the names it reads are.
- **`uninstall` deletes all configuration too**, for the app's defaults. What was there before lum is gone, so there is nothing else to go back to.
- **lum keeps no record.** It has its own files, fetches the others, and compares both with what is there.
- **lum carries its own files**, in `config/` as they lie in the app's folder. A repository of dotfiles would be one more thing to keep, and to fetch.
- **Others' code is fetched, always at the newest commit** of the default branch. A pinned one would hold every fix back until someone changes lum. Releases are no alternative: of the five repositories only uosc's has any. So every `install` is an update, and there is no command for that.
- **It comes as GitHub's archive of `HEAD`**, and lum takes only the files the catalog lists. That needs neither `git` nor GitHub's API, which allows 60 requests an hour, and lum's repository holds none of the code.
- **Nothing changes until everything is fetched**, so without the network an install of mpv fails and leaves the folder as it is. `status` goes by the newest commits too, and says `unknown` of what it cannot fetch.
- **A link is deleted, not followed**, or lum would change files outside the folder. The config folder itself may be one.
- **lum refuses a folder that holds more than the app's own**, such as the home folder: `$MPV_HOME` and `$TERN_CONFIG_DIR` can name any.
- **Tern's settings are compared by what they say**, since Tern writes the file its own way with every change. lum names a setting it does not have, and leaves out the value: Tern keeps the environment of agents there, tokens included.
- **lum writes while Tern runs, and tells its windows.** Every window has the settings in memory and would write them back. ADR-0026 wants the app closed, but lum is mostly run in the terminal it is setting up. So it has the windows read the file again, through `tern ctl`, and on every install, since a window may be older than a file that is already right.
- **lum never restarts Tern.** `tern restart` would do the same from anywhere, and the programs in Tern go on, but it closes and opens every window. lum only names it, after a new font or when it reached no window.
- **One group for all of them**, `lum dotfiles install <app>`, since the rule is the same for each. Another app is an entry in the catalog and its files. `lum apps` is not the place: it installs apps, and mpv and Tern come from the package manager or their own installer.

## Consequences

- A change made in the app is gone with the next install. To last, it goes into `src/dotfiles/<app>/config/`. What was nowhere else, such as the token of an agent added in Tern, is gone for good.
- What lum stops having goes from each machine with its next install.
- An install takes whatever upstream has at that moment, a commit it has not finished included. lum shows which commit that is, and has no way back to an older one.
- Two machines have the same scripts only when both were installed since upstream's last commit.
- Each `install` and `status` of mpv downloads some 3 MB, nearly all of it uosc.
- When a repository moves a file or goes away, no install of mpv works until lum's catalog has changed. A machine that has the files keeps them.
- After an install outside Tern, an open window can still save its old settings over lum's. `lum dotfiles status tern` shows it, and another install puts it right.
- The setups are as public as lum's repository.
- `mpv-state.json` in lum's config folder, the record of `lum mpv`, is no longer read.
