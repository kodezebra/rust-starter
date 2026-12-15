//! Raw design tokens — plain data, no UI-framework types.
//!
//! The same values can drive other backends (web, PDF) later; conversion to
//! egui colours happens at the edge behind the `widgets` feature.

/// An sRGB colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const WHITE: Self = Self::new(255, 255, 255);
    pub const BLACK: Self = Self::new(0, 0, 0);

    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// `0xRRGGBB` literal, convenient when copying values from a design file.
    pub const fn hex(value: u32) -> Self {
        Self {
            r: ((value >> 16) & 0xff) as u8,
            g: ((value >> 8) & 0xff) as u8,
            b: (value & 0xff) as u8,
        }
    }

    /// Parse `#RRGGBB` or `RRGGBB`. Other formats are rejected, never guessed:
    /// a settings typo should keep the product accent, not make a near-miss.
    pub fn parse_hex(value: &str) -> Option<Self> {
        let value = value.trim().strip_prefix('#').unwrap_or(value.trim());
        if value.len() != 6 || !value.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        u32::from_str_radix(value, 16).ok().map(Self::hex)
    }

    /// WCAG 2.x relative luminance (channels linearised first).
    pub fn relative_luminance(self) -> f32 {
        fn linear(channel: u8) -> f32 {
            let channel = f32::from(channel) / 255.0;
            if channel <= 0.040_45 {
                channel / 12.92
            } else {
                ((channel + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * linear(self.r) + 0.7152 * linear(self.g) + 0.0722 * linear(self.b)
    }

    /// WCAG contrast ratio, always in `1.0..=21.0`.
    pub fn contrast_ratio(self, other: Self) -> f32 {
        let a = self.relative_luminance();
        let b = other.relative_luminance();
        let (lighter, darker) = if a > b { (a, b) } else { (b, a) };
        (lighter + 0.05) / (darker + 0.05)
    }

    /// Black or white, whichever reads better on this colour. Derived, never
    /// stored by hand.
    pub fn best_ink(self) -> Self {
        if Self::WHITE.contrast_ratio(self) >= Self::BLACK.contrast_ratio(self) {
            Self::WHITE
        } else {
            Self::BLACK
        }
    }

    /// Blend `other` into `self`; `amount` is clamped to `0.0..=1.0`.
    pub fn mix(self, other: Self, amount: f32) -> Self {
        let amount = amount.clamp(0.0, 1.0);
        let lerp =
            |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * amount).round() as u8;
        Self::new(
            lerp(self.r, other.r),
            lerp(self.g, other.g),
            lerp(self.b, other.b),
        )
    }
}

#[cfg(feature = "widgets")]
impl From<Rgb> for egui::Color32 {
    fn from(color: Rgb) -> Self {
        egui::Color32::from_rgb(color.r, color.g, color.b)
    }
}

/// Spacing scale. Layout gaps snap to these steps: 2/4/8/12/16/24.
#[derive(Clone, Copy, Debug)]
pub struct Spacing {
    pub xxs: f32,
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub xl: f32,
}

pub const SPACING: Spacing = Spacing {
    xxs: 2.0,
    xs: 4.0,
    sm: 8.0,
    md: 12.0,
    lg: 16.0,
    xl: 24.0,
};

/// Corner radii. Controls `sm`, cards `md`, dialogs `lg`, badges `pill`.
#[derive(Clone, Copy, Debug)]
pub struct Radii {
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub pill: f32,
}

pub const RADII: Radii = Radii {
    sm: 8.0,
    md: 12.0,
    lg: 16.0,
    pill: 999.0,
};

/// Type scale in points. One step per job so a screen never invents a size.
#[derive(Clone, Copy, Debug)]
pub struct TypeScale {
    pub small: f32,
    /// Persistent chrome (status bar): above `small`, below `body`.
    pub status: f32,
    pub body: f32,
    pub button: f32,
    pub heading: f32,
    pub kpi: f32,
    pub receipt: f32,
}

pub const TYPE: TypeScale = TypeScale {
    small: 13.0,
    status: 13.5,
    body: 16.0,
    button: 16.0,
    heading: 22.0,
    kpi: 30.0,
    receipt: 13.0,
};

/// Row heights for data-dense screens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Density {
    pub compact: f32,
    pub comfortable: f32,
    /// Smallest control a finger can hit; touch surfaces keep this floor even
    /// at compact density (desktop apps simply don't use those rows).
    pub touch_min: f32,
}

pub const DENSITY: Density = Density {
    compact: 32.0,
    comfortable: 40.0,
    touch_min: 44.0,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wcag_luminance_uses_linear_channels() {
        assert!((Rgb::WHITE.relative_luminance() - 1.0).abs() < 1e-6);
        assert!(Rgb::BLACK.relative_luminance().abs() < 1e-6);
        assert!((Rgb::WHITE.contrast_ratio(Rgb::BLACK) - 21.0).abs() < 1e-4);
        assert!((Rgb::hex(0x77_77_77).contrast_ratio(Rgb::WHITE) - 4.48).abs() < 0.02);
    }

    #[test]
    fn hex_round_trips_and_rejects_typos() {
        let color = Rgb::hex(0x04_78_57);
        assert_eq!(Rgb::parse_hex("#047857"), Some(color));
        assert_eq!(Rgb::parse_hex("047857"), Some(color));
        assert_eq!(Rgb::parse_hex("#04785"), None);
        assert_eq!(Rgb::parse_hex("#04785g"), None);
    }

    #[test]
    fn best_ink_is_chosen_by_contrast() {
        assert_eq!(Rgb::WHITE.best_ink(), Rgb::BLACK);
        assert_eq!(Rgb::BLACK.best_ink(), Rgb::WHITE);
    }

    #[test]
    fn screenshot_orange_fails_white_text_but_the_deepened_fill_passes() {
        let screenshot = Rgb::hex(0xEA7B32);
        assert!(screenshot.contrast_ratio(Rgb::WHITE) < 3.0);
        assert!(Rgb::hex(0xC7_5109).contrast_ratio(Rgb::WHITE) >= 4.5);
    }
}
