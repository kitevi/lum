# Written by lum: `lum dotfiles install zsh` puts its own version back over any change.

# The environment. .zshrc reads this file too, in a shell that is not a login shell.

# A folder is on PATH once, where it came first.
typeset -U path PATH

# Homebrew, on a Mac.
for prefix in /opt/homebrew /usr/local; do
	if [ -x "$prefix/bin/brew" ]; then
		eval "$("$prefix/bin/brew" shellenv)"
		break
	fi
done
unset prefix

# lum, and other programs of your own.
path=("$HOME/.local/bin" $path)

# Runtimes and tools: lum's mise configuration has the list.
if command -v mise >/dev/null 2>&1; then
	eval "$(mise activate zsh)"
fi

# Go's workspace, in a hidden folder. GOBIN is Go's own default for it, but unless it is set, mise
# points it into its copy of Go, and what `go install` put there goes with the next update.
export GOPATH="$HOME/.go"
export GOBIN="$GOPATH/bin"
export GOMODCACHE="$GOPATH/pkg/mod"
path=("$GOBIN" $path)

# npm does not run the install scripts of packages, a common way in for malicious ones.
export NPM_CONFIG_IGNORE_SCRIPTS=true
