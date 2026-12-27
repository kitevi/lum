# Written by lum: `lum dotfiles install zsh` puts its own version back over any change.

# A shell that is not a login shell has not read .zprofile.
[[ -o login ]] || source "${ZDOTDIR:-$HOME}/.zprofile"

# vi, vim and nvim open VS Code. Where it is not installed, they open the first of the three that is.
# They return at once, while $EDITOR waits until the file is closed, as Git needs it to.
if command -v code >/dev/null 2>&1; then
	export EDITOR="code --wait --reuse-window"
	vi() { command code --reuse-window "$@"; }
else
	for EDITOR in nvim vim vi; do
		whence -p "$EDITOR" >/dev/null && break
	done
	export EDITOR
	vi() { command "$EDITOR" "$@"; }
fi
vim() { vi "$@"; }
nvim() { vi "$@"; }
export VISUAL="$EDITOR"

# vi's keys on the command line.
bindkey -v

if command -v starship >/dev/null 2>&1; then
	eval "$(starship init zsh)"
fi

alias e='exit'

# mise installs pi, so pi has to update itself through mise. `pi update` updates its packages too.
export PI_SELF_UPDATE_COMMAND="mise upgrade npm:@earendil-works/pi-coding-agent"
pi() {
	if [[ "$1" == "update" && "$#" -eq 1 ]]; then
		command pi update --all
	else
		command pi "$@"
	fi
}

# Update everything from Homebrew and mise.
upd() {
	if command -v brew >/dev/null 2>&1; then
		brew update --quiet &&
			brew upgrade --quiet --greedy-auto-updates &&
			brew autoremove --quiet &&
			brew cleanup --quiet --prune=all -s &&
			rm -rf "$(brew --cache)"
	fi

	if command -v mise >/dev/null 2>&1; then
		mise install --yes
		mise upgrade --yes
		mise prune --yes
	fi
}

# API keys, the tools lum installs, and completion.
eval "$(lum env init)"
