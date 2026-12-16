#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

VERSION="$(sed -n 's/^project(realtek-mic-effects VERSION \([^ ]*\).*/\1/p' CMakeLists.txt)"
if [[ -z "${VERSION}" ]]; then
    echo "Could not read the project version from CMakeLists.txt." >&2
    exit 1
fi

OUT_DIR="${1:-${ROOT}/dist}"
mkdir -p "${OUT_DIR}"
OUT="${OUT_DIR}/realfilter-${VERSION}.tar.gz"

git archive --format=tar.gz --prefix="realfilter-${VERSION}/" -o "${OUT}" HEAD
printf 'Created %s\n' "${OUT}"
