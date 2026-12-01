#!/usr/bin/env bash
# Installs the SaveSync app for this user, without root. Made for SteamOS (desktop mode), where
# the system folders are read-only, and works on any x86_64 Linux. Run it again to update.
#
#   bash install.sh               install or update
#   bash install.sh --uninstall   remove the app (your settings stay)
#
# The app comes only from the newest release of savesync-app/savesync-desktop, and its SHA-256 is
# checked before anything is installed.
set -euo pipefail

REPO=savesync-app/savesync-desktop
# Only tests point these somewhere else.
API=${SAVESYNC_RELEASE_API:-https://api.github.com/repos/$REPO/releases/latest}
DOWNLOADS=${SAVESYNC_RELEASE_DOWNLOADS:-https://github.com/$REPO/releases/download/}
ASSET=SaveSync-linux-x64.tar.gz
ID=app.savesync.SaveSync
DATA=${XDG_DATA_HOME:-$HOME/.local/share}
CONFIG=${XDG_CONFIG_HOME:-$HOME/.config}
DIR=$DATA/savesync-desktop
APP=$DIR/savesync-desktop

say() { printf '%s\n' "$*"; }

# Started from SaveSync-installer.desktop, this runs in its own window: keep it open at the end.
finish() {
  if [ -t 0 ] && [ -t 1 ]; then
    printf '\nPress Enter to close this window.'
    read -r _ || true
  fi
}

fail() {
  say ""
  say "SaveSync was not installed: $*"
  finish
  exit 1
}

stop_app() {
  if pgrep -u "$(id -u)" -f "^$APP( |\$)" >/dev/null 2>&1; then
    pkill -u "$(id -u)" -f "^$APP( |\$)" || true
    sleep 1
    return 0
  fi
  return 1
}

uninstall() {
  stop_app || true
  rm -rf -- "$DIR"
  rm -f -- "$HOME/.local/bin/savesync-desktop" "$DATA/applications/$ID.desktop" \
    "$DATA/icons/hicolor/scalable/apps/$ID.svg" "$CONFIG/autostart/savesync.desktop"
  say "SaveSync is removed."
  say "Your settings stay in $CONFIG/savesync. The Decky plugin uses them too."
  finish
}

if [ "${1:-}" = "--uninstall" ]; then
  uninstall
  exit 0
fi

say "SaveSync installer"
say "=================="
say "This puts the SaveSync app in your home folder. It needs no password."
say ""

[ "$(uname -m)" = x86_64 ] || fail "SaveSync for Linux is only made for x86_64 for now."
for cmd in curl tar sha256sum python3 pgrep; do
  command -v "$cmd" >/dev/null 2>&1 || fail "the command $cmd is missing."
done

# Installed by the package manager (for example the AUR package): update it there instead.
if [ -x /usr/bin/savesync-desktop ]; then
  say "SaveSync is already installed with your package manager (/usr/bin/savesync-desktop)."
  say "Update it there, for example with: paru -Syu"
  finish
  exit 0
fi

say "Looking for the newest version…"
release=$(curl -fsSL -H "Accept: application/vnd.github+json" "$API") ||
  fail "GitHub is not reachable. Check the internet connection."
# version, download link and SHA-256, one per line
info=$(printf '%s' "$release" | python3 -I -c '
import json, sys
rel = json.load(sys.stdin)
asset = next(a for a in rel["assets"] if a["name"] == sys.argv[1])
print(rel["tag_name"].lstrip("v"))
print(asset["browser_download_url"])
print((asset.get("digest") or "").removeprefix("sha256:"))
' "$ASSET") || fail "the newest release has no $ASSET."
version=$(sed -n 1p <<<"$info")
url=$(sed -n 2p <<<"$info")
sha=$(sed -n 3p <<<"$info")
case $url in
  "$DOWNLOADS"*) ;;
  *) fail "the release links somewhere else." ;;
esac
[[ $sha =~ ^[0-9a-f]{64}$ ]] || fail "the release has no checksum."

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
say "Downloading SaveSync $version…"
curl -fL --progress-bar -o "$work/$ASSET" "$url" || fail "the download did not finish. Try again."
printf '%s  %s\n' "$sha" "$work/$ASSET" | sha256sum -c --status || fail "the download is damaged. Try again."
tar -xzf "$work/$ASSET" -C "$work" || fail "could not unpack the download."
src=$work/savesync-desktop/usr
[ -x "$src/bin/savesync-desktop" ] || fail "the download has no program in it."

# An update keeps the user's choice about starting with the desktop.
fresh=true
[ -e "$APP" ] && fresh=false

# A running SaveSync stops for a moment, so the new version starts.
was_running=false
if stop_app; then
  was_running=true
fi

mkdir -p "$DIR" "$HOME/.local/bin" "$DATA/applications" "$DATA/icons/hicolor/scalable/apps" "$CONFIG/autostart"
install -m755 "$src/bin/savesync-desktop" "$APP.new"
mv -f "$APP.new" "$APP"
install -m644 "$src/share/licenses/savesync-desktop/LICENSE" "$DIR/LICENSE"
ln -sf "$APP" "$HOME/.local/bin/savesync-desktop"
install -m644 "$src/share/icons/hicolor/scalable/apps/$ID.svg" "$DATA/icons/hicolor/scalable/apps/$ID.svg"
sed "s|^Exec=savesync-desktop|Exec=\"$APP\"|" "$src/share/applications/$ID.desktop" >"$DATA/applications/$ID.desktop"
# A copy of this script, to remove the app later. Piped into bash, there is no file to copy.
if [ -f "$0" ]; then
  install -m755 "$0" "$DIR/install.sh"
else
  curl -fsSL -o "$DIR/install.sh" "${DOWNLOADS}v$version/install.sh" || true
fi
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$DATA/applications" >/dev/null 2>&1 || true

# On the first install: start with the desktop, so saves also sync in desktop mode.
# Settings → "Start with my computer" turns it off; the app writes the same file.
if $fresh; then
  cat >"$CONFIG/autostart/savesync.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=SaveSync
Comment=Cloud saves for every launcher and emulator
Exec="$APP" --minimized
Icon=$ID
X-GNOME-Autostart-enabled=true
EOF
fi

if $was_running; then
  (setsid "$APP" --minimized >/dev/null 2>&1 &)
else
  (setsid "$APP" >/dev/null 2>&1 &)
fi

say ""
say "Done: SaveSync $version is installed and open. You find it in the app menu."
say ""
say "Next:"
say "  1. Connect it to your server: type its address and a pairing code from the web console"
say "     (Devices → Add device)."
say "  2. On a Steam Deck or another handheld with Decky Loader: open Settings → Game Mode →"
say "     Install. Then SaveSync is in the Quick Access menu in Game Mode, too."
say ""
say "To update SaveSync, run this installer again."
say "To remove it: bash $DIR/install.sh --uninstall"
finish
