#!/usr/bin/env bash
set -euxo pipefail

: "${VERSION:?}"

# Pacman's user-namespace sandbox is unavailable in some container emulators.
sed -i '/^\[options\]/a DisableSandbox' /etc/pacman.conf
pacman -Syu --noconfirm --needed \
    clang lld llvm cmake pkgconf fftw libsndfile libpipewire lv2 pipewire-audio git

id builder >/dev/null 2>&1 || useradd -m builder
mkdir -p /home/builder/archpkg
cp /src/ci/packaging/arch/PKGBUILD /home/builder/archpkg/PKGBUILD
chown -R builder:builder /home/builder/archpkg

su - builder -c 'cd /home/builder/archpkg && makepkg -f --noconfirm'

mkdir -p /out
cp /home/builder/archpkg/realfilter-*.pkg.tar.zst /out/
ls -l /out
