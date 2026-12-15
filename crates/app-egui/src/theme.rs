//! This product's palette values + desktop zoom ladder.
//!
//! `shared-ui` owns the mechanism (`Palette`, `install`); this module owns
//! the values. Warm-neutral canvas, white surfaces, one restrained orange
//! accent (deepened to `#C75109` so white button text clears AA — the
//! screenshot's `#EA7B32` is a chart hue only, never text/fill).

use shared_ui::palette::Palette;
use shared_ui::tokens::Rgb;

/// Light theme (default), from the reference screenshot, AA-checked below.
pub const LIGHT: Palette = Palette {
    bg: Rgb::hex(0xF6_F6_F4),
    surface: Rgb::hex(0xFF_FF_FF),
    surface_alt: Rgb::hex(0xE5_E0D8),
    text: Rgb::hex(0x26_26_26),
    text_muted: Rgb::hex(0x52_525B),
    accent: Rgb::hex(0xC7_5109),
    accent_text: Rgb::hex(0xFF_FF_FF),
    // surface.mix(accent, 0.14) — the screenshot's peach selected-row wash.
    accent_soft: Rgb::hex(0xF7_E7_DD),
    border: Rgb::hex(0xE7_E5_E4),
    border_strong: Rgb::hex(0x78_71_6C),
    danger: Rgb::hex(0xB4_2318),
    success: Rgb::hex(0x06_7647),
    warning: Rgb::hex(0xB5_4708),
};

/// Dark theme — warm charcoal canvas, pale peach-orange accent fill with
/// dark ink (white on `#EA7B32` is only 2.85:1; black clears 7:1). The
/// derived `accent_ink` lightens the orange until it clears AA as text.
pub const DARK: Palette = Palette {
    bg: Rgb::hex(0x17_1412),
    surface: Rgb::hex(0x21_1D1B),
    surface_alt: Rgb::hex(0x2E_2825),
    text: Rgb::hex(0xF5_F0EA),
    text_muted: Rgb::hex(0xA7_9E96),
    accent: Rgb::hex(0xEA7B32),
    accent_text: Rgb::hex(0x00_0000),
    // surface.mix(accent, 0.18)
    accent_soft: Rgb::hex(0x45_2E1F),
    border: Rgb::hex(0x3A_332E),
    border_strong: Rgb::hex(0x8A_7F76),
    danger: Rgb::hex(0xF9_7066),
    success: Rgb::hex(0x32_D583),
    warning: Rgb::hex(0xFD_B022),
};

/// High-contrast dark palette (stride POS values, AA-tested there): black
/// canvas, white text, yellow accent with black ink. A separate stored
/// theme, not a flag on Dark.
pub const CONTRAST: Palette = Palette {
    bg: Rgb::hex(0x00_0000),
    surface: Rgb::hex(0x0A_0A0A),
    surface_alt: Rgb::hex(0x1A_1A1A),
    text: Rgb::hex(0xFF_FFFF),
    text_muted: Rgb::hex(0xD9_D9D9),
    accent: Rgb::hex(0xFF_D400),
    accent_text: Rgb::hex(0x00_0000),
    accent_soft: Rgb::hex(0x3D_3300),
    border: Rgb::hex(0x59_5959),
    border_strong: Rgb::hex(0xB3_B3B3),
    danger: Rgb::hex(0xFF_6B6B),
    success: Rgb::hex(0x66_E0A3),
    warning: Rgb::hex(0xFF_B000),
};

/// The palette (and egui dark-mode flag) for a theme choice.
pub fn palette_for(theme: shared_ui::theme::Theme) -> (&'static Palette, bool) {
    match theme {
        shared_ui::theme::Theme::Light => (&LIGHT, false),
        shared_ui::theme::Theme::Dark => (&DARK, true),
        shared_ui::theme::Theme::Contrast => (&CONTRAST, true),
    }
}

/// Chart series carry no state and are deliberately not the accent: the
/// accent is the colour of things you can press, a chart line is a fact.
pub const CHART_ORANGE: Rgb = Rgb::hex(0xEA7B32);
pub const CHART_GREY: Rgb = Rgb::hex(0xA8_A2_9E);

/// Desktop display density. Mouse-first business desktop renders slightly
/// under 100% by default (stride clinic pattern): nominal token sizes are
/// unchanged, the persisted setting snaps to this ladder.
pub const DESKTOP_ZOOM: f32 = 0.90;
pub const ZOOM_STEPS: &[f32] = &[0.80, 0.85, 0.90, 0.95, 1.0, 1.05, 1.10, 1.15];

/// Nearest ladder rung to a continuous value (slider drags, saved settings).
pub fn snap_zoom(value: f32) -> f32 {
    *ZOOM_STEPS
        .iter()
        .min_by_key(|z| ((**z - value).abs() * 1000.0) as i64)
        .unwrap_or(&DESKTOP_ZOOM)
}

/// One step up/down the ladder from `current`, clamped at the ends.
pub fn step_zoom(current: f32, up: bool) -> f32 {
    let nearest = ZOOM_STEPS
        .iter()
        .enumerate()
        .min_by_key(|(_, z)| ((**z - current).abs() * 1000.0) as i64)
        .map(|(i, _)| i)
        .unwrap_or(ZOOM_STEPS.len() - 1);
    let next = if up {
        (nearest + 1).min(ZOOM_STEPS.len() - 1)
    } else {
        nearest.saturating_sub(1)
    };
    ZOOM_STEPS[next]
}

/// Install the product palette for `theme` and apply the desktop zoom.
/// Re-called on every appearance change, because a palette install resets
/// fonts/visuals — zoom is re-applied here for the same reason.
pub fn apply(ctx: &egui::Context, zoom: f32, theme: shared_ui::theme::Theme) {
    let (palette, dark) = palette_for(theme);
    shared_ui::theme::install(ctx, palette, dark);
    ctx.set_zoom_factor(snap_zoom(zoom));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_palette_is_readable() {
        LIGHT.assert_roles_readable("light");
    }

    #[test]
    fn dark_and_contrast_palettes_are_readable() {
        DARK.assert_roles_readable("dark");
        CONTRAST.assert_roles_readable("contrast");
    }

    #[test]
    fn dark_accent_soft_matches_the_derived_wash() {
        assert_eq!(DARK.surface.mix(DARK.accent, 0.18), DARK.accent_soft);
    }

    #[test]
    fn accent_soft_matches_the_derived_wash() {
        let derived = LIGHT.surface.mix(LIGHT.accent, 0.14);
        assert_eq!(derived, LIGHT.accent_soft);
    }

    #[test]
    fn zoom_steps_walk_snap_and_clamp() {
        assert_eq!(snap_zoom(DESKTOP_ZOOM), 0.90);
        assert_eq!(step_zoom(0.90, true), 0.95);
        assert_eq!(step_zoom(0.90, false), 0.85);
        assert_eq!(step_zoom(1.15, true), 1.15);
        assert_eq!(step_zoom(0.80, false), 0.80);
        assert_eq!(snap_zoom(2.0), 1.15);
        assert_eq!(snap_zoom(0.1), 0.80);
    }
}
