# VS Code Finds Definitions with an Extension of lum's Own

## Status

Accepted. Builds on ADR-0047, which installs an extension that is not on the Marketplace, and ADR-0051, which gives what sets a machine up commands of its own.

## Context

Agents write most of the code now, and with that the language servers went from VS Code: one for each language, to install, to start and to feed with memory. One thing was missed after that, Ctrl+click on a name while reading.

ctags finds where things are defined, in well over a hundred languages. Extensions for it, such as CTags Companion, read a `tags` file, which has to be made again after every change, and agents change files all the time. ctags also leaves out most local variables. Defhop needs no `tags` file, but it is for Java only, and keeps an index and an engine running.

## Decision

- **lum has an extension of its own, Ctagapult**: one file of JavaScript, without dependencies and without a build.
- **`lum vscode install` installs it**, as ADR-0047 does with Blood's. It is not on the Marketplace, which wants a Microsoft account for something only lum's machines use.
- **There is no index.** On a click, ripgrep finds the files with the word in them and ctags parses only those. That takes about 15 ms in a small repository, and mostly 20 ms to 100 ms in one with 700 Java files. Nothing runs between two clicks, and nothing is ever out of date.
- **Regular expressions find the variables**, in the file itself. Without them 31% of clicks lead straight to the right place, with them 97%.
- **What stands around the word decides between several definitions**: what is before the dot and the type it was declared with, whether it is a call, and what the file imports. Only after that a definition in the same file or folder wins. A version that went by file and folder alone was some 35 lines shorter, but led only 86% of clicks straight to the right place, and 4% somewhere else or nowhere.
- **It searches the repository of the file, not the open folder.** `code --goto`, which Tern runs for a path in the terminal, opens a file in the window used last, whatever that one has open.
- **ripgrep and ctags are the machine's.** lum does not install them for it. The extension says which one is missing, and only when a click needs it.
- **VS Code is the record.** The version is made from the extension's files, so VS Code says itself whether it has the one lum has.
- **It finds definitions only.** References and Blood, which ctags does not know, are left out for now.

## Consequences

- It goes by names, so it can be wrong. Compared with what the compilers say, on 2,414 names in five repositories of Java, Go and Rust, 97% led straight to the definition, 3% to a list with it, and 0.5% somewhere else or nowhere. In open source projects that last figure was 1.3% for Go and 5.7% for Rust.
- What is left needs a language server: in `a.b().c` nothing says what `b` returns. More rules are not worth it.
- About half of the Rust misses come from ctags, which stops reading in the middle of about 1% of Rust files.
- For JSP there was no compiler to compare with. Of 120 clicks, 51 led to one place, 55 to a list of up to five, 4 to a longer one and 10 nowhere.
- Of 663 names from libraries, 61 led to something in the repository that has the same name. The others led nowhere.
- lum has some 120 lines of JavaScript to maintain, although it prefers dependencies over code of its own. Once an extension does the same without an index, this one can go.
- No test in lum covers what it finds.
- On a Mac, `lum homebrew install` uninstalls Universal Ctags for as long as it is not on lum's list.
