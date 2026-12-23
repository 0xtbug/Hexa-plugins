#!/bin/sh
# Checks, builds and tests plugins: the folders given, or every one in
# plugins/ and examples/. Goes through them all and fails at the end if any
# did.
set -u
cd "$(dirname "$0")/.."
[ $# -gt 0 ] || set -- plugins/* examples/*/
failed=""
for dir in "$@"; do
  dir="${dir%/}"
  echo "== $dir"
  # People see what changed before they install or update.
  case "$dir" in plugins/*)
    version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$dir/plugin.toml" | head -1)
    sh scripts/changelog.sh "$dir/CHANGELOG.md" "$version" >/dev/null || failed="$failed $dir(changelog)" ;;
  esac
  (cd "$dir" && cargo fmt --check && cargo hexa check && cargo hexa build && cargo test --quiet) || failed="$failed $dir"
done
[ -z "$failed" ] || { echo "failed:$failed"; exit 1; }
