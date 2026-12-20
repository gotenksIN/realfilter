#!/usr/bin/env bash
set -euxo pipefail

: "${VERSION:?}"

dnf install -y --setopt=install_weak_deps=False \
    rpm-build cmake cmake-rpm-macros clang compiler-rt lld llvm \
    pkgconf-pkg-config fftw-devel libsndfile-devel pipewire-devel lv2-devel \
    systemd-rpm-macros ninja-build

TOP="/work/rpmbuild"
mkdir -p "${TOP}"/{BUILD,BUILDROOT,RPMS,SOURCES,SPECS,SRPMS}
cp "/src/dist/realfilter-${VERSION}.tar.gz" "${TOP}/SOURCES/realfilter-${VERSION}.tar.gz"
cp "/src/dist/realfilter-gui-${VERSION}-x86_64-linux-gnu" "${TOP}/SOURCES/"

rpmbuild -ba --define "_topdir ${TOP}" /src/repo/packaging/fedora/realfilter.spec

mkdir -p /out
cp "${TOP}"/RPMS/x86_64/*.rpm /out/
ls -l /out
