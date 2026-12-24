# KADRAN Design Direction

## Identity & Mood
KADRAN is a low-strain study chronometer framed as a quiet pixel-art sanctuary. Each session sits inside one of five hand-quantized 16-bit scenes (Knight, Cat, Night City, Station, Library) rendered at exact integer multiples of `320×180` (`1280×720` default = `4×`, `640×360` Zen = `2×`).

## Anti-Slop Design Decisions (R-31)
- **Full-bleed canvas instead of dashboard boxes:** The pixel-art scene fills the viewport edge-to-edge. Heavy nested borders, floating SaaS cards, and stacked boxes are removed so the artwork and clock breathe.
- **One deliberate accent per world:** Each world derives its single accent directly from the light source in its pixel art (bonfire amber, desk-lamp honey, Night City yellow, commuter coral, brass lamp gold). Neutral darks hold the chrome.
- **Quiet lower-third focus anchor:** A smooth atmospheric scrim darkens only the bottom band so the `Silkscreen Bold` clock and controls stay legible at WCAG AA+ contrast without an opaque card covering the art.
- **On-demand right slide-over drawer (`Tab`):** Subjects, daily goal, streak, knight rank, laps, 12-week heatmap, session history, and soundscape DSP live behind a single clean drawer separated by typography, whitespace, and subtle 1px horizontal rules.
- **No decorative clutter:** Zero em dashes in UI copy (`R-02`), zero decorative emoji in buttons or headings (`R-04`), zero fake stats or buzzwords (`R-16`, `R-17`).
- **Motion with purpose:** Ambient rain, snow, embers, AV lights, and candle shimmer reinforce the calm passage of study time (`R-19`). Distraction marks trigger a brief wind gust on the campfire embers.

## Typography
- **Display Clock & Numeric Indices:** `Silkscreen Bold` (bundled SIL OFL). Chosen for authentic 16-bit integer-grid legibility that matches `320×180` pixel art.
- **UI Labels & Turkish Prose:** `Pixelify Sans` (bundled SIL OFL). Full Turkish diacritic coverage (`ğüşıöçĞÜŞİÖÇ`) matching the pixel world without sterile system sans fallback.

## Worlds & Tokens
| World | Chassis | Panel | Border | Text | Muted | Accent | Deep Flow |
|---|---|---|---|---|---|---|---|
| Şövalye (`knight`) | `#121114` | `#19181D` | `#34323B` | `#EDE5D6` | `#9B9488` | `#F09B36` | `#F7CE52` |
| Kedi (`cat`) | `#141110` | `#1D1917` | `#3A312C` | `#F0E8DA` | `#A69689` | `#E5A454` | `#F5CC6B` |
| Night City (`cyberpunk`) | `#0B0C11` | `#12141D` | `#292E42` | `#E5E8F0` | `#8B93AB` | `#EBD634` | `#4CD4E3` |
| İstasyon (`station`) | `#10161B` | `#172027` | `#2E3E4A` | `#E6EFEA` | `#8EA4AE` | `#D96A72` | `#F0C66B` |
| Kütüphane (`library`) | `#12100E` | `#1B1714` | `#382F28` | `#ECE3D2` | `#A19484` | `#DBA24A` | `#F5CD6A` |

## Dials
- `ENERGY`: 2 (warm, focused, never loud)
- `RHYTHM`: 2 (full-bleed scene + quiet lower anchor + structured drawer)
- `MOTION`: 2 (gentle atmospheric pixel loops; zero bouncing UI chrome)
