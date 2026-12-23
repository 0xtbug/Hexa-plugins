#!/bin/sh
# Packs plugins, and their catalog pages, into dist/: the folders given, or every one in plugins/.
# Install the files with Plugins > Install from file in Hexa.
set -eu
cd "$(dirname "$0")/.."
root="$PWD"
[ $# -gt 0 ] || set -- plugins/*
mkdir -p dist
for dir in "$@"; do
  dir="${dir%/}"
  id=$(sed -n 's/^id = "\(.*\)"/\1/p' "$dir/plugin.toml" | head -1)
  version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$dir/plugin.toml" | head -1)
  (cd "$dir" && cargo hexa check && cargo hexa pack && mv "$id-$version.hexa-plugin" "$id-$version.hexa-page" "$root/dist/")
done
