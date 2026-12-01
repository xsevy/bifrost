#!/bin/sh
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
app="${1:-$HOME/Applications}/Bifrost.app"
lsregister=/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/Cargo.toml" | head -n 1)

cargo build --release --manifest-path "$root/Cargo.toml" -p bifrost-app

pkill -x bifrost-app || true
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$root/crates/app/Info.plist" "$app/Contents/Info.plist"
plutil -replace CFBundleShortVersionString -string "$version" "$app/Contents/Info.plist"
plutil -replace CFBundleVersion -string "$version" "$app/Contents/Info.plist"
cp "$root/target/release/bifrost-app" "$app/Contents/MacOS/bifrost-app"
cp "$root/crates/app/assets/AppIcon.icns" "$app/Contents/Resources/AppIcon.icns"
codesign --force --sign - "$app"
"$lsregister" -f "$app"

echo "$app"
