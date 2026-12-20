# RealFilter

Clean-room microphone effects for PipeWire, tuned for rear-panel analog Realtek microphones (`ALC892`) at 44.1 kHz or 48 kHz.
The effects remove speaker echo and background noise from your microphone.

It provides:

- A PipeWire input device with echo cancellation, noise suppression, and a 100 Hz high-pass filter.
- An LV2 noise-suppression plugin for hosts such as Ardour, REAPER, Carla, or a PipeWire filter chain.
- `realfilter-process` for cleaning up recorded WAV files.
- Optional live monitoring (sidetone) so you can hear your processed voice in headphones.

## Installation

Requires PipeWire 1.6 or later on x86_64 Linux.

### Arch Linux (AUR)

Install [`realfilter`](https://aur.archlinux.org/packages/realfilter) with an AUR helper:

```bash
yay -S realfilter
# or: paru -S realfilter
```

To skip the build, install [`realfilter-bin`](https://aur.archlinux.org/packages/realfilter-bin) instead.
It installs the Arch package from the GitHub release.

Or build it manually:

```bash
git clone https://aur.archlinux.org/realfilter.git
cd realfilter
makepkg -si
```

### Other distributions

Use the packages attached to the [latest release](https://github.com/gotenksIN/realfilter/releases) or the recipe for your distribution in `packaging/` or `debian/`.
See [INSTALLATION.md](INSTALLATION.md) for per-distribution commands.

## Turn on the effects

Packages install a PipeWire drop-in at `/usr/share/pipewire/pipewire.conf.d/60-realfilter.conf`, so PipeWire loads RealFilter for every user.
PipeWire reads it when it starts, so log out and back in after you install, or restart PipeWire:

```bash
systemctl --user restart pipewire pipewire-pulse
```

Then select **RealFilter (AEC + NS)** as your input.

## Settings

Your settings live in `${XDG_CONFIG_HOME:-$HOME/.config}/pipewire/pipewire.conf.d/60-realfilter.conf`.
The settings window creates this copy of the packaged drop-in when you first change a setting.
To edit the file by hand, see [Runtime configuration](ARCHITECTURE.md#runtime-configuration).
You can also change every effect setting while PipeWire runs; see [Change settings without restarting](ARCHITECTURE.md#change-settings-without-restarting).

The most common settings are `realfilter.gain_db` (output gain, `-24.0` to `+30.0 dB`) and `realfilter.ns_floor_db` (noise-suppression floor).
For microphone boost, multi-microphone pinning, and every effect option, see [Runtime configuration](ARCHITECTURE.md#runtime-configuration).

### Settings window

Run `realfilter-gui`, or open **RealFilter** from your application menu, to change the effect settings in a window.
It applies every change right away and saves it to `60-realfilter.conf`.
The packages include it, and each GitHub release also attaches standalone binaries for glibc and musl systems.
To build it from a source checkout, use Rust and `rustup`:

```bash
cd gui
cargo run --release
```

## Clean up recordings

```bash
realfilter-process --mic raw_mic.wav --ref speaker_loopback.wav --out clean_mic.wav
```

Omit `--ref` to run without echo cancellation.
Run `realfilter-process --help` for all options.

## Monitor your voice

Always use headphones; speakers cause feedback.
For a quick test, press Ctrl+C to stop:

```bash
pw-loopback -C realfilter_source
```

On systemd systems, the packaged service adds persistent toggling:

```bash
realfilter-sidetone on
realfilter-sidetone status
realfilter-sidetone off
```

For sink pinning and the AEC interaction, see [Sidetone details](ARCHITECTURE.md#sidetone-details).

## Documentation

- [INSTALLATION.md](INSTALLATION.md): per-distribution install commands.
- [ARCHITECTURE.md](ARCHITECTURE.md): technical overview, advanced configuration, build prerequisites, and source installation.
- [packaging/README.md](packaging/README.md): packaging recipes and release workflow.
- [CONTEXT.md](CONTEXT.md): design decisions.
