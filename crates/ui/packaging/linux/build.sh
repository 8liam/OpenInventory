#!/bin/bash
# Builds the program on an old system, because it needs the C library it was built with or a newer one.
# The Electron app ran on old systems too, and an update must not take it away there.
#
#   build.sh <folder for the program and the libraries that go with it>
#
# Needs docker, and rustup with the project's toolchain, which the container borrows.
set -euo pipefail
out=$(mkdir -p "$1" && cd "$1" && pwd)
root=$(cd "$(dirname "$0")/../../../.." && pwd)
cargo_home=${CARGO_HOME:-$HOME/.cargo} rustup_home=${RUSTUP_HOME:-$HOME/.rustup}

# AlmaLinux 8 with glibc 2.28 and a newer compiler. https://github.com/pypa/manylinux
image=quay.io/pypa/manylinux_2_28_x86_64@sha256:70ef1f19865cfe172f19bc340a8937d119f29a00822803ae3f1880a6e5ae4de7

docker run --rm --interactive --workdir "$root" \
  --volume "$root:$root" --volume "$out:$out" \
  --volume "$cargo_home:$cargo_home" --volume "$rustup_home:$rustup_home" \
  --env "CARGO_HOME=$cargo_home" --env "RUSTUP_HOME=$rustup_home" --env CARGO_TERM_COLOR \
  --env "OPENINVENTORY_VERSION=${OPENINVENTORY_VERSION:-}" --env "OUT=$out" --env "OWNER=$(id -u):$(id -g)" \
  "$image" bash -s <<'CONTAINER'
set -euo pipefail
trap 'chown -R "$OWNER" target "$CARGO_HOME" "$OUT"' EXIT
export PATH=$CARGO_HOME/bin:$PATH
dnf install --assumeyes --quiet \
  fontconfig-devel wayland-devel libxkbcommon-devel libxkbcommon-x11-devel libxcb-devel libX11-devel
# Another folder than other builds, whose build scripts need the newer C library.
cargo build --release -p oi-ui --bin openinventory-app --locked --target-dir target/linux
cp target/linux/release/openinventory-app "$OUT/"

# Not every desktop has the last two, and the three of them belong to one version. The other libraries
# are part of every desktop, or have to be those of its graphics driver.
mkdir -p "$OUT/libraries" "$OUT/licenses"
for name in libxkbcommon.so.0 libxkbcommon-x11.so.0 libxcb-xkb.so.1; do
  cp --dereference "/usr/lib64/$name" "$OUT/libraries/"
  package=$(rpm --query --file --queryformat '%{NAME}' "/usr/lib64/$name")
  licence=$(rpm --query --licensefiles "$package" | head -n 1)
  # A part of a package can leave the licence to the main one.
  licence=${licence:-$(rpm --query --licensefiles "${package%-x11}" | head -n 1)}
  cp "$licence" "$OUT/licenses/$package.txt"
done
CONTAINER
