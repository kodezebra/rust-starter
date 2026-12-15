//! Theme selection and palette application.
//!
//! `Theme` is just the selector; each product maps it to its own palette
//! values. Unknown stored spellings fall back to Light so a hand-edited
//! settings file never stops the app opening.

use crate::palette::Palette;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    Light,
    Dark,
    /// A deliberate high-contrast palette — a third destination, not a flag
    /// on Dark, so two settings can never disagree.
    Contrast,
}

impl Theme {
    /// Settings-file spelling; must not change (stored on disk).
    pub fn name(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
            Theme::Contrast => "contrast",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Theme::Light => "Light",
            Theme::Dark => "Dark",
            Theme::Contrast => "Contrast",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value {
            "dark" => Theme::Dark,
            "contrast" => Theme::Contrast,
            _ => Theme::Light,
        }
    }

    /// Two-way switch walk: Contrast returns to Light, never traps.
    pub fn flipped(self) -> Self {
        match self {
            Theme::Light => Theme::Dark,
            Theme::Dark | Theme::Contrast => Theme::Light,
        }
    }
}

/// Apply a palette once at startup (and again on an appearance change — the
/// shell/app is the only place allowed to touch global visuals; screens
/// never do). Stores the palette in `ctx.data` so widgets read it via
/// [`current`] instead of threading it through every call.
#[cfg(feature = "widgets")]
pub fn install(ctx: &egui::Context, palette: &Palette, dark: bool) {
    install_fonts(ctx);
    install_style(ctx, palette, dark);
    install_image_loaders(ctx);
    ctx.data_mut(|data| data.insert_temp(palette_id(), *palette));
}

/// Install a product palette with one brand accent derived over it.
#[cfg(feature = "widgets")]
pub fn install_accent(
    ctx: &egui::Context,
    palette: &Palette,
    accent: crate::tokens::Rgb,
    dark: bool,
) {
    install(ctx, &palette.with_accent(accent, dark), dark);
}

#[cfg(feature = "widgets")]
pub fn current(ctx: &egui::Context) -> Palette {
    ctx.data(|data| data.get_temp::<Palette>(palette_id()))
        .unwrap_or_default()
}

#[cfg(feature = "widgets")]
fn palette_id() -> egui::Id {
    egui::Id::new("shared_ui_palette")
}

/// Medium-weight UI face (Inter Medium): labels/secondary text.
#[cfg(feature = "widgets")]
pub fn medium() -> egui::FontFamily {
    egui::FontFamily::Name("medium".into())
}

/// Semibold UI face (Inter SemiBold): emphasis without size.
#[cfg(feature = "widgets")]
pub fn semibold() -> egui::FontFamily {
    egui::FontFamily::Name("semibold".into())
}

/// Monospaced numeric face (JetBrains Mono): money columns line up.
#[cfg(feature = "widgets")]
pub fn numeric() -> egui::FontFamily {
    egui::FontFamily::Name("numeric".into())
}

#[cfg(feature = "widgets")]
fn install_fonts(ctx: &egui::Context) {
    use std::sync::Arc;

    let mut fonts = egui::FontDefinitions::default();
    // Static TTFs, not the variable font: ab_glyph cannot apply variable
    // axes, so Medium/SemiBold must be real static instances.
    for (name, bytes) in [
        (
            "inter",
            include_bytes!("../fonts/Inter-Regular.ttf") as &[u8],
        ),
        ("inter-medium", include_bytes!("../fonts/Inter-Medium.ttf")),
        (
            "inter-semibold",
            include_bytes!("../fonts/Inter-SemiBold.ttf"),
        ),
        (
            "jetbrains-mono",
            include_bytes!("../fonts/JetBrainsMono-Regular.ttf"),
        ),
    ] {
        fonts.font_data.insert(
            name.to_owned(),
            Arc::new(egui::FontData::from_static(bytes)),
        );
    }
    // Bundled egui fonts stay behind as fallbacks for glyphs Inter lacks.
    if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
        family.insert(0, "inter".to_owned());
    }
    if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
        family.insert(0, "jetbrains-mono".to_owned());
    }
    let proportional = fonts
        .families
        .get(&egui::FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let monospace = fonts
        .families
        .get(&egui::FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();
    let mut medium = vec!["inter-medium".to_owned()];
    medium.extend(proportional.iter().cloned());
    fonts
        .families
        .insert(egui::FontFamily::Name("medium".into()), medium);
    let mut semibold = vec!["inter-semibold".to_owned()];
    semibold.extend(proportional);
    fonts
        .families
        .insert(egui::FontFamily::Name("semibold".into()), semibold);
    let mut numeric = vec!["jetbrains-mono".to_owned()];
    numeric.extend(monospace);
    fonts
        .families
        .insert(egui::FontFamily::Name("numeric".into()), numeric);
    ctx.set_fonts(fonts);
}

#[cfg(feature = "widgets")]
fn install_style(ctx: &egui::Context, palette: &Palette, dark: bool) {
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.dark_mode = dark;
    visuals.panel_fill = palette.bg.into();
    visuals.window_fill = palette.surface.into();
    visuals.faint_bg_color = palette.surface_alt.into();
    visuals.extreme_bg_color = palette.surface.into();
    visuals.text_edit_bg_color = Some(palette.surface.into());
    visuals.code_bg_color = palette.surface_alt.into();
    visuals.override_text_color = Some(palette.text.into());
    visuals.weak_text_color = Some(palette.text_muted.into());
    visuals.hyperlink_color = palette.accent_ink().into();
    visuals.warn_fg_color = palette.warning.into();
    visuals.error_fg_color = palette.danger.into();

    // Selected text/rows share a pale wash + derived ink: "active" reads
    // without becoming a solid brand block (and stays AA).
    let accent_ink = palette.accent_ink();
    visuals.selection.bg_fill = palette.accent_soft.into();
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, accent_ink);

    visuals.window_corner_radius = egui::CornerRadius::same(crate::tokens::RADII.lg as u8);
    visuals.menu_corner_radius = egui::CornerRadius::same(crate::tokens::RADII.md as u8);
    visuals.window_stroke = egui::Stroke::new(1.0_f32, palette.border);

    let corner = egui::CornerRadius::same(crate::tokens::RADII.sm as u8);
    let hairline = egui::Stroke::new(1.0_f32, palette.border);
    let text = egui::Stroke::new(1.0_f32, palette.text);
    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_fill = palette.surface.into();
    widgets.noninteractive.weak_bg_fill = palette.surface.into();
    widgets.noninteractive.bg_stroke = hairline;
    widgets.noninteractive.fg_stroke = text;
    widgets.noninteractive.corner_radius = corner;

    widgets.inactive.bg_fill = palette.surface_alt.into();
    widgets.inactive.weak_bg_fill = palette.surface.into();
    widgets.inactive.bg_stroke = hairline;
    widgets.inactive.fg_stroke = text;
    widgets.inactive.corner_radius = corner;

    widgets.hovered.bg_fill = palette.surface_alt.into();
    widgets.hovered.weak_bg_fill = palette.accent_soft.into();
    widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, accent_ink);
    widgets.hovered.fg_stroke = text;
    widgets.hovered.corner_radius = corner;

    widgets.active.bg_fill = palette.accent_soft.into();
    widgets.active.weak_bg_fill = palette.accent_soft.into();
    widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, accent_ink);
    widgets.active.fg_stroke = text;
    widgets.active.corner_radius = corner;
    widgets.open = widgets.active;

    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (
                egui::TextStyle::Small,
                egui::FontId::proportional(crate::tokens::TYPE.small),
            ),
            (
                egui::TextStyle::Body,
                egui::FontId::proportional(crate::tokens::TYPE.body),
            ),
            (
                egui::TextStyle::Button,
                egui::FontId::proportional(crate::tokens::TYPE.button),
            ),
            (
                egui::TextStyle::Heading,
                egui::FontId::proportional(crate::tokens::TYPE.heading),
            ),
            (
                egui::TextStyle::Monospace,
                egui::FontId::new(crate::tokens::TYPE.receipt, egui::FontFamily::Monospace),
            ),
        ]
        .into();
        style.spacing.item_spacing = egui::vec2(crate::tokens::SPACING.sm, 6.0);
        style.spacing.button_padding = egui::vec2(12.0, 8.0);
        style.spacing.interact_size = egui::vec2(44.0, 36.0);
    });

    // Both egui themes get the product palette, so an OS light/dark change
    // cannot repaint the app in a foreign scheme.
    ctx.set_visuals_of(egui::Theme::Light, visuals.clone());
    ctx.set_visuals_of(egui::Theme::Dark, visuals);
    ctx.set_theme(if dark {
        egui::ThemePreference::Dark
    } else {
        egui::ThemePreference::Light
    });
}

#[cfg(feature = "icons")]
fn install_image_loaders(ctx: &egui::Context) {
    // install() runs again on a theme switch; loaders must not stack.
    let marker = egui::Id::new("shared_ui_image_loaders");
    let already = ctx.data(|data| data.get_temp::<bool>(marker).unwrap_or(false));
    if already {
        return;
    }
    egui_extras::install_image_loaders(ctx);
    ctx.data_mut(|data| data.insert_temp(marker, true));
}

#[cfg(all(feature = "widgets", not(feature = "icons")))]
fn install_image_loaders(_ctx: &egui::Context) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_parse_falls_back_to_light() {
        assert_eq!(Theme::parse("dark"), Theme::Dark);
        assert_eq!(Theme::parse("contrast"), Theme::Contrast);
        assert_eq!(Theme::parse("garbage"), Theme::Light);
        assert_eq!(Theme::Contrast.flipped(), Theme::Light);
        assert_eq!(Theme::Light.name(), "light");
    }
}
