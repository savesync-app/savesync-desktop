#!/usr/bin/env bash
# Packs the Linux build: scripts/package-linux.sh BINARY OUT.tar.gz
# The tarball holds one folder, savesync-desktop/, with a usr tree: the program, its desktop entry,
# its icon and the license. linux/install.sh and the AUR package savesync-desktop-bin use it.
set -euo pipefail
cd "$(dirname "$0")/.."

bin=${1:?usage: package-linux.sh BINARY OUT.tar.gz}
out=${2:?usage: package-linux.sh BINARY OUT.tar.gz}
id=app.savesync.SaveSync

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
root=$stage/savesync-desktop/usr
install -Dm755 "$bin" "$root/bin/savesync-desktop"
install -Dm644 "linux/$id.desktop" "$root/share/applications/$id.desktop"
install -Dm644 res/logo.svg "$root/share/icons/hicolor/scalable/apps/$id.svg"
install -Dm644 LICENSE "$root/share/licenses/savesync-desktop/LICENSE"
tar --owner=0 --group=0 --numeric-owner -czf "$out" -C "$stage" savesync-desktop
echo "$out"
