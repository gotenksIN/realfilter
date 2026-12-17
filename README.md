# Realtek mic effects for PipeWire

Clean-room microphone effects for PipeWire, tuned for rear-panel analog Realtek microphones (`ALC892`) at 44.1 kHz or 48 kHz.
The effects remove speaker echo and background noise from your microphone.

What you get:

- A PipeWire input device with echo cancellation, noise suppression, and a 100 Hz high-pass filter.
- An LV2 noise-suppression plugin for hosts such as Ardour, REAPER, Carla, or a PipeWire filter chain.
- `rmic-process` for cleaning up recorded WAV files.
- Optional live monitoring (sidetone) so you can hear your processed voice in headphones.

## Installation

Requires PipeWire 1.6 or later on x86_64 Linux.

### Arch Linux (AUR)

The AUR package is [`realfilter`](https://aur.archlinux.org/packages/realfilter).
It builds from the tagged source archive on your machine; the AUR does not distribute binaries.

```bash
yay -S realfilter
# or: paru -S realfilter
```

Manual build:

```bash
git clone https://aur.archlinux.org/realfilter.git
cd realfilter
makepkg -si
```

### Other distributions

Use the packages attached to the [latest release](https://github.com/gotenksIN/realfilter/releases) or the recipe for your distribution in `packaging/` or `debian/`.
See [INSTALLATION.md](INSTALLATION.md) for per-distribution commands, including Debian, Ubuntu, Fedora, Alpine, NixOS, and Gentoo notes.

### Activate the effects

Packages install the plugin and tools but do not activate the effects or enable sidetone.
Copy the example config, restart the user PipeWire services, and select **Realtek Mic Effects (AEC + NS)** as your input:

```bash
CONFIG_HOME="${XDG_CONFIG_HOME:-$HOME/.config}"
install -Dm644 /usr/share/realtek-mic-effects/60-realtek-mic-effects.conf \
    "${CONFIG_HOME}/pipewire/pipewire.conf.d/60-realtek-mic-effects.conf"
systemctl --user restart pipewire pipewire-pulse
```

On systemd systems, enable live monitoring with `realtek-mic-sidetone on`.

## Configure

### Microphone boost (0–30 dB)

1. Select **Realtek Mic Effects (AEC + NS)** as your input device in desktop sound settings or your app.
2. Configure hardware rear microphone boost (`ALC892` **Rear Mic Boost** steps from `0` to `+30 dB` in `10 dB` increments; `+10 dB` matches the Realtek Audio Console default):
   1. Find your card number with `arecord -l`.
   2. Set the boost interactively or from the command line:
      - Interactively: open `alsamixer -c <card>`, press `F4` for the **Capture** view, select **Rear Mic Boost**, and adjust to `0`, `10`, `20`, or `30 dB` (shown in the top-left `dB gain` readout).
      - Command line (substitute `0dB`, `10dB`, `20dB`, or `30dB`):

        ```bash
        amixer -c <card> sset 'Rear Mic Boost' 10dB
        ```

   3. Persist the mixer state across reboots:

      ```bash
      sudo alsactl store
      ```

   PipeWire maps `100%` on the hardware mic slider to maximum ALSA gain, stacking `Capture` (`+30 dB`) on top of **Rear Mic Boost** (`+30 dB`) for `+60 dB` total and clipping the input.
   Lower the hardware mic slider in sound settings (or run `pactl set-source-volume <source> 40%`) before fine-tuning `Rear Mic Boost` and `Capture` in `alsamixer`; WirePlumber restores the PipeWire slider value on restart, which otherwise resets raw `amixer` changes back to `100%`.

3. If your system has multiple microphones (such as a webcam mic), pin the hardware mic in `capture.props` inside `${XDG_CONFIG_HOME:-$HOME/.config}/pipewire/pipewire.conf.d/60-realtek-mic-effects.conf` and restart PipeWire:

   ```
   capture.props = {
       node.passive = true
       target.object = "<source_name>"   # see: pactl list short sources
   }
   ```

### Effect settings

Edit `aec.args` in `${XDG_CONFIG_HOME:-$HOME/.config}/pipewire/pipewire.conf.d/60-realtek-mic-effects.conf` and restart PipeWire.
Use `realtek.gain_db` (`-24.0` to `+30.0 dB`, default `0.0`) in `aec.args` for fine digital makeup gain after DSP.
The example config also exposes switches for the high-pass filter, echo cancellation, delay estimation, noise suppression, and their floors.

## Offline WAV processing

Use `rmic-process` after a package install, or `./build/rmic-process` from a source build:

```bash
rmic-process --mic raw_mic.wav --ref speaker_loopback.wav --out clean_mic.wav
```

Omit `--ref` to run without echo cancellation.

| Option | Effect |
| --- | --- |
| `--no-aec` | Disable echo cancellation |
| `--no-ns` | Disable noise suppression |
| `--no-hpf` | Disable the 100 Hz high-pass filter |
| `--floor-db <dB>` | Set the noise suppression floor (default `-18`) |
| `--gain-db <dB>` | Set the digital output gain (default `0`) |

## Live mic monitoring (sidetone)

Sidetone routes the processed microphone signal to your headphones so you can hear your voice or check effect settings.
Always use headphones; speakers cause acoustic feedback.

For a quick one-off test (press Ctrl+C to stop):

```bash
pw-loopback -C realtek_mic_effects_source
```

### Permanent toggleable sidetone

`realtek-mic-sidetone` (from a package install) or `scripts/sidetone.sh` (from a source checkout) manages the `realtek-mic-sidetone` systemd user service, persisting across logins.
The packaged unit stays disabled until you turn sidetone on.
Alpine packages omit the command and unit; use the one-off `pw-loopback -C realtek_mic_effects_source` command there:

| Command | Effect |
| --- | --- |
| `realtek-mic-sidetone on` | Start sidetone now and at login |
| `realtek-mic-sidetone off` | Stop sidetone and disable it at login |
| `realtek-mic-sidetone toggle` | Switch between on and off |
| `realtek-mic-sidetone status` | Show current state and pinned sink |

Bind `realtek-mic-sidetone toggle` (or `<repo>/scripts/sidetone.sh toggle` for a source checkout) to a desktop keyboard shortcut for one-key toggling.

To pin sidetone to a specific headphone sink instead of the default output:

```bash
pactl list short sinks
realtek-mic-sidetone --sink <sink_name>
```

Clear the pin with `realtek-mic-sidetone --sink default`.
Both loopback streams disable fallback (`node.dont-fallback=true`, `node.linger=true`), so sidetone waits if the processed source or pinned sink is absent rather than falling back to the raw mic or speakers.
For extra `pw-loopback` flags (such as `SIDETONE_ARGS="-l 20"`), create `${XDG_CONFIG_HOME:-$HOME/.config}/realtek-mic-effects/sidetone.env`; a sink pinned via `--sink` is stored separately in `sidetone-sink.env` and overrides `-P` in `SIDETONE_ARGS`.

### Sidetone and AEC interaction

The default PipeWire config sets `monitor.mode = true`, feeding the default output monitor into the AEC reference.
If sidetone also plays to that default output while `realtek.aec = true`, your own voice enters the AEC reference and gets cancelled.

Pick one of these setups when using sidetone:

- **Headphones only (simplest):** set `realtek.aec = false` in `aec.args` and restart PipeWire.
  Headphones do not bleed into the mic, so AEC is unnecessary.
- **Speakers + headphone sidetone (keep AEC on):**
  1. In `${XDG_CONFIG_HOME:-$HOME/.config}/pipewire/pipewire.conf.d/60-realtek-mic-effects.conf`, set `monitor.mode = false` and add a dedicated reference sink next to `source.props`:

     ```
     sink.props = {
         node.name = "realtek_mic_effects_sink"
         node.description = "Realtek Mic Effects Reference"
     }
     ```

  2. Restart PipeWire and select **Realtek Mic Effects Reference** as your default playback output.
  3. Pin sidetone to your hardware headphone sink (`realtek-mic-sidetone --sink <sink_name>`) so sidetone bypasses the AEC reference.

## Documentation

- [INSTALLATION.md](INSTALLATION.md): per-distribution install commands.
- [ARCHITECTURE.md](ARCHITECTURE.md): technical overview, build prerequisites, and source installation.
- [packaging/README.md](packaging/README.md): packaging recipes and release workflow.
- [CONTEXT.md](CONTEXT.md): design decisions.
