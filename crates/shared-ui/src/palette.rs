//! Semantic colour roles — the only colour vocabulary screens may use.
//!
//! `shared-ui` owns the mechanism; each product owns its palette values
//! (its `theme.rs`). A colour that carries no state (e.g. a chart series)
//! belongs in the product's theme module with a comment saying why.

use crate::tokens::Rgb;

/// The full colour set for one theme. Keep roles semantic, not literal.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    /// Window background, behind panels.
    pub bg: Rgb,
    /// Raised surfaces: sidebar, cards, dialogs.
    pub surface: Rgb,
    /// Alternate surface: table stripes, inactive wells.
    pub surface_alt: Rgb,
    pub text: Rgb,
    pub text_muted: Rgb,
    /// Primary action colour (fill).
    pub accent: Rgb,
    /// Text drawn on top of `accent`.
    pub accent_text: Rgb,
    /// Pale accent wash: selected rows, text selection. Accent-coloured text
    /// on it stays the readable "active" signal.
    pub accent_soft: Rgb,
    /// Hairline between surfaces.
    pub border: Rgb,
    /// Outline for inputs/focusables; ≥3:1 against `surface` and `bg`.
    pub border_strong: Rgb,
    pub danger: Rgb,
    pub success: Rgb,
    pub warning: Rgb,
}

impl Default for Palette {
    /// Neutral light fallback, used only if nothing has been installed yet.
    /// Products always install their own palette before drawing.
    fn default() -> Self {
        Self {
            bg: Rgb::hex(0xF7_F8_FA),
            surface: Rgb::hex(0xFF_FF_FF),
            surface_alt: Rgb::hex(0xE2_E7_F0),
            text: Rgb::hex(0x1B_1F_26),
            text_muted: Rgb::hex(0x5D_66_75),
            accent: Rgb::hex(0x25_63_EB),
            accent_text: Rgb::hex(0xFF_FF_FF),
            accent_soft: Rgb::hex(0xE9_EF_FC),
            border: Rgb::hex(0xDF_E4_EC),
            border_strong: Rgb::hex(0x66_70_85),
            danger: Rgb::hex(0xD9_2D_20),
            success: Rgb::hex(0x12_80_5C),
            warning: Rgb::hex(0xB4_53_09),
        }
    }
}

impl Palette {
    /// Derive the accent family from one brand colour, keeping the product's
    /// own canvas/text/semantic roles. `dark` controls the wash mix.
    pub fn with_accent(mut self, accent: Rgb, dark: bool) -> Self {
        self.accent = accent;
        self.accent_text = accent.best_ink();
        self.accent_soft = self.surface.mix(accent, if dark { 0.18 } else { 0.14 });
        self
    }

    /// The accent as text or a thin stroke. Brand fills are often too light
    /// for small text (orange on white is the classic failure); walk the
    /// accent toward black/white only until it clears 4.5:1 on every surface
    /// it can land on. Hue survives, contrast survives.
    pub fn accent_ink(&self) -> Rgb {
        if self.readable(self.accent) {
            return self.accent;
        }
        let target = if self.bg.relative_luminance() < 0.5 {
            Rgb::WHITE
        } else {
            Rgb::BLACK
        };
        let (mut low, mut high) = (0.0_f32, 1.0_f32);
        for _ in 0..20 {
            let middle = (low + high) * 0.5;
            if self.readable(self.accent.mix(target, middle)) {
                high = middle;
            } else {
                low = middle;
            }
        }
        self.accent.mix(target, high)
    }

    fn readable(&self, color: Rgb) -> bool {
        [self.bg, self.surface, self.surface_alt, self.accent_soft]
            .into_iter()
            .all(|bg| color.contrast_ratio(bg) >= 4.5)
    }

    /// Assert every text role clears AA on canvas and surface, and the strong
    /// border clears 3:1. Products call this in tests for their palettes.
    pub fn assert_roles_readable(&self, palette_name: &str) {
        for (role, color) in [
            ("text", self.text),
            ("text_muted", self.text_muted),
            ("danger", self.danger),
            ("success", self.success),
            ("warning", self.warning),
        ] {
            for (surface, bg) in [("canvas", self.bg), ("surface", self.surface)] {
                assert!(
                    color.contrast_ratio(bg) >= 4.5,
                    "{palette_name} {role} on {surface} is below 4.5:1"
                );
            }
        }
        for bg in [self.bg, self.surface, self.surface_alt] {
            assert!(
                self.border_strong.contrast_ratio(bg) >= 3.0,
                "{palette_name} border_strong is below 3:1"
            );
            assert!(
                self.accent_ink().contrast_ratio(bg) >= 4.49,
                "{palette_name} accent_ink is below 4.5:1"
            );
        }
        assert!(
            self.accent_text.contrast_ratio(self.accent) >= 4.49,
            "{palette_name} accent_text on accent is below 4.5:1"
        );
        for bg in [self.surface, self.surface_alt] {
            assert!(
                self.accent_soft.contrast_ratio(bg) > 1.05,
                "{palette_name} accent_soft wash must be visible"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_palette_roles_are_readable() {
        Palette::default().assert_roles_readable("default");
    }

    #[test]
    fn a_light_brand_accent_is_darkened_until_its_ink_is_readable() {
        // Screenshot orange: 2.85:1 as text on white. The derived ink must
        // clear AA on every surface while the fill stays the brand colour.
        let palette = Palette::default().with_accent(Rgb::hex(0xEA7B32), false);
        let ink = palette.accent_ink();
        for bg in [
            palette.bg,
            palette.surface,
            palette.surface_alt,
            palette.accent_soft,
        ] {
            assert!(ink.contrast_ratio(bg) >= 4.49, "ink on {bg:?}");
        }
        assert!(palette.accent_text.contrast_ratio(palette.accent) >= 4.49);
        assert_eq!(palette.accent, Rgb::hex(0xEA7B32));
    }

    #[test]
    fn with_accent_leaves_non_accent_roles_alone() {
        let base = Palette::default();
        let palette = base.with_accent(Rgb::hex(0xC7_5109), false);
        assert_eq!(palette.bg, base.bg);
        assert_eq!(palette.text, base.text);
        assert_eq!(palette.danger, base.danger);
        assert_ne!(palette.accent, base.accent);
    }
}
