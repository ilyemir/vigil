use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Visuals};
use std::sync::Arc;

/// Cozy dark pixel-art RPG color palettes designed for zero eye strain during long study sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeKind {
    #[default]
    GeceKampi,
    BuyuluOrman,
}

impl ThemeKind {
    pub fn toggle(self) -> Self {
        match self {
            Self::GeceKampi => Self::BuyuluOrman,
            Self::BuyuluOrman => Self::GeceKampi,
        }
    }

    pub fn label_tr(self) -> &'static str {
        match self {
            Self::GeceKampi => "Gece Kampı",
            Self::BuyuluOrman => "Büyülü Orman",
        }
    }

    pub fn palette(self) -> Palette {
        match self {
            Self::GeceKampi => Palette {
                chassis: hex("#100D18"),
                panel: hex("#181526"),
                elevated: hex("#231E36"),
                hairline: hex("#3B3254"),
                text_primary: hex("#F2E9D8"),
                text_secondary: hex("#A99EC0"),
                text_muted: hex("#6E6486"),
                accent_sweep: hex("#F28C38"),
                deep_flow: hex("#F7D053"),
                rattrapante: hex("#7BD88F"),
                break_accent: hex("#E0625E"),
                scope_bg: hex("#0C0A13"),
                bevel_hi: hex("#574A7A"),
                bevel_lo: hex("#0B0911"),
            },
            Self::BuyuluOrman => Palette {
                chassis: hex("#0D1518"),
                panel: hex("#142126"),
                elevated: hex("#1E3036"),
                hairline: hex("#324E57"),
                text_primary: hex("#EAF2EC"),
                text_secondary: hex("#96B5AE"),
                text_muted: hex("#5F7A75"),
                accent_sweep: hex("#5EEAD4"),
                deep_flow: hex("#F7D053"),
                rattrapante: hex("#86EFAC"),
                break_accent: hex("#F07878"),
                scope_bg: hex("#091012"),
                bevel_hi: hex("#4B7482"),
                bevel_lo: hex("#080D0F"),
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub chassis: Color32,
    pub panel: Color32,
    pub elevated: Color32,
    pub hairline: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent_sweep: Color32,
    pub deep_flow: Color32,
    pub rattrapante: Color32,
    pub break_accent: Color32,
    pub scope_bg: Color32,
    pub bevel_hi: Color32,
    pub bevel_lo: Color32,
}

impl Palette {
    pub fn apply(&self, ctx: &egui::Context) {
        let mut visuals = Visuals::dark();
        visuals.panel_fill = self.chassis;
        visuals.window_fill = self.panel;
        visuals.faint_bg_color = self.elevated;
        visuals.extreme_bg_color = self.scope_bg;
        visuals.override_text_color = Some(self.text_primary);
        visuals.window_stroke = Stroke::new(2.0, self.hairline);
        visuals.window_corner_radius = CornerRadius::same(2);

        visuals.widgets.noninteractive.bg_fill = self.panel;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(2.0, self.hairline);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(2);

        visuals.widgets.inactive.bg_fill = self.elevated;
        visuals.widgets.inactive.bg_stroke = Stroke::new(2.0, self.hairline);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(2);

        visuals.widgets.hovered.bg_fill = blend(self.elevated, self.accent_sweep, 0.20);
        visuals.widgets.hovered.bg_stroke = Stroke::new(2.0, self.accent_sweep);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(2);

        visuals.widgets.active.bg_fill = blend(self.elevated, self.accent_sweep, 0.34);
        visuals.widgets.active.bg_stroke = Stroke::new(2.0, self.accent_sweep);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.active.corner_radius = CornerRadius::same(2);

        visuals.selection.bg_fill = self.accent_sweep.gamma_multiply(0.32);
        visuals.selection.stroke = Stroke::new(1.5, self.accent_sweep);

        ctx.set_visuals(visuals);
    }
}

/// Parses `#RRGGBB` into `Color32`, falling back to campfire amber if malformed.
pub fn hex(s: &str) -> Color32 {
    let clean = s.trim().trim_start_matches('#');
    if clean.len() == 6
        && let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&clean[0..2], 16),
            u8::from_str_radix(&clean[2..4], 16),
            u8::from_str_radix(&clean[4..6], 16),
        )
    {
        return Color32::from_rgb(r, g, b);
    }
    Color32::from_rgb(0xF2, 0x8C, 0x38)
}

/// Linearly blends two RGB colors (`t = 0.0` -> `a`, `t = 1.0` -> `b`).
pub fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    Color32::from_rgb(
        (a.r() as f32 * inv + b.r() as f32 * t).round() as u8,
        (a.g() as f32 * inv + b.g() as f32 * t).round() as u8,
        (a.b() as f32 * inv + b.b() as f32 * t).round() as u8,
    )
}

/// Installs bundled SIL OFL pixel-art fonts (`Pixelify Sans` + `Silkscreen Bold`).
/// Both are embedded right inside the binary so typography stays identical everywhere.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let pixelify = include_bytes!("../assets/fonts/PixelifySans.ttf");
    let silkscreen = include_bytes!("../assets/fonts/Silkscreen-Bold.ttf");

    fonts
        .font_data
        .insert("pixelify_sans".into(), Arc::new(FontData::from_static(pixelify)));
    fonts
        .font_data
        .insert("silkscreen_bold".into(), Arc::new(FontData::from_static(silkscreen)));

    // Proportional: Pixelify Sans (crisp cozy pixel font with full Turkish support)
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "pixelify_sans".into());

    // Monospace: Silkscreen Bold for retro pixel clocks/digits, Pixelify Sans right behind it
    // so any Turkish letters in monospace UI labels match the pixel aesthetic seamlessly.
    let mono = fonts.families.entry(FontFamily::Monospace).or_default();
    mono.insert(0, "silkscreen_bold".into());
    mono.insert(1, "pixelify_sans".into());

    ctx.set_fonts(fonts);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_and_theme_toggle() {
        assert_eq!(hex("#100D18"), Color32::from_rgb(0x10, 0x0D, 0x18));
        assert_eq!(hex("F28C38"), Color32::from_rgb(0xF2, 0x8C, 0x38));
        assert_eq!(ThemeKind::GeceKampi.toggle(), ThemeKind::BuyuluOrman);
        assert_eq!(ThemeKind::BuyuluOrman.toggle(), ThemeKind::GeceKampi);
    }
}
