use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Visuals};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Interface language (English default for global users, Turkish toggle persisted in `journal.json`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    En,
    Tr,
}

impl Lang {
    pub fn toggle(self) -> Self {
        match self {
            Self::En => Self::Tr,
            Self::Tr => Self::En,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "EN",
            Self::Tr => "TR",
        }
    }
}

/// Five low-strain 16-bit pixel-art worlds. Each palette derives its single accent
/// from the primary light source inside its scene (`DESIGN.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeKind {
    #[default]
    Knight,
    Cat,
    Cyberpunk,
    Station,
    Orbit,
}

impl ThemeKind {
    pub const ALL: [Self; 5] = [
        Self::Knight,
        Self::Cat,
        Self::Cyberpunk,
        Self::Station,
        Self::Orbit,
    ];

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&t| t == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    pub fn label(self, lang: Lang) -> &'static str {
        match lang {
            Lang::En => match self {
                Self::Knight => "Knight",
                Self::Cat => "Cat",
                Self::Cyberpunk => "Night City",
                Self::Station => "Station",
                Self::Orbit => "Orbit",
            },
            Lang::Tr => match self {
                Self::Knight => "Şövalye",
                Self::Cat => "Kedi",
                Self::Cyberpunk => "Night City",
                Self::Station => "İstasyon",
                Self::Orbit => "Orbit",
            },
        }
    }

    #[cfg(test)]
    pub fn id(self) -> &'static str {
        match self {
            Self::Knight => "knight",
            Self::Cat => "cat",
            Self::Cyberpunk => "cyberpunk",
            Self::Station => "station",
            Self::Orbit => "orbit",
        }
    }

    pub fn palette(self) -> Palette {
        match self {
            Self::Knight => Palette {
                chassis: hex("#121114"),
                panel: hex("#19181D"),
                elevated: hex("#24222A"),
                hairline: hex("#34323B"),
                text_primary: hex("#EDE5D6"),
                text_secondary: hex("#B2AA9C"),
                text_muted: hex("#8B8477"),
                accent_sweep: hex("#F09B36"),
                deep_flow: hex("#F7CE52"),
                rattrapante: hex("#7DC47F"),
                break_accent: hex("#D95C54"),
                scope_bg: hex("#0E0D11"),
            },
            Self::Cat => Palette {
                chassis: hex("#141110"),
                panel: hex("#1D1917"),
                elevated: hex("#292320"),
                hairline: hex("#3A312C"),
                text_primary: hex("#F0E8DA"),
                text_secondary: hex("#B6A698"),
                text_muted: hex("#8E7F72"),
                accent_sweep: hex("#E5A454"),
                deep_flow: hex("#F5CC6B"),
                rattrapante: hex("#84C98B"),
                break_accent: hex("#D9685F"),
                scope_bg: hex("#0F0C0B"),
            },
            Self::Cyberpunk => Palette {
                chassis: hex("#0B0C11"),
                panel: hex("#12141D"),
                elevated: hex("#1B1E2C"),
                hairline: hex("#292E42"),
                text_primary: hex("#E5E8F0"),
                text_secondary: hex("#A1A9BF"),
                text_muted: hex("#767F99"),
                accent_sweep: hex("#EBD634"),
                deep_flow: hex("#4CD4E3"),
                rattrapante: hex("#5EE39E"),
                break_accent: hex("#E84A6A"),
                scope_bg: hex("#08090D"),
            },
            Self::Station => Palette {
                chassis: hex("#10161B"),
                panel: hex("#172027"),
                elevated: hex("#212E38"),
                hairline: hex("#2E3E4A"),
                text_primary: hex("#E6EFEA"),
                text_secondary: hex("#A0B6BF"),
                text_muted: hex("#79909A"),
                accent_sweep: hex("#D96A72"),
                deep_flow: hex("#F0C66B"),
                rattrapante: hex("#7CD1A4"),
                break_accent: hex("#E06C6C"),
                scope_bg: hex("#0C1115"),
            },
            Self::Orbit => Palette {
                chassis: hex("#0C1016"),
                panel: hex("#131822"),
                elevated: hex("#1C2432"),
                hairline: hex("#2C374A"),
                text_primary: hex("#E7EDF5"),
                text_secondary: hex("#A3B1C4"),
                text_muted: hex("#7C8BA1"),
                accent_sweep: hex("#5AC2C9"),
                deep_flow: hex("#EAB661"),
                rattrapante: hex("#79D49B"),
                break_accent: hex("#E06C65"),
                scope_bg: hex("#090C11"),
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
}

impl Palette {
    pub fn apply(&self, ctx: &egui::Context) {
        let mut visuals = Visuals::dark();
        visuals.panel_fill = self.chassis;
        visuals.window_fill = self.panel;
        visuals.faint_bg_color = self.elevated;
        visuals.extreme_bg_color = self.scope_bg;
        visuals.override_text_color = Some(self.text_primary);
        visuals.window_stroke = Stroke::new(1.0, self.hairline);
        visuals.window_corner_radius = CornerRadius::same(2);

        visuals.widgets.noninteractive.bg_fill = self.panel;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, self.hairline);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(2);

        visuals.widgets.inactive.bg_fill = self.elevated;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, self.hairline);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(2);

        visuals.widgets.hovered.bg_fill = blend(self.elevated, self.accent_sweep, 0.18);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, self.accent_sweep);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(2);

        visuals.widgets.active.bg_fill = blend(self.elevated, self.accent_sweep, 0.30);
        visuals.widgets.active.bg_stroke = Stroke::new(1.0, self.accent_sweep);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.active.corner_radius = CornerRadius::same(2);

        visuals.selection.bg_fill = self.accent_sweep.gamma_multiply(0.28);
        visuals.selection.stroke = Stroke::new(1.0, self.accent_sweep);

        ctx.set_visuals(visuals);
    }
}

/// Parses `#RRGGBB` into `Color32`.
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
    Color32::from_rgb(0xF0, 0x9B, 0x36)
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

    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "pixelify_sans".into());

    let mono = fonts.families.entry(FontFamily::Monospace).or_default();
    mono.insert(0, "silkscreen_bold".into());
    mono.insert(1, "pixelify_sans".into());

    ctx.set_fonts(fonts);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_five_themes_cycle_cleanly() {
        let mut t = ThemeKind::Knight;
        let mut seen = Vec::new();
        for _ in 0..ThemeKind::ALL.len() {
            seen.push(t.id());
            t = t.next();
        }
        assert_eq!(t, ThemeKind::Knight);
        assert_eq!(seen, ["knight", "cat", "cyberpunk", "station", "orbit"]);
    }
}
