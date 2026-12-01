#!/bin/sh
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
sed -n '/^\[workspace\.package\]$/,/^\[/s/^version = "\(.*\)"$/\1/p' "$root/Cargo.toml"
