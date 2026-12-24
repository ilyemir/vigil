# Contributing to VIGIL

Thank you for your interest in improving VIGIL. Contributions of bug fixes, cross-platform improvements, translations, and pixel-art polish are welcome.

## Prerequisites

- Rust toolchain supporting edition `2024` (install via [rustup.rs](https://rustup.rs))
- **Linux (Ubuntu/Debian):** `sudo apt install libasound2-dev libxkbcommon-dev libfontconfig1-dev libgl1-mesa-dev`
- **Windows:** MSVC Build Tools (recommended via rustup)
- **macOS:** Xcode Command Line Tools (`xcode-select --install`)

## Local Checks

Before opening a pull request, please run:

```bash
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
./target/release/vigil --smoke-test
```

## Guidelines

- Keep external dependencies minimal and avoid adding heavy audio asset files; soundscapes are synthesized procedurally in `src/audio.rs`.
- Avoid unverified platform-specific assumptions (use `std::env::temp_dir()`, `replace_file_atomic`, and `#[cfg(...)]` gates for OS tools).
- Keep UI copy concise and clear in both English (`Lang::En`) and Turkish (`Lang::Tr`).
- For visual UI changes, test across all five worlds (`Knight`, `Cat`, `Night City`, `Station`, `Orbit`) and both `Tasks` and `12 Weeks` drawer tabs.
- Do not include secrets, personal `journal.json` files, or `.raw` screenshot dumps in commits.
