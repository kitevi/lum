//! `zsh`: lum's block in its startup files. The rest of both files is the user's. See `README.md`.

use std::{env, fs, path::PathBuf};

use anyhow::{Context, Result, bail, ensure};

use crate::{
    git_id::artifacts::read_optional,
    items::{DELETE, INSTALL, Intent, Item, NOT_INSTALLED, Ownership, Plan, Run, State, UPDATE},
    paths::{home_path, zsh_config_dir},
};

pub(crate) struct Zsh;

const NO_ZSH: &str = "zsh is not on PATH; install it with your package manager";

const BEGIN: &str = "# >>> lum >>>";
const END: &str = "# <<< lum <<<";

const BLOCKS: [(&str, &str); 2] = [
    (".zprofile", include_str!("config/.zprofile")),
    (".zshrc", include_str!("config/.zshrc")),
];

impl Item for Zsh {
    fn name(&self) -> &'static str {
        "zsh"
    }

    fn category(&self) -> &'static str {
        "config"
    }

    fn description(&self) -> &'static str {
        "Environment, editor, prompt and shortcuts, in a block of .zprofile and .zshrc"
    }

    fn ownership(&self) -> Ownership {
        Ownership::Partial
    }

    fn platform_unavailable(&self) -> Option<String> {
        unsupported_platform()
    }

    fn state(&self) -> Result<State> {
        if let Some(reason) = unsupported_platform() {
            return Ok(State::Unavailable(reason));
        }
        if crate::homebrew::program("zsh").is_none() {
            return Ok(State::Unavailable(NO_ZSH.into()));
        }
        let files = startup_files()?;
        Ok(if files.iter().all(|file| file.text == file.without) {
            State::NotInstalled
        } else if files.iter().all(|file| file.text == file.with) {
            State::Installed
        } else {
            State::Outdated
        })
    }

    fn plan(&'static self, _intent: Intent, _force: bool) -> Result<Plan> {
        if let Some(reason) = unsupported_platform() {
            bail!(reason);
        }
        ensure!(crate::homebrew::program("zsh").is_some(), NO_ZSH);
        let files = startup_files()?;
        let mut plan = Plan::new();
        install_lum(&mut plan)?;
        for file in files.iter().filter(|file| file.text != file.with) {
            let path = file.path.clone();
            let with = file.with.clone();
            plan.step(UPDATE, path.display().to_string(), move |_| {
                write_startup(&path, &with)
            });
        }
        plan.follow_up(NEW_SHELL);
        Ok(plan)
    }

    fn uninstall(&self, run: &mut Run) -> Result<()> {
        if let Some(reason) = unsupported_platform() {
            bail!(reason);
        }
        let files = startup_files()?;
        for file in files.iter().filter(|file| file.text != file.without) {
            let block = format!("lum's block in {}", file.path.display());
            run.step(DELETE, block, || file.write(&file.without))?;
        }
        ensure!(run.changed, NOT_INSTALLED);
        run.follow_up(NEW_SHELL);
        Ok(())
    }
}

const NEW_SHELL: &str = "Open a new shell for it. Those that are open keep what they had.";

fn unsupported_platform() -> Option<String> {
    cfg!(windows).then(|| "only supported on Linux and macOS".into())
}

/// One of zsh's startup files.
struct Startup {
    path: PathBuf,
    /// What is in it.
    text: String,
    /// The same with lum's block as it should be.
    with: String,
    /// The same without lum's block.
    without: String,
}

fn startup_files() -> Result<Vec<Startup>> {
    let read = |(name, block): &(&str, &str)| {
        let path = zsh_config_dir()?.join(name);
        let texts = || {
            let text = read_optional(&path)?;
            Ok((with_block(&text, block)?, without_block(&text)?, text))
        };
        let texts: Result<_> = texts();
        let (with, without, text) = texts.with_context(|| path.display().to_string())?;
        Ok(Startup {
            path,
            text,
            with,
            without,
        })
    };
    BLOCKS.iter().map(read).collect()
}

impl Startup {
    fn write(&self, text: &str) -> Result<()> {
        write_startup(&self.path, text)
    }
}

fn write_startup(path: &std::path::Path, text: &str) -> Result<()> {
    fs::create_dir_all(zsh_config_dir()?)
        .and_then(|()| fs::write(path, text))
        .with_context(|| format!("failed to write {}", path.display()))
}

/// `text` with lum's block as it should be: where it is, or else first, so that what the user has
/// can change what it sets.
fn with_block(text: &str, block: &str) -> Result<String> {
    let block = format!("{BEGIN}\n{block}{END}\n");
    let gap = if text.is_empty() { "" } else { "\n" };
    Ok(match around_block(text)? {
        Some((before, after)) => format!("{before}{block}{after}"),
        None => format!("{block}{gap}{text}"),
    })
}

/// `text` without lum's block, and without the empty line that came with one that goes first.
fn without_block(text: &str) -> Result<String> {
    Ok(match around_block(text)? {
        Some(("", after)) => after.strip_prefix('\n').unwrap_or(after).to_owned(),
        Some((before, after)) => format!("{before}{after}"),
        None => text.to_owned(),
    })
}

/// What comes before and after lum's block, if there is one.
fn around_block(text: &str) -> Result<Option<(&str, &str)>> {
    let Some((before, rest)) = text.split_once(BEGIN) else {
        ensure!(
            !text.contains(END),
            "it has `{END}` without `{BEGIN}`; fix the file by hand"
        );
        return Ok(None);
    };
    let (_, after) = rest
        .split_once(END)
        .with_context(|| format!("it has `{BEGIN}` without `{END}`; fix the file by hand"))?;
    Ok(Some((before, after.strip_prefix('\n').unwrap_or(after))))
}

/// Put lum where the block has it on `PATH`, since the block runs it. One that is there, or
/// elsewhere on `PATH`, stays the one it is.
fn install_lum(plan: &mut Plan) -> Result<()> {
    let lum = home_path(".local/bin/lum")?;
    if lum.exists() || which::which("lum").is_ok() {
        return Ok(());
    }
    let what = lum.display().to_string();
    plan.step(INSTALL, what, move |_| {
        fs::create_dir_all(home_path(".local/bin")?)
            .and_then(|()| fs::copy(env::current_exe()?, &lum))
            .with_context(|| format!("failed to install {}", lum.display()))?;
        Ok(())
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_block_is_replaced_where_it_is_and_goes_first_where_it_is_not() {
        let block = "# >>> lum >>>\nnew\n# <<< lum <<<\n";
        for (text, wanted, without) in [
            ("", block.to_owned(), ""),
            ("mine\n", format!("{block}\nmine\n"), "mine\n"),
            ("no newline", format!("{block}\nno newline"), "no newline"),
            (
                "above\n# >>> lum >>>\nold\nolder\n# <<< lum <<<\nbelow\n",
                format!("above\n{block}below\n"),
                "above\nbelow\n",
            ),
            ("# >>> lum >>>\n# <<< lum <<<", block.to_owned(), ""),
        ] {
            assert_eq!(with_block(text, "new\n").unwrap(), wanted, "{text:?}");
            assert_eq!(with_block(&wanted, "new\n").unwrap(), wanted, "{text:?}");
            assert_eq!(without_block(text).unwrap(), without, "{text:?}");
            assert_eq!(without_block(&wanted).unwrap(), without, "{text:?}");
        }
        for damaged in ["# >>> lum >>>\nmine\n", "mine\n# <<< lum <<<\n"] {
            assert!(with_block(damaged, "new\n").is_err(), "{damaged:?}");
        }
    }
}
