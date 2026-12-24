# Changelog

All notable changes to VIGIL are documented in this file.

## [0.3.0] - 2026-12-24

### Added
- Cross-platform Windows and macOS support:
  - Atomic file replacement helper (`replace_file_atomic`) fixing Windows `fs::rename` overwrite errors.
  - Portable `std::env::temp_dir()` fallback for `vigil-live.json`.
  - Cross-platform desktop notifications (`notify-send` on Linux, `osascript` on macOS, hidden PowerShell `NotifyIcon` on Windows with `CREATE_NO_WINDOW`).
  - Linux-only `eframe` display features (`wayland`, `x11`) scoped under `[target.'cfg(target_os = "linux")'.dependencies]`.
  - PowerShell build and install script at `scripts/install-windows.ps1`.
- Global English default interface across GUI, Braille TUI, CLI, and Markdown reports.
- Instant `EN / TR` language toggle inside the drawer header (persisted in `journal.json`) plus `--lang en|tr` CLI flag.
- Community health documentation (`CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, issue and PR templates).

### Changed
- Default subjects, knight rank titles, weekday labels, and demo screenshots updated to English.
- Enriched `Cargo.toml` metadata (`authors`, `repository`, `homepage`, `readme`, `keywords`, `categories`).

## [0.2.0] - 2026-12-24

### Added
- Renamed project from `KADRAN` to `VIGIL` with automatic read-migration from legacy `kadran/journal.json`.
- Upgraded all five pixel-art worlds to HD `640x360` (160-color palette) with exact integer scaling (`2x` on `1280x720`, `1x` on `640x360` Zen).
- Replaced Library with the 5th world: **Orbit** (starship observation cabin with ringed planet, live CRT telemetry, console LEDs, meteor, and steaming mug).
- Added pixel-locked subject animations (cat breathing, blinking/waking eyes, ear twitch, tail and ivy sway; knight armor breathing, boiling multi-tongue campfire, shooting star; Night City highway traffic, scanline billboards, puddle ripples; Station train steam and alternating crossing lights).
- Added interactive scene clicks and smooth ~260 ms world crossfades.
- Upgraded audio engine to a 6-channel real-time procedural DSP mixer including a new 26 Hz rhythmic cat purr synthesizer, soft-limited stereo summing, and interaction chimes.
- Added persisted study task checklist inside the drawer (`Tasks` tab) with focus-note linking.

## [0.1.0] - 2026-12-24

### Added
- Initial Rust study chronometer with Flowmodoro (5:1 + `1.25x` Deep Flow bonus), Pomodoro (50/10), and Rattrapante lap stopwatch.
- Procedural 48 kHz stereo ambient audio, 12-week heatmap, session journal, Waybar JSON status, and Ratatui Braille TUI.
