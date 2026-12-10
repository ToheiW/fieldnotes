use gpui_kit::{App, Hsla, Pixels, px, rgb};

/// Centralized warm minimalist macOS palette, typography, and spacing tokens.
pub struct Palette;

impl Palette {
    pub fn canvas() -> Hsla {
        rgb(0xFAF8F5).into()
    }

    pub fn surface() -> Hsla {
        rgb(0xFFFFFF).into()
    }

    pub fn surface_subtle() -> Hsla {
        rgb(0xF3EFE8).into()
    }

    pub fn surface_hover() -> Hsla {
        rgb(0xECE7DF).into()
    }

    pub fn surface_active() -> Hsla {
        rgb(0xE3DDD3).into()
    }

    pub fn border() -> Hsla {
        rgb(0xE6E0D6).into()
    }

    pub fn border_strong() -> Hsla {
        rgb(0xD4CCC0).into()
    }

    pub fn text_primary() -> Hsla {
        rgb(0x262421).into()
    }

    pub fn text_secondary() -> Hsla {
        rgb(0x5E5850).into()
    }

    pub fn text_muted() -> Hsla {
        rgb(0x696259).into()
    }

    pub fn accent() -> Hsla {
        rgb(0x4F735E).into()
    }

    pub fn accent_hover() -> Hsla {
        rgb(0x3F614E).into()
    }

    pub fn accent_soft() -> Hsla {
        rgb(0xE8F0EB).into()
    }

    pub fn accent_soft_active() -> Hsla {
        rgb(0xDCE8E0).into()
    }

    pub fn quote_bg() -> Hsla {
        rgb(0xFDF6E9).into()
    }

    pub fn quote_border() -> Hsla {
        rgb(0xE9D7B4).into()
    }

    pub fn milestone_bg() -> Hsla {
        rgb(0xFBF2E1).into()
    }

    pub fn milestone_fg() -> Hsla {
        rgb(0x82571C).into()
    }

    pub fn star_active() -> Hsla {
        rgb(0x9A630F).into()
    }

    pub fn danger() -> Hsla {
        rgb(0xA9352F).into()
    }

    pub fn danger_soft() -> Hsla {
        rgb(0xFBECEB).into()
    }

    pub fn radar_zero() -> Hsla {
        rgb(0xD15B54).into()
    }

    pub fn radar_low() -> Hsla {
        rgb(0xD9933A).into()
    }

    pub fn radar_good() -> Hsla {
        rgb(0x4E8C62).into()
    }

    pub fn overlay_scrim() -> Hsla {
        Self::overlay_scrim_at(1.0)
    }

    #[must_use]
    pub fn overlay_scrim_at(progress: f32) -> Hsla {
        gpui_kit::hsla(0.0, 0.0, 0.1, 0.25 * progress.clamp(0.0, 1.0))
    }

    /// Returns `(background, border)` for the 100% Class Progress completion pill,
    /// subtly blooming during the `360ms` celebratory beat and settling calmly at rest.
    #[must_use]
    pub fn completion_pill_colors(pulse_intensity: f32) -> (Hsla, Hsla) {
        let t = pulse_intensity.clamp(0.0, 1.0);
        let accent = Self::accent();
        let bg = Self::accent_soft().blend(accent.opacity(0.14 * t));
        let border = accent.opacity(0.22 + 0.46 * t);
        (bg, border)
    }

    pub fn transparent() -> Hsla {
        gpui_kit::transparent_black()
    }
}

pub const AVATAR_COLOR_TOKENS: &[&str] =
    &["sage", "sky", "coral", "lavender", "amber", "teal", "stone"];

pub const TAG_COLOR_TOKENS: &[&str] =
    &["sage", "coral", "sky", "lavender", "amber", "teal", "stone"];

/// Returns `(background, foreground)` for a Student avatar or Domain Tag token.
#[must_use]
pub fn semantic_pill_colors(token: &str) -> (Hsla, Hsla) {
    match token {
        "sage" => (rgb(0xE6F0E9).into(), rgb(0x355843).into()),
        "sky" => (rgb(0xE5F0F8).into(), rgb(0x2E5673).into()),
        "coral" => (rgb(0xFAEBE7).into(), rgb(0x8A3F32).into()),
        "lavender" => (rgb(0xEFEAF8).into(), rgb(0x543F78).into()),
        "amber" => (rgb(0xFBF2E1).into(), rgb(0x82571C).into()),
        "teal" => (rgb(0xE4F2F0).into(), rgb(0x2A5E58).into()),
        _ => (rgb(0xEFECE6).into(), rgb(0x524C44).into()),
    }
}

pub struct Spacing;

impl Spacing {
    pub const XS: Pixels = px(4.0);
    pub const SM: Pixels = px(8.0);
    pub const MD: Pixels = px(12.0);
    pub const LG: Pixels = px(16.0);
    pub const XL: Pixels = px(24.0);
}

pub struct Radius;

impl Radius {
    pub const SM: Pixels = px(6.0);
    pub const MD: Pixels = px(8.0);
    pub const LG: Pixels = px(12.0);
    pub const PILL: Pixels = px(999.0);
}

pub struct FontSize;

impl FontSize {
    pub const XS: Pixels = px(11.0);
    pub const SM: Pixels = px(12.5);
    pub const BASE: Pixels = px(14.0);
    pub const LG: Pixels = px(16.0);
    pub const XL: Pixels = px(20.0);
}

pub struct MotionDuration;

impl MotionDuration {
    pub const PRESS_MS: u64 = 120;
    pub const PRESS_REDUCED_MS: u64 = 100;
    pub const DROPDOWN_MS: u64 = 180;
    pub const DROPDOWN_REDUCED_MS: u64 = 140;
    pub const ACCORDION_MS: u64 = 200;
    pub const ACCORDION_REDUCED_MS: u64 = 140;
    pub const PANEL_MS: u64 = 220;
    pub const PANEL_REDUCED_MS: u64 = 150;
    pub const DRAWER_ENTER_MS: u64 = 280;
    pub const DRAWER_ENTER_REDUCED_MS: u64 = 180;
    pub const DRAWER_EXIT_MS: u64 = 220;
    pub const DRAWER_EXIT_REDUCED_MS: u64 = 160;
    pub const SCRIM_FADE_MS: u64 = 200;
    pub const SCRIM_FADE_REDUCED_MS: u64 = 160;
    pub const PROGRESS_MS: u64 = 260;
    pub const PROGRESS_REDUCED_MS: u64 = 160;
    pub const COMPLETION_PULSE_MS: u64 = 360;
}

/// Control points `(x1, y1, x2, y2)` for standardized cubic-bezier curves.
pub struct CubicBezier;

impl CubicBezier {
    pub const EASE_OUT: (f32, f32, f32, f32) = (0.23, 1.0, 0.32, 1.0);
    pub const EASE_IN_OUT: (f32, f32, f32, f32) = (0.77, 0.0, 0.175, 1.0);
    pub const EASE_DRAWER: (f32, f32, f32, f32) = (0.32, 0.72, 0.0, 1.0);
}

pub fn apply_theme(cx: &mut App) {
    let theme = gpui_kit::base::Theme::global_mut(cx);
    theme.tokens.colors.background = Palette::canvas();
    theme.tokens.colors.foreground = Palette::text_primary();
    theme.tokens.colors.border = Palette::border();
    theme.tokens.colors.muted = Palette::surface_subtle();
    theme.tokens.colors.muted_foreground = Palette::text_muted();
    theme.tokens.colors.primary = Palette::accent();
    theme.tokens.colors.primary_foreground = Palette::surface();
}
