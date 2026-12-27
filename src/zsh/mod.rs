//! `lum zsh`: lum's block in zsh's startup files. The rest of both files is the user's. See
//! `README.md` and ADR-0051.

use std::{env, fs};

use anyhow::{Context, Result, ensure};

use crate::{
    cli::ZshCommand,
    git_id::artifacts::read_optional,
    paths::{home_path, zsh_config_dir},
};

const BEGIN: &str = "# >>> lum >>>";
const END: &str = "# <<< lum <<<";

const BLOCKS: [(&str, &str); 2] = [
    (".zprofile", include_str!("config/.zprofile")),
    (".zshrc", include_str!("config/.zshrc")),
];

pub fn run(command: ZshCommand) -> Result<()> {
    ensure!(
        !cfg!(windows),
        "lum zsh is only supported on Linux and macOS"
    );
    match command {
        ZshCommand::Install { dry_run } => install(dry_run),
    }
}

fn install(dry_run: bool) -> Result<()> {
    install_lum(dry_run)?;
    let mut changed = false;
    for (name, block) in BLOCKS {
        let file = zsh_config_dir()?.join(name);
        let shown = file.display();
        let there = read_optional(&file).with_context(|| format!("failed to read {shown}"))?;
        let text = with_block(&there, block).with_context(|| format!("failed to edit {shown}"))?;
        if text == there {
            println!("\u{2022} {shown}: up to date");
        } else if dry_run {
            println!("\u{2022} {shown}: would update");
        } else {
            fs::create_dir_all(zsh_config_dir()?)
                .and_then(|()| fs::write(&file, text))
                .with_context(|| format!("failed to write {shown}"))?;
            println!("\u{2713} Updated {shown}");
            changed = true;
        }
    }
    if changed {
        println!("Note: open a new shell to use it. Those that are open keep what they had.");
    }
    Ok(())
}

/// Put lum where the block has it on `PATH`, since the block runs it. One that is there, or
/// elsewhere on `PATH`, stays the one it is.
fn install_lum(dry_run: bool) -> Result<()> {
    let lum = home_path(".local/bin/lum")?;
    let shown = lum.display();
    if lum.exists() || which::which("lum").is_ok() {
        return Ok(());
    }
    if dry_run {
        println!("\u{2022} {shown}: would install");
        return Ok(());
    }
    fs::create_dir_all(home_path(".local/bin")?)
        .and_then(|()| fs::copy(env::current_exe()?, &lum))
        .with_context(|| format!("failed to install {shown}"))?;
    println!("\u{2713} Installed {shown}");
    Ok(())
}

/// `text` with lum's block as it should be: where it is, or else first, so that what the user has
/// can change what it sets.
fn with_block(text: &str, block: &str) -> Result<String> {
    let block = format!("{BEGIN}\n{block}{END}\n");
    let Some((before, rest)) = text.split_once(BEGIN) else {
        ensure!(
            !text.contains(END),
            "it has `{END}` without `{BEGIN}`; fix the file by hand"
        );
        let gap = if text.is_empty() { "" } else { "\n" };
        return Ok(format!("{block}{gap}{text}"));
    };
    let (_, after) = rest
        .split_once(END)
        .with_context(|| format!("it has `{BEGIN}` without `{END}`; fix the file by hand"))?;
    let after = after.strip_prefix('\n').unwrap_or(after);
    Ok(format!("{before}{block}{after}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_block_is_replaced_where_it_is_and_goes_first_where_it_is_not() {
        let block = "# >>> lum >>>\nnew\n# <<< lum <<<\n";
        for (text, wanted) in [
            ("", block.to_owned()),
            ("mine\n", format!("{block}\nmine\n")),
            ("no newline", format!("{block}\nno newline")),
            (
                "above\n# >>> lum >>>\nold\nolder\n# <<< lum <<<\nbelow\n",
                format!("above\n{block}below\n"),
            ),
            ("# >>> lum >>>\n# <<< lum <<<", block.to_owned()),
        ] {
            assert_eq!(with_block(text, "new\n").unwrap(), wanted, "{text:?}");
            assert_eq!(with_block(&wanted, "new\n").unwrap(), wanted, "{text:?}");
        }
        for damaged in ["# >>> lum >>>\nmine\n", "mine\n# <<< lum <<<\n"] {
            assert!(with_block(damaged, "new\n").is_err(), "{damaged:?}");
        }
    }
}
