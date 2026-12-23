#!/bin/bash
# Updates a released Electron AppImage to this app, as it happens on a user's machine, and looks for the
# user's data in it:
#
#   takeover.sh <Electron AppImage> <folder with our AppImage and latest-linux.yml> <version> <folder for pictures>
#
# For a CI machine only. Needs a display, a Vulkan driver, openbox, xdotool, imagemagick, node
# and python3.
set -euo pipefail
test -n "${CI:-}"
old=$(readlink -f "$1") new=$(readlink -f "$2") version=$3 pictures=$4
port=8123 debug_port=9333
name=OpenInventory-$version-linux-x86_64.AppImage
data=$(cd "$(dirname "$0")/../../tests/app" && pwd)/takeover.mjs
work=$(mktemp -d)
mkdir -p "$pictures"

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

cp "$old" "$work/old.AppImage"
chmod +x "$work/old.AppImage"
# Where it looks for updates is inside, so it runs unpacked and is told which file it is.
(cd "$work" && ./old.AppImage --appimage-extract > /dev/null)
cat > "$work/squashfs-root/resources/app-update.yml" <<YML
provider: generic
url: http://127.0.0.1:$port
updaterCacheDirName: openinventory-updater
YML
python3 -m http.server "$port" --bind 127.0.0.1 --directory "$new" &
feed=$!
wait_until "the feed answers" 60 curl --fail "http://127.0.0.1:$port/latest-linux.yml"
# Keys go to the window in front, and it takes a window manager to have one.
openbox &

# A user of the Electron version, with data and an update that waits for an answer.
start_electron() {
  local home=$work/$1
  apps=$home/apps
  running=$apps/$(basename "$old")
  export XDG_CONFIG_HOME=$home/config XDG_CACHE_HOME=$home/cache
  mkdir -p "$apps" "$XDG_CONFIG_HOME"
  cp "$work/old.AppImage" "$running"
  node "$data" login
  APPIMAGE=$running "$work/squashfs-root/openinventory" --no-sandbox "--remote-debugging-port=$debug_port" &
  app=$!
  node "$data" fill "$debug_port"
  wait_until "it asks about the update" 180 xdotool search --name '^Update ready$'
}
replaced() {
  check "the old file is gone" test ! -e "$running"
  check "the new one is in its place" cmp "$apps/$name" "$new/$name"
  check "and can be started" test -x "$apps/$name"
}
start() {
  local picture=$1
  shift
  "$apps/$name" "$@" > "$pictures/$picture.log" 2>&1 &
  app=$!
  opened "$picture"
  check "it is still running" kill -0 "$app"
}
opened() {
  wait_until "it has a window" 60 xdotool search --name '^OpenInventory$'
  sleep 10
  import -window root "$pictures/$1.png"
  process=$(pgrep --newest openinventory-a)
}
stop() {
  kill -TERM "$process"
  wait_until "it ends" 30 test ! -e "/proc/$process"
}
has_the_data() {
  local ports
  ports=$(ss --listening --tcp --numeric --processes --no-header | grep "pid=$process," | awk '{ print $4 }' | sed 's/.*://')
  # One word for each port.
  # shellcheck disable=SC2086
  node "$data" check $ports
}
keyboard_library() { grep --only-matching --max-count 1 '/.*libxkbcommon-x11.*' "/proc/$process/maps"; }

echo "--- Restart now in the Electron version opens the new one with the same data"
start_electron restart
xdotool search --name '^Update ready$' windowactivate --sync
sleep 1
# On its own, because a key for a named window is one that GTK does not take.
xdotool key Return
wait "$app"
ok "the Electron version ends with 0"
opened restarted
replaced
has_the_data
stop

echo "--- The Electron version installs the update as it ends"
start_electron quit
kill -TERM "$app"
wait "$app"
ok "it ends with 0, so the new file did what was asked of it"
kill "$feed"
replaced
check "nothing opens after the user has quit" test -z "$(pgrep openinventory-a)"

echo "--- The new app starts, with the arguments of an old menu entry"
start started --no-sandbox
check "it knows which file it is, which updates need" \
  grep -zq "^APPIMAGE=$apps/$name$" "/proc/$process/environ"
has_the_data
library=$(keyboard_library)
check "it uses the system's $library" grep -q "^/usr/lib/" <<< "$library"
stop

echo "--- It starts on a system without that library too"
# As after an update: the version before has its own copy in the path, in an image that goes away.
left=$work/.mount_old/usr/lib
mkdir -p "$left"
sudo mv "$library" "$left/libxkbcommon-x11.so.0"
sudo ldconfig
LD_LIBRARY_PATH=$left start without-library
check "with $(keyboard_library)" grep -q "^/tmp/.mount_" <<< "$(keyboard_library)"
stop
sudo mv "$left/libxkbcommon-x11.so.0" "$library"
sudo ldconfig
