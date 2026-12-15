//! Action buttons. One primary per view — the only filled action; secondary
//! actions are neutral. Destructive is never the primary. Heights: a screen
//! action is `40` nominal (desktop, rendered through the zoom ladder);
//! compact rows use [`primary_action`] with an explicit height.

use crate::theme;
use crate::tokens::{RADII, TYPE};
use egui::{CornerRadius, RichText, Stroke, Ui};

/// The one emphasised action per view. Height 40 (see module doc).
pub fn primary_button(ui: &mut Ui, label: &str) -> egui::Response {
    primary_action(ui, label, 40.0)
}

/// The primary action at an explicit height (dialog footers, toolbars).
pub fn primary_action(ui: &mut Ui, label: &str, height: f32) -> egui::Response {
    primary_sized(ui, label, egui::vec2(0.0, height))
}

/// The primary action at an explicit size (e.g. a full-width sidebar CTA).
pub fn primary_sized(ui: &mut Ui, label: &str, size: egui::Vec2) -> egui::Response {
    let palette = theme::current(ui.ctx());
    ui.add(
        egui::Button::new(
            RichText::new(label)
                .size(TYPE.button)
                .family(theme::semibold())
                .color(palette.accent_text),
        )
        .fill(palette.accent)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(RADII.sm as u8))
        .min_size(size),
    )
}

/// A neutral command/alternate action: never more weight than the primary.
pub fn secondary_button(ui: &mut Ui, label: &str) -> egui::Response {
    secondary_action(ui, label, 40.0)
}

pub fn secondary_action(ui: &mut Ui, label: &str, height: f32) -> egui::Response {
    let palette = theme::current(ui.ctx());
    ui.add(
        egui::Button::new(
            RichText::new(label)
                .size(TYPE.button)
                .family(theme::medium())
                .color(palette.text),
        )
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, palette.border))
        .corner_radius(CornerRadius::same(RADII.sm as u8))
        .min_size(egui::vec2(0.0, height)),
    )
}

/// The only red control, reserved for hard-to-undo work.
pub fn destructive_button(ui: &mut Ui, label: &str) -> egui::Response {
    let palette = theme::current(ui.ctx());
    ui.add(
        egui::Button::new(
            RichText::new(label)
                .size(TYPE.button)
                .family(theme::semibold())
                .color(palette.danger.best_ink()),
        )
        .fill(palette.danger)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(RADII.sm as u8))
        .min_size(egui::vec2(0.0, 40.0)),
    )
}

/// A square icon button for chrome/cell actions.
#[cfg(feature = "icons")]
pub fn icon_button(ui: &mut Ui, icon: crate::icons::Icon, size: f32) -> egui::Response {
    let palette = theme::current(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(size), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered();
        let fill = if hovered {
            egui::Color32::from(palette.surface_alt)
        } else {
            egui::Color32::TRANSPARENT
        };
        let stroke = if hovered {
            egui::Stroke::new(1.0, palette.border_strong)
        } else {
            egui::Stroke::NONE
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(RADII.sm as u8),
            fill,
            stroke,
            egui::StrokeKind::Inside,
        );
        let color = if hovered {
            palette.accent_ink().into()
        } else {
            ui.visuals().text_color()
        };
        let glyph = size * 0.55;
        icon.image(glyph, color).paint_at(
            ui,
            egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(glyph)),
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
