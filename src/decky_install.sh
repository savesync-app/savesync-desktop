#!/bin/sh
# Installs or updates SaveSync for Decky Loader. The SaveSync app runs this as root through
# pkexec, because Decky keeps its plugins in a folder only root may change.
#
#   decky_install.sh ZIP SHA256 PLUGINS USER
#
# ZIP is the plugin as the app downloaded it. It is copied to a folder only root can write to and
# checked again there, so nothing can swap it after the check. If anything fails, the plugin that
# was installed before stays.
set -eu

fail() {
  echo "$*" >&2
  exit 1
}

[ "$#" -eq 4 ] || fail "usage: decky_install.sh ZIP SHA256 PLUGINS USER"
zip=$1
sha=$2
plugins=$3
user=$4

for cmd in id getent cut mktemp sha256sum cp mv rm chown chmod grep find; do
  command -v "$cmd" >/dev/null 2>&1 || fail "$cmd is missing"
done

# pkexec says who asked for this. Trust that over the argument.
if [ -n "${PKEXEC_UID:-}" ]; then
  user=$(id -un "$PKEXEC_UID") || fail "unknown user"
fi
group=$(id -gn "$user") || fail "unknown user $user"
home=$(getent passwd "$user" | cut -d: -f6)
[ -n "$home" ] || fail "unknown user $user"
[ "$plugins" = "$home/homebrew/plugins" ] || fail "$plugins is not the plugin folder of Decky Loader"
# No links on the way, so root writes nowhere but in Decky's own folder.
{ [ -d "$plugins" ] && [ ! -L "$plugins" ] && [ ! -L "$home/homebrew" ]; } || fail "Decky Loader is not installed"
case $sha in
  "" | *[!0-9a-f]*) fail "bad checksum" ;;
esac
[ "${#sha}" -eq 64 ] || fail "bad checksum"

unpack() {
  if command -v bsdtar >/dev/null 2>&1; then
    bsdtar -xf "$1" -C "$2"
  elif command -v python3 >/dev/null 2>&1; then
    python3 -I -m zipfile -e "$1" "$2"
  elif command -v unzip >/dev/null 2>&1; then
    unzip -q "$1" -d "$2"
  else
    return 1
  fi
}

is_savesync() {
  grep -Eq '"name"[[:space:]]*:[[:space:]]*"SaveSync"' "$1"
}

work=$(mktemp -d)
target=$plugins/SaveSync
decky_was_running=false

cleanup() {
  rm -rf -- "$work" "$plugins/.SaveSync.new"
  # Still there when the swap did not finish: put the old plugin back.
  if [ -d "$plugins/.SaveSync.old" ]; then
    [ -e "$target" ] || mv -- "$plugins/.SaveSync.old" "$target"
    rm -rf -- "$plugins/.SaveSync.old"
  fi
  if [ "$decky_was_running" = true ]; then
    systemctl start plugin_loader >/dev/null 2>&1 || true
  fi
}
trap cleanup EXIT
trap 'exit 1' INT TERM

# 1. Check the download in a folder only root can write to.
cp -- "$zip" "$work/plugin.zip" || fail "could not read the download"
printf '%s  %s\n' "$sha" "$work/plugin.zip" | sha256sum -c --status || fail "The download is damaged. Try again."
mkdir "$work/x"
unpack "$work/plugin.zip" "$work/x" >/dev/null 2>&1 || fail "could not unpack the plugin"
new=$work/x/SaveSync
for f in plugin.json package.json main.py dist/index.js bin/savesync; do
  [ -f "$new/$f" ] || fail "the plugin has no $f"
done
[ -z "$(find "$work/x" -type l)" ] || fail "the plugin has links in it"
is_savesync "$new/plugin.json" || fail "this is not the SaveSync plugin"
if grep -q '"root"' "$new/plugin.json"; then
  fail "the plugin asks for root rights"
fi

# 2. The folder SaveSync is in now. Decky names it after the zip; people may have renamed it.
old=""
for d in "$plugins"/*; do
  { [ -d "$d" ] && [ ! -L "$d" ] && [ -f "$d/plugin.json" ]; } || continue
  if is_savesync "$d/plugin.json"; then
    old=$d
    target=$d
    break
  fi
done
if [ -z "$old" ] && { [ -e "$target" ] || [ -L "$target" ]; }; then
  fail "$target is in the way"
fi

# 3. Stop Decky while the files change, so the plugin and its sync agent are not running.
if systemctl is-active --quiet plugin_loader >/dev/null 2>&1; then
  decky_was_running=true
  systemctl stop plugin_loader || fail "could not stop Decky Loader"
fi

# 4. Stage it next to the old one, then swap. Whatever was left at .SaveSync.new goes first, so
# cp never writes into it (or through a link someone put there).
rm -rf -- "$plugins/.SaveSync.new"
cp -R -- "$new" "$plugins/.SaveSync.new"
# No setuid bits and nothing others may change, whatever modes the zip had.
chmod -R u-s,g-s,go-w "$plugins/.SaveSync.new"
# The rights Decky gives a plugin: the files belong to the user, the folder and plugin.json to root.
chown -R "$user:$group" "$plugins/.SaveSync.new"
chown root:root "$plugins/.SaveSync.new" "$plugins/.SaveSync.new/plugin.json"
chmod 755 "$plugins/.SaveSync.new" "$plugins/.SaveSync.new/plugin.json" "$plugins/.SaveSync.new/bin/savesync"
if [ -n "$old" ]; then
  mv -- "$old" "$plugins/.SaveSync.old"
fi
mv -- "$plugins/.SaveSync.new" "$target" || fail "could not install the plugin"
rm -rf -- "$plugins/.SaveSync.old"
echo "installed in $target"
