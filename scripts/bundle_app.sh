#!/bin/sh
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
app="${1:-$HOME/Applications}/Bifrost.app"
lsregister=/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister

cargo build --release --manifest-path "$root/Cargo.toml" -p bifrost-app

pkill -x bifrost-app || true
"$root/scripts/assemble_app.sh" "$root/target/release/bifrost-app" "$app"
"$lsregister" -f "$app"

echo "$app"
