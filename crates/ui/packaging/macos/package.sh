#!/bin/bash
# Makes the dmg and the zip for one kind of Mac.
#
#   package.sh <version> <arm64 or x64> <program> <rust-crates.html> <folder for the packages>
set -euo pipefail
version=$1 arch=$2 program=$3 crates=$4 out=$5
here=$(cd "$(dirname "$0")" && pwd)

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
contents=$work/OpenInventory.app/Contents
mkdir -p "$contents/MacOS" "$contents/Resources" "$out"
install -m 755 "$program" "$contents/MacOS/OpenInventory"
sed "s/@VERSION@/$version/" "$here/Info.plist" > "$contents/Info.plist"
plutil -lint "$contents/Info.plist"
cp "$here/../icons/icon.icns" "$contents/Resources/"
"$here/../notices.sh" "$crates" "$contents/Resources"

# Ad hoc: without any signature the app does not start on Apple silicon. A Developer ID would be named here.
codesign --force --sign - "$work/OpenInventory.app"
codesign --verify --strict --verbose "$work/OpenInventory.app"

name=$out/OpenInventory-$version-mac-$arch
ditto -c -k --sequesterRsrc --keepParent "$work/OpenInventory.app" "$name.zip"
ln -s /Applications "$work/Applications"
# The machine's own services sometimes hold on to the image for a moment.
for attempt in 1 2 3; do
  hdiutil create -volname "OpenInventory $version" -srcfolder "$work" -fs HFS+ -format UDZO \
    -imagekey zlib-level=9 -ov "$name.dmg" && break
  test "$attempt" -lt 3
  sleep 5
done
