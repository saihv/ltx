#!/bin/sh
# Installs ltx for macOS or Linux: curl -fsSL https://raw.githubusercontent.com/saihv/ltx/main/install.sh | sh
set -eu
case "$(uname -m)" in
  arm64 | aarch64) cpu=aarch64 ;;
  x86_64) cpu=x86_64 ;;
  *) echo "ltx has no ready-made program for $(uname -m)" >&2; exit 1 ;;
esac
case "$(uname -s)" in
  Darwin) target=$cpu-apple-darwin ;;
  Linux) target=$cpu-unknown-linux-musl ;;
  *) echo "ltx has no ready-made program for $(uname -s)" >&2; exit 1 ;;
esac
from=${LTX_FROM:-https://github.com/saihv/ltx/releases/latest/download}
to=${LTX_TO:-$HOME/.local/bin}
new=$(mktemp -d)
trap 'rm -rf "$new"' EXIT
curl -fsSL "$from/ltx-$target.tar.gz" -o "$new/ltx.tar.gz"
tar xzf "$new/ltx.tar.gz" -C "$new"
mkdir -p "$to"
mv "$new/ltx" "$to/ltx"
echo "Installed $to/ltx"
case ":$PATH:" in *":$to:"*) ;; *) echo "Add $to to your PATH to run it as ltx" ;; esac
