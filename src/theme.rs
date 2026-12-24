use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Visuals};
use std::sync::Arc;

/// Precision horological color schemes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeKind {
    #[default]
    ObsidyenBakir,
    KagitMurekkep,
}

impl ThemeKind {
    pub fn toggle(self) -> Self {
        match self {
            Self::ObsidyenBakir => Self::KagitMurekkep,
            Self::KagitMurekkep => Self::ObsidyenBakir,
        }
    }

    pub fn label_tr(self) -> &'static str {
        match self {
            Self::ObsidyenBakir => "Obsidyen",
            Self::KagitMurekkep => "Kağıt",
        }
    }

    pub fn palette(self) -> Palette {
        match self {
            Self::ObsidyenBakir => Palette {
                dark: true,
                chassis: hex("#141617"),
                dial_face: hex("#1A1D1F"),
                panel: hex("#1D2023"),
                elevated: hex("#25292D"),
                hairline: hex("#30353A"),
                text_primary: hex("#ECE5D5"),
                text_secondary: hex("#968D7E"),
                text_muted: hex("#635D53"),
                accent_sweep: hex("#E08A3C"),
                deep_flow: hex("#F2B84B"),
                rattrapante: hex("#8EC07C"),
                break_accent: hex("#DF5A49"),
                scope_bg: hex("#111315"),
            },
            Self::KagitMurekkep => Palette {
                dark: false,
                chassis: hex("#ECE6DA"),
                dial_face: hex("#E2DCD0"),
                panel: hex("#F3EEE3"),
                elevated: hex("#EAE3D5"),
                hairline: hex("#C8C0B0"),
                text_primary: hex("#1D2021"),
                text_secondary: hex("#5C534A"),
                text_muted: hex("#8C8275"),
                accent_sweep: hex("#C84B31"),
                deep_flow: hex("#B57614"),
                rattrapante: hex("#3E7A56"),
                break_accent: hex("#2E6F95"),
                scope_bg: hex("#DBD4C6"),
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub chassis: Color32,
    pub dial_face: Color32,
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
        let mut visuals = if self.dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };
        visuals.panel_fill = self.chassis;
        visuals.window_fill = self.panel;
        visuals.faint_bg_color = self.elevated;
        visuals.extreme_bg_color = self.scope_bg;
        visuals.override_text_color = Some(self.text_primary);
        visuals.window_stroke = Stroke::new(1.0, self.hairline);
        visuals.window_corner_radius = CornerRadius::same(8);

        visuals.widgets.noninteractive.bg_fill = self.panel;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, self.hairline);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(5);

        visuals.widgets.inactive.bg_fill = self.elevated;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, self.hairline);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(5);

        visuals.widgets.hovered.bg_fill = blend(self.elevated, self.accent_sweep, 0.16);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, self.accent_sweep);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(5);

        visuals.widgets.active.bg_fill = blend(self.elevated, self.accent_sweep, 0.28);
        visuals.widgets.active.bg_stroke = Stroke::new(1.0, self.accent_sweep);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.active.corner_radius = CornerRadius::same(5);

        visuals.selection.bg_fill = self.accent_sweep.gamma_multiply(0.30);
        visuals.selection.stroke = Stroke::new(1.0, self.accent_sweep);

        ctx.set_visuals(visuals);
    }
}

/// Parses `#RRGGBB` into `Color32`, falling back to copper-amber if malformed.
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
    Color32::from_rgb(0xE0, 0x8A, 0x3C)
}

/// Linearly blends two RGB colors (`t = 0.0` → `a`, `t = 1.0` → `b`).
pub fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    Color32::from_rgb(
        (a.r() as f32 * inv + b.r() as f32 * t).round() as u8,
        (a.g() as f32 * inv + b.g() as f32 * t).round() as u8,
        (a.b() as f32 * inv + b.b() as f32 * t).round() as u8,
    )
}

/// Installs system IBM Plex Sans & IBM Plex Mono when available, preserving egui fallback fonts.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let sans_candidates = [
        "/usr/share/fonts/truetype/ibm-plex/IBMPlexSans-Regular.ttf",
        "/usr/share/fonts/truetype/ibm-plex/IBMPlexSans-Medium.ttf",
    ];
    for path in sans_candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("ibm_plex_sans".into(), Arc::new(FontData::from_owned(bytes)));
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, "ibm_plex_sans".into());
            break;
        }
    }

    let mono_candidates = [
        "/usr/share/fonts/truetype/ibm-plex/IBMPlexMono-Medium.ttf",
        "/usr/share/fonts/truetype/ibm-plex/IBMPlexMono-Regular.ttf",
    ];
    for path in mono_candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("ibm_plex_mono".into(), Arc::new(FontData::from_owned(bytes)));
            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .insert(0, "ibm_plex_mono".into());
            break;
        }
    }

    ctx.set_fonts(fonts);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_and_theme_toggle() {
        assert_eq!(hex("#141617"), Color32::from_rgb(0x14, 0x16, 0x17));
        assert_eq!(hex("E08A3C"), Color32::from_rgb(0xE0, 0x8A, 0x3C));
        assert_eq!(
            ThemeKind::ObsidyenBakir.toggle(),
            ThemeKind::KagitMurekkep
        );
        assert_eq!(
            ThemeKind::KagitMurekkep.toggle(),
            ThemeKind::ObsidyenBakir
        );
    }
}
