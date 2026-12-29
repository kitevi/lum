# `lum dotfiles install zsh` writes this block anew. The rest of the file is yours, and what comes
# after the block can change what it sets.

# The environment. lum's block in .zshrc reads this file too, in a shell that is not a login shell.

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

# Runtimes and tools: `lum dotfiles install mise` has a list of them.
if command -v mise >/dev/null 2>&1; then
	eval "$(mise activate zsh)"
fi

# Go's workspace, in a hidden folder. GOBIN is Go's own default for it, but unless it is set, mise
# points it into its copy of Go, and what `go install` put there goes with the next update.
export GOPATH="$HOME/.go"
export GOBIN="$GOPATH/bin"
export GOMODCACHE="$GOPATH/pkg/mod"
path=("$GOBIN" $path)
# Experiments of Go, some of them on by default by now. Go stops with an error at a name it does not
# know.
export GOEXPERIMENT=newinliner,greenteagc,runtimefreegc,sizespecializedmalloc,randomizedheapbase64,heapminimum512kib

# npm does not run the install scripts of packages, a common way in for malicious ones.
export NPM_CONFIG_IGNORE_SCRIPTS=true
