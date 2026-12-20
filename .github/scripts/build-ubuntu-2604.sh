#!/usr/bin/env bash
set -euxo pipefail

: "${VERSION:?}"
export DEBIAN_FRONTEND=noninteractive

apt-get update -qq
apt-get install -y -qq --no-install-recommends ca-certificates curl gnupg

install -d /etc/apt/keyrings
curl -fsSL https://apt.llvm.org/llvm-snapshot.gpg.key | gpg --dearmor -o /etc/apt/keyrings/llvm.gpg
echo "deb [signed-by=/etc/apt/keyrings/llvm.gpg] https://apt.llvm.org/resolute/ llvm-toolchain-resolute-23 main" \
    > /etc/apt/sources.list.d/llvm.list

apt-get update -qq
apt-get install -y -qq --no-install-recommends \
    build-essential dpkg-dev fakeroot debhelper \
    cmake clang-23 lld-23 llvm-23 libclang-rt-23-dev pkgconf \
    libfftw3-dev libsndfile1-dev libpipewire-0.3-dev libspa-0.2-dev lv2-dev

mkdir -p /work
tar -xzf "/src/dist/realfilter-${VERSION}.tar.gz" -C /work
cd "/work/realfilter-${VERSION}"
# debian/rules installs the prebuilt settings window from the tree root.
install -m 755 "/src/dist/realfilter-gui-${VERSION}-x86_64-linux-gnu" realfilter-gui
dpkg-buildpackage -us -uc -b

mkdir -p /out
for deb in /work/realfilter_*_amd64.deb; do
    cp "${deb}" "/out/ubuntu-26.04-$(basename "${deb}")"
done
ls -l /out
