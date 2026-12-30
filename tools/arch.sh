#!/usr/bin/env bash
# Turns the DEB package into one for Arch Linux: tools/arch.sh <file.deb> <folder>
set -euo pipefail
deb=$(realpath "$1") out=$(realpath "$2")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
ar x "$deb"
mkdir pkg
tar -xf data.tar.* -C pkg
version=$(tar -xOf control.tar.* --wildcards '*control' | sed -n 's/^Version: //p')
cat > pkg/.PKGINFO <<INFO
pkgname = tezgah
pkgbase = tezgah
pkgver = $version-1
pkgdesc = Shows which projects exist only on this disk
url = https://github.com/Can-5/tezgah
builddate = $(date +%s)
packager = Can-5 <Can-5@users.noreply.github.com>
size = $(du -sb pkg/usr | cut -f1)
arch = x86_64
license = MIT
depend = webkit2gtk-4.1
depend = gtk3
depend = git
INFO
tar --owner=0 --group=0 --numeric-owner -C pkg --zstd -cf "$out/tezgah-$version-1-x86_64.pkg.tar.zst" .PKGINFO usr
