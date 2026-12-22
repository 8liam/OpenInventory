#!/bin/bash
# Makes the AppImage: a folder as a compressed image, behind the program that mounts it.
#
#   package.sh <version> <program> <rust-crates.html> <folder for the package>
#
# Needs curl, patchelf and squashfs-tools.
set -euo pipefail
version=$1 program=$2 crates=$3 out=$4
here=$(cd "$(dirname "$0")" && pwd)

# https://github.com/AppImage/type2-runtime, the static one, which needs no libfuse on the system.
runtime_url=https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64
runtime_sha256=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d
# Not every desktop has the last two, and the three of them belong to one version. The other libraries
# are part of every desktop, or have to be those of its graphics driver.
libraries=(libxkbcommon.so.0 libxkbcommon-x11.so.0 libxcb-xkb.so.1)

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app=$work/app
mkdir -p "$app/usr/bin" "$app/usr/lib" "$out"
install -m 755 "$program" "$app/usr/bin/openinventory-app"
install -m 755 "$here/AppRun" "$app/AppRun"
cp "$here/openinventory.desktop" "$app/"
cp "$here/../icons/icon.png" "$app/openinventory.png"
ln -s openinventory.png "$app/.DirIcon"
"$here/../notices.sh" "$crates" "$app/usr/share/doc/openinventory"
cp "$here/appimage-runtime.txt" "$app/usr/share/doc/openinventory/licenses/"

for name in "${libraries[@]}"; do
  library=$(ldd "$program" | awk -v name="$name" '$1 == name { print $3 }')
  test -n "$library"
  install -m 644 "$(readlink -f "$library")" "$app/usr/lib/$name"
  patchelf --set-rpath '$ORIGIN' "$app/usr/lib/$name"
  package=$(dpkg -S "$(readlink -f "$library")" | head -n 1 | cut -d : -f 1)
  cp "/usr/share/doc/$package/copyright" "$app/usr/share/doc/openinventory/licenses/$package.txt"
done
# In the program and not in LD_LIBRARY_PATH, which the browser it opens would get as well.
patchelf --set-rpath '$ORIGIN/../lib' "$app/usr/bin/openinventory-app"
if ldd "$app/usr/bin/openinventory-app" | grep "not found"; then exit 1; fi

curl --fail --silent --show-error --location --output "$work/runtime" "$runtime_url"
echo "$runtime_sha256  $work/runtime" | sha256sum --check
mksquashfs "$app" "$work/image" -root-owned -noappend -no-progress -comp zstd -Xcompression-level 19
package=$out/OpenInventory-$version-linux-x86_64.AppImage
cat "$work/runtime" "$work/image" > "$package"
chmod 755 "$package"
