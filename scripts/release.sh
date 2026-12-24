#!/usr/bin/env bash
set -euo pipefail

version=$(python3 scripts/package_version.py)
tag="v${version}"

git log -1 --oneline
git tag -a "$tag" -m "Release $tag"
git push origin "refs/tags/$tag"
