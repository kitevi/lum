# Fonts

lum installs fonts from a hardcoded catalog into the current user's font directory. The commands are those of [`lum packages`](../items/README.md).

lum does not know which version of a font is there, so one that is installed counts as up to date. `install --force` fetches it again.

## Storage

Each font gets a directory of its own, named in the catalog, under the user font directory:

- macOS: `~/Library/Fonts`
- Linux: `$XDG_DATA_HOME/fonts`, or `~/.local/share/fonts`
- Windows: `%LOCALAPPDATA%\Microsoft\Windows\Fonts`

That directory existing is what makes a font installed; there is no state file.

## Install

`install` downloads the font's zip and extracts its `.ttf` files flat, skipping the catalog's `excluded_files`; an archive without any fails. The download and the files are staged in a temporary directory beside the destination and only replace an existing copy once both succeeded, so a failed reinstall keeps the old one. Install and uninstall then run `fc-cache` on Linux and macOS, best effort.

`LUM_FONT_TEST_ARTIFACT_<NAME>` (the font name upper-cased, `-` as `_`) replaces the download URL, for tests.

## Catalog

`CATALOG` in `catalog.rs` lists the fonts; today that is `dmca-sans-serif`. Its archive also carries Arial and Tahoma alias files, which `excluded_files` leaves out so that fontconfig does not prefer them over the real Windows fonts.
