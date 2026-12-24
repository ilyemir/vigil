use crate::theme::ThemeKind;
use egui::{Color32, ColorImage};

pub const SCENE_W: usize = 320;
pub const SCENE_H: usize = 180;

const KNIGHT_PNG: &[u8] = include_bytes!("../assets/scenes/knight.png");
const CAT_PNG: &[u8] = include_bytes!("../assets/scenes/cat.png");
const CYBERPUNK_PNG: &[u8] = include_bytes!("../assets/scenes/cyberpunk.png");
const STATION_PNG: &[u8] = include_bytes!("../assets/scenes/station.png");
const LIBRARY_PNG: &[u8] = include_bytes!("../assets/scenes/library.png");

/// Live state inputs driving per-world crisp pixel animation overlays.
#[derive(Debug, Clone, Copy)]
pub struct SceneState {
    pub time_secs: f64,
    pub running: bool,
    pub deep_flow: bool,
    pub is_break: bool,
    /// `0.0..=1.0` decaying wind gust when the user logs a distraction (`D`).
    pub distraction_gust: f32,
    pub theme: ThemeKind,
}

/// Cached decoded pixel buffers for all 5 embedded `320×180` worlds.
pub struct SceneBank {
    decoded: [Option<Vec<Color32>>; 5],
    scratch: Vec<Color32>,
}

impl Default for SceneBank {
    fn default() -> Self {
        Self::new()
    }
}

impl SceneBank {
    pub fn new() -> Self {
        Self {
            decoded: [None, None, None, None, None],
            scratch: vec![Color32::BLACK; SCENE_W * SCENE_H],
        }
    }

    /// Renders one complete animated `320×180` frame reusing an internal buffer.
    pub fn render(&mut self, state: SceneState) -> ColorImage {
        let idx = state.theme as usize;
        if self.decoded[idx].is_none() {
            let bytes = match state.theme {
                ThemeKind::Knight => KNIGHT_PNG,
                ThemeKind::Cat => CAT_PNG,
                ThemeKind::Cyberpunk => CYBERPUNK_PNG,
                ThemeKind::Station => STATION_PNG,
                ThemeKind::Library => LIBRARY_PNG,
            };
            let decoded = image::load_from_memory(bytes)
                .expect("embedded scene PNG must decode")
                .to_rgba8();
            assert_eq!(decoded.width() as usize, SCENE_W);
            assert_eq!(decoded.height() as usize, SCENE_H);
            let pixels = decoded
                .pixels()
                .map(|p| Color32::from_rgb(p[0], p[1], p[2]))
                .collect();
            self.decoded[idx] = Some(pixels);
        }
        let base = self.decoded[idx].as_deref().unwrap();
        self.scratch.copy_from_slice(base);
        let t = state.time_secs;

        match state.theme {
            ThemeKind::Knight => animate_knight(&mut self.scratch, t, &state),
            ThemeKind::Cat => animate_cat(&mut self.scratch, t, &state),
            ThemeKind::Cyberpunk => animate_cyberpunk(&mut self.scratch, t, &state),
            ThemeKind::Station => animate_station(&mut self.scratch, t, &state),
            ThemeKind::Library => animate_library(&mut self.scratch, t, &state),
        }

        // Subtle top & bottom atmospheric scrims so HUD text stays crisp without opaque boxes.
        let p = state.theme.palette();
        apply_scrim(&mut self.scratch, p.chassis);

        ColorImage::new([SCENE_W, SCENE_H], self.scratch.clone())
    }
}

#[inline]
fn set_px(buf: &mut [Color32], x: i32, y: i32, c: Color32) {
    if x >= 0 && y >= 0 && (x as usize) < SCENE_W && (y as usize) < SCENE_H {
        buf[y as usize * SCENE_W + x as usize] = c;
    }
}

#[inline]
fn add_px(buf: &mut [Color32], x: i32, y: i32, c: Color32, s: f32) {
    if x >= 0 && y >= 0 && (x as usize) < SCENE_W && (y as usize) < SCENE_H {
        let i = y as usize * SCENE_W + x as usize;
        let o = buf[i];
        let s = s.clamp(0.0, 1.0);
        buf[i] = Color32::from_rgb(
            (o.r() as f32 + c.r() as f32 * s).min(255.0) as u8,
            (o.g() as f32 + c.g() as f32 * s).min(255.0) as u8,
            (o.b() as f32 + c.b() as f32 * s).min(255.0) as u8,
        );
    }
}

#[inline]
fn blend_px(buf: &mut [Color32], x: i32, y: i32, c: Color32, t: f32) {
    if x >= 0 && y >= 0 && (x as usize) < SCENE_W && (y as usize) < SCENE_H {
        let i = y as usize * SCENE_W + x as usize;
        let o = buf[i];
        let t = t.clamp(0.0, 1.0);
        let inv = 1.0 - t;
        buf[i] = Color32::from_rgb(
            (o.r() as f32 * inv + c.r() as f32 * t).round() as u8,
            (o.g() as f32 * inv + c.g() as f32 * t).round() as u8,
            (o.b() as f32 * inv + c.b() as f32 * t).round() as u8,
        );
    }
}

fn apply_scrim(buf: &mut [Color32], tint: Color32) {
    // Top band for quiet header navigation (0..22)
    for y in 0..22 {
        let f = 1.0 - y as f32 / 22.0;
        let alpha = f * f * 0.58;
        let row = y * SCENE_W;
        for x in 0..SCENE_W {
            let o = buf[row + x];
            let inv = 1.0 - alpha;
            buf[row + x] = Color32::from_rgb(
                (o.r() as f32 * inv + tint.r() as f32 * alpha).round() as u8,
                (o.g() as f32 * inv + tint.g() as f32 * alpha).round() as u8,
                (o.b() as f32 * inv + tint.b() as f32 * alpha).round() as u8,
            );
        }
    }
    // Bottom band for clock + controls (112..180) — strong legibility on bright snow/wood
    let start_y = 112usize;
    let span = (SCENE_H - start_y) as f32;
    for y in start_y..SCENE_H {
        let f = (y - start_y) as f32 / span;
        let alpha = (f * f * 0.90).clamp(0.0, 0.90);
        let row = y * SCENE_W;
        for x in 0..SCENE_W {
            let o = buf[row + x];
            let inv = 1.0 - alpha;
            buf[row + x] = Color32::from_rgb(
                (o.r() as f32 * inv + tint.r() as f32 * alpha).round() as u8,
                (o.g() as f32 * inv + tint.g() as f32 * alpha).round() as u8,
                (o.b() as f32 * inv + tint.b() as f32 * alpha).round() as u8,
            );
        }
    }
}

fn animate_knight(buf: &mut [Color32], t: f64, s: &SceneState) {
    let fire_x = 197i32;
    let fire_y = 134i32;
    let power = if s.deep_flow {
        1.25
    } else if s.running {
        1.0
    } else if s.is_break {
        0.75
    } else {
        0.55
    };
    let flicker = ((t * 7.8).sin() * 0.08 + (t * 14.3 + 0.9).sin() * 0.05) as f32;
    let glow = (0.14 * power + flicker).clamp(0.04, 0.28);
    let glow_col = if s.deep_flow {
        Color32::from_rgb(0xF7, 0xCE, 0x52)
    } else {
        Color32::from_rgb(0xF0, 0x9B, 0x36)
    };

    // Subtle pulsing bonfire warmth on surrounding stone & knight armor
    for dy in -42..=22 {
        for dx in -68..=52 {
            let dist = ((dx * dx + dy * dy * 2) as f32).sqrt();
            if dist < 64.0 {
                let fall = (1.0 - dist / 64.0).powi(2);
                add_px(buf, fire_x + dx, fire_y + dy, glow_col, fall * glow);
            }
        }
    }

    // Flickering upper flame tongues stamped right over the fire pit
    let flame_h = (13.0 * power).round() as i32;
    for i in 0..3 {
        let sway = ((t * (8.5 + i as f64 * 2.1) + i as f64).sin() * 2.2
            + s.distraction_gust as f64 * 5.0)
            .round() as i32;
        let fh = flame_h + (((t * 11.0 + i as f64 * 1.7).sin() * 3.0).round() as i32);
        for row in 0..fh {
            let y = fire_y - row;
            let frac = row as f32 / fh.max(1) as f32;
            let x = fire_x + (i - 1) * 3 + (sway as f32 * frac * frac).round() as i32;
            let col = if frac < 0.35 {
                Color32::from_rgb(0xFF, 0xF3, 0xB8)
            } else if frac < 0.72 {
                Color32::from_rgb(0xF7, 0xB9, 0x3E)
            } else {
                Color32::from_rgb(0xE8, 0x6A, 0x24)
            };
            add_px(buf, x, y, col, 0.52 * (1.0 - frac * 0.45));
        }
    }

    // Rising glowing ember sparks (wind-pushed on distraction gust)
    let count = if s.deep_flow { 26 } else { 18 };
    for i in 0..count {
        let fi = i as f64;
        let speed = 13.0 + (i % 5) as f64 * 4.5;
        let life = (t * speed + fi * 17.3) % 78.0;
        let y = fire_y - 6 - life as i32;
        let drift = (life * 0.14 + fi * 1.9).sin() * 8.0
            + (i as f64 - count as f64 * 0.5) * 1.1
            + s.distraction_gust as f64 * life * 0.85;
        let x = fire_x + drift.round() as i32;
        let col = if life < 22.0 {
            Color32::from_rgb(0xFF, 0xF0, 0x9C)
        } else if life < 50.0 {
            Color32::from_rgb(0xF0, 0x9B, 0x36)
        } else {
            Color32::from_rgb(0xC9, 0x4E, 0x24)
        };
        set_px(buf, x, y, col);
    }

    // Twinkling stars visible through the stone archway
    for &(sx, sy, ph) in &[(226, 30, 0.2), (242, 24, 1.5), (255, 38, 2.7), (235, 48, 3.8)] {
        let tw = ((t * 1.9 + ph).sin() + 1.0) * 0.5;
        if tw > 0.65 {
            add_px(buf, sx, sy, Color32::from_rgb(0xE8, 0xEC, 0xFF), (tw as f32 - 0.5) * 0.9);
        }
    }

    // Extra golden fireflies during Deep Flow
    if s.deep_flow {
        for i in 0..6 {
            let fi = i as f64;
            let fx = 80.0 + ((t * (0.28 + fi * 0.04) + fi * 2.1).sin() * 0.5 + 0.5) * 185.0;
            let fy = 40.0 + ((t * (0.37 + fi * 0.05) + fi * 1.4).cos() * 0.5 + 0.5) * 76.0;
            let p = ((t * 2.4 + fi * 1.3).sin() + 1.0) * 0.5;
            if p > 0.45 {
                add_px(buf, fx.round() as i32, fy.round() as i32, glow_col, p as f32 * 0.85);
            }
        }
    }
}

fn animate_cat(buf: &mut [Color32], t: f64, s: &SceneState) {
    // Diagonal gentle midnight rain confined to the window glass panes (x: 68..252, y: 0..118)
    let rain_col = Color32::from_rgb(0x9E, 0xB8, 0xD4);
    for i in 0..38 {
        let fi = i as f64;
        let speed = 52.0 + (i % 4) as f64 * 12.0;
        let py = (t * speed + fi * 31.7) % 126.0;
        let px = 68.0 + ((fi * 23.1 + py * -0.28 + 320.0) % 184.0);
        let ix = px.round() as i32;
        let iy = py.round() as i32;
        // Skip central wooden mullion frame
        if (152..=168).contains(&ix) || (42..=48).contains(&iy) {
            continue;
        }
        blend_px(buf, ix, iy, rain_col, 0.28);
        blend_px(buf, ix - 1, iy + 1, rain_col, 0.20);
        blend_px(buf, ix - 2, iy + 2, rain_col, 0.12);
    }

    // Warm subtle breathing pulse on the brass desk lamp
    let lamp_pulse = (((t * 1.7).sin() * 0.5 + 0.5) as f32) * if s.deep_flow { 0.14 } else { 0.08 };
    let lamp_col = Color32::from_rgb(0xF5, 0xB8, 0x5C);
    for dy in -28..=28 {
        for dx in -28..=28 {
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            if d < 28.0 {
                add_px(buf, 224 + dx, 78 + dy, lamp_col, (1.0 - d / 28.0).powi(2) * lamp_pulse);
            }
        }
    }

    // Rising cozy mug steam wisps
    let steam_col = Color32::from_rgb(0xE8, 0xDE, 0xCC);
    for i in 0..5 {
        let fi = i as f64;
        let rise = (t * 8.0 + fi * 4.4) % 20.0;
        let sx = 214.0 + (rise * 0.35 + fi).sin() * 2.2;
        let sy = 104.0 - rise;
        let alpha = (1.0 - rise as f32 / 20.0) * 0.36;
        blend_px(buf, sx.round() as i32, sy.round() as i32, steam_col, alpha);
    }
}

fn animate_cyberpunk(buf: &mut [Color32], t: f64, s: &SceneState) {
    // Misty Night City diagonal rain
    let rain_col = Color32::from_rgb(0x76, 0x9C, 0xB8);
    for i in 0..52 {
        let fi = i as f64;
        let speed = 82.0 + (i % 5) as f64 * 14.0;
        let py = (t * speed + fi * 29.0) % 142.0;
        let px = (fi * 37.3 + 400.0 - py * 0.24) % SCENE_W as f64;
        let ix = px.round() as i32;
        let iy = py.round() as i32;
        blend_px(buf, ix, iy, rain_col, 0.22);
        blend_px(buf, ix - 1, iy + 2, rain_col, 0.14);
    }

    // Distant flying AV cars cruising along skyline lanes
    let avs = [
        (58, 18.0, 1.0, Color32::from_rgb(0x4C, 0xD4, 0xE3), 12.0),
        (72, -14.0, -1.0, Color32::from_rgb(0xE8, 0x4A, 0x6A), 85.0),
        (94, 24.0, 1.0, Color32::from_rgb(0xEB, 0xD6, 0x34), 160.0),
        (106, -19.0, -1.0, Color32::from_rgb(0x4C, 0xD4, 0xE3), 240.0),
    ];
    for (ly, speed, dir, col, offset) in avs {
        let x = ((offset + t * speed).rem_euclid(SCENE_W as f64)).round() as i32;
        if (60..260).contains(&x) {
            set_px(buf, x, ly, col);
            set_px(buf, x - (dir as i32), ly, col);
            add_px(buf, x - (dir as i32) * 2, ly, col, 0.45);
            add_px(buf, x, ly - 1, col, 0.20);
        }
    }

    // Subtle neon shimmer on wet balcony concrete
    let shimmer = ((t * 2.6).sin() * 0.5 + 0.5) as f32 * if s.deep_flow { 0.16 } else { 0.08 };
    let cyan = Color32::from_rgb(0x4C, 0xD4, 0xE3);
    let yellow = Color32::from_rgb(0xEB, 0xD6, 0x34);
    for x in 40..280 {
        if (x / 18) % 2 == 0 {
            add_px(buf, x, 162, cyan, shimmer * 0.4);
        } else if (x / 23) % 3 == 0 {
            add_px(buf, x, 166, yellow, shimmer * 0.35);
        }
    }
}

fn animate_station(buf: &mut [Color32], t: f64, s: &SceneState) {
    // Two-depth drifting winter snowfall
    let far_snow = Color32::from_rgb(0xC2, 0xD4, 0xDC);
    let near_snow = Color32::from_rgb(0xEF, 0xF5, 0xF8);
    let wind = 10.0 + s.distraction_gust as f64 * 26.0;

    for i in 0..46 {
        let fi = i as f64;
        let speed = 13.0 + (i % 4) as f64 * 3.5;
        let y = (t * speed + fi * 19.3) % (SCENE_H as f64 - 8.0);
        let x = (fi * 41.7 + t * wind * 0.45 + (y * 0.08 + fi).sin() * 4.5)
            .rem_euclid(SCENE_W as f64);
        blend_px(buf, x.round() as i32, y.round() as i32, far_snow, 0.55);
    }
    for i in 0..22 {
        let fi = i as f64;
        let speed = 22.0 + (i % 3) as f64 * 5.0;
        let y = (t * speed + fi * 27.1) % (SCENE_H as f64 - 6.0);
        let x = (fi * 59.3 + t * wind + (y * 0.1 + fi * 1.4).sin() * 6.0)
            .rem_euclid(SCENE_W as f64);
        let ix = x.round() as i32;
        let iy = y.round() as i32;
        blend_px(buf, ix, iy, near_snow, 0.85);
        if i % 3 == 0 {
            blend_px(buf, ix + 1, iy, far_snow, 0.40);
        }
    }

    // Pulsing red railway crossing signal on the left track
    let blink = ((t * 2.1).sin() * 0.5 + 0.5) as f32;
    if blink > 0.3 {
        let red = Color32::from_rgb(0xF0, 0x5A, 0x5A);
        add_px(buf, 54, 91, red, blink * 0.75);
        add_px(buf, 53, 91, red, blink * 0.35);
        add_px(buf, 55, 91, red, blink * 0.35);
    }

    // Gentle warm pulse on overhead station lamp
    let lamp_p = ((t * 1.4).sin() * 0.5 + 0.5) as f32 * if s.deep_flow { 0.15 } else { 0.08 };
    let warm = Color32::from_rgb(0xF5, 0xC6, 0x70);
    for dy in -18..=18 {
        for dx in -18..=18 {
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            if d < 18.0 {
                add_px(buf, 181 + dx, 36 + dy, warm, (1.0 - d / 18.0).powi(2) * lamp_p);
            }
        }
    }
}

fn animate_library(buf: &mut [Color32], t: f64, s: &SceneState) {
    // Rain streaks on the arched window (x: 131..190, y: 20..94)
    let rain_col = Color32::from_rgb(0x90, 0xAC, 0xC8);
    for i in 0..22 {
        let fi = i as f64;
        let speed = 46.0 + (i % 3) as f64 * 10.0;
        let py = 20.0 + ((t * speed + fi * 17.0) % 74.0);
        let px = 132.0 + ((fi * 13.7 + 120.0 - py * 0.2) % 56.0);
        let ix = px.round() as i32;
        let iy = py.round() as i32;
        if (157..=162).contains(&ix) {
            continue;
        }
        blend_px(buf, ix, iy, rain_col, 0.26);
        blend_px(buf, ix - 1, iy + 1, rain_col, 0.16);
    }

    // Warm candle flicker at (123, 98)
    let flick = ((t * 9.2).sin() * 0.5 + (t * 15.7).cos() * 0.5) as f32;
    let candle_col = Color32::from_rgb(0xF5, 0xC0, 0x58);
    let strength = (0.12 + flick * 0.05 + if s.deep_flow { 0.06 } else { 0.0 }).clamp(0.05, 0.24);
    for dy in -22..=22 {
        for dx in -22..=22 {
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            if d < 22.0 {
                add_px(buf, 123 + dx, 98 + dy, candle_col, (1.0 - d / 22.0).powi(2) * strength);
            }
        }
    }
    let tip_x = 123 + ((t * 10.0).sin() * 0.8 + s.distraction_gust as f64 * 2.0).round() as i32;
    add_px(buf, tip_x, 96, Color32::from_rgb(0xFF, 0xF0, 0xA8), 0.72);

    // Floating golden dust motes in banker lamp beam
    let mote_col = Color32::from_rgb(0xF5, 0xCD, 0x6A);
    for i in 0..10 {
        let fi = i as f64;
        let mx = 86.0 + ((t * (0.22 + fi * 0.04) + fi * 1.9).sin() * 0.5 + 0.5) * 90.0;
        let my = 66.0 + ((t * (0.31 + fi * 0.05) + fi * 2.3).cos() * 0.5 + 0.5) * 48.0;
        let alpha = ((t * 1.8 + fi * 1.1).sin() * 0.5 + 0.5) as f32 * 0.48;
        if alpha > 0.18 {
            add_px(buf, mx.round() as i32, my.round() as i32, mote_col, alpha);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_five_embedded_worlds_decode_and_animate() {
        let mut bank = SceneBank::new();
        for theme in ThemeKind::ALL {
            let f1 = bank.render(SceneState {
                time_secs: 0.0,
                running: true,
                deep_flow: false,
                is_break: false,
                distraction_gust: 0.0,
                theme,
            });
            let f2 = bank.render(SceneState {
                time_secs: 1.4,
                running: true,
                deep_flow: true,
                is_break: false,
                distraction_gust: 0.5,
                theme,
            });
            assert_eq!(f1.resolution(), [SCENE_W, SCENE_H]);
            assert_eq!(f2.resolution(), [SCENE_W, SCENE_H]);
            assert_ne!(f1.pixels(), f2.pixels(), "{theme:?} should animate between frames");
        }
    }
}
