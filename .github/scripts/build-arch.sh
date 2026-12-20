#!/usr/bin/env bash
set -euxo pipefail

: "${VERSION:?}"

# Pacman's user-namespace sandbox is unavailable in some container emulators.
sed -i '/^\[options\]/a DisableSandbox' /etc/pacman.conf
pacman -Syu --noconfirm --needed \
    clang lld llvm cmake pkgconf fftw libsndfile libpipewire lv2 pipewire-audio git pacman-contrib \
    libxcb libxkbcommon libxkbcommon-x11 wayland hicolor-icon-theme

id builder >/dev/null 2>&1 || useradd -m builder
mkdir -p /home/builder/archpkg
cp /src/repo/packaging/arch/PKGBUILD /home/builder/archpkg/PKGBUILD
# makepkg uses this file instead of downloading the release asset, which may not be uploaded yet.
cp "/src/dist/realfilter-gui-${VERSION}-x86_64-linux-gnu" "/home/builder/archpkg/realfilter-gui-${VERSION}"
# The tagged PKGBUILD cannot pin the checksum of its own tag archive, so take the
# version from the release and the checksum from the archive GitHub serves.
sed -i "s/^pkgver=.*/pkgver=${VERSION}/" /home/builder/archpkg/PKGBUILD
chown -R builder:builder /home/builder/archpkg

su - builder -c 'cd /home/builder/archpkg && updpkgsums && makepkg --printsrcinfo > .SRCINFO && makepkg -f --noconfirm'

mkdir -p /out /aur
cp /home/builder/archpkg/realfilter-*.pkg.tar.zst /out/
cp /home/builder/archpkg/PKGBUILD /home/builder/archpkg/.SRCINFO /aur/
ls -lA /out /aur
