use crate::theme::ThemeKind;
use egui::{Color32, ColorImage};

pub const SCENE_W: usize = 176;
pub const SCENE_H: usize = 110;

/// Live state inputs driving the reactive 16-bit pixel-art campfire diorama.
#[derive(Debug, Clone, Copy)]
pub struct SceneState {
    pub time_secs: f64,
    pub running: bool,
    pub deep_flow: bool,
    pub is_break: bool,
    /// `0.0..=1.0` decaying wind gust when the user logs a distraction (`[D]`).
    pub distraction_gust: f32,
    pub theme: ThemeKind,
}

const BAYER_2X2: [[f32; 2]; 2] = [[0.0, 0.5], [0.75, 0.25]];

struct ScenePalette {
    sky_top: Color32,
    sky_mid: Color32,
    sky_horizon: Color32,
    mountain_far: Color32,
    mountain_near: Color32,
    tree_far: Color32,
    tree_near: Color32,
    tree_lit: Color32,
    ruin_dark: Color32,
    ruin_mid: Color32,
    ruin_moss: Color32,
    ground_dark: Color32,
    ground_mid: Color32,
    ground_lit: Color32,
    grass_hi: Color32,
    star_dim: Color32,
    star_hi: Color32,
    moon: Color32,
    fire_base: Color32,
    fire_outer: Color32,
    fire_mid: Color32,
    fire_core: Color32,
    fire_spark: Color32,
    glow_color: Color32,
    firefly: Color32,
}

impl ScenePalette {
    fn for_theme(theme: ThemeKind, deep_flow: bool, is_break: bool) -> Self {
        match theme {
            ThemeKind::GeceKampi => {
                let (fire_base, fire_outer, fire_mid, fire_core, fire_spark, glow_color, firefly) =
                    if deep_flow {
                        (
                            rgb(0x8C, 0x34, 0x0A),
                            rgb(0xF2, 0x8C, 0x28),
                            rgb(0xF7, 0xD0, 0x53),
                            rgb(0xFF, 0xF8, 0xC4),
                            rgb(0xFF, 0xE6, 0x80),
                            rgb(0xF7, 0xA8, 0x36),
                            rgb(0xF7, 0xD0, 0x53),
                        )
                    } else if is_break {
                        (
                            rgb(0x6E, 0x24, 0x1A),
                            rgb(0xC9, 0x4E, 0x38),
                            rgb(0xEC, 0x9A, 0x4C),
                            rgb(0xFF, 0xE8, 0xA6),
                            rgb(0xFF, 0xBA, 0x7A),
                            rgb(0xDE, 0x73, 0x42),
                            rgb(0x9C, 0xE5, 0xB4),
                        )
                    } else {
                        (
                            rgb(0x59, 0x1F, 0x0A),
                            rgb(0xB5, 0x3B, 0x1B),
                            rgb(0xE8, 0x7B, 0x24),
                            rgb(0xF7, 0xD0, 0x53),
                            rgb(0xFF, 0xF7, 0xB5),
                            rgb(0xE8, 0x7B, 0x24),
                            rgb(0xF2, 0xC4, 0x64),
                        )
                    };
                Self {
                    sky_top: rgb(0x0E, 0x0A, 0x17),
                    sky_mid: rgb(0x18, 0x13, 0x29),
                    sky_horizon: rgb(0x28, 0x1F, 0x3F),
                    mountain_far: rgb(0x1B, 0x16, 0x2C),
                    mountain_near: rgb(0x14, 0x11, 0x22),
                    tree_far: rgb(0x13, 0x19, 0x24),
                    tree_near: rgb(0x0F, 0x17, 0x1B),
                    tree_lit: rgb(0x2B, 0x24, 0x23),
                    ruin_dark: rgb(0x27, 0x24, 0x36),
                    ruin_mid: rgb(0x3E, 0x3A, 0x4F),
                    ruin_moss: rgb(0x32, 0x4D, 0x3C),
                    ground_dark: rgb(0x14, 0x11, 0x1D),
                    ground_mid: rgb(0x22, 0x1B, 0x28),
                    ground_lit: rgb(0x47, 0x2B, 0x1E),
                    grass_hi: rgb(0x2F, 0x3E, 0x34),
                    star_dim: rgb(0x5F, 0x56, 0x78),
                    star_hi: rgb(0xF2, 0xE9, 0xD8),
                    moon: rgb(0xF2, 0xE6, 0xC2),
                    fire_base,
                    fire_outer,
                    fire_mid,
                    fire_core,
                    fire_spark,
                    glow_color,
                    firefly,
                }
            }
            ThemeKind::BuyuluOrman => {
                let (fire_base, fire_outer, fire_mid, fire_core, fire_spark, glow_color, firefly) =
                    if deep_flow {
                        (
                            rgb(0x0E, 0x52, 0x5C),
                            rgb(0x1C, 0x9C, 0x98),
                            rgb(0x5E, 0xEA, 0xD4),
                            rgb(0xE0, 0xFF, 0xF5),
                            rgb(0xF7, 0xD0, 0x53),
                            rgb(0x3E, 0xD6, 0xC2),
                            rgb(0xF7, 0xD0, 0x53),
                        )
                    } else {
                        (
                            rgb(0x0F, 0x46, 0x52),
                            rgb(0x1E, 0x8A, 0x88),
                            rgb(0x5E, 0xEA, 0xD4),
                            rgb(0xD2, 0xFF, 0xF0),
                            rgb(0xFF, 0xF4, 0xB8),
                            rgb(0x34, 0xC2, 0xB2),
                            rgb(0x86, 0xEF, 0xAC),
                        )
                    };
                Self {
                    sky_top: rgb(0x08, 0x10, 0x14),
                    sky_mid: rgb(0x0E, 0x1D, 0x22),
                    sky_horizon: rgb(0x18, 0x30, 0x34),
                    mountain_far: rgb(0x10, 0x20, 0x25),
                    mountain_near: rgb(0x0C, 0x18, 0x1B),
                    tree_far: rgb(0x0E, 0x22, 0x21),
                    tree_near: rgb(0x0A, 0x1B, 0x19),
                    tree_lit: rgb(0x18, 0x3B, 0x38),
                    ruin_dark: rgb(0x1E, 0x2D, 0x30),
                    ruin_mid: rgb(0x34, 0x4A, 0x4D),
                    ruin_moss: rgb(0x2F, 0x64, 0x4B),
                    ground_dark: rgb(0x0C, 0x15, 0x17),
                    ground_mid: rgb(0x14, 0x24, 0x24),
                    ground_lit: rgb(0x1B, 0x3E, 0x3C),
                    grass_hi: rgb(0x2D, 0x59, 0x48),
                    star_dim: rgb(0x4E, 0x6F, 0x73),
                    star_hi: rgb(0xE0, 0xF5, 0xEF),
                    moon: rgb(0xD8, 0xF2, 0xE8),
                    fire_base,
                    fire_outer,
                    fire_mid,
                    fire_core,
                    fire_spark,
                    glow_color,
                    firefly,
                }
            }
        }
    }
}

#[inline]
const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

#[inline]
fn lerp_rgb(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    Color32::from_rgb(
        (a.r() as f32 * inv + b.r() as f32 * t).round() as u8,
        (a.g() as f32 * inv + b.g() as f32 * t).round() as u8,
        (a.b() as f32 * inv + b.b() as f32 * t).round() as u8,
    )
}

#[inline]
fn add_rgb(a: Color32, b: Color32, strength: f32) -> Color32 {
    let s = strength.clamp(0.0, 1.0);
    Color32::from_rgb(
        (a.r() as f32 + b.r() as f32 * s).min(255.0) as u8,
        (a.g() as f32 + b.g() as f32 * s).min(255.0) as u8,
        (a.b() as f32 + b.b() as f32 * s).min(255.0) as u8,
    )
}

struct Canvas {
    pixels: Vec<Color32>,
}

impl Canvas {
    fn new(fill: Color32) -> Self {
        Self {
            pixels: vec![fill; SCENE_W * SCENE_H],
        }
    }

    #[inline]
    fn px(&mut self, x: i32, y: i32, c: Color32) {
        if x >= 0 && y >= 0 && (x as usize) < SCENE_W && (y as usize) < SCENE_H {
            self.pixels[y as usize * SCENE_W + x as usize] = c;
        }
    }

    #[inline]
    fn get(&self, x: i32, y: i32) -> Color32 {
        if x >= 0 && y >= 0 && (x as usize) < SCENE_W && (y as usize) < SCENE_H {
            self.pixels[y as usize * SCENE_W + x as usize]
        } else {
            Color32::BLACK
        }
    }

    #[inline]
    fn blend_px(&mut self, x: i32, y: i32, c: Color32, t: f32) {
        if x >= 0 && y >= 0 && (x as usize) < SCENE_W && (y as usize) < SCENE_H {
            let old = self.get(x, y);
            self.px(x, y, lerp_rgb(old, c, t));
        }
    }

    #[inline]
    fn add_px(&mut self, x: i32, y: i32, c: Color32, s: f32) {
        if x >= 0 && y >= 0 && (x as usize) < SCENE_W && (y as usize) < SCENE_H {
            let old = self.get(x, y);
            self.px(x, y, add_rgb(old, c, s));
        }
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color32) {
        for dy in 0..h {
            for dx in 0..w {
                self.px(x + dx, y + dy, c);
            }
        }
    }

    fn into_color_image(self) -> ColorImage {
        ColorImage::new([SCENE_W, SCENE_H], self.pixels)
    }
}

/// Renders one complete `176×110` 16-bit pixel-art campfire & resting knight frame.
pub fn render_scene(state: SceneState) -> ColorImage {
    let sp = ScenePalette::for_theme(state.theme, state.deep_flow, state.is_break);
    let mut c = Canvas::new(sp.sky_top);
    let t = state.time_secs;

    // Flickering fire intensity driven by state + gentle multi-sine breathing.
    let base_power = if state.deep_flow {
        1.22
    } else if state.running {
        1.0
    } else if state.is_break {
        0.78
    } else {
        0.58
    };
    let flicker = (t * 7.3).sin() * 0.06 + (t * 13.7 + 1.1).sin() * 0.04 + (t * 2.1).cos() * 0.03;
    let power = (base_power + flicker as f32).clamp(0.42, 1.38);

    let fire_x = 104_i32;
    let fire_y = 85_i32;
    let horizon_y = 74_i32;

    // 1. Ordered Bayer-dithered midnight sky
    for y in 0..horizon_y {
        let frac = y as f32 / horizon_y as f32;
        for x in 0..SCENE_W as i32 {
            let bayer = BAYER_2X2[(y & 1) as usize][(x & 1) as usize];
            let col = if frac < 0.55 {
                let lf = frac / 0.55;
                if lf > bayer * 0.85 + 0.12 {
                    sp.sky_mid
                } else {
                    sp.sky_top
                }
            } else {
                let lf = (frac - 0.55) / 0.45;
                if lf > bayer * 0.85 + 0.12 {
                    sp.sky_horizon
                } else {
                    sp.sky_mid
                }
            };
            c.px(x, y, col);
        }
    }

    // 2. Twinkling pixel stars
    const STARS: [(i32, i32, f64); 26] = [
        (14, 11, 0.2), (29, 7, 1.1), (44, 19, 2.3), (58, 9, 0.7), (71, 24, 3.1),
        (86, 12, 1.9), (99, 6, 2.8), (112, 22, 0.5), (125, 10, 4.0), (160, 14, 1.5),
        (168, 28, 3.7), (22, 31, 2.1), (37, 26, 0.9), (52, 34, 4.4), (79, 32, 1.3),
        (94, 29, 3.3), (118, 35, 2.6), (132, 33, 0.4), (154, 38, 2.9), (8, 24, 3.9),
        (64, 18, 1.7), (89, 20, 4.8), (105, 16, 0.8), (164, 44, 2.2), (33, 41, 3.5),
        (124, 42, 1.0),
    ];
    for (sx, sy, phase) in STARS {
        let twinkle = ((t * 1.6 + phase).sin() + 1.0) * 0.5;
        let col = if twinkle > 0.78 {
            sp.star_hi
        } else if twinkle > 0.42 {
            lerp_rgb(sp.star_dim, sp.star_hi, 0.45)
        } else {
            sp.star_dim
        };
        c.px(sx, sy, col);
        if twinkle > 0.92 && (sx + sy) % 3 == 0 {
            c.blend_px(sx - 1, sy, sp.star_dim, 0.5);
            c.blend_px(sx + 1, sy, sp.star_dim, 0.5);
        }
    }

    // 3. Crescent moon + subtle dithered moonlight halo
    let mx = 144_i32;
    let my = 20_i32;
    for dy in -18..=18 {
        for dx in -18..=18 {
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            if d > 8.5 && d < 18.0 {
                let fall = 1.0 - (d - 8.5) / 9.5;
                let bayer = BAYER_2X2[((my + dy) & 1) as usize][((mx + dx) & 1) as usize];
                if fall * 0.5 > bayer {
                    c.add_px(mx + dx, my + dy, sp.moon, 0.08);
                }
            }
        }
    }
    for dy in -8..=8 {
        for dx in -8..=8 {
            let d_outer = ((dx * dx + dy * dy) as f32).sqrt();
            let d_cut = (((dx + 3) * (dx + 3) + (dy - 1) * (dy - 1)) as f32).sqrt();
            if d_outer <= 7.8 && d_cut >= 6.8 {
                c.px(mx + dx, my + dy, sp.moon);
            }
        }
    }

    // 4. Distant mountain ridge + closer dark hills
    for x in 0..SCENE_W as i32 {
        let xf = x as f32;
        let far_h = 56.0
            + (xf * 0.045).sin() * 8.0
            + (xf * 0.11 + 1.2).cos() * 4.5
            + (xf * 0.23).sin() * 2.0;
        for y in far_h as i32..horizon_y {
            c.px(x, y, sp.mountain_far);
        }
        let near_h = 64.0
            + (xf * 0.06 + 2.4).sin() * 6.0
            + (xf * 0.14).cos() * 3.0;
        for y in near_h as i32..horizon_y {
            c.px(x, y, sp.mountain_near);
        }
    }

    // 5. Layered pixel pine trees framing the clearing
    for &(tx, base_y, th, far) in &[
        (8, 76, 30, true),
        (24, 75, 24, true),
        (42, 74, 19, true),
        (134, 74, 21, true),
        (149, 75, 28, true),
        (166, 76, 32, true),
    ] {
        draw_pine(&mut c, tx, base_y, th, if far { sp.tree_far } else { sp.tree_near }, sp.tree_far);
    }
    for &(tx, base_y, th) in &[
        (3, 84, 42),
        (19, 82, 34),
        (155, 83, 38),
        (170, 86, 44),
    ] {
        let lit = if tx > 120 { sp.tree_lit } else { sp.tree_near };
        draw_pine(&mut c, tx, base_y, th, sp.tree_near, lit);
    }

    // 6. Mossy ancient stone ruin pillar on far left
    draw_ruin_pillar(&mut c, 32, 78, &sp);

    // 7. Forest clearing ground with pixel grass tufts
    for y in horizon_y..SCENE_H as i32 {
        let depth = (y - horizon_y) as f32 / (SCENE_H as i32 - horizon_y) as f32;
        for x in 0..SCENE_W as i32 {
            let h = pixel_hash(x, y);
            let col = if depth < 0.14 {
                if h.is_multiple_of(3) { sp.grass_hi } else { sp.ground_dark }
            } else if h.is_multiple_of(11) {
                sp.grass_hi
            } else if h.is_multiple_of(4) {
                sp.ground_mid
            } else {
                sp.ground_dark
            };
            c.px(x, y, col);
        }
    }
    // Scattered grass blades
    for &(gx, gy) in &[
        (18, 86), (26, 92), (48, 88), (54, 96), (82, 95), (128, 92), (140, 86), (150, 96), (160, 90),
    ] {
        c.px(gx, gy, sp.grass_hi);
        c.px(gx + 1, gy - 1, sp.grass_hi);
        c.px(gx - 1, gy - 1, lerp_rgb(sp.grass_hi, sp.ground_dark, 0.35));
    }

    // 8. Soft dynamic radial dithered firelight pool on ground and surroundings
    let glow_r = 56.0 * power;
    for y in 42..SCENE_H as i32 {
        for x in 36..168 {
            let dx = (x - fire_x) as f32;
            let dy = (y - (fire_y - 3)) as f32 * 1.45; // flattened perspective ellipse
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < glow_r {
                let norm = 1.0 - dist / glow_r;
                let strength = norm * norm * 0.46 * power.min(1.25);
                let bayer = BAYER_2X2[(y & 1) as usize][(x & 1) as usize];
                let dither_boost = if y >= horizon_y { 1.0 } else { 0.48 };
                let s = strength * dither_boost;
                if s > 0.04 {
                    if y >= horizon_y && dist < 24.0 * power && s > bayer * 0.35 {
                        c.blend_px(x, y, sp.ground_lit, (s * 1.15).min(0.8));
                    }
                    c.add_px(x, y, sp.glow_color, s * (0.75 + 0.25 * (1.0 - bayer)));
                }
            }
        }
    }

    // 9. Fallen mossy log bench (left of fire) + small stump (break mug holder)
    draw_log_bench(&mut c, 54, 83, &sp);

    // 10. Resting Pixel-Art Knight seated on the log facing the campfire
    let breath_step = ((t * 1.3).sin() > 0.25) as i32; // slow calm breathing
    let cape_phase = (t * 2.8) as usize;
    draw_knight(&mut c, 64, 59 + breath_step, breath_step, cape_phase, power, &sp);

    // Small steaming mug on a stump when on Break!
    if state.is_break {
        draw_break_mug(&mut c, 85, 81, t, &sp);
    }

    // 11. Campfire hearth stones, crossed logs, embers, and leaping flames
    draw_campfire(&mut c, fire_x, fire_y, t, power, state.distraction_gust, &sp);

    // 12. Rising ember sparks & drifting fireflies
    draw_embers(&mut c, fire_x, fire_y - 6, t, power, state.distraction_gust, &sp);
    if state.deep_flow || state.is_break || state.running {
        draw_fireflies(&mut c, t, state.deep_flow, &sp);
    }

    // 13. Subtle horizontal ground vignette at very bottom (grounding frame)
    for x in 0..SCENE_W as i32 {
        c.blend_px(x, SCENE_H as i32 - 1, rgb(0x08, 0x06, 0x0C), 0.45);
        c.blend_px(x, SCENE_H as i32 - 2, rgb(0x08, 0x06, 0x0C), 0.22);
    }

    c.into_color_image()
}

fn draw_pine(c: &mut Canvas, cx: i32, base_y: i32, height: i32, dark: Color32, lit: Color32) {
    // Trunk
    c.rect(cx - 1, base_y - 5, 3, 6, rgb(0x1E, 0x16, 0x18));
    let tiers = 4;
    for tier in 0..tiers {
        let ty_bot = base_y - 4 - tier * (height / (tiers + 1));
        let tier_h = (height / tiers) + 3;
        let max_w = 10 - tier * 2;
        for row in 0..tier_h {
            let w = ((tier_h - row) as f32 / tier_h as f32 * max_w as f32).ceil() as i32;
            let y = ty_bot - row;
            for dx in -w..=w {
                let col = if dx >= w - 1 && lit != dark { lit } else { dark };
                c.px(cx + dx, y, col);
            }
        }
    }
}

fn draw_ruin_pillar(c: &mut Canvas, x: i32, base_y: i32, sp: &ScenePalette) {
    // Crumbled medieval stone arch stump
    c.rect(x, base_y - 20, 8, 20, sp.ruin_dark);
    c.rect(x + 1, base_y - 22, 6, 3, sp.ruin_dark);
    c.rect(x + 6, base_y - 20, 2, 20, sp.ruin_mid);
    // Horizontal stone block seams
    for sy in [base_y - 15, base_y - 10, base_y - 5] {
        c.rect(x, sy, 8, 1, rgb(0x14, 0x11, 0x1E));
    }
    // Hanging pixel moss
    for &(mx, my, mh) in &[(x + 1, base_y - 21, 5), (x + 3, base_y - 20, 3), (x + 6, base_y - 18, 4)] {
        c.rect(mx, my, 1, mh, sp.ruin_moss);
    }
    // Tiny fallen stone brick next to pillar
    c.rect(x + 10, base_y - 2, 4, 2, sp.ruin_mid);
}

fn draw_log_bench(c: &mut Canvas, x: i32, y: i32, sp: &ScenePalette) {
    let bark_d = rgb(0x2D, 0x1B, 0x14);
    let bark_m = rgb(0x47, 0x2B, 0x1E);
    let bark_hi = rgb(0x63, 0x3D, 0x28);
    c.rect(x, y, 27, 6, bark_d);
    c.rect(x + 1, y, 25, 2, bark_m);
    c.rect(x + 2, y, 22, 1, bark_hi);
    // Cut end rings
    c.rect(x + 26, y + 1, 2, 4, rgb(0x5E, 0x3B, 0x26));
    c.px(x + 27, y + 2, bark_d);
    // Moss patch on left end
    c.rect(x + 1, y, 5, 2, sp.ruin_moss);
    c.px(x + 3, y - 1, sp.ruin_moss);
}

fn draw_knight(
    c: &mut Canvas,
    x: i32,
    y: i32,
    breath: i32,
    cape_phase: usize,
    power: f32,
    sp: &ScenePalette,
) {
    let steel_d = rgb(0x3E, 0x45, 0x54);
    let steel_m = rgb(0x6F, 0x7D, 0x91);
    let steel_hi = rgb(0xB4, 0xC4, 0xD8);
    let visor = rgb(0x12, 0x0F, 0x1B);
    let cape_d = rgb(0x42, 0x1E, 0x1F);
    let cape_m = rgb(0x6E, 0x32, 0x2C);
    let leather = rgb(0x3A, 0x23, 0x1C);
    let rim = lerp_rgb(steel_hi, sp.glow_color, (0.65 * power).clamp(0.35, 0.92));

    // Seated legs & greaves (anchored to ground, unaffected by breathing bob)
    let leg_y = y - breath + 18;
    c.rect(x + 4, leg_y, 7, 4, steel_d);
    c.rect(x + 9, leg_y + 1, 4, 7, steel_d);
    c.rect(x + 11, leg_y + 1, 2, 6, steel_m);
    c.rect(x + 12, leg_y + 1, 1, 5, rim); // fire-facing shin highlight
    c.rect(x + 9, leg_y + 7, 6, 2, leather); // iron-shod boot
    c.px(x + 14, leg_y + 7, rim);

    // Flowing tattered cloak drifting behind the knight
    let flutter = ((cape_phase % 6) as i32 - 2).clamp(-1, 1);
    c.rect(x - 1, y + 8, 6, 13, cape_d);
    c.rect(x - 3, y + 12, 4, 11, cape_d);
    c.rect(x - 5 + flutter, y + 18, 4, 6, cape_d);
    c.rect(x, y + 9, 4, 10, cape_m);
    c.rect(x - 2, y + 14, 3, 6, cape_m);
    // Cape hem pixel fringe
    c.px(x - 6 + flutter, y + 23, cape_d);
    c.px(x - 4 + flutter, y + 24, cape_d);

    // Torso breastplate
    c.rect(x + 3, y + 8, 8, 10, steel_d);
    c.rect(x + 4, y + 9, 6, 7, steel_m);
    c.rect(x + 9, y + 9, 2, 8, rim); // warm firelight rim on chest
    // Leather belt + brass buckle
    c.rect(x + 3, y + 15, 8, 2, leather);
    c.px(x + 8, y + 15, sp.fire_mid);

    // Pauldron (shoulder armor)
    c.rect(x + 2, y + 8, 4, 4, steel_m);
    c.rect(x + 2, y + 8, 3, 1, steel_hi);
    c.rect(x + 8, y + 8, 3, 3, steel_m);
    c.px(x + 10, y + 9, rim);

    // Greathelm + red/gold crest plume
    c.rect(x + 3, y + 1, 7, 7, steel_d);
    c.rect(x + 4, y + 1, 5, 6, steel_m);
    c.rect(x + 4, y + 1, 4, 1, steel_hi);
    c.rect(x + 9, y + 2, 1, 5, rim); // warm fire-lit face of helm
    // Visor slit + subtle breathing eye-glint
    c.rect(x + 6, y + 4, 4, 1, visor);
    c.px(x + 8, y + 5, visor);
    c.px(x + 8, y + 4, lerp_rgb(visor, sp.fire_mid, 0.35 * power));
    // Tattered crest plume fluttering slightly behind helm
    let p_wave = cape_phase.is_multiple_of(4) as i32;
    c.rect(x + 2, y - 1, 4, 2, cape_m);
    c.rect(x - 1, y - p_wave, 3, 2, cape_m);
    c.px(x - 2, y + 1 - p_wave, cape_d);

    // Gauntleted arm resting forward on the planted greatsword
    c.rect(x + 8, y + 11, 5, 3, steel_m);
    c.rect(x + 12, y + 10, 3, 3, steel_hi);
    c.px(x + 14, y + 11, rim);

    // Planted Greatsword standing in the earth in front of knight
    let sw_x = x + 15;
    let sw_top = y + 3 - breath;
    let sw_ground = y - breath + 26;
    // Pommel & grip
    c.rect(sw_x, sw_top, 2, 2, sp.fire_mid);
    c.rect(sw_x, sw_top + 2, 2, 6, leather);
    // Crossguard
    c.rect(sw_x - 3, sw_top + 8, 8, 2, steel_m);
    c.px(sw_x + 4, sw_top + 8, rim);
    // Blade gleaming with firelight
    for by in (sw_top + 10)..sw_ground {
        c.px(sw_x, by, steel_m);
        c.px(sw_x + 1, by, rim);
    }
}

fn draw_break_mug(c: &mut Canvas, x: i32, y: i32, t: f64, sp: &ScenePalette) {
    // Small stump
    c.rect(x - 1, y + 3, 6, 4, rgb(0x3B, 0x24, 0x1A));
    // Ceramic mug
    c.rect(x, y, 4, 3, rgb(0xD9, 0xC8, 0xB2));
    c.px(x + 4, y + 1, rgb(0xD9, 0xC8, 0xB2));
    c.px(x + 1, y, rgb(0x6E, 0x3D, 0x22));
    // Rising 1px steam wisps
    for i in 0..3 {
        let off = ((t * 2.5 + i as f64 * 1.1) % 5.0) as i32;
        let wx = ((t * 2.0 + i as f64).sin() * 1.2).round() as i32;
        c.blend_px(x + 1 + wx, y - 1 - off, sp.star_hi, 0.55 - off as f32 * 0.09);
    }
}

fn draw_campfire(
    c: &mut Canvas,
    cx: i32,
    cy: i32,
    t: f64,
    power: f32,
    gust: f32,
    sp: &ScenePalette,
) {
    // Stone hearth ring
    let st_d = rgb(0x2D, 0x2A, 0x36);
    let st_m = rgb(0x4E, 0x48, 0x57);
    let st_lit = lerp_rgb(st_m, sp.glow_color, 0.42 * power);
    for &(sx, sy, sw) in &[
        (cx - 11, cy, 4),
        (cx - 8, cy + 2, 5),
        (cx - 2, cy + 3, 5),
        (cx + 4, cy + 2, 5),
        (cx + 8, cy, 4),
        (cx - 10, cy - 2, 3),
        (cx + 8, cy - 2, 3),
    ] {
        c.rect(sx, sy, sw, 3, st_d);
        c.rect(sx, sy, sw, 1, st_lit);
    }

    // Crossed oak firewood logs
    let log_d = rgb(0x36, 0x1E, 0x13);
    let log_m = rgb(0x5A, 0x33, 0x20);
    for i in -7..=7 {
        c.rect(cx + i, cy - 1 + (i / 4), 2, 2, log_d);
        c.px(cx + i, cy - 1 - (i / 4), log_m);
    }

    // Glowing coal bed
    c.rect(cx - 5, cy, 11, 2, sp.fire_base);
    for dx in -4..=4 {
        let pulse = ((t * 6.0 + dx as f64 * 1.4).sin() + 1.0) * 0.5;
        if pulse > 0.35 {
            c.px(cx + dx, cy + (dx.abs() % 2), if pulse > 0.72 { sp.fire_mid } else { sp.fire_outer });
        }
    }

    // Animated leaping multi-tongue pixel flames
    let lean = (gust * 4.5 + (t * 3.1).sin() as f32 * 0.9).round();
    let max_h = (15.0 * power).round() as i32;

    for row in 0..max_h {
        let y = cy - 1 - row;
        let frac = row as f32 / max_h.max(1) as f32;
        let half_w = ((1.0 - frac * frac * 0.88) * (5.2 + 0.8 * power)).round() as i32;
        let sway = (lean * frac * frac
            + ((t * 9.5 + row as f64 * 0.55).sin() as f32) * (0.6 + frac * 1.5))
            .round() as i32;

        for dx in -half_w..=half_w {
            let x = cx + dx + sway;
            let edge_dist = (dx.abs() as f32) / half_w.max(1) as f32;
            let heat = 1.0 - frac * 0.72 - edge_dist * 0.55;
            if heat < 0.06 {
                continue;
            }
            let col = if heat > 0.74 {
                sp.fire_core
            } else if heat > 0.48 {
                sp.fire_mid
            } else if heat > 0.24 {
                sp.fire_outer
            } else {
                sp.fire_base
            };
            c.px(x, y, col);
        }
    }

    // Detached licking flame tip pixel
    let tip_off = ((t * 11.0).sin() * 2.0).round() as i32;
    let tip_y = cy - max_h - 1 - ((t * 8.0).cos().abs() * 2.0) as i32;
    c.px(cx + tip_off + lean as i32, tip_y, sp.fire_outer);
    c.px(cx + tip_off + lean as i32, tip_y + 1, sp.fire_mid);
}

fn draw_embers(
    c: &mut Canvas,
    ox: i32,
    oy: i32,
    t: f64,
    power: f32,
    gust: f32,
    sp: &ScenePalette,
) {
    let count = (12.0 * power).round().clamp(8.0, 22.0) as usize;
    for i in 0..count {
        let seed = i as f64 * 1.73205;
        let speed = 10.0 + (i % 5) as f64 * 3.8;
        let life = (t * speed + seed * 19.0) % 52.0;
        let y = oy - life as i32;
        if y < 6 {
            continue;
        }
        let drift = ((life * 0.16 + seed).sin() * 6.5) as f32
            + gust * (life as f32 * 0.65)
            + ((i as f32 - count as f32 * 0.5) * 0.85);
        let x = ox + drift.round() as i32;
        let col = if life < 16.0 {
            sp.fire_spark
        } else if life < 34.0 {
            sp.fire_mid
        } else {
            sp.fire_outer
        };
        c.px(x, y, col);
    }
}

fn draw_fireflies(c: &mut Canvas, t: f64, deep_flow: bool, sp: &ScenePalette) {
    let count = if deep_flow { 8 } else { 5 };
    for i in 0..count {
        let fi = i as f64;
        let x = (24.0 + ((t * (0.28 + fi * 0.05) + fi * 2.1).sin() * 0.5 + 0.5) * 130.0).round()
            as i32;
        let y = (34.0 + ((t * (0.41 + fi * 0.06) + fi * 1.7).cos() * 0.5 + 0.5) * 42.0).round()
            as i32;
        let pulse = ((t * 2.2 + fi * 1.9).sin() + 1.0) * 0.5;
        if pulse > 0.35 {
            c.px(x, y, sp.firefly);
            if pulse > 0.78 {
                c.add_px(x - 1, y, sp.firefly, 0.25);
                c.add_px(x + 1, y, sp.firefly, 0.25);
                c.add_px(x, y - 1, sp.firefly, 0.25);
                c.add_px(x, y + 1, sp.firefly, 0.25);
            }
        }
    }
}

#[inline]
fn pixel_hash(x: i32, y: i32) -> u32 {
    let mut n = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263);
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    n ^ (n >> 16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixel_scene_renders_expected_dimensions_and_changes_over_time() {
        let f1 = render_scene(SceneState {
            time_secs: 0.0,
            running: true,
            deep_flow: false,
            is_break: false,
            distraction_gust: 0.0,
            theme: ThemeKind::GeceKampi,
        });
        let f2 = render_scene(SceneState {
            time_secs: 1.25,
            running: true,
            deep_flow: true,
            is_break: false,
            distraction_gust: 0.6,
            theme: ThemeKind::GeceKampi,
        });
        let f3 = render_scene(SceneState {
            time_secs: 0.5,
            running: true,
            deep_flow: false,
            is_break: true,
            distraction_gust: 0.0,
            theme: ThemeKind::BuyuluOrman,
        });

        assert_eq!(f1.resolution(), [SCENE_W, SCENE_H]);
        assert_eq!(f2.resolution(), [SCENE_W, SCENE_H]);
        assert_eq!(f3.resolution(), [SCENE_W, SCENE_H]);
        assert_ne!(f1.pixels(), f2.pixels());
        assert_ne!(f1.pixels(), f3.pixels());
    }
}
