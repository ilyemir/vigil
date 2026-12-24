<p align="center">
  <img src="assets/logo.png" width="96" alt="VIGIL logo" />
</p>

<h1 align="center">VIGIL</h1>

<p align="center">
  A lightweight cross-platform Rust study chronometer with five HD pixel-art worlds, Flowmodoro break banking, a 6-channel procedural DSP sound mixer, and a Braille terminal UI.
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-F09B36?style=flat-square" alt="MIT License" /></a>
  <img src="https://img.shields.io/badge/rust-edition%202024-B53B1B?style=flat-square" alt="Rust 2024" />
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-5AC2C9?style=flat-square" alt="Cross-platform" />
  <img src="https://img.shields.io/badge/version-0.3.0-EDE5D6?style=flat-square" alt="Version 0.3.0" />
</p>

<p align="center">
  <img src="assets/screenshots/vigil-cat.gif" width="48%" alt="VIGIL Cat animated scene" />
  <img src="assets/screenshots/vigil-knight.gif" width="48%" alt="VIGIL Knight animated scene" />
</p>

## Highlights

- **Five HD `640x360` pixel-art worlds:** Integer-scaled (`2x` on `1280x720`, `1x` in Zen mode) with smooth ~260 ms crossfades and pixel-locked subject animations rather than generic weather overlays.
- **Living, interactive scenes:**
  - **Knight:** Armor breathing cycle, fire-synced visor and sword glint, boiling multi-tongue campfire, rising smoke and embers, swaying moss, and archway shooting star. Click the fire to stoke sparks.
  - **Cat:** Sleeping chest breathing, natural blinking and waking golden eyes, ear twitch, tail and ivy sway, pane-clipped rain with sliding droplets, mug steam, and toggling apartment lights. Click the cat to wake it with a purr and floating pixel hearts.
  - **Night City:** Elevated highway headlight and taillight streams, scanline-scrolling holographic billboards, flying AV spinners, sweeping canyon light, parallax rain, and expanding puddle ripple rings.
  - **Station:** Warm breathing commuter train windows, rising roof-vent exhaust steam, alternating red railway crossing lights, twinkling valley houses, and 3-depth snowfall warmed beneath the platform lamp.
  - **Orbit:** Starfield viewport over a ringed gas giant with limb aurora shimmer, scrolling CRT sine waves and equalizer bars, blinking console LEDs, periodic shooting meteor, and steaming coffee mug.
- **Three timing engines:**
  - **Flowmodoro (`5:1`):** Count up freely and bank earned break time. Past 35 minutes, Deep Flow unlocks a `1.25x` break multiplier.
  - **Pomodoro (`50/10`):** Structured countdown blocks with an automatic long break every fourth cycle.
  - **Chronometer:** Precision stopwatch with Rattrapante split laps and live pace deltas.
- **6-channel procedural DSP sound mixer:** Mix **Campfire**, **Rain**, **26 Hz Cat Purr**, **Deep Hum**, **40 Hz Gamma Binaural**, and **Mechanical Tick** simultaneously at 48 kHz stereo with zero bundled audio files. Soft-knee `tanh` limiting prevents clipping at any combination.
- **Study journal & tasks:** Persisted task checklist with focus-note linking, 12-week heatmap, subject breakdown, focus purity score, streak tracking, knight rank XP progression, Markdown copy, and CSV export.
- **Bilingual (`EN / TR`):** English by default, with a one-click `EN / TR` toggle in the drawer header and `--lang en|tr` CLI flag.
- **Terminal & Waybar integration:** Interactive Ratatui Braille-dial TUI (`vigil tui`), `vigil status --waybar`, `vigil stats`, and `vigil export`.

## Worlds

| Knight (`knight`) | Cat (`cat`) |
| :---: | :---: |
| ![Knight world](assets/screenshots/world-knight.png) | ![Cat world](assets/screenshots/world-cat.png) |

| Night City (`cyberpunk`) | Station (`station`) |
| :---: | :---: |
| ![Night City world](assets/screenshots/world-cyberpunk.png) | ![Station world](assets/screenshots/world-station.png) |

<p align="center">
  <img src="assets/screenshots/world-orbit.png" width="70%" alt="Orbit world" />
</p>

## Drawer, Zen Mode & Braille TUI

| Tasks & 6-Channel Mixer | 12-Week Heatmap & Analytics |
| :---: | :---: |
| ![Tasks drawer](assets/screenshots/drawer-tasks.png) | ![Analytics drawer](assets/screenshots/drawer-analytics.png) |

| Zen Mode (`640x360`) | Braille TUI |
| :---: | :---: |
| ![Zen HUD](assets/screenshots/zen-hud.png) | ![Braille TUI](assets/screenshots/tui-braille.png) |

## Installation

### Windows

Install Rust via [rustup.rs](https://rustup.rs) (with MSVC Build Tools), then run PowerShell:

```powershell
git clone https://github.com/ilyemir/vigil.git
cd vigil
powershell -ExecutionPolicy Bypass -File .\scripts\install-windows.ps1
```

The script builds `target\release\vigil.exe`, copies it to `%LOCALAPPDATA%\Vigil\vigil.exe`, and shows how to add it to your user `PATH`. You can also build manually with `cargo build --release`.

### Linux

Install system development libraries first:

```bash
# Ubuntu / Debian
sudo apt install libasound2-dev libxkbcommon-dev libfontconfig1-dev libgl1-mesa-dev

# Fedora
sudo dnf install alsa-lib-devel libxkbcommon-devel fontconfig-devel mesa-libGL-devel

# Arch Linux
sudo pacman -S alsa-lib libxkbcommon fontconfig mesa
```

Then build and run:

```bash
git clone https://github.com/ilyemir/vigil.git
cd vigil
cargo build --release
./target/release/vigil
```

### macOS

Install Xcode Command Line Tools (`xcode-select --install`) and Rust via [rustup.rs](https://rustup.rs), then:

```bash
git clone https://github.com/ilyemir/vigil.git
cd vigil
cargo build --release
./target/release/vigil
```

## CLI Usage

```bash
vigil                                  # Launch desktop GUI (English default)
vigil --lang tr                        # Override interface language (en or tr)
vigil tui                              # Launch Braille-dial terminal UI
vigil status                           # Print current session status
vigil status --waybar                  # Single-line JSON for Waybar custom modules
vigil stats --days 7                   # Terminal bar chart and subject breakdown
vigil export --format md --out r.md    # Export journal as Markdown
vigil export --format csv --out r.csv  # Export journal as CSV
```

## Data Paths

| Platform | Journal | Live Status IPC |
| --- | --- | --- |
| Windows | `%LOCALAPPDATA%\vigil\journal.json` | `%TEMP%\vigil-live.json` |
| Linux | `~/.local/share/vigil/journal.json` | `$XDG_RUNTIME_DIR/vigil-live.json` |
| macOS | `~/Library/Application Support/vigil/journal.json` | `$TMPDIR/vigil-live.json` |

Existing legacy `kadran/journal.json` files are migrated automatically on first launch.

## Keyboard Shortcuts

| Key | Action |
| --- | --- |
| `Space` | Start / Pause |
| `Tab` | Toggle journal, tasks, and sound mixer drawer |
| `G` | Cycle through all 5 HD worlds |
| `Click` | Interact with the scene (cat / campfire / meteor) |
| `L` | Split Rattrapante lap |
| `B` | Take earned break or return to focus |
| `D` | Mark distraction |
| `S` / `Enter` | Save session |
| `R` | Reset timer |
| `M` | Cycle ambient sound mix |
| `1` - `9` | Select subject |
| `Z` | Toggle Zen compact mode (`640x360`) |
| `P` | Toggle always-on-top |
| `F1` / `?` | Open shortcut reference |

## Documentation & Community

- [Changelog](CHANGELOG.md)
- [Design Direction](DESIGN.md)
- [Contributing Guide](CONTRIBUTING.md)
- [Code of Conduct](CODE_OF_CONDUCT.md)
- [Security Policy](SECURITY.md)

## License

[MIT](LICENSE)
