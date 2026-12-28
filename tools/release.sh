#!/usr/bin/env bash
# Builds "VANTOR-Setup-x.y.z.exe" for publishing. Raise the version in src-tauri/Cargo.toml and package.json first.
# Rust writes the build machine's folders into the program; the two remaps below replace them, so no user name is published.
set -e
cd "$(dirname "$0")/.."
v=$(grep -m1 '^version' src-tauri/Cargo.toml | cut -d'"' -f2)
w() { cygpath -w "$1"; }
sep=$'\x1f'
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$(w "${CARGO_HOME:-$HOME/.cargo}")=cargo${sep}--remap-path-prefix=$(w "$PWD")=vantor${sep}--remap-path-prefix=$(w "$HOME")=home"
npx vite build
(cd src-tauri && cargo build --profile ship --features tauri/custom-protocol)
cp "${CARGO_TARGET_DIR:-src-tauri/target}/ship/vantor.exe" "VANTOR-Setup-$v.exe"
if grep -aqi "users.$(basename "$HOME")" "VANTOR-Setup-$v.exe"; then echo "Your user name is still inside the program. Do not publish it." >&2; exit 1; fi
echo "VANTOR-Setup-$v.exe is ready"
