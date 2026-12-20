# Installation

You can install `realfilter` from a distribution package or build it from source.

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
The `realfilter` AUR package builds the plugins and `realfilter-process` on your machine from the tagged source archive.
It downloads the prebuilt `realfilter-gui` binary from the GitHub release.

To skip the build, install [`realfilter-bin`](https://aur.archlinux.org/packages/realfilter-bin) instead:

```bash
yay -S realfilter-bin
# or: paru -S realfilter-bin
```

`realfilter-bin` installs the files of the Arch package that the release workflow builds and attaches to the GitHub release.
It conflicts with `realfilter`, so install only one of them.
Do not install the optional `-debug` package unless you need debugging symbols.

### Debian and Ubuntu

```bash
sudo apt install ./realfilter_*_amd64.deb
```

For Ubuntu 26.04, use the `ubuntu-26.04-realfilter_*_amd64.deb` asset. Debian 13 and Ubuntu 26.10 are not supported because their archives do not provide the required Clang 23 packages.

### Fedora

```bash
sudo dnf install ./realfilter-[0-9]*.x86_64.rpm
```

Debug packages are optional. The Fedora spec is the starting point for other RPM distributions; adapt its build requirements and macro names for those distributions.

### Alpine

Alpine packages are signed by the temporary CI build key, so allow the untrusted package signature when installing the release asset:

```bash
sudo apk add --allow-untrusted ./realfilter-[0-9]*.apk
```

The Alpine package omits the systemd user unit and the `realfilter-sidetone` command because Alpine uses OpenRC. Use the one-off `pw-loopback` command below for live monitoring. The release also includes an optional `realfilter-doc` package.

### NixOS

Use the flake package or NixOS module:

```nix
{
  inputs.realfilter.url = "github:gotenksIN/realfilter";

  # In a NixOS configuration:
  imports = [ inputs.realfilter.nixosModules.default ];
  services.realfilter.enable = true;
  # Optional:
  # services.realfilter.sidetone.enable = true;
}
```

The module leaves effects and sidetone disabled until you enable them. The release Nix tarball is the built store output for inspection; use the flake or the module for installation on NixOS.

### Gentoo

The Gentoo ebuild remains a manual recipe in `packaging/gentoo/`. Copy the package directory into a local overlay, generate its `Manifest`, and emerge it as described in `packaging/README.md`.

## Turn on the PipeWire effects

Every package except the Nix one installs the drop-in `/usr/share/pipewire/pipewire.conf.d/60-realfilter.conf`, so PipeWire loads RealFilter for every user.
PipeWire reads it when it starts.
After you install, log out and back in, or restart the user PipeWire services:

```bash
systemctl --user restart pipewire pipewire-pulse
```

On Alpine/OpenRC, restart PipeWire with OpenRC user service management instead.
Then select **RealFilter (AEC + NS)** as your input device.

Change the effect settings in `realfilter-gui`.
To tune DSP parameters by hand, or to pin a specific microphone in `capture.props`, edit your user copy as [Runtime configuration](ARCHITECTURE.md#runtime-configuration) describes. See [Runtime configuration](ARCHITECTURE.md#runtime-configuration) for microphone boost and multi-microphone notes.

## LV2 plugin

The LV2 bundle is installed in the system LV2 directory and is discovered automatically by LV2 hosts:

- `/usr/lib/lv2/realfilter_ns.lv2/`
- `/usr/lib64/lv2/realfilter_ns.lv2/` on lib64 distributions

No PipeWire configuration or restart is required solely to make the LV2 plugin available.

## Sidetone

On systemd systems, the packaged unit stays disabled until you turn it on:

```bash
realfilter-sidetone on
realfilter-sidetone status
realfilter-sidetone off
```

Use headphones; speakers cause acoustic feedback. On NixOS, enable `services.realfilter.sidetone.enable` instead. On Alpine, use:

```bash
pw-loopback -C realfilter_source
```

## Build from source

See [ARCHITECTURE.md](ARCHITECTURE.md) for build prerequisites and `./scripts/install.sh`, or use the CMake install rules directly:

```bash
cmake --preset release
cmake --build --preset release -j"$(nproc)"
DESTDIR=/tmp/stage cmake --install build
```
