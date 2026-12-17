# Installation

You can install `realtek-mic-effects` from a distribution package or build it from source.

Packages install the plugin files and tools. They do not activate the effects or enable sidetone; activate them as a user after installation.

## Distribution packages

The GitHub release workflow publishes x86_64 packages for:

- Arch Linux
- Debian unstable/testing
- Ubuntu 26.04 LTS
- Fedora 45+
- Alpine edge
- NixOS

Install the package from your distribution's package source (the AUR for Arch) or from the release assets, or build it from the recipe in `packaging/` or `debian/`.

### Arch Linux

Install the AUR package [`realfilter`](https://aur.archlinux.org/packages/realfilter) with an AUR helper:

```bash
yay -S realfilter
# or: paru -S realfilter
```

Or build it manually:

```bash
git clone https://aur.archlinux.org/realfilter.git
cd realfilter
makepkg -si
```

Install Arch packages from the AUR instead of the GitHub release assets.
The AUR package is source-based: `makepkg` downloads the tagged source archive and builds the package on your machine. It does not ship a prebuilt binary.
Do not install the optional `-debug` package unless you need debugging symbols.

### Debian and Ubuntu

```bash
sudo apt install ./realtek-mic-effects_*_amd64.deb
```

For Ubuntu 26.04, use the `ubuntu-26.04-realtek-mic-effects_*_amd64.deb` asset. Debian 13 and Ubuntu 26.10 are not supported because their archives do not provide the required Clang 23 packages.

### Fedora

```bash
sudo dnf install ./realtek-mic-effects-[0-9]*.x86_64.rpm
```

Debug packages are optional. The Fedora spec is the starting point for other RPM distributions; adapt its build requirements and macro names for those distributions.

### Alpine

Alpine packages are signed by the temporary CI build key, so allow the untrusted package signature when installing the release asset:

```bash
sudo apk add --allow-untrusted ./realtek-mic-effects-[0-9]*.apk
```

The Alpine package omits the systemd user unit and the `realtek-mic-sidetone` command because Alpine uses OpenRC. Use the one-off `pw-loopback` command below for live monitoring. The release also includes an optional `realtek-mic-effects-doc` package.

### NixOS

Use the flake package or NixOS module:

```nix
{
  inputs.realfilter.url = "github:gotenksIN/realfilter";

  # In a NixOS configuration:
  imports = [ inputs.realfilter.nixosModules.default ];
  services.realtek-mic-effects.enable = true;
  # Optional:
  # services.realtek-mic-effects.sidetone.enable = true;
}
```

The module leaves effects and sidetone disabled until you enable them. The release Nix tarball is the built store output for inspection; use the flake or the module for installation on NixOS.

### Gentoo

The Gentoo ebuild remains a manual recipe in `packaging/gentoo/`. Copy the package directory into a local overlay, generate its `Manifest`, and emerge it as described in `packaging/README.md`.

## Activate the PipeWire effects

Copy the packaged example to your user PipeWire configuration:

```bash
CONFIG_HOME="${XDG_CONFIG_HOME:-$HOME/.config}"
install -Dm644 /usr/share/realtek-mic-effects/60-realtek-mic-effects.conf \
    "${CONFIG_HOME}/pipewire/pipewire.conf.d/60-realtek-mic-effects.conf"
```

Restart the user PipeWire services and select **Realtek Mic Effects (AEC + NS)** as your input device:

```bash
systemctl --user restart pipewire pipewire-pulse
```

On Alpine/OpenRC, restart PipeWire with OpenRC user service management instead.

Edit `aec.args` in the user config to tune DSP parameters, and pin a specific microphone in `capture.props` if needed. See [Runtime configuration](ARCHITECTURE.md#runtime-configuration) for microphone boost and multi-microphone notes.

## LV2 plugin

The LV2 bundle is installed in the system LV2 directory and is discovered automatically by LV2 hosts:

- `/usr/lib/lv2/rmic_ns.lv2/`
- `/usr/lib64/lv2/rmic_ns.lv2/` on lib64 distributions

No PipeWire configuration or restart is required solely to make the LV2 plugin available.

## Sidetone

On systemd systems, the packaged unit stays disabled until you turn it on:

```bash
realtek-mic-sidetone on
realtek-mic-sidetone status
realtek-mic-sidetone off
```

Use headphones; speakers cause acoustic feedback. On NixOS, enable `services.realtek-mic-effects.sidetone.enable` instead. On Alpine, use:

```bash
pw-loopback -C realtek_mic_effects_source
```

## Build from source

See [ARCHITECTURE.md](ARCHITECTURE.md) for build prerequisites and `./scripts/install.sh`, or use the CMake install rules directly:

```bash
cmake --preset release
cmake --build --preset release -j"$(nproc)"
DESTDIR=/tmp/stage cmake --install build
```
