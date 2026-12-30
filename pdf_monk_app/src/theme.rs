//! Exact 4-Theme Skin Engine & Design System matching PDF Monk Android.
//! Supports ThemeMode (System, Light, Dark) x ThemeSkin (CalmSaffron, OneUi, IosHig, Material3E).

use egui::{Color32, CornerRadius, Stroke, Visuals};

pub const SAFFRON: Color32 = Color32::from_rgb(0xFF, 0x5E, 0x14);
pub const SAFFRON_DEEP: Color32 = Color32::from_rgb(0xD8, 0x43, 0x00);
pub const AMBER: Color32 = Color32::from_rgb(0xFF, 0xA9, 0x4D);
pub const EMERALD: Color32 = Color32::from_rgb(0x1C, 0x9A, 0x60);
pub const EMERALD_DARK: Color32 = Color32::from_rgb(0x5A, 0xE6, 0xA2);
pub const CRIMSON: Color32 = Color32::from_rgb(0xD6, 0x36, 0x28);
pub const CRIMSON_DARK: Color32 = Color32::from_rgb(0xFF, 0x86, 0x7C);
pub const COBALT: Color32 = Color32::from_rgb(0x26, 0x76, 0xD8);
pub const MONK_SKIN: Color32 = Color32::from_rgb(0xFF, 0xD4, 0xB8);
pub const MONK_HALO: Color32 = Color32::from_rgb(0xFF, 0xC1, 0x45);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeSkin {
    CalmSaffron,
    OneUi,
    IosHig,
    Material3E,
}

impl ThemeSkin {
    pub const ALL: [ThemeSkin; 4] = [
        ThemeSkin::CalmSaffron,
        ThemeSkin::OneUi,
        ThemeSkin::IosHig,
        ThemeSkin::Material3E,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ThemeSkin::CalmSaffron => "Saffron",
            ThemeSkin::OneUi => "One UI",
            ThemeSkin::IosHig => "iOS",
            ThemeSkin::Material3E => "M3E",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            ThemeSkin::CalmSaffron => "Warm Paper",
            ThemeSkin::OneUi => "Samsung",
            ThemeSkin::IosHig => "Cupertino",
            ThemeSkin::Material3E => "Material 3",
        }
    }

    pub fn card_radius(self) -> u8 {
        match self {
            ThemeSkin::CalmSaffron => 20,
            ThemeSkin::OneUi => 26,
            ThemeSkin::IosHig => 14,
            ThemeSkin::Material3E => 24,
        }
    }
}

#[derive(Clone, Copy)]
pub struct MonkPalette {
    pub dark: bool,
    pub primary: Color32,
    pub bg: Color32,
    pub card: Color32,
    pub card_elevated: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub success: Color32,
    pub error: Color32,
    pub radius: u8,
}

impl MonkPalette {
    pub fn for_skin(skin: ThemeSkin, dark: bool) -> Self {
        let radius = skin.card_radius();
        let (success, error) = if dark {
            (EMERALD_DARK, CRIMSON_DARK)
        } else {
            (EMERALD, CRIMSON)
        };
        match (skin, dark) {
            (ThemeSkin::CalmSaffron, false) => Self {
                dark,
                primary: Color32::from_rgb(0xFF, 0x5E, 0x14),
                bg: Color32::from_rgb(0xFC, 0xFA, 0xF8),
                card: Color32::WHITE,
                card_elevated: Color32::from_rgb(0xF6, 0xEF, 0xE9),
                border: Color32::from_rgb(0xE7, 0xDC, 0xD2),
                text: Color32::from_rgb(0x18, 0x12, 0x0E),
                muted: Color32::from_rgb(0x6B, 0x58, 0x4C),
                success,
                error,
                radius,
            },
            (ThemeSkin::CalmSaffron, true) => Self {
                dark,
                primary: Color32::from_rgb(0xFF, 0x7A, 0x33),
                bg: Color32::from_rgb(0x0E, 0x0A, 0x08),
                card: Color32::from_rgb(0x19, 0x13, 0x0F),
                card_elevated: Color32::from_rgb(0x28, 0x1F, 0x19),
                border: Color32::from_rgb(0x5E, 0x4A, 0x3E),
                text: Color32::from_rgb(0xFF, 0xFC, 0xF9),
                muted: Color32::from_rgb(0xD9, 0xC5, 0xB9),
                success,
                error,
                radius,
            },
            (ThemeSkin::OneUi, false) => Self {
                dark,
                primary: Color32::from_rgb(0x03, 0x81, 0xFE),
                bg: Color32::from_rgb(0xF6, 0xF6, 0xF6),
                card: Color32::WHITE,
                card_elevated: Color32::from_rgb(0xEE, 0xEE, 0xEE),
                border: Color32::from_rgb(0xE6, 0xE6, 0xE6),
                text: Color32::from_rgb(0x12, 0x12, 0x12),
                muted: Color32::from_rgb(0x63, 0x63, 0x66),
                success,
                error,
                radius,
            },
            (ThemeSkin::OneUi, true) => Self {
                dark,
                primary: Color32::from_rgb(0x3E, 0x9B, 0xFF),
                bg: Color32::BLACK,
                card: Color32::from_rgb(0x17, 0x17, 0x17),
                card_elevated: Color32::from_rgb(0x24, 0x24, 0x24),
                border: Color32::from_rgb(0x2E, 0x2E, 0x2E),
                text: Color32::from_rgb(0xFA, 0xFA, 0xFA),
                muted: Color32::from_rgb(0xAE, 0xAE, 0xB2),
                success,
                error,
                radius,
            },
            (ThemeSkin::IosHig, false) => Self {
                dark,
                primary: Color32::from_rgb(0x00, 0x7A, 0xFF),
                bg: Color32::from_rgb(0xF2, 0xF2, 0xF7),
                card: Color32::WHITE,
                card_elevated: Color32::from_rgb(0xEF, 0xEF, 0xF4),
                border: Color32::from_rgb(0xC6, 0xC6, 0xC8),
                text: Color32::from_rgb(0x1C, 0x1C, 0x1E),
                muted: Color32::from_rgb(0x6C, 0x6C, 0x70),
                success,
                error,
                radius,
            },
            (ThemeSkin::IosHig, true) => Self {
                dark,
                primary: Color32::from_rgb(0x0A, 0x84, 0xFF),
                bg: Color32::BLACK,
                card: Color32::from_rgb(0x1C, 0x1C, 0x1E),
                card_elevated: Color32::from_rgb(0x2C, 0x2C, 0x2E),
                border: Color32::from_rgb(0x38, 0x38, 0x3A),
                text: Color32::WHITE,
                muted: Color32::from_rgb(0xAE, 0xAE, 0xB2),
                success,
                error,
                radius,
            },
            (ThemeSkin::Material3E, false) => Self {
                dark,
                primary: Color32::from_rgb(0x67, 0x50, 0xA4),
                bg: Color32::from_rgb(0xFE, 0xF7, 0xFF),
                card: Color32::WHITE,
                card_elevated: Color32::from_rgb(0xE7, 0xE0, 0xEC),
                border: Color32::from_rgb(0xCA, 0xC4, 0xD0),
                text: Color32::from_rgb(0x1D, 0x1B, 0x20),
                muted: Color32::from_rgb(0x49, 0x45, 0x4F),
                success,
                error,
                radius,
            },
            (ThemeSkin::Material3E, true) => Self {
                dark,
                primary: Color32::from_rgb(0xD0, 0xBC, 0xFF),
                bg: Color32::from_rgb(0x14, 0x12, 0x18),
                card: Color32::from_rgb(0x1D, 0x1B, 0x20),
                card_elevated: Color32::from_rgb(0x49, 0x45, 0x4F),
                border: Color32::from_rgb(0x93, 0x8F, 0x99),
                text: Color32::from_rgb(0xE6, 0xE0, 0xE9),
                muted: Color32::from_rgb(0xCA, 0xC4, 0xD0),
                success,
                error,
                radius,
            },
        }
    }

    pub fn apply(&self, ctx: &egui::Context) {
        let mut visuals = if self.dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };
        visuals.panel_fill = self.bg;
        visuals.window_fill = self.card;
        visuals.override_text_color = Some(self.text);
        visuals.selection.bg_fill = self.primary.gamma_multiply(0.28);
        visuals.selection.stroke = Stroke::new(1.0_f32, self.primary);
        visuals.widgets.noninteractive.bg_fill = self.card;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(0.8_f32, self.border);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(12);
        visuals.widgets.inactive.bg_fill = self.card_elevated;
        visuals.widgets.inactive.bg_stroke = Stroke::new(0.9_f32, self.border);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(10);
        visuals.widgets.hovered.bg_fill = self.primary.gamma_multiply(0.15);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, self.primary);
        visuals.widgets.active.bg_fill = self.primary;
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
        ctx.set_visuals(visuals);
    }
}

pub fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}
