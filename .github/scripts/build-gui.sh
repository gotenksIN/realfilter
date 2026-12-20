#!/bin/sh
set -eux

: "${VERSION:?}"

# Build with the toolchain gui/rust-toolchain.toml pins, not the distribution's Rust.
if [ -f /etc/alpine-release ]; then
    apk add --no-cache build-base rustup
    rustup-init -y --profile minimal --default-toolchain none
    libc=musl
    # Rune loads libwayland-client and libxkbcommon with dlopen, which a static musl binary cannot do.
    export RUSTFLAGS="-C target-feature=-crt-static"
else
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -qq
    apt-get install -y -qq --no-install-recommends ca-certificates build-essential git rustup
    libc=gnu
fi
export PATH="${HOME}/.cargo/bin:${PATH}"

mkdir -p /work
cp -a /src/repo/gui /work/gui
cd /work/gui
rustup toolchain install "$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)" --profile minimal
cargo build --release --locked

mkdir -p /out
cp target/release/realfilter-gui "/out/realfilter-gui-${VERSION}-x86_64-linux-${libc}"
ls -l /out
