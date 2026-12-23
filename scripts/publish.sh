#!/bin/sh
# For the release workflow: publishes plugins from catalog.toml. With a tag
# (<folder>-v<version>) that one; without, every plugin whose version isn't
# in the signed index yet. Everything is tested and packed before anything
# is published. Needs gh, jq, GH_TOKEN and HEXA_CATALOG_KEY.
set -eu
cd "$(dirname "$0")/.."
tag="${1:-}"
[ -n "${HEXA_CATALOG_KEY:-}" ] || { echo "the HEXA_CATALOG_KEY secret is missing"; exit 1; }

field() { sed -n "s/^$1 = \"\(.*\)\"/\1/p" "$2/plugin.toml" | head -1; }

mkdir -p .catalog
gh release view catalog >/dev/null 2>&1 || gh release create catalog --latest=false \
  --title "Catalog index" --notes "The signed index Hexa reads; every plugin release updates it."
# Only a catalog with no index yet starts a new one; a failed download stops
# here rather than drop every other plugin.
if gh release view catalog --json assets --jq '.assets[].name' | grep -qx index.json; then
  gh release download catalog --clobber --dir .catalog --pattern 'index.json*'
fi

todo=""
for dir in $(sed -n 's/^path = "\(.*\)"/\1/p' catalog.toml); do
  name=$(basename "$dir")
  id=$(field id "$dir")
  version=$(field version "$dir")
  if [ -n "$tag" ]; then
    [ "$name" = "${tag%-v*}" ] || continue
    [ "$tag" = "$name-v$version" ] || { echo "$dir/plugin.toml says $version"; exit 1; }
  elif [ -f .catalog/index.json ] && jq -e --arg id "$id" --arg v "$version" \
    '.plugins[] | select(.id == $id and .version == $v)' .catalog/index.json >/dev/null; then
    continue
  fi
  todo="$todo $dir"
done
if [ -z "$todo" ]; then
  [ -z "$tag" ] || { echo "no plugin for the tag $tag in catalog.toml"; exit 1; }
  echo "every version is published already"
  exit 0
fi

# shellcheck disable=SC2086 # a list of folders without spaces
sh scripts/test.sh $todo
# shellcheck disable=SC2086
sh scripts/pack.sh $todo

for dir in $todo; do
  release="$(basename "$dir")-v$(field version "$dir")"
  package="$(field id "$dir")-$(field version "$dir").hexa-plugin"
  page="$(field id "$dir")-$(field version "$dir").hexa-page"
  { sh scripts/changelog.sh "$dir/CHANGELOG.md" "$(field version "$dir")"
    printf '\n[About this plugin](https://github.com/%s/tree/main/%s)\n' "$GITHUB_REPOSITORY" "$dir"
  } >.catalog/notes.md
  if gh release view "$release" >/dev/null 2>&1; then
    gh release upload "$release" "dist/$package" "dist/$page" --clobber
  else
    gh release create "$release" "dist/$package" "dist/$page" --target "$GITHUB_SHA" \
      --title "$(field name "$dir") $(field version "$dir")" --notes-file .catalog/notes.md
  fi
  files="https://github.com/$GITHUB_REPOSITORY/releases/download/$release"
  cargo hexa index .catalog/index.json "dist/$package" "$files/$package" \
    "dist/$page" "$files/$page"
  # After each plugin, so a later failure doesn't lose this one.
  gh release upload catalog .catalog/index.json .catalog/index.json.sig --clobber
done
