#!/bin/bash
# Makes the AppImage: a folder as a compressed image, behind the program that mounts it.
#
#   package.sh <version> <folder of build.sh> <rust-crates.html> <folder for the package>
#
# Needs curl and squashfs-tools.
set -euo pipefail
version=$1 built=$2 crates=$3 out=$4
here=$(cd "$(dirname "$0")" && pwd)

# https://github.com/AppImage/type2-runtime, the static one, which needs no libfuse on the system.
runtime_url=https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64
runtime_sha256=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app=$work/app
mkdir -p "$app/usr/bin" "$app/usr/lib" "$out"
install -m 755 "$built/openinventory-app" "$app/usr/bin/openinventory-app"
install -m 644 "$built"/libraries/* "$app/usr/lib/"
install -m 755 "$here/AppRun" "$app/AppRun"
cp "$here/openinventory.desktop" "$app/"
cp "$here/../icons/icon.png" "$app/openinventory.png"
ln -s openinventory.png "$app/.DirIcon"
"$here/../notices.sh" "$crates" "$app/usr/share/doc/openinventory"
cp "$here/"{appimage-runtime,libxkbcommon,libxcb}.txt "$app/usr/share/doc/openinventory/licenses/"

curl --fail --silent --show-error --location --output "$work/runtime" "$runtime_url"
echo "$runtime_sha256  $work/runtime" | sha256sum --check
mksquashfs "$app" "$work/image" -root-owned -noappend -no-progress -comp zstd -Xcompression-level 19
package=$out/OpenInventory-$version-linux-x86_64.AppImage
cat "$work/runtime" "$work/image" > "$package"
chmod 755 "$package"
