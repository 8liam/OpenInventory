#!/bin/sh
# Collects what every package has to carry: our licence, the credits, the licences of the parts we
# name in them, and those of every crate in the program.
#
#   notices.sh <rust-crates.html from cargo-about> <folder>
set -eu
crates=$1
folder=$2
root=$(cd "$(dirname "$0")/../../.." && pwd)

mkdir -p "$folder/licenses"
cp "$root/CREDITS.md" "$root/LICENSE" "$root/NOTICE" "$folder/"
cp "$root"/licenses/*.txt "$folder/licenses/"
cp "$crates" "$folder/licenses/rust-crates.html"

# Every font in the program has its licence here.
for font in "$root"/crates/ui/assets/fonts/*.ttf; do
  case "$(basename "$font")" in
    Inter-*) licence=inter ;;
    JetBrainsMono-*) licence=jetbrains-mono ;;
    Newsreader-*) licence=newsreader ;;
    *) echo "No licence is known for $font" >&2 && exit 1 ;;
  esac
  grep -q "SIL OPEN FONT LICENSE" "$folder/licenses/$licence.txt"
done
