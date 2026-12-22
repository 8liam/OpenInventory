#!/bin/bash
# Updates a released Electron AppImage to this app, as it happens on a user's machine, and starts it:
#
#   takeover.sh <Electron AppImage> <folder with our AppImage and latest-linux.yml> <version> <folder for pictures>
#
# For a CI machine only. Needs a display, a Vulkan driver, xdotool, imagemagick and python3.
set -euo pipefail
test -n "${CI:-}"
old=$(readlink -f "$1") new=$(readlink -f "$2") version=$3 pictures=$4
port=8123
name=OpenInventory-$version-linux-x86_64.AppImage
work=$(mktemp -d)
mkdir -p "$work/apps" "$pictures"
export XDG_CONFIG_HOME=$work/config XDG_CACHE_HOME=$work/cache

ok() { echo "ok: $1"; }
check() {
  local what=$1
  shift
  "$@" || { echo "Failed: $what" >&2 && exit 1; }
  ok "$what"
}
wait_until() {
  local what=$1 seconds=$2
  shift 2
  for _ in $(seq "$((seconds * 4))"); do
    if "$@" > /dev/null 2>&1; then ok "$what" && return; fi
    sleep 0.25
  done
  echo "Timed out after ${seconds}s: $what" >&2
  exit 1
}

echo "--- The Electron version finds the update and installs it as it ends"
cp "$old" "$work/apps/"
running=$work/apps/$(basename "$old")
chmod +x "$running"
# Where it looks for updates is inside, so it runs unpacked and is told which file it is.
(cd "$work" && "$running" --appimage-extract > /dev/null)
cat > "$work/squashfs-root/resources/app-update.yml" <<YML
provider: generic
url: http://127.0.0.1:$port
updaterCacheDirName: openinventory-updater
YML
python3 -m http.server "$port" --bind 127.0.0.1 --directory "$new" &
feed=$!
wait_until "the feed answers" 60 curl --fail "http://127.0.0.1:$port/latest-linux.yml"
APPIMAGE=$running "$work/squashfs-root/openinventory" --no-sandbox &
app=$!
wait_until "it has downloaded the update" 180 test -f "$XDG_CACHE_HOME/openinventory-updater/pending/update-info.json"
kill -TERM "$app"
wait "$app"
ok "it ends with 0, so the new file did what was asked of it"
kill "$feed"
check "the old file is gone" test ! -e "$running"
check "the new one is in its place" cmp "$work/apps/$name" "$new/$name"
check "and can be started" test -x "$work/apps/$name"

start() {
  local picture=$1
  shift
  "$work/apps/$name" "$@" > "$pictures/$picture.log" 2>&1 &
  app=$!
  wait_until "it has a window" 60 xdotool search --name '^OpenInventory$'
  sleep 10
  import -window root "$pictures/$picture.png"
  check "it is still running" kill -0 "$app"
  process=$(pgrep --newest openinventory-a)
}
stop() {
  kill -TERM "$process"
  wait "$app" || true
}
keyboard_library() { grep --only-matching --max-count 1 '/.*libxkbcommon-x11.*' "/proc/$process/maps"; }

echo "--- The new app starts, with the arguments of an old menu entry"
export OPENINVENTORY_DATA_DIR=$work/data
start started --no-sandbox
check "it knows which file it is, which updates need" \
  grep -zq "^APPIMAGE=$work/apps/$name$" "/proc/$process/environ"
library=$(keyboard_library)
check "it uses the system's $library" grep -q "^/usr/lib/" <<< "$library"
stop

echo "--- It starts on a system without that library too"
sudo mv "$library" "$work/library"
sudo ldconfig
start without-library
check "with $(keyboard_library)" grep -q "/.mount_" <<< "$(keyboard_library)"
stop
sudo mv "$work/library" "$library"
sudo ldconfig
