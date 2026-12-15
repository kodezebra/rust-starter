//! Action vocabulary (POS `actions.rs` tiers, Clinic desktop density).
//!
//! A button is a claim about what happens next, so there are only a few:
//!
//! - [`primary_button`] completes the screen's purpose. One per view, the
//!   only filled accent; rightmost in a footer ([`footer`]).
//! - [`secondary_button`] is a command or alternate (Save/Cancel/Back):
//!   neutral surface, strong border. Never heavier than the primary.
//! - [`quiet_button`] is a tertiary route (Back/Copy/Refresh): surface +
//!   hairline, muted regular text — present as a button, competing with
//!   nothing.
//! - [`danger_button`] is a consequential named verb (Waive/Delete-first-
//!   press): danger outline + ink on surface. Consequential without
//!   becoming a second filled primary.
//! - [`destructive_button`] is hard-to-undo work only: solid danger fill,
//!   in a confirmation, never the primary.
//!
//! Heights are desktop (mouse-first), not POS-touch: [`MAIN`] 40 for screen
//! actions, [`COMPACT`] 36 inside rows/toolbars/cards. Every button carries
//! a measured minimum width so a wrapped row moves the whole button to the
//! next line instead of squeezing its label, plus a scoped focus ring.

use crate::components::focus_ring;
use crate::theme;
use crate::tokens::{RADII, SPACING, TYPE};
use egui::{Color32, CornerRadius, RichText, Stroke, Ui};

/// Height of an action that carries a screen/dialog footer (desktop).
pub const MAIN: f32 = 40.0;
/// Height of an action inside a row, field row, or card.
pub const COMPACT: f32 = 36.0;

/// Label width at button size + padding + slack: the floor that keeps a
/// wrapped row from stacking glyphs vertically (clinic `measured_min_width`).
fn measured_min_width(ui: &Ui, label: &str) -> f32 {
    let text_width = ui
        .painter()
        .layout_no_wrap(
            label.to_owned(),
            egui::FontId::new(TYPE.button, theme::semibold()),
            Color32::WHITE,
        )
        .size()
        .x;
    text_width + ui.spacing().button_padding.x * 2.0 + 8.0
}

/// The shared button core: scoped focus ring, measured width unless the
/// caller fixed one, one radius, one height convention.
fn styled(
    ui: &mut Ui,
    label: &str,
    size: egui::Vec2,
    fill: Color32,
    stroke: Stroke,
    ink: Color32,
    bold: bool,
) -> egui::Response {
    let width = if size.x > 0.0 {
        size.x
    } else {
        measured_min_width(ui, label)
    };
    let mut text = RichText::new(label).size(TYPE.button).color(ink);
    if bold {
        text = text.family(theme::semibold());
    }
    ui.scope(|ui| {
        focus_ring(ui);
        ui.add(
            egui::Button::new(text)
                .fill(fill)
                .stroke(stroke)
                .corner_radius(CornerRadius::same(RADII.sm as u8))
                .min_size(egui::vec2(width, size.y)),
        )
    })
    .inner
}

// --- Primary ---------------------------------------------------------------

/// The one emphasised action per view.
pub fn primary_button(ui: &mut Ui, label: &str) -> egui::Response {
    primary_action(ui, label, MAIN)
}

/// The primary action at an explicit height (dialog footers, toolbars).
pub fn primary_action(ui: &mut Ui, label: &str, height: f32) -> egui::Response {
    primary_sized(ui, label, egui::vec2(0.0, height))
}

/// The primary action row-height.
pub fn primary_compact(ui: &mut Ui, label: &str) -> egui::Response {
    primary_action(ui, label, COMPACT)
}

/// The primary action at an explicit size (e.g. full-width sidebar CTA).
pub fn primary_sized(ui: &mut Ui, label: &str, size: egui::Vec2) -> egui::Response {
    let palette = theme::current(ui.ctx());
    if size.x > 0.0 {
        // Fixed-width callers (sidebar CTA) keep their width verbatim.
        return ui
            .scope(|ui| {
                focus_ring(ui);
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
            })
            .inner;
    }
    styled(
        ui,
        label,
        size,
        palette.accent.into(),
        Stroke::NONE,
        palette.accent_text.into(),
        true,
    )
}

// --- Secondary -------------------------------------------------------------

/// Neutral command/alternate: surface fill, strong border, semibold ink.
pub fn secondary_button(ui: &mut Ui, label: &str) -> egui::Response {
    secondary_action(ui, label, MAIN)
}

pub fn secondary_action(ui: &mut Ui, label: &str, height: f32) -> egui::Response {
    let palette = theme::current(ui.ctx());
    styled(
        ui,
        label,
        egui::vec2(0.0, height),
        palette.surface.into(),
        Stroke::new(1.0, palette.border_strong),
        palette.text.into(),
        true,
    )
}

pub fn secondary_compact(ui: &mut Ui, label: &str) -> egui::Response {
    secondary_action(ui, label, COMPACT)
}

/// Secondary at a fixed width (header actions, full-width rows).
pub fn secondary_sized(ui: &mut Ui, label: &str, width: f32) -> egui::Response {
    let palette = theme::current(ui.ctx());
    styled(
        ui,
        label,
        egui::vec2(width, MAIN),
        palette.surface.into(),
        Stroke::new(1.0, palette.border_strong),
        palette.text.into(),
        true,
    )
}

// --- Quiet -----------------------------------------------------------------

/// Tertiary route: surface + hairline, muted regular text. Still a button,
/// never a competitor (POS `quiet`).
pub fn quiet_button(ui: &mut Ui, label: &str) -> egui::Response {
    quiet_action(ui, label, MAIN)
}

pub fn quiet_action(ui: &mut Ui, label: &str, height: f32) -> egui::Response {
    let palette = theme::current(ui.ctx());
    styled(
        ui,
        label,
        egui::vec2(0.0, height),
        palette.surface.into(),
        Stroke::new(1.0, palette.border),
        palette.text_muted.into(),
        false,
    )
}

pub fn quiet_compact(ui: &mut Ui, label: &str) -> egui::Response {
    quiet_action(ui, label, COMPACT)
}

// --- Danger (outline) / Destructive (filled) -------------------------------

/// Consequential named verb: danger outline + ink on surface (clinic
/// `danger_button`). Reads as serious without rivalling the primary.
pub fn danger_button(ui: &mut Ui, label: &str) -> egui::Response {
    danger_action(ui, label, MAIN)
}

pub fn danger_action(ui: &mut Ui, label: &str, height: f32) -> egui::Response {
    let palette = theme::current(ui.ctx());
    styled(
        ui,
        label,
        egui::vec2(0.0, height),
        palette.surface.into(),
        Stroke::new(1.0, palette.danger),
        palette.danger.into(),
        true,
    )
}

pub fn danger_compact(ui: &mut Ui, label: &str) -> egui::Response {
    danger_action(ui, label, COMPACT)
}

/// Hard-to-undo work only: solid danger fill, inside a confirmation.
pub fn destructive_button(ui: &mut Ui, label: &str) -> egui::Response {
    destructive_action(ui, label, MAIN)
}

pub fn destructive_compact(ui: &mut Ui, label: &str) -> egui::Response {
    destructive_action(ui, label, COMPACT)
}

pub fn destructive_action(ui: &mut Ui, label: &str, height: f32) -> egui::Response {
    let palette = theme::current(ui.ctx());
    styled(
        ui,
        label,
        egui::vec2(0.0, height),
        palette.danger.into(),
        Stroke::NONE,
        palette.danger.best_ink().into(),
        true,
    )
}

// --- Footer ----------------------------------------------------------------

/// A dialog/card footer: right-aligned, one action-height tall.
/// Add the primary first — the row runs right-to-left, so the first button
/// added is the rightmost on screen (POS `footer`).
pub fn footer(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.add_space(SPACING.md);
    end(ui, add);
}

/// The same right alignment without the leading space (settings cards).
pub fn end(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    // Allocate exactly one action height: a footer that claims the rest of
    // the dialog would push the content being decided on out of view.
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), MAIN),
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = SPACING.sm;
            add(ui);
        },
    );
}

// --- Icon button -----------------------------------------------------------

/// A square icon button for chrome/cell actions.
#[cfg(feature = "icons")]
pub fn icon_button(ui: &mut Ui, icon: crate::icons::Icon, size: f32) -> egui::Response {
    let palette = theme::current(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(size), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered();
        let fill = if hovered {
            Color32::from(palette.surface_alt)
        } else {
            Color32::TRANSPARENT
        };
        let stroke = if hovered {
            Stroke::new(1.0, palette.border_strong)
        } else {
            Stroke::NONE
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

/// A selectable card with a glyph and a label (appearance switch):
/// selected = accent wash + 2px ink border, the same "chosen" pair a
/// navigation row uses, so chosen means one thing app-wide.
#[cfg(feature = "icons")]
pub fn choice_card(
    ui: &mut Ui,
    icon: crate::icons::Icon,
    label: &str,
    selected: bool,
    width: f32,
) -> egui::Response {
    let palette = theme::current(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 76.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let fill: Color32 = if selected {
            palette.accent_soft.into()
        } else if response.hovered() {
            palette.surface_alt.into()
        } else {
            palette.surface.into()
        };
        let border = if selected {
            Stroke::new(2.0, palette.accent_ink())
        } else if response.hovered() {
            Stroke::new(1.0, palette.border_strong)
        } else {
            Stroke::new(1.0, palette.border)
        };
        let painter = ui.painter();
        painter.rect(
            rect,
            CornerRadius::same(RADII.md as u8),
            fill,
            border,
            egui::StrokeKind::Inside,
        );
        let color: Color32 = if selected {
            palette.accent_ink().into()
        } else {
            palette.text.into()
        };
        let glyph = 22.0;
        icon.image(glyph, color).paint_at(
            ui,
            egui::Rect::from_center_size(
                egui::pos2(rect.center().x, rect.min.y + 26.0),
                egui::Vec2::splat(glyph),
            ),
        );
        let galley = painter.layout_no_wrap(
            label.to_owned(),
            egui::FontId::new(TYPE.small, theme::semibold()),
            color,
        );
        painter.galley(
            egui::pos2(
                rect.center().x - galley.size().x * 0.5,
                rect.max.y - 12.0 - galley.size().y,
            ),
            galley,
            color,
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_footer_takes_one_action_height_not_the_rest_of_the_dialog() {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx, &crate::palette::Palette::default(), false);
        let mut consumed = 0.0;
        let mut row_spacing = 0.0;
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(420.0, 600.0),
                )),
                ..Default::default()
            },
            |ui| {
                let before = ui.cursor().top();
                row_spacing = ui.spacing().item_spacing.y;
                footer(ui, |ui| {
                    let _ = primary_button(ui, "Done");
                });
                consumed = ui.cursor().top() - before;
            },
        );
        output.drop_without_applying_deltas();
        assert!(
            consumed <= SPACING.md + MAIN + row_spacing + 1.0,
            "a footer consumed {consumed} px of a 600 px dialog"
        );
    }
}
