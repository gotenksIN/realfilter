#!/bin/sh
set -eux

: "${VERSION:?}"

apk add --no-cache \
    alpine-sdk clang23 compiler-rt lld23 llvm23 cmake pkgconf samurai \
    fftw-dev libsndfile-dev pipewire-dev lv2-dev \
    pipewire-tools pipewire-echo-cancel

adduser -D builder
addgroup builder abuild
mkdir -p /home/builder/work
cp "/src/dist/realfilter-${VERSION}.tar.gz" /home/builder/work/
cp /src/repo/packaging/alpine/APKBUILD /home/builder/work/APKBUILD
sed -i "s#^source=.*#source=\"realfilter-\$pkgver.tar.gz\"#" /home/builder/work/APKBUILD
chown -R builder:builder /home/builder

su - builder -c 'cd /home/builder/work && abuild-keygen -a -n -q'
install -m 644 /home/builder/.config/abuild/*.rsa.pub /etc/apk/keys/
su - builder -c 'cd /home/builder/work && abuild checksum && REPODEST=/home/builder/packages abuild -r'

mkdir -p /out
find /home/builder/packages -name '*.apk' -exec cp {} /out/ \;
ls -l /out
