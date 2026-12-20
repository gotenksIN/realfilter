#!/usr/bin/env bash
set -euxo pipefail

: "${VERSION:?}"
export DEBIAN_FRONTEND=noninteractive

apt-get update -qq
apt-get install -y -qq --no-install-recommends \
    ca-certificates build-essential dpkg-dev fakeroot debhelper \
    cmake clang-23 lld-23 llvm-23 libclang-rt-23-dev pkgconf \
    libfftw3-dev libsndfile1-dev libpipewire-0.3-dev libspa-0.2-dev lv2-dev

mkdir -p /work
tar -xzf "/src/dist/realfilter-${VERSION}.tar.gz" -C /work
cd "/work/realfilter-${VERSION}"
# debian/rules installs the prebuilt settings window from the tree root.
install -m 755 "/src/dist/realfilter-gui-${VERSION}-x86_64-linux-gnu" realfilter-gui
dpkg-buildpackage -us -uc -b

mkdir -p /out
cp /work/realfilter_*_amd64.deb /out/
ls -l /out
