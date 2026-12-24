# VIGIL Design Direction

## Identity & Mood
VIGIL is a lightweight Rust study chronometer framed as a quiet HD pixel-art sanctuary. Each session sits inside one of five crisp `640x360` 16-bit pixel-art worlds (Knight, Cat, Night City, Station, Orbit) rendered at exact integer multiples (`1280x720` default = `2x`, `640x360` Zen = `1x`) with live pixel-locked subject animations.

## Anti-Slop Design Decisions (R-31)
- **Full-bleed canvas instead of dashboard boxes:** The HD pixel-art scene fills the viewport edge-to-edge. Heavy nested borders and stacked SaaS cards are removed so the artwork and clock breathe.
- **One deliberate accent per world:** Each world derives its single accent directly from the primary light source in its pixel art (bonfire amber, desk-lamp honey, Night City yellow, commuter coral, orbital CRT teal). Neutral darks hold the chrome.
- **Quiet lower-third focus anchor:** A smooth atmospheric scrim darkens only the top and bottom bands so the `Silkscreen Bold` clock and status line stay legible at WCAG AA+ contrast across all five worlds without opaque boxes covering the art.
- **On-demand right slide-over drawer (`Tab`):** Study tasks, laps, 12-week heatmap, session history, subjects, knight rank, and a 6-channel procedural DSP sound mixer live behind a single clean drawer separated by whitespace and 1px horizontal rules.
- **No decorative clutter:** Zero em dashes in UI copy (`R-02`), zero decorative emoji in buttons or headings (`R-04`), zero fake stats or buzzwords (`R-16`, `R-17`).
- **Living subject motion with purpose:** The subjects themselves breathe, blink, sway, and react to clicks (`R-19`). Clicking the sleeping cat wakes it with a soft purr; clicking the campfire stokes sparks; switching worlds crossfades smoothly.

## Typography
- **Display Clock & Numeric Indices:** `Silkscreen Bold` (bundled SIL OFL). Crisp integer-grid legibility matching `640x360` HD pixel art.
- **UI Labels & Turkish Prose:** `Pixelify Sans` (bundled SIL OFL). Full Turkish diacritic coverage (`ğüşıöçĞÜŞİÖÇ`) matching the pixel world.

## Worlds & Tokens
| World | Chassis | Panel | Border | Text | Muted | Accent | Deep Flow |
|---|---|---|---|---|---|---|---|
| Şövalye (`knight`) | `#121114` | `#19181D` | `#34323B` | `#EDE5D6` | `#8B8477` | `#F09B36` | `#F7CE52` |
| Kedi (`cat`) | `#141110` | `#1D1917` | `#3A312C` | `#F0E8DA` | `#8E7F72` | `#E5A454` | `#F5CC6B` |
| Night City (`cyberpunk`) | `#0B0C11` | `#12141D` | `#292E42` | `#E5E8F0` | `#767F99` | `#EBD634` | `#4CD4E3` |
| İstasyon (`station`) | `#10161B` | `#172027` | `#2E3E4A` | `#E6EFEA` | `#79909A` | `#D96A72` | `#F0C66B` |
| Orbit (`orbit`) | `#0C1016` | `#131822` | `#2C374A` | `#E7EDF5` | `#7C8BA1` | `#5AC2C9` | `#EAB661` |

## Dials
- `ENERGY`: 2 (warm, focused, never loud)
- `RHYTHM`: 2 (full-bleed scene + quiet lower anchor + structured drawer)
- `MOTION`: 2 (pixel-locked breathing, blinking, traffic, steam, and smooth crossfades)
