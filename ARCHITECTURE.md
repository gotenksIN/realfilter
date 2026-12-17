# Architecture and development

Technical overview for contributors and packagers.
For durable design decisions, read [CONTEXT.md](CONTEXT.md).
For repository rules, read [AGENTS.md](AGENTS.md).

## Components

- **PipeWire SPA plugin** (`libspa-aec-realtek.so`): 100 Hz high-pass filter, GCC-PHAT delay estimator, two-path PBFDAF echo canceller (AEC), and Bark-band OM-LSA noise/residual-echo suppressor.
- **LV2 plugin** (`rmic_ns.lv2`): standalone OM-LSA noise suppressor with a switchable 100 Hz high-pass filter, without AEC.
- **Offline WAV CLI** (`rmic-process`): processes WAV files through the same DSP pipeline.
- **Sidetone service** (`realtek-mic-sidetone.service` + `scripts/sidetone.sh`): toggleable live mic monitoring, equivalent to Windows **Listen to this device**.

## Installed layout

CMake installs:

- The SPA plugin to the `libspa-0.2` pkg-config `plugindir` under `aec/`.
  Override this with `-DRMIC_SPA_PLUGIN_DIR=<dir>`.
- The LV2 bundle to `${CMAKE_INSTALL_LIBDIR}/lv2/rmic_ns.lv2`.
  Override this with `-DRMIC_LV2_DIR=<dir>`.
- `rmic-process` and `realtek-mic-sidetone` (installed from `scripts/sidetone.sh`) to the binary directory.
- The systemd user unit to `lib/systemd/user`.
  Override this with `-DRMIC_SYSTEMD_USER_UNIT_DIR=<dir>`.
- The example PipeWire config to `${CMAKE_INSTALL_DATADIR}/realtek-mic-effects`.
- `README.md` and `LICENSE` to the documentation directory.

Packages leave the effects and the sidetone unit inactive.
Users activate them as described in [README.md](README.md) and [INSTALLATION.md](INSTALLATION.md).

## Prerequisites

- Clang 23 (`clang-23`, `clang++-23`), LLD 23 (`ld.lld-23`), and LLVM 23 tools (`llvm-ar-23`, `llvm-ranlib-23`)
- CMake 3.31+
- PipeWire 1.6+ with development headers
- FFTW3 single precision with threads, libsndfile, and LV2 development headers

Debian / Ubuntu:

```bash
sudo apt install clang-23 lld-23 llvm-23 cmake pkgconf libfftw3-dev libsndfile1-dev \
    libpipewire-0.3-dev libspa-0.2-dev lv2-dev pipewire-bin alsa-utils \
    pulseaudio-utils
```

If your distribution does not ship LLVM 23, install `clang-23`, `lld-23`, and `llvm-23` from [apt.llvm.org](https://apt.llvm.org).

Verify versions:

```bash
clang-23 --version
ld.lld-23 --version
cmake --version
pkg-config --modversion libpipewire-0.3
```

## Build from source

```bash
cmake --preset release
cmake --build --preset release -j"$(nproc)"
```

The `release` preset builds into `build/` using Clang 23, LLD 23, ThinLTO, CFI/CET hardening, and `-march=native`.
To build portable binaries for other x86-64 CPUs, pass `-DRMIC_NATIVE_ARCH=OFF` when configuring.
If `build/` was configured with a different toolchain, pass `--fresh` to `cmake`.

Outputs:

- `build/libspa-aec-realtek.so` — PipeWire `audio.aec` plugin
- `build/rmic_ns.lv2/` — LV2 plugin bundle
- `build/rmic-process` — offline WAV processor

## Source installation

Run the install script to build and install the LV2 bundle, PipeWire drop-in, sidetone service, and SPA plugin:

```bash
./scripts/install.sh
```

The script installs user files into `~/.lv2/`, `${XDG_CONFIG_HOME:-$HOME/.config}/pipewire/pipewire.conf.d/`, and `${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user/` (preserving an existing `60-realtek-mic-effects.conf` if you modified it).
If your system SPA plugin directory requires root, run the `sudo install` command the script prints.

<details>
<summary>Manual source-install commands</summary>

```bash
CONFIG_HOME="${XDG_CONFIG_HOME:-$HOME/.config}"
sudo install -Dm755 build/libspa-aec-realtek.so \
    "$(pkg-config --variable=plugindir libspa-0.2)/aec/libspa-aec-realtek.so"
install -Dm644 config/60-realtek-mic-effects.conf \
    "${CONFIG_HOME}/pipewire/pipewire.conf.d/60-realtek-mic-effects.conf"
mkdir -p ~/.lv2 && rm -rf ~/.lv2/rmic_ns.lv2 && cp -r build/rmic_ns.lv2 ~/.lv2/
install -Dm644 config/realtek-mic-sidetone.service \
    "${CONFIG_HOME}/systemd/user/realtek-mic-sidetone.service"
systemctl --user daemon-reload
```

</details>

## Packaging

Downstream recipes and release details live in [packaging/README.md](packaging/README.md).
The Debian packaging tree is in `debian/`.
