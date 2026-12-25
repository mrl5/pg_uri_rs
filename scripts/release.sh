#!/usr/bin/env bash
set -euo pipefail

version=$(python3 scripts/package_version.py)
tag="v${version}"

git log -1 --oneline
git -c gpg.format=openpgp tag -s "$tag" -m "Release $tag"
bash scripts/verify-release.sh "$tag"
git push origin "refs/tags/$tag"
