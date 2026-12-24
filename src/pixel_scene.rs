use crate::theme::ThemeKind;
use egui::{Color32, ColorImage};

pub const SCENE_W: usize = 640;
pub const SCENE_H: usize = 360;

const KNIGHT_PNG: &[u8] = include_bytes!("../assets/scenes/knight.png");
const CAT_PNG: &[u8] = include_bytes!("../assets/scenes/cat.png");
const CYBERPUNK_PNG: &[u8] = include_bytes!("../assets/scenes/cyberpunk.png");
const STATION_PNG: &[u8] = include_bytes!("../assets/scenes/station.png");
const ORBIT_PNG: &[u8] = include_bytes!("../assets/scenes/orbit.png");

/// Live state inputs driving per-world HD pixel-locked subject animations.
#[derive(Debug, Clone, Copy)]
pub struct SceneState {
    pub time_secs: f64,
    pub running: bool,
    pub deep_flow: bool,
    pub is_break: bool,
    /// `0.0..=1.0` decaying wind gust when the user logs a distraction (`D`).
    pub distraction_gust: f32,
    /// `0.0..=1.0` decaying pulse from clicking the world or starting a session.
    pub interaction_pulse: f32,
    /// Optional scene pixel coordinate (`0..640`, `0..360`) of the last interaction click.
    pub interaction_pos: Option<(i32, i32)>,
    pub theme: ThemeKind,
}

/// Cached decoded pixel buffers for all 5 embedded HD `640×360` worlds.
pub struct SceneBank {
    decoded: [Option<Vec<Color32>>; 5],
    scratch: Vec<Color32>,
    scratch_prev: Vec<Color32>,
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
            scratch_prev: vec![Color32::BLACK; SCENE_W * SCENE_H],
        }
    }

    fn ensure_decoded(&mut self, theme: ThemeKind) -> &[Color32] {
        let idx = theme as usize;
        if self.decoded[idx].is_none() {
            let bytes = match theme {
                ThemeKind::Knight => KNIGHT_PNG,
                ThemeKind::Cat => CAT_PNG,
                ThemeKind::Cyberpunk => CYBERPUNK_PNG,
                ThemeKind::Station => STATION_PNG,
                ThemeKind::Orbit => ORBIT_PNG,
            };
            let decoded = image::load_from_memory(bytes)
                .expect("embedded HD scene PNG must decode")
                .to_rgba8();
            assert_eq!(decoded.width() as usize, SCENE_W);
            assert_eq!(decoded.height() as usize, SCENE_H);
            let pixels = decoded
                .pixels()
                .map(|p| Color32::from_rgb(p[0], p[1], p[2]))
                .collect();
            self.decoded[idx] = Some(pixels);
        }
        self.decoded[idx].as_deref().unwrap()
    }

    fn render_into_buf(base: &[Color32], dst: &mut [Color32], state: SceneState) {
        dst.copy_from_slice(base);
        let t = state.time_secs;
        match state.theme {
            ThemeKind::Knight => animate_knight(base, dst, t, &state),
            ThemeKind::Cat => animate_cat(base, dst, t, &state),
            ThemeKind::Cyberpunk => animate_cyberpunk(base, dst, t, &state),
            ThemeKind::Station => animate_station(base, dst, t, &state),
            ThemeKind::Orbit => animate_orbit(base, dst, t, &state),
        }
        // Brief gentle sparkle feedback at exact user click position
        if state.interaction_pulse > 0.35
            && let Some((cx, cy)) = state.interaction_pos
        {
            let a = (state.interaction_pulse - 0.35) * 1.1;
            draw_pixel_sparkle(dst, cx, cy, state.theme.palette().deep_flow, a, true);
        }
        apply_scrim(dst, state.theme.palette().chassis);
    }

    /// Renders one complete animated `640×360` frame.
    #[cfg(test)]
    pub fn render(&mut self, state: SceneState) -> ColorImage {
        self.render_blended(state, None, 1.0)
    }

    /// Renders an animated `640×360` frame, smoothly crossfading from `prev_theme` when `blend_t < 1.0`.
    pub fn render_blended(
        &mut self,
        state: SceneState,
        prev_theme: Option<ThemeKind>,
        blend_t: f32,
    ) -> ColorImage {
        let idx = state.theme as usize;
        self.ensure_decoded(state.theme);
        if let Some(prev) = prev_theme
            && prev != state.theme
            && blend_t < 0.995
        {
            let prev_idx = prev as usize;
            self.ensure_decoded(prev);
            let cur_base = self.decoded[idx].as_deref().unwrap();
            Self::render_into_buf(cur_base, &mut self.scratch, state);

            let prev_state = SceneState { theme: prev, ..state };
            let prev_base = self.decoded[prev_idx].as_deref().unwrap();
            Self::render_into_buf(prev_base, &mut self.scratch_prev, prev_state);

            let k = smoothstep(blend_t.clamp(0.0, 1.0));
            let inv = 1.0 - k;
            for i in 0..self.scratch.len() {
                let a = self.scratch_prev[i];
                let b = self.scratch[i];
                self.scratch[i] = Color32::from_rgb(
                    (a.r() as f32 * inv + b.r() as f32 * k).round() as u8,
                    (a.g() as f32 * inv + b.g() as f32 * k).round() as u8,
                    (a.b() as f32 * inv + b.b() as f32 * k).round() as u8,
                );
            }
            return ColorImage::new([SCENE_W, SCENE_H], self.scratch.clone());
        }

        let base = self.decoded[idx].as_deref().unwrap();
        Self::render_into_buf(base, &mut self.scratch, state);
        ColorImage::new([SCENE_W, SCENE_H], self.scratch.clone())
    }
}

#[inline]
fn smoothstep(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn get_px(buf: &[Color32], x: i32, y: i32) -> Color32 {
    let cx = x.clamp(0, SCENE_W as i32 - 1) as usize;
    let cy = y.clamp(0, SCENE_H as i32 - 1) as usize;
    buf[cy * SCENE_W + cx]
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

#[inline]
fn fill_rect(buf: &mut [Color32], x: i32, y: i32, w: i32, h: i32, c: Color32, alpha: f32) {
    for dy in 0..h {
        for dx in 0..w {
            blend_px(buf, x + dx, y + dy, c, alpha);
        }
    }
}

#[inline]
fn luma(c: Color32) -> f32 {
    0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32
}

/// Shifts pixels matching `mask` inside `rect = [x0, y0, x1, y1]` vertically by `dy` px
/// while softly preserving edges so breathing causes zero black tears.
fn shift_region_vertical(
    dst: &mut [Color32],
    base: &[Color32],
    rect: [i32; 4],
    dy: i32,
    mask: impl Fn(i32, i32, Color32) -> bool,
) {
    if dy == 0 {
        return;
    }
    let [x0, y0, x1, y1] = rect;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let src_y = y - dy;
            if src_y >= y0 && src_y <= y1 {
                let c = get_px(base, x, src_y);
                if mask(x, src_y, c) {
                    set_px(dst, x, y, c);
                }
            }
        }
    }
}

/// Shifts pixels matching `mask` inside `rect = [x0, y0, x1, y1]` horizontally by `dx` px.
fn shift_region_horizontal(
    dst: &mut [Color32],
    base: &[Color32],
    rect: [i32; 4],
    dx_for_row: impl Fn(i32) -> i32,
    mask: impl Fn(i32, i32, Color32) -> bool,
) {
    let [x0, y0, x1, y1] = rect;
    for y in y0..=y1 {
        let dx = dx_for_row(y);
        if dx == 0 {
            continue;
        }
        for x in x0..=x1 {
            let sx = x - dx;
            if sx >= x0 && sx <= x1 {
                let c = get_px(base, sx, y);
                if mask(sx, y, c) {
                    set_px(dst, x, y, c);
                }
            }
        }
    }
}

fn draw_pixel_heart(buf: &mut [Color32], cx: i32, cy: i32, col: Color32, alpha: f32) {
    const HEART: [&str; 5] = [
        ".X.X.",
        "XXXXX",
        "XXXXX",
        ".XXX.",
        "..X..",
    ];
    for (ry, row) in HEART.iter().enumerate() {
        for (rx, ch) in row.bytes().enumerate() {
            if ch == b'X' {
                blend_px(buf, cx + rx as i32 - 2, cy + ry as i32 - 2, col, alpha);
            }
        }
    }
}

fn draw_pixel_sparkle(buf: &mut [Color32], cx: i32, cy: i32, col: Color32, alpha: f32, big: bool) {
    add_px(buf, cx, cy, col, alpha);
    add_px(buf, cx - 1, cy, col, alpha * 0.6);
    add_px(buf, cx + 1, cy, col, alpha * 0.6);
    add_px(buf, cx, cy - 1, col, alpha * 0.6);
    add_px(buf, cx, cy + 1, col, alpha * 0.6);
    if big {
        add_px(buf, cx - 2, cy, col, alpha * 0.25);
        add_px(buf, cx + 2, cy, col, alpha * 0.25);
        add_px(buf, cx, cy - 2, col, alpha * 0.25);
        add_px(buf, cx, cy + 2, col, alpha * 0.25);
    }
}

fn draw_expanding_ring(buf: &mut [Color32], cx: i32, cy: i32, rx: f32, ry: f32, col: Color32, alpha: f32) {
    let steps = 28usize;
    for i in 0..steps {
        let a = (i as f32 / steps as f32) * std::f32::consts::TAU;
        let x = cx + (a.cos() * rx).round() as i32;
        let y = cy + (a.sin() * ry).round() as i32;
        add_px(buf, x, y, col, alpha);
    }
}

fn draw_soft_glow(buf: &mut [Color32], cx: i32, cy: i32, radius: i32, col: Color32, strength: f32) {
    let rf = radius as f32;
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            if d < rf {
                let fall = (1.0 - d / rf).powi(2);
                add_px(buf, cx + dx, cy + dy, col, fall * strength);
            }
        }
    }
}

fn apply_scrim(buf: &mut [Color32], tint: Color32) {
    // Top atmospheric band for floating navigation bar (0..44)
    for y in 0..44 {
        let f = 1.0 - y as f32 / 44.0;
        let alpha = f * f * 0.56;
        let row = y * SCENE_W;
        let inv = 1.0 - alpha;
        for x in 0..SCENE_W {
            let o = buf[row + x];
            buf[row + x] = Color32::from_rgb(
                (o.r() as f32 * inv + tint.r() as f32 * alpha).round() as u8,
                (o.g() as f32 * inv + tint.g() as f32 * alpha).round() as u8,
                (o.b() as f32 * inv + tint.b() as f32 * alpha).round() as u8,
            );
        }
    }
    // Bottom band for crisp Silkscreen clock + quiet controls (226..360)
    let start_y = 226usize;
    let span = (SCENE_H - start_y) as f32;
    for y in start_y..SCENE_H {
        let f = (y - start_y) as f32 / span;
        let alpha = (f * f * 0.88).clamp(0.0, 0.88);
        let row = y * SCENE_W;
        let inv = 1.0 - alpha;
        for x in 0..SCENE_W {
            let o = buf[row + x];
            buf[row + x] = Color32::from_rgb(
                (o.r() as f32 * inv + tint.r() as f32 * alpha).round() as u8,
                (o.g() as f32 * inv + tint.g() as f32 * alpha).round() as u8,
                (o.b() as f32 * inv + tint.b() as f32 * alpha).round() as u8,
            );
        }
    }
}

/// Checks whether a pixel belongs to the wide octagonal starship viewport glass in `orbit.png`.
#[inline]
fn in_orbit_viewport(x: i32, y: i32) -> bool {
    if !(86..=552).contains(&x) || !(44..=204).contains(&y) {
        return false;
    }
    // Skip left/right beveled corner frames
    let dx_l = x - 86;
    let dx_r = 552 - x;
    let dy_t = y - 44;
    let dy_b = 204 - y;
    if dx_l + dy_t < 46 || dx_r + dy_t < 46 || dx_l + dy_b < 46 || dx_r + dy_b < 46 {
        return false;
    }
    // Skip internal vertical slanted strut frames near x=166 and x=472
    let left_strut_x = 194 - ((y - 110).abs() as f32 * 0.34) as i32;
    if (x - left_strut_x).abs() < 6 {
        return false;
    }
    let right_strut_x = 446 + ((y - 110).abs() as f32 * 0.34) as i32;
    (x - right_strut_x).abs() >= 6
}

// =========================================================================
// WORLD 1: KNIGHT (Resting Knight, Breathing Armor, Boiling Campfire)
// =========================================================================
fn animate_knight(base: &[Color32], buf: &mut [Color32], t: f64, s: &SceneState) {
    let fire_x = 392i32;
    let fire_y = 266i32;

    // 1. Calm resting knight breathing (1px vertical chest/pauldron/helm heave on 4.2s cycle)
    let breath = ((t * std::f64::consts::TAU / 4.2).sin() * 0.5 + 0.5) as f32;
    if breath > 0.56 {
        shift_region_vertical(buf, base, [178, 124, 240, 214], -1, |x, y, c| {
            // Restrict to bright steel/leather armor pixels + dark outline near torso core
            let dx = (x - 207) as f32;
            let dy = (y - 166) as f32;
            let inside = (dx / 30.0).powi(2) + (dy / 40.0).powi(2) <= 1.0;
            inside && luma(c) > 28.0
        });
    }

    // 2. Subtle draft sway on hanging dungeon moss vines (top-center)
    shift_region_horizontal(
        buf,
        base,
        [262, 0, 308, 108],
        |y| {
            let weight = (y as f32 / 108.0).clamp(0.0, 1.0);
            if weight < 0.25 {
                0
            } else {
                ((t * 1.45 + y as f64 * 0.05).sin() * weight as f64 * 1.15
                    + s.distraction_gust as f64 * weight as f64 * 2.2)
                    .round() as i32
            }
        },
        |_x, _y, c| c.g() > c.b() + 4 && luma(c) > 26.0,
    );

    // 3. Fire intensity reacting to timer state & click stoke
    let power = if s.deep_flow {
        1.28
    } else if s.running {
        1.02
    } else if s.is_break {
        0.74
    } else {
        0.58
    } + s.interaction_pulse * 0.45;
    let flicker = ((t * 7.6).sin() * 0.07 + (t * 14.7 + 0.9).sin() * 0.05) as f32;
    let glow_strength = (0.14 * power + flicker).clamp(0.05, 0.34);
    let glow_col = if s.deep_flow {
        Color32::from_rgb(0xF7, 0xCE, 0x52)
    } else {
        Color32::from_rgb(0xF0, 0x9B, 0x36)
    };

    // Dynamic firelight wash over flagstones and knight armor
    for dy in -108..=52 {
        for dx in -172..=124 {
            let dist = ((dx * dx + dy * dy * 2) as f32).sqrt();
            if dist < 146.0 {
                let fall = (1.0 - dist / 146.0).powi(2);
                add_px(buf, fire_x + dx, fire_y + dy, glow_col, fall * glow_strength);
            }
        }
    }

    // 4. Fire-synced warm specular rim pulsing on knight's visor & sword blade
    let rim_pulse = (0.35 + flicker * 2.5 + s.interaction_pulse * 0.35).clamp(0.15, 0.82);
    for (vx, vy) in [(208, 157), (210, 157), (212, 157), (214, 156), (216, 155)] {
        add_px(buf, vx, vy, Color32::from_rgb(0xFF, 0xD8, 0x82), rim_pulse * 0.72);
    }
    // Sword edge moving glint
    let glint_pos = ((t * 0.45) % 1.0) as f32;
    let gx = (113.0 + glint_pos * 34.0).round() as i32;
    let gy = (196.0 + glint_pos * 88.0).round() as i32;
    add_px(buf, gx, gy, Color32::from_rgb(0xFF, 0xF0, 0xC8), 0.55);
    add_px(buf, gx + 1, gy + 2, Color32::from_rgb(0xF0, 0xB8, 0x62), 0.38);

    // 5. Boiling multi-layer pixel campfire flames (5 erratic tongues + core)
    let wind = s.distraction_gust as f64 * 12.0;
    for i in -2..=2 {
        let fi = i as f64;
        let phase = t * (8.4 + fi.abs() * 1.9) + fi * 1.47;
        let base_h = match i {
            0 => 48.0,
            -1 | 1 => 36.0,
            _ => 24.0,
        };
        let fh = ((base_h + (phase * 1.3).sin() * 8.0) * power as f64).round() as i32;
        let half_w = match i {
            0 => 7,
            -1 | 1 => 5,
            _ => 4,
        };
        for row in 0..fh.max(6) {
            let frac = row as f32 / fh.max(1) as f32;
            let curl = ((phase - frac as f64 * 2.8).sin() * (4.0 * frac as f64)
                + wind * frac as f64 * frac as f64)
                .round() as i32;
            let cx = fire_x + i * 7 + curl;
            let cy = fire_y - row;
            let w = ((1.0 - frac * 0.85) * half_w as f32).ceil() as i32;
            for dx in -w..=w {
                let edge = dx.abs() as f32 / w.max(1) as f32;
                let col = if frac < 0.28 && edge < 0.55 {
                    Color32::from_rgb(0xFF, 0xF6, 0xC8)
                } else if frac < 0.62 {
                    Color32::from_rgb(0xFA, 0xB8, 0x3E)
                } else {
                    Color32::from_rgb(0xE0, 0x5E, 0x22)
                };
                let alpha = (0.58 * (1.0 - frac * 0.42) * (1.0 - edge * 0.35)).clamp(0.08, 0.72);
                add_px(buf, cx + dx, cy, col, alpha);
            }
        }
    }

    // 6. Faint curling heat/smoke wisps rising into dungeon vault
    let smoke_col = Color32::from_rgb(0x8E, 0x86, 0x82);
    for i in 0..10 {
        let fi = i as f64;
        let life = (t * 14.0 + fi * 12.7) % 125.0;
        let frac = life as f32 / 125.0;
        let sy = fire_y - 44 - life.round() as i32;
        let sx = fire_x as f64 + (life * 0.08 + fi * 1.3).sin() * 14.0 + wind * frac as f64 * 1.4;
        let a = (1.0 - frac) * 0.14;
        fill_rect(buf, sx.round() as i32, sy, 3, 2, smoke_col, a);
    }

    // 7. Rising ember sparks (extra burst when campfire is clicked)
    let spark_count = if s.interaction_pulse > 0.1 {
        52
    } else if s.deep_flow {
        40
    } else {
        28
    };
    for i in 0..spark_count {
        let fi = i as f64;
        let speed = 22.0 + (i % 6) as f64 * 7.5 + s.interaction_pulse as f64 * 28.0;
        let life = (t * speed + fi * 23.1) % 158.0;
        let y = fire_y - 16 - life as i32;
        let drift = (life * 0.09 + fi * 1.9).sin() * 18.0
            + ((i % 7) as f64 - 3.0) * 6.5
            + wind * life * 0.032;
        let x = fire_x + drift.round() as i32;
        let col = if life < 42.0 {
            Color32::from_rgb(0xFF, 0xF2, 0xA8)
        } else if life < 96.0 {
            Color32::from_rgb(0xF5, 0xA2, 0x3A)
        } else {
            Color32::from_rgb(0xC9, 0x4E, 0x24)
        };
        if i % 4 == 0 && life < 68.0 {
            set_px(buf, x, y, col);
            set_px(buf, x + 1, y, col);
        } else {
            set_px(buf, x, y, col);
        }
    }

    // 8. Stone archway twinkling stars + periodic diagonal shooting star
    for &(sx, sy, ph, big) in &[
        (468, 76, 0.2, true),
        (502, 58, 1.4, false),
        (530, 84, 2.6, false),
        (492, 108, 3.7, true),
        (456, 122, 0.9, false),
        (542, 118, 4.1, false),
    ] {
        let tw = ((t * 1.9 + ph).sin() * 0.5 + 0.5) as f32;
        if tw > 0.35 {
            draw_pixel_sparkle(
                buf,
                sx,
                sy,
                Color32::from_rgb(0xE8, 0xEE, 0xFF),
                (tw - 0.3) * 0.95,
                big && tw > 0.72,
            );
        }
    }
    let meteor_cycle = t % 11.5;
    if meteor_cycle < 1.15 {
        let mf = meteor_cycle as f32 / 1.15;
        let mx = 446.0 + mf * 98.0;
        let my = 46.0 + mf * 54.0;
        for step in 0..9 {
            let tail_a = (1.0 - step as f32 / 9.0) * (1.0 - mf * 0.4) * 0.92;
            let px = (mx - step as f32 * 2.2).round() as i32;
            let py = (my - step as f32 * 1.2).round() as i32;
            if (438..558).contains(&px) && (36..165).contains(&py) {
                add_px(buf, px, py, Color32::from_rgb(0xFF, 0xFA, 0xDC), tail_a);
            }
        }
    }

    // 9. Extra golden fireflies during Deep Flow
    if s.deep_flow {
        for i in 0..10 {
            let fi = i as f64;
            let fx = 140.0 + ((t * (0.26 + fi * 0.03) + fi * 2.1).sin() * 0.5 + 0.5) * 390.0;
            let fy = 78.0 + ((t * (0.35 + fi * 0.04) + fi * 1.4).cos() * 0.5 + 0.5) * 155.0;
            let p = ((t * 2.3 + fi * 1.3).sin() * 0.5 + 0.5) as f32;
            if p > 0.42 {
                draw_pixel_sparkle(buf, fx.round() as i32, fy.round() as i32, glow_col, p * 0.78, false);
            }
        }
    }
}

// =========================================================================
// WORLD 2: CAT (Breathing, Eye Blink/Wake, Ear Twitch, Tail & Ivy Sway)
// =========================================================================
fn animate_cat(base: &[Color32], buf: &mut [Color32], t: f64, s: &SceneState) {
    // 1. Rain streaks confined cleanly to the 4 window glass panes (avoiding wooden mullions)
    let rain_col = Color32::from_rgb(0xA4, 0xC0, 0xDC);
    let panes: [(i32, i32); 4] = [(134, 216), (228, 306), (334, 410), (422, 498)];
    for i in 0..76 {
        let fi = i as f64;
        let speed = 96.0 + (i % 5) as f64 * 22.0;
        let py = (t * speed + fi * 37.3) % 222.0;
        let px = 134.0 + ((fi * 43.7 + 720.0 - py * 0.30) % 368.0);
        let ix = px.round() as i32;
        let iy = py.round() as i32;
        if (92..=98).contains(&iy) {
            continue;
        }
        let in_pane = panes.iter().any(|&(a, b)| ix >= a && ix <= b);
        if !in_pane {
            continue;
        }
        let len = if i % 3 == 0 { 5 } else { 3 };
        for k in 0..len {
            let a = (0.30 - k as f32 * 0.055).max(0.08);
            blend_px(buf, ix - k / 2, iy + k, rain_col, a);
        }
    }

    // Slow sliding condensation droplets on window glass
    for i in 0..10 {
        let fi = i as f64;
        let pane = panes[i % 4];
        let dx = pane.0 + 12 + ((fi * 29.0) as i32 % (pane.1 - pane.0 - 20).max(1));
        let dy = ((t * (5.5 + (i % 3) as f64 * 2.2) + fi * 41.0) % 208.0).round() as i32;
        if (92..=98).contains(&dy) {
            continue;
        }
        blend_px(buf, dx, dy, Color32::from_rgb(0xC6, 0xDF, 0xF2), 0.62);
        blend_px(buf, dx, dy - 1, Color32::from_rgb(0x88, 0xA6, 0xC2), 0.32);
    }

    // 2. Distant city apartment windows gently switching warm lights on & off
    for (idx, &(wx, wy)) in [
        (158, 152), (176, 156), (192, 166), (186, 148),
        (352, 178), (376, 166), (388, 180), (406, 192), (362, 188),
    ]
    .iter()
    .enumerate()
    {
        let phase = (t * 0.24 + idx as f64 * 2.13).sin();
        if phase > 0.28 {
            let col = if idx % 3 == 0 {
                Color32::from_rgb(0xFF, 0xDC, 0x8E)
            } else {
                Color32::from_rgb(0xB8, 0xE6, 0xF5)
            };
            fill_rect(buf, wx, wy, 3, 4, col, ((phase - 0.28) as f32).min(0.65));
        }
    }

    // 3. Hanging potted ivy gently swaying in the midnight breeze
    shift_region_horizontal(
        buf,
        base,
        [96, 54, 178, 174],
        |y| {
            let w = ((y - 54) as f32 / 120.0).clamp(0.0, 1.0);
            if w < 0.22 {
                0
            } else {
                ((t * 1.35 + y as f64 * 0.045).sin() * w as f64 * 1.35
                    + s.distraction_gust as f64 * w as f64 * 2.0)
                    .round() as i32
            }
        },
        |_x, _y, c| c.g() > c.b() + 5 && luma(c) > 24.0,
    );

    // 4. Cat breathing: smooth 3.8s rhythmic 1-2px rise/fall of the curled tuxedo back & shoulders
    let breath_cycle = ((t * std::f64::consts::TAU / 3.8).sin() * 0.5 + 0.5) as f32;
    let body_dy = if breath_cycle > 0.72 {
        -2
    } else if breath_cycle > 0.34 {
        -1
    } else {
        0
    };
    if body_dy != 0 {
        shift_region_vertical(buf, base, [146, 174, 244, 224], body_dy, |x, y, _c| {
            let dx = (x - 196) as f32;
            let dy = (y - 202) as f32;
            // Elliptical mask locked to the cat's curled dark back (leaves pillow & eyes untouched)
            (dx / 46.0).powi(2) + (dy / 26.0).powi(2) <= 1.0 && y < 221
        });
    }

    // 5. White tail-tip gentle sway (faster happy swish when clicked!)
    let tail_speed = if s.interaction_pulse > 0.08 { 9.0 } else { 1.65 };
    let tail_amp = if s.interaction_pulse > 0.08 { 2.0 } else { 1.1 };
    let tail_dx = ((t * tail_speed).sin() * tail_amp).round() as i32;
    if tail_dx != 0 {
        shift_region_horizontal(
            buf,
            base,
            [192, 214, 218, 238],
            |y| {
                let w = ((238 - y) as f32 / 24.0).clamp(0.0, 1.0);
                (tail_dx as f32 * w).round() as i32
            },
            |_x, _y, c| luma(c) > 125.0,
        );
    }

    // 6. Occasional ear twitch (also triggered immediately on interaction/click)
    let ear_cycle = t % 6.2;
    let ear_twitch = (ear_cycle > 1.8 && ear_cycle < 2.02)
        || (ear_cycle > 2.12 && ear_cycle < 2.26)
        || s.interaction_pulse > 0.72;
    if ear_twitch {
        shift_region_horizontal(
            buf,
            base,
            [244, 170, 264, 190],
            |y| if y < 182 { -1 } else { 0 },
            |_x, _y, c| luma(c) > 20.0,
        );
    }

    // 7. Organic eye-opening & blinking cycle (wakes cleanly on timer start / click / Deep Flow)
    //    Within a 6.4s loop: wakes for ~2.6s (with a realistic quick double-blink inside!),
    //    making animated GIFs and live study sessions unmistakably alive.
    let wake_t = t % 6.4;
    let natural_awake = (1.6..=4.3).contains(&wake_t);
    let mid_blink = (2.85..=3.02).contains(&wake_t);
    let eyes_open = (s.interaction_pulse > 0.08 && !((0.7..=0.84).contains(&s.interaction_pulse)))
        || (natural_awake && !mid_blink);
    let half_lid = !eyes_open && ((1.48..1.6).contains(&wake_t) || (4.3..4.44).contains(&wake_t));

    // Measured eye positions from `zoom_cat.png`:
    // Left eye slit:  (256..263, 204..206) -> center (259, 205)
    // Right eye slit: (274..280, 208..210) -> center (277, 209)
    let iris = Color32::from_rgb(0xE8, 0xC6, 0x52); // warm golden-amber cat iris
    let iris_hi = Color32::from_rgb(0xFF, 0xEA, 0x9C);
    let pupil = Color32::from_rgb(0x16, 0x13, 0x18);
    let glint = Color32::from_rgb(0xFF, 0xFB, 0xEE);

    if eyes_open {
        // Left eye (3px tall curved golden eye with vertical pupil + white catchlight)
        fill_rect(buf, 256, 204, 6, 3, iris, 0.96);
        set_px(buf, 257, 203, iris_hi);
        set_px(buf, 258, 203, iris_hi);
        set_px(buf, 259, 203, iris);
        set_px(buf, 258, 204, pupil);
        set_px(buf, 258, 205, pupil);
        set_px(buf, 259, 204, pupil);
        set_px(buf, 259, 205, pupil);
        set_px(buf, 257, 204, glint);
        // Dark upper lid outline
        for x in 256..=261 {
            set_px(buf, x, 202, pupil);
        }

        // Right eye
        fill_rect(buf, 273, 208, 6, 3, iris, 0.96);
        set_px(buf, 274, 207, iris_hi);
        set_px(buf, 275, 207, iris_hi);
        set_px(buf, 276, 207, iris);
        set_px(buf, 275, 208, pupil);
        set_px(buf, 275, 209, pupil);
        set_px(buf, 276, 208, pupil);
        set_px(buf, 276, 209, pupil);
        set_px(buf, 274, 208, glint);
        for x in 273..=278 {
            set_px(buf, x, 206, pupil);
        }
    } else if half_lid {
        fill_rect(buf, 256, 205, 6, 1, iris, 0.80);
        set_px(buf, 258, 205, pupil);
        fill_rect(buf, 273, 209, 6, 1, iris, 0.80);
        set_px(buf, 275, 209, pupil);
    }

    // 8. Rising cozy floating pixel hearts when the user clicks the cat
    if s.interaction_pulse > 0.04 {
        let p = 1.0 - s.interaction_pulse;
        let heart_col = Color32::from_rgb(0xF5, 0xA8, 0x82);
        let hx = 266 + ((t * 4.5).sin() * 5.0).round() as i32;
        let hy = 178 - (p * 28.0).round() as i32;
        draw_pixel_heart(buf, hx, hy, heart_col, (s.interaction_pulse * 1.4).min(0.95));
        if s.interaction_pulse > 0.25 {
            let hx2 = 286 - ((t * 3.8).sin() * 4.0).round() as i32;
            let hy2 = 186 - (p * 20.0).round() as i32;
            draw_pixel_heart(buf, hx2, hy2, Color32::from_rgb(0xFA, 0xCE, 0x7A), s.interaction_pulse * 0.85);
        }
    }

    // 9. Warm breathing glow from the brass desk lamp
    let lamp_pulse = (((t * 1.6).sin() * 0.5 + 0.5) as f32)
        * if s.deep_flow { 0.16 } else { 0.09 };
    draw_soft_glow(buf, 458, 162, 58, Color32::from_rgb(0xF5, 0xBA, 0x5E), lamp_pulse);

    // 10. Curling coffee mug steam wisps
    let steam_col = Color32::from_rgb(0xEB, 0xE2, 0xD2);
    for i in 0..9 {
        let fi = i as f64;
        let rise = (t * 14.0 + fi * 6.5) % 44.0;
        let frac = rise as f32 / 44.0;
        let sx = 430.0 + (rise * 0.18 + fi * 1.4).sin() * (2.5 + frac as f64 * 4.0);
        let sy = 216.0 - rise;
        let alpha = (1.0 - frac) * 0.36;
        blend_px(buf, sx.round() as i32, sy.round() as i32, steam_col, alpha);
        blend_px(buf, sx.round() as i32 + 1, sy.round() as i32, steam_col, alpha * 0.65);
    }
}

// =========================================================================
// WORLD 3: CYBERPUNK (Traffic Streams, Glitch Billboards, AVs, Ripples)
// =========================================================================
fn animate_cyberpunk(_base: &[Color32], buf: &mut [Color32], t: f64, s: &SceneState) {
    // 1. Central atmospheric searchlight beam gently sweeping between megatowers
    let beam_angle = (t * 0.38).sin() as f32;
    let beam_top_x = 342.0 + beam_angle * 48.0;
    let beam_col = Color32::from_rgb(0x4C, 0xD4, 0xE3);
    for y in 42..196 {
        let f = (y - 42) as f32 / 154.0;
        let cx = beam_top_x + (338.0 - beam_top_x) * f;
        let half_w = (4.0 + (1.0 - f) * 16.0).round() as i32;
        for dx in -half_w..=half_w {
            let edge = dx.abs() as f32 / half_w.max(1) as f32;
            add_px(buf, cx.round() as i32 + dx, y, beam_col, (1.0 - edge) * 0.055 * (0.4 + f * 0.6));
        }
    }

    // 2. Elevated highway moving traffic streams (warm headlights & crimson taillights)
    let head_col = Color32::from_rgb(0xFF, 0xF0, 0xB8);
    let tail_col = Color32::from_rgb(0xF5, 0x4C, 0x62);
    // Upper viaduct: x 292..446, y ~ 202 + (x - 292) * 0.14
    for i in 0..8 {
        let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
        let speed = 26.0 + (i % 3) as f64 * 8.0;
        let prog = ((t * speed + i as f64 * 23.0) % 156.0) as f32;
        let x = if dir > 0.0 { 292.0 + prog } else { 446.0 - prog };
        let y = 202.0 + (x - 292.0) * 0.14 + if dir > 0.0 { 2.0 } else { -1.0 };
        let col = if dir > 0.0 { head_col } else { tail_col };
        let ix = x.round() as i32;
        let iy = y.round() as i32;
        set_px(buf, ix, iy, col);
        set_px(buf, ix - dir as i32, iy, col);
        add_px(buf, ix - dir as i32 * 2, iy, col, 0.55);
        add_px(buf, ix - dir as i32 * 3, iy, col, 0.25);
    }
    // Lower curving highway: x 248..384, y ~ 282 - (x - 248) * 0.31
    for i in 0..8 {
        let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
        let speed = 34.0 + (i % 4) as f64 * 9.0;
        let prog = ((t * speed + i as f64 * 21.0) % 136.0) as f32;
        let x = if dir > 0.0 { 248.0 + prog } else { 384.0 - prog };
        let y = 282.0 - (x - 248.0) * 0.31 + if dir > 0.0 { 3.0 } else { -2.0 };
        let col = if dir > 0.0 { head_col } else { tail_col };
        let ix = x.round() as i32;
        let iy = y.round() as i32;
        set_px(buf, ix, iy, col);
        set_px(buf, ix + 1, iy, col);
        add_px(buf, ix - dir as i32 * 2, iy + (dir as i32), col, 0.52);
    }

    // 3. Living holographic skyscraper billboards (flicker + scrolling scanline + click glitch)
    let billboards: [(i32, i32, i32, i32, Color32, f64); 8] = [
        (216, 108, 13, 30, Color32::from_rgb(0x4C, 0xD4, 0xE3), 0.3),
        (244, 114, 14, 34, Color32::from_rgb(0xEB, 0xD6, 0x34), 1.4),
        (132, 152, 14, 62, Color32::from_rgb(0xEB, 0xD6, 0x34), 2.1),
        (177, 220, 10, 44, Color32::from_rgb(0x4C, 0xD4, 0xE3), 3.0),
        (420, 118, 12, 40, Color32::from_rgb(0x4C, 0xD4, 0xE3), 0.8),
        (410, 166, 10, 32, Color32::from_rgb(0xE8, 0x4A, 0x6A), 2.7),
        (512, 92, 44, 52, Color32::from_rgb(0x4C, 0xD4, 0xE3), 1.9),
        (476, 226, 12, 48, Color32::from_rgb(0xEB, 0xD6, 0x34), 3.8),
    ];
    for (bx, by, bw, bh, col, ph) in billboards {
        let buzz = ((t * 6.5 + ph).sin() * 0.5 + 0.5) as f32;
        let scan_y = by + ((t * 28.0 + ph * 17.0) as i32).rem_euclid(bh);
        // Subtle glow breathe
        fill_rect(buf, bx, by, bw, bh, col, buzz * 0.08 + s.interaction_pulse * 0.10);
        // Scrolling holo scanline
        for dx in 0..bw {
            add_px(buf, bx + dx, scan_y, col, 0.34);
            add_px(buf, bx + dx, (scan_y + 1).min(by + bh - 1), col, 0.14);
        }
        // Occasional crisp glitch line on click or rare pulse
        if s.interaction_pulse > 0.25 || ((t * 1.7 + ph).sin() > 0.96) {
            let gy = by + ((t * 97.0 + ph * 31.0) as i32).rem_euclid(bh);
            for dx in 0..bw {
                add_px(buf, bx + dx + 2, gy, Color32::from_rgb(0xFF, 0x72, 0x9C), 0.42);
            }
        }
    }

    // 4. Flying AV spinners with blinking nav strobes
    let avs = [
        (82, 34.0, 1.0, Color32::from_rgb(0x4C, 0xD4, 0xE3), 40.0),
        (118, -28.0, -1.0, Color32::from_rgb(0xE8, 0x4A, 0x6A), 190.0),
        (148, 42.0, 1.0, Color32::from_rgb(0xEB, 0xD6, 0x34), 310.0),
        (174, -36.0, -1.0, Color32::from_rgb(0x4C, 0xD4, 0xE3), 480.0),
        (132, 24.0, 1.0, Color32::from_rgb(0xE8, 0x4A, 0x6A), 250.0),
    ];
    for (idx, (ly, speed, dir, col, offset)) in avs.into_iter().enumerate() {
        let x = ((offset + t * speed).rem_euclid(SCENE_W as f64)).round() as i32;
        if (120..520).contains(&x) {
            set_px(buf, x, ly, col);
            set_px(buf, x - dir as i32, ly, col);
            set_px(buf, x, ly + 1, col);
            add_px(buf, x - dir as i32 * 2, ly, col, 0.55);
            add_px(buf, x - dir as i32 * 4, ly, col, 0.25);
            if ((t * 5.0 + idx as f64).sin()) > 0.2 {
                add_px(buf, x, ly - 1, Color32::from_rgb(0xFF, 0xFF, 0xFF), 0.72);
            }
        }
    }

    // 5. Two-depth parallax neon rain
    let far_rain = Color32::from_rgb(0x66, 0x8A, 0xA6);
    let near_rain = Color32::from_rgb(0x9C, 0xC6, 0xE0);
    for i in 0..80 {
        let fi = i as f64;
        let speed = 152.0 + (i % 5) as f64 * 26.0;
        let py = (t * speed + fi * 31.7) % 286.0;
        let px = (fi * 53.3 + 800.0 - py * 0.24) % SCENE_W as f64;
        let ix = px.round() as i32;
        let iy = py.round() as i32;
        blend_px(buf, ix, iy, far_rain, 0.22);
        blend_px(buf, ix - 1, iy + 3, far_rain, 0.14);
    }
    for i in 0..38 {
        let fi = i as f64;
        let speed = 228.0 + (i % 4) as f64 * 32.0;
        let py = (t * speed + fi * 43.1) % 300.0;
        let px = (fi * 67.1 + 800.0 - py * 0.28) % SCENE_W as f64;
        let ix = px.round() as i32;
        let iy = py.round() as i32;
        for k in 0..5 {
            blend_px(buf, ix - k / 2, iy + k, near_rain, 0.26 - k as f32 * 0.04);
        }
    }

    // 6. Wet balcony puddle neon reflections + expanding raindrop ripple rings
    let cyan = Color32::from_rgb(0x4C, 0xD4, 0xE3);
    let yellow = Color32::from_rgb(0xEB, 0xD6, 0x34);
    let shimmer = ((t * 2.8).sin() * 0.5 + 0.5) as f32 * if s.deep_flow { 0.22 } else { 0.11 };
    for x in 120..520 {
        if (x / 24) % 3 == 0 {
            let py = 334 + ((x / 17) % 14);
            add_px(buf, x, py, cyan, shimmer * 0.45);
        } else if (x / 29) % 4 == 0 {
            let py = 328 + ((x / 19) % 18);
            add_px(buf, x, py, yellow, shimmer * 0.35);
        }
    }
    for i in 0..7 {
        let fi = i as f64;
        let cycle = (t * 0.85 + fi * 0.37) % 1.0;
        let cx = 135 + ((i * 73) % 390);
        let cy = 326 + ((i * 19) % 26);
        let alpha = (1.0 - cycle as f32) * 0.34;
        draw_expanding_ring(
            buf,
            cx,
            cy,
            2.0 + cycle as f32 * 14.0,
            1.0 + cycle as f32 * 4.2,
            near_rain,
            alpha,
        );
    }
}

// =========================================================================
// WORLD 4: STATION (Warm Train Windows, Roof Steam, Alternating Crossing)
// =========================================================================
fn animate_station(_base: &[Color32], buf: &mut [Color32], t: f64, s: &SceneState) {
    // 1. Living commuter train windows (gentle cozy interior light breathing)
    let win_rects: [(i32, i32, i32, i32); 8] = [
        (384, 166, 8, 30),
        (395, 166, 10, 32),
        (422, 162, 16, 40),
        (446, 158, 22, 44),
        (478, 156, 26, 46),
        (512, 154, 12, 42),
        (544, 148, 16, 54),
        (572, 144, 16, 56),
    ];
    let warm_win = Color32::from_rgb(0xFF, 0xDF, 0x9C);
    for (i, (wx, wy, ww, wh)) in win_rects.into_iter().enumerate() {
        let pulse = ((t * 1.15 + i as f64 * 0.9).sin() * 0.5 + 0.5) as f32;
        fill_rect(buf, wx, wy, ww, wh, warm_win, 0.04 + pulse * 0.07);
    }

    // 2. Rising white roof-vent exhaust steam plumes curling into winter night air
    let steam_col = Color32::from_rgb(0xD8, 0xE6, 0xEE);
    let wind = 8.0 + s.distraction_gust as f64 * 22.0;
    for &(vx, vy) in &[(434, 126), (502, 104), (596, 78)] {
        for i in 0..14 {
            let fi = i as f64;
            let life = (t * 16.0 + fi * 5.2) % 72.0;
            let frac = life as f32 / 72.0;
            let sx = vx as f64 + life * wind * 0.025 + (life * 0.14 + fi).sin() * (3.0 + frac as f64 * 8.0);
            let sy = vy as f64 - life * 0.85;
            let size = if frac > 0.5 { 4 } else { 2 };
            let a = (1.0 - frac) * 0.24;
            fill_rect(buf, sx.round() as i32, sy.round() as i32, size, size, steam_col, a);
        }
    }

    // 3. Alternating left/right blinking red railway crossing lights on measured pole
    let alt = (t * 2.2).sin() > 0.0;
    let red_glow = Color32::from_rgb(0xF5, 0x4A, 0x4A);
    if alt {
        draw_soft_glow(buf, 107, 182, 11, red_glow, 0.72);
        add_px(buf, 107, 182, Color32::from_rgb(0xFF, 0xB8, 0xB8), 0.90);
    } else {
        draw_soft_glow(buf, 106, 174, 10, red_glow, 0.65);
        add_px(buf, 106, 174, Color32::from_rgb(0xFF, 0xB8, 0xB8), 0.85);
    }

    // 4. Distant valley village windows twinkling gently
    for (i, &(vx, vy)) in [(142, 186), (156, 186), (166, 188), (264, 164)]
        .iter()
        .enumerate()
    {
        let p = ((t * 0.9 + i as f64 * 1.7).sin() * 0.5 + 0.5) as f32;
        if p > 0.3 {
            fill_rect(buf, vx, vy, 2, 2, Color32::from_rgb(0xF5, 0xC6, 0x6E), p * 0.55);
        }
    }

    // 5. Overhead sodium platform lamp warm glow breathing
    let lamp_p = ((t * 1.35).sin() * 0.5 + 0.5) as f32
        * if s.deep_flow { 0.22 } else { 0.12 }
        + s.interaction_pulse * 0.14;
    draw_soft_glow(buf, 364, 72, 46, Color32::from_rgb(0xF5, 0xC6, 0x70), lamp_p);

    // 6. Three-depth swirling winter snowfall (warms gold when passing under the sodium lamp!)
    let far_snow = Color32::from_rgb(0xB8, 0xCC, 0xD8);
    let mid_snow = Color32::from_rgb(0xDC, 0xE8, 0xEF);
    let near_snow = Color32::from_rgb(0xF2, 0xF7, 0xFA);
    let lamp_flake = Color32::from_rgb(0xFF, 0xE2, 0xA8);
    let snow_wind = 18.0 + s.distraction_gust as f64 * 44.0 + s.interaction_pulse as f64 * 26.0;

    for i in 0..88 {
        let fi = i as f64;
        let speed = 22.0 + (i % 5) as f64 * 5.0;
        let y = (t * speed + fi * 23.3) % (SCENE_H as f64 - 12.0);
        let x = (fi * 49.7 + t * snow_wind * 0.42 + (y * 0.045 + fi).sin() * 8.0)
            .rem_euclid(SCENE_W as f64);
        let ix = x.round() as i32;
        let iy = y.round() as i32;
        let col = if (ix - 364).abs() < 42 && iy > 62 && iy < 165 { lamp_flake } else { far_snow };
        blend_px(buf, ix, iy, col, 0.48);
    }
    for i in 0..42 {
        let fi = i as f64;
        let speed = 36.0 + (i % 4) as f64 * 7.0;
        let y = (t * speed + fi * 31.1) % (SCENE_H as f64 - 8.0);
        let x = (fi * 71.3 + t * snow_wind * 0.78 + (y * 0.06 + fi * 1.4).sin() * 11.0)
            .rem_euclid(SCENE_W as f64);
        let ix = x.round() as i32;
        let iy = y.round() as i32;
        let col = if (ix - 364).abs() < 48 && iy > 60 && iy < 170 { lamp_flake } else { mid_snow };
        blend_px(buf, ix, iy, col, 0.72);
    }
    for i in 0..18 {
        let fi = i as f64;
        let speed = 52.0 + (i % 3) as f64 * 9.0;
        let y = (t * speed + fi * 43.7) % (SCENE_H as f64 - 6.0);
        let x = (fi * 89.1 + t * snow_wind + (y * 0.08 + fi * 2.1).sin() * 14.0)
            .rem_euclid(SCENE_W as f64);
        let ix = x.round() as i32;
        let iy = y.round() as i32;
        blend_px(buf, ix, iy, near_snow, 0.88);
        blend_px(buf, ix + 1, iy, near_snow, 0.65);
        blend_px(buf, ix, iy + 1, mid_snow, 0.55);
    }
}

// =========================================================================
// WORLD 5: ORBIT (Live CRT Telemetry, Planet Aurora, Meteor, Cabin Lamp)
// =========================================================================
fn animate_orbit(_base: &[Color32], buf: &mut [Color32], t: f64, s: &SceneState) {
    // 1. Deep-space twinkling stars & slow orbital dust inside the panoramic viewport
    let star_col = Color32::from_rgb(0xE8, 0xF2, 0xFF);
    let stars: [(i32, i32, f64, bool); 12] = [
        (232, 82, 0.3, true),
        (268, 118, 1.5, true),
        (140, 96, 2.2, false),
        (124, 134, 0.9, true),
        (214, 152, 3.1, false),
        (292, 62, 1.9, false),
        (320, 174, 2.6, false),
        (418, 158, 0.5, true),
        (444, 68, 3.7, false),
        (512, 88, 1.1, false),
        (492, 128, 2.9, false),
        (264, 72, 4.0, false),
    ];
    for (sx, sy, ph, big) in stars {
        let tw = ((t * 1.7 + ph).sin() * 0.5 + 0.5) as f32;
        if tw > 0.32 && in_orbit_viewport(sx, sy) {
            draw_pixel_sparkle(buf, sx, sy, star_col, (tw - 0.25) * 0.92, big && tw > 0.72);
        }
    }

    // Subtle planet limb aurora shimmer & dusty gold ring sparkle
    let aurora_col = if s.deep_flow {
        Color32::from_rgb(0xEA, 0xB6, 0x61)
    } else {
        Color32::from_rgb(0x5A, 0xC2, 0xC9)
    };
    for i in 0..18 {
        let a = -2.4 + (i as f32 / 18.0) * 1.9;
        let px = (356.0 + a.cos() * 38.0).round() as i32;
        let py = (118.0 + a.sin() * 37.0).round() as i32;
        let pulse = ((t * 1.5 + i as f64 * 0.45).sin() * 0.5 + 0.5) as f32;
        if in_orbit_viewport(px, py) {
            add_px(buf, px, py, aurora_col, pulse * 0.28);
        }
    }
    // Travelling shimmer sparkle across the planet's dusty gold rings
    let ring_f = ((t * 0.24) % 1.0) as f32;
    let rx = (292.0 + ring_f * 142.0).round() as i32;
    let ry = (158.0 - ring_f * 78.0).round() as i32;
    if in_orbit_viewport(rx, ry) {
        draw_pixel_sparkle(buf, rx, ry, Color32::from_rgb(0xFF, 0xE6, 0xB0), 0.72, false);
    }

    // Periodic shooting meteor (also triggered immediately on clicking the viewport!)
    let m_phase = if s.interaction_pulse > 0.05 {
        Some(1.0 - s.interaction_pulse)
    } else {
        let c = t % 9.5;
        if c < 1.05 { Some(c as f32 / 1.05) } else { None }
    };
    if let Some(mf) = m_phase {
        let mx = 196.0 + mf * 224.0;
        let my = 56.0 + mf * 98.0;
        for step in 0..14 {
            let ta = (1.0 - step as f32 / 14.0) * (1.0 - mf * 0.35) * 0.92;
            let px = (mx - step as f32 * 2.5).round() as i32;
            let py = (my - step as f32 * 1.1).round() as i32;
            if in_orbit_viewport(px, py) {
                add_px(buf, px, py, Color32::from_rgb(0xD8, 0xF8, 0xFF), ta);
            }
        }
    }

    // 2. Live vintage CRT monitor telemetry (scrolling sine wave + animated bar chart + LED)
    let crt_teal = Color32::from_rgb(0x6C, 0xE4, 0xE8);
    let crt_amber = Color32::from_rgb(0xF5, 0xC2, 0x6A);
    // Faint dark overlay inside wave region so animated telemetry pops cleanly
    fill_rect(buf, 118, 185, 50, 18, Color32::from_rgb(0x0D, 0x16, 0x1E), 0.48);
    for dx in 0..48 {
        let x = 119 + dx;
        let p = dx as f64 * 0.24 + t * 3.4;
        let y1 = (194.0 + (p.sin() * 6.5)).round() as i32;
        let y2 = (194.0 + ((p * 0.72 + 1.8).cos() * 5.0)).round() as i32;
        add_px(buf, x, y1, crt_teal, 0.85);
        add_px(buf, x, y2, crt_amber, 0.75);
    }
    // Animated CRT horizontal scanline sweep
    let scan_y = 177 + ((t * 24.0) as i32).rem_euclid(46);
    for x in 114..171 {
        add_px(buf, x, scan_y, crt_teal, 0.14);
    }
    // Animated equalizer bars (bottom right of CRT screen)
    fill_rect(buf, 152, 207, 17, 12, Color32::from_rgb(0x0D, 0x16, 0x1E), 0.55);
    for b in 0..5 {
        let h = (3.0 + ((t * 3.6 + b as f64 * 1.1).sin() * 0.5 + 0.5) * 8.0).round() as i32;
        let bx = 153 + b * 3;
        fill_rect(buf, bx, 219 - h, 2, h, crt_teal, 0.88);
    }
    // CRT power LED pulse
    if (t * 2.1).sin() > -0.2 {
        add_px(buf, 174, 228, crt_amber, 0.85);
    }

    // 3. Staggered console indicator LEDs along the metallic desk edge
    for (idx, &(lx, ly, is_teal)) in [
        (232, 224, false),
        (484, 225, true),
        (492, 225, true),
        (500, 225, false),
        (554, 264, false),
        (562, 264, true),
        (60, 264, false),
        (72, 264, true),
    ]
    .iter()
    .enumerate()
    {
        if (t * (1.2 + idx as f64 * 0.43) + idx as f64 * 1.7).sin() > 0.1 {
            let col = if is_teal { crt_teal } else { crt_amber };
            add_px(buf, lx, ly, col, 0.85);
            add_px(buf, lx + 1, ly, col, 0.55);
        }
    }

    // 4. Steaming dark ceramic coffee mug
    let steam_col = Color32::from_rgb(0xE6, 0xEA, 0xF0);
    for i in 0..8 {
        let fi = i as f64;
        let rise = (t * 13.0 + fi * 6.0) % 38.0;
        let frac = rise as f32 / 38.0;
        let sx = 398.0 + (rise * 0.2 + fi * 1.3).sin() * (2.2 + frac as f64 * 3.5);
        let sy = 221.0 - rise;
        let a = (1.0 - frac) * 0.34;
        blend_px(buf, sx.round() as i32, sy.round() as i32, steam_col, a);
    }

    // 5. Warm breathing amber glow on the hooded desk lamp
    let lamp_p = ((t * 1.5).sin() * 0.5 + 0.5) as f32 * if s.deep_flow { 0.20 } else { 0.10 };
    draw_soft_glow(buf, 506, 168, 52, Color32::from_rgb(0xF2, 0xB8, 0x62), lamp_p);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_five_hd_worlds_decode_animate_and_crossfade() {
        let mut bank = SceneBank::new();
        for theme in ThemeKind::ALL {
            let s1 = SceneState {
                time_secs: 0.2,
                running: true,
                deep_flow: false,
                is_break: false,
                distraction_gust: 0.0,
                interaction_pulse: 0.0,
                interaction_pos: None,
                theme,
            };
            let s2 = SceneState {
                time_secs: 2.1,
                running: true,
                deep_flow: true,
                is_break: false,
                distraction_gust: 0.5,
                interaction_pulse: 0.85,
                interaction_pos: Some((260, 200)),
                theme,
            };
            let f1 = bank.render(s1);
            let f2 = bank.render(s2);
            assert_eq!(f1.resolution(), [SCENE_W, SCENE_H]);
            assert_eq!(f2.resolution(), [SCENE_W, SCENE_H]);
            assert_ne!(f1.pixels(), f2.pixels(), "{theme:?} should animate between frames");

            let blended = bank.render_blended(s2, Some(theme.next()), 0.5);
            assert_eq!(blended.resolution(), [SCENE_W, SCENE_H]);
        }
    }
}
