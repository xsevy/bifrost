#!/bin/sh
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
out=$(mkdir -p "$1" && cd "$1" && pwd)
name="bifrost-$("$root/scripts/version.sh")-macos-universal"
arm=aarch64-apple-darwin
intel=x86_64-apple-darwin
target="$root/target"
stage="$target/package/$name"

cd "$root"
rustup toolchain install
rustup target add "$arm" "$intel"
cargo build --release --locked --target "$arm" --target "$intel" -p bifrost-app -p bifrost-cli

rm -rf "$stage"
mkdir -p "$stage"
lipo -create -output "$stage/bifrost" "$target/$arm/release/bifrost" "$target/$intel/release/bifrost"
codesign --force --sign - "$stage/bifrost"
lipo -create -output "$target/package/bifrost-app" "$target/$arm/release/bifrost-app" "$target/$intel/release/bifrost-app"
"$root/scripts/assemble_app.sh" "$target/package/bifrost-app" "$stage/Bifrost.app"

ditto -c -k --keepParent "$stage" "$out/$name.zip"
cd "$out"
shasum -a 256 "$name.zip" >"$name.zip.sha256"
