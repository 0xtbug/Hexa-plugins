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
  (cd "$dir" && cargo fmt --check && cargo hexa check && cargo hexa build && cargo test --quiet) || failed="$failed $dir"
done
[ -z "$failed" ] || { echo "failed:$failed"; exit 1; }
