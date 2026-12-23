#!/bin/sh
# Install the CLI using Cargo's user directory. No elevated permissions.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
bin=${CARGO_INSTALL_ROOT:-${CARGO_HOME:-"$HOME/.cargo"}}/bin
# --force replaces a program that Cargo did not install, such as a link to a build.
cargo install --force --locked --path "$root/tools/rnkit" --root "${bin%/bin}"
case ":${PATH:-}:" in
  *":$bin:"*) ;;
  *)
    case "${SHELL##*/}" in
      zsh) profile=${ZDOTDIR:-$HOME}/.zshrc ;;
      bash) profile="$HOME/.bashrc"
            if [ "$(uname -s)" = Darwin ]; then profile="$HOME/.bash_profile"; fi ;;
      sh|dash) profile="$HOME/.profile" ;;
      *) printf 'Add %s to your shell PATH.\n' "$bin"; exit 0 ;;
    esac
    escaped=$(printf '%s' "$bin" | sed "s/'/'\\\\''/g")
    line="export PATH='$escaped':\$PATH"
    if ! grep -Fqx "$line" "$profile" 2>/dev/null; then
      printf '\n# Rust Native Kit CLI\n%s\n' "$line" >> "$profile"
    fi
    printf 'Open a new terminal or run %s\n' "$line"
    ;;
esac
"$bin/rnkit" --version
