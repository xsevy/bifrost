#!/bin/sh
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
binary=$1
app=$2
version=$("$root/scripts/version.sh")

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$root/crates/app/Info.plist" "$app/Contents/Info.plist"
plutil -replace CFBundleShortVersionString -string "$version" "$app/Contents/Info.plist"
plutil -replace CFBundleVersion -string "$version" "$app/Contents/Info.plist"
cp "$binary" "$app/Contents/MacOS/bifrost-app"
cp "$root/crates/app/assets/AppIcon.icns" "$app/Contents/Resources/AppIcon.icns"
codesign --force --sign - "$app"
