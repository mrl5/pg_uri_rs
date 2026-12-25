#!/usr/bin/env bash
set -euo pipefail

tag=${1:?Usage: bash scripts/verify-release.sh <tag>}
git -c gpg.ssh.program=false -c gpg.x509.program=false verify-tag "refs/tags/$tag"
