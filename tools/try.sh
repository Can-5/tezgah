#!/usr/bin/env bash
# Starts the built program, looks whether it stays open, and takes a picture: tools/try.sh <program> <picture.png>
# For CI only: it writes Tezgâh's settings, so that the window shows real projects.
set -euo pipefail
[ "${CI:-}" = true ] || { echo "only for CI" >&2; exit 1; }
program=$1 picture=$2 id=io.github.can5.tezgah
work=$RUNNER_TEMP/projeler
mkdir -p "$work/deniz/target/debug" "$work/fener"
echo '[package]' > "$work/deniz/Cargo.toml"
head -c 5000000 /dev/zero > "$work/deniz/target/debug/deniz"
echo 1 > "$work/fener/main.py"
git -C "$work/fener" init -q
case $(uname) in
  Darwin) settings=$HOME/Library/Application\ Support/$id ;;
  Linux) settings=$HOME/.config/$id ;;
  *) settings=$(cygpath "$APPDATA")/$id; work=$(cygpath -m "$work") ;;
esac
mkdir -p "$settings"
printf '{"roots": ["%s"], "language": "en"}' "$work" > "$settings/settings.json"
"$program" > try.log 2>&1 &
pid=$!
sleep 15
cat try.log
kill -0 $pid || { echo "the program ended by itself" >&2; exit 1; }
case $(uname) in
  Darwin) screencapture -x "$picture" ;;
  Linux) import -window root "$picture" ;;
  *) powershell -Command "Add-Type -AssemblyName System.Windows.Forms, System.Drawing; \$s = [Windows.Forms.Screen]::PrimaryScreen.Bounds; \$b = New-Object Drawing.Bitmap \$s.Width, \$s.Height; [Drawing.Graphics]::FromImage(\$b).CopyFromScreen(\$s.Location, [Drawing.Point]::Empty, \$s.Size); \$b.Save('$(cygpath -w "$picture")')" ;;
esac
kill $pid
echo "it stays open"
