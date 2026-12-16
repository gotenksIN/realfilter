#!/usr/bin/env bash
set -euxo pipefail

: "${VERSION:?}"

mkdir -p /work/repo
cp -a /src/repo/. /work/repo/
cd /work/repo
git config --global --add safe.directory /work/repo || true

nix --extra-experimental-features "nix-command flakes" \
    --option filter-syscalls "${NIX_FILTER_SYSCALLS:-true}" \
    build .#realtek-mic-effects --out-link result --print-build-logs

OUT="$(readlink -f result)"
mkdir -p /out
tar -czf "/out/nix-x86_64-linux-realtek-mic-effects-${VERSION}.tar.gz" \
    -C "$(dirname "${OUT}")" "$(basename "${OUT}")"
ls -lh /out
