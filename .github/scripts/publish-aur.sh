#!/usr/bin/env bash
# Usage: publish-aur.sh <recipe-dir>
# Pushes PKGBUILD and .SRCINFO from <recipe-dir> to the AUR package repository.
# Env: VERSION (required), AUR_REMOTE, DRY_RUN=true to stop before updating the remote.
set -euo pipefail

: "${VERSION:?}"
recipe="$(cd "$1" && pwd)"
remote="${AUR_REMOTE:-ssh://aur@aur.archlinux.org/realfilter.git}"
dry_run="${DRY_RUN:-false}"

grep -qx "pkgver=${VERSION}" "${recipe}/PKGBUILD" || {
    echo "PKGBUILD does not set pkgver=${VERSION}." >&2
    exit 1
}
grep -qx "	pkgver = ${VERSION}" "${recipe}/.SRCINFO" || {
    echo ".SRCINFO does not match pkgver ${VERSION}." >&2
    exit 1
}

work="$(mktemp -d)"
trap 'rm -rf "${work}"' EXIT
git clone --quiet "${remote}" "${work}/aur"
cd "${work}/aur"
git config user.name "realfilter release workflow"
git config user.email "41898282+github-actions[bot]@users.noreply.github.com"
cp "${recipe}/PKGBUILD" "${recipe}/.SRCINFO" .
git add PKGBUILD .SRCINFO

if git diff --cached --quiet; then
    echo "AUR already has realfilter ${VERSION}."
else
    git commit --quiet -m "Update to ${VERSION}"
    git show --stat --format='%h %s' HEAD
fi

if [[ "${dry_run}" == "true" ]]; then
    git push --dry-run origin HEAD:master
    echo "Dry run: the AUR remote was not changed."
    exit 0
fi

git push origin HEAD:master
remote_head="$(git ls-remote "${remote}" refs/heads/master | cut -f1)"
if [[ "${remote_head}" != "$(git rev-parse HEAD)" ]]; then
    echo "AUR master is ${remote_head}, expected $(git rev-parse HEAD)." >&2
    exit 1
fi
echo "AUR master is $(git rev-parse --short HEAD) with realfilter ${VERSION}."
