#!/usr/bin/env bash
set -euxo pipefail

: "${VERSION:?}"

# Pacman's user-namespace sandbox is unavailable in some container emulators.
sed -i '/^\[options\]/a DisableSandbox' /etc/pacman.conf
pacman -Syu --noconfirm --needed \
    clang lld llvm cmake pkgconf fftw libsndfile libpipewire lv2 pipewire-audio git

id builder >/dev/null 2>&1 || useradd -m builder
mkdir -p /home/builder/archpkg
cp /src/repo/packaging/arch/PKGBUILD /home/builder/archpkg/PKGBUILD

# Build the VCS package from the release commit without fetching moving main.
cp -a /src/repo /tmp/source
chown -R root:root /tmp/source
git config --global --add safe.directory /tmp/source
cd /tmp/source
if ! git symbolic-ref -q HEAD >/dev/null; then
    git checkout -qB ci-release HEAD
fi
git clone -q --bare /tmp/source /tmp/localrepo.git
git -C /tmp/localrepo.git symbolic-ref HEAD "$(git -C /tmp/source symbolic-ref HEAD)"
sed -i 's#git+https://github.com/gotenksIN/realfilter.git#git+file:///tmp/localrepo.git#' \
    /home/builder/archpkg/PKGBUILD

chown -R builder:builder /home/builder/archpkg /tmp/localrepo.git
su - builder -c 'cd /home/builder/archpkg && makepkg -f --noconfirm'

mkdir -p /out
cp /home/builder/archpkg/realtek-mic-effects-git-*.pkg.tar.zst /out/
ls -l /out
