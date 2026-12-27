#!/bin/sh
# Builds the phone app and puts it on the gh-pages branch, which GitHub Pages serves.
set -e
cd "$(dirname "$0")/.."
[ "$1" = built ] || sh web/build.sh
if find site -type f | grep -vE '^site/(app\.(js|css)|index\.html|sw\.js|manifest\.webmanifest|(engine|pdf)\.wasm|icon-(180|512)\.png)$'; then echo "Unexpected files in site, so nothing was published"; exit 1; fi
export GIT_INDEX_FILE="$(git rev-parse --git-dir)/pages-index"
rm -f "$GIT_INDEX_FILE"
for f in $(cd site && ls); do git update-index --add --cacheinfo "100644,$(git hash-object -w "site/$f"),$f"; done
git update-index --add --cacheinfo "100644,$(git hash-object -w --stdin </dev/null),.nojekyll"
tree=$(git write-tree); rm -f "$GIT_INDEX_FILE"
parent=$(git rev-parse -q --verify origin/gh-pages || true)
git push origin "$(git commit-tree "$tree" ${parent:+-p "$parent"} -m "Phone app"):refs/heads/gh-pages"
