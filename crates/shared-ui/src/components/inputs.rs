//! Text inputs (clinic `text_field`/`unit_input`, POS `field`/`prefixed_field`).
//!
//! Every field shares one contract: [`MAIN`] desktop height (40), a strong
//! border (≥3:1 — a hairline disappears on a card), and a scoped 2px focus
//! ring. Validation is inline, never a popup: [`inline_error`] under the
//! control, and the border itself takes the warning/focus ink in
//! [`unit_input`]. Heights are desktop, not POS-touch 44.

use super::{caption, field_label, focus_ring};
use crate::components::buttons::MAIN;
use crate::theme;
use crate::tokens::{RADII, SPACING, TYPE};
use egui::{Margin, RichText, Stroke, Ui};

fn scope_field<R>(ui: &mut Ui, edit: impl FnOnce(&mut Ui) -> R) -> R {
    let palette = theme::current(ui.ctx());
    ui.scope(|ui| {
        focus_ring(ui);
        ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1.0, palette.border_strong);
        edit(ui)
    })
    .inner
}

/// A single-line field at a fixed width (`text_field` in both products).
pub fn text_field(ui: &mut Ui, text: &mut String, hint: &str, width: f32) -> egui::Response {
    field(ui, text, hint, width, false)
}

/// The same field with characters replaced by dots (PINs, secrets — POS).
pub fn secret_field(ui: &mut Ui, text: &mut String, hint: &str, width: f32) -> egui::Response {
    field(ui, text, hint, width, true)
}

fn field(ui: &mut Ui, text: &mut String, hint: &str, width: f32, secret: bool) -> egui::Response {
    scope_field(ui, |ui| {
        let edit = egui::TextEdit::singleline(text)
            .hint_text(hint)
            .margin(Margin::symmetric(SPACING.md as i8, SPACING.sm as i8));
        let edit = if secret { edit.password(true) } else { edit };
        ui.add_sized([width, MAIN], edit)
    })
}

/// A multi-line field at an explicit height, full available width
/// (clinic consult notes; the notes editor body).
pub fn text_area(ui: &mut Ui, text: &mut String, hint: &str, height: f32) -> egui::Response {
    scope_field(ui, |ui| {
        ui.add_sized(
            [ui.available_width(), height],
            egui::TextEdit::multiline(text)
                .hint_text(hint)
                .margin(Margin::symmetric(10, 8)),
        )
    })
}

/// A labelled single-line field with a unit suffix and an optional inline
/// warning (clinic `unit_input`). The border carries the state — warning
/// ink when warned, derived accent ink at 1.5px when focused, strong
/// border otherwise — and the warning is its own line *below* the stack,
/// never in the field row (in-row it widens the parent past its rect).
pub fn unit_input(
    ui: &mut Ui,
    label: &str,
    value: &mut String,
    hint: &str,
    unit: &str,
    warning: Option<&str>,
    width: f32,
) -> egui::Response {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = SPACING.xs;
        field_label(ui, label);
        let (response, ink) = ui
            .horizontal(|ui| {
                let palette = theme::current(ui.ctx());
                let response = scope_field(ui, |ui| {
                    ui.add_sized(
                        [width, MAIN],
                        egui::TextEdit::singleline(value)
                            .hint_text(hint)
                            .margin(Margin::symmetric(SPACING.md as i8, SPACING.sm as i8)),
                    )
                });
                // Derived ink, not the raw accent fill: a light brand fill
                // (orange) is not AA as a 1.5px stroke's text-sibling cue.
                let ink = if warning.is_some() {
                    palette.warning
                } else if response.has_focus() {
                    palette.accent_ink()
                } else {
                    palette.border_strong
                };
                ui.painter().rect_stroke(
                    response.rect.expand(1.0),
                    egui::CornerRadius::same(RADII.sm as u8),
                    Stroke::new(if response.has_focus() { 1.5 } else { 1.0 }, ink),
                    egui::StrokeKind::Inside,
                );
                if !unit.is_empty() {
                    caption(ui, unit);
                }
                (response, ink)
            })
            .inner;
        if let Some(message) = warning {
            ui.add_space(SPACING.xs);
            ui.label(RichText::new(message).size(TYPE.small).color(ink));
        }
        response
    })
    .inner
}

/// A field with a fixed prefix painted inside its frame (POS
/// `prefixed_field`, e.g. a currency code before the amount). `TextEdit`
/// has no prefix API, so the left margin makes room and the code is
/// painted over the frame's own gutter.
pub fn prefixed_field(
    ui: &mut Ui,
    text: &mut String,
    prefix: &str,
    hint: &str,
    width: f32,
) -> egui::Response {
    let palette = theme::current(ui.ctx());
    let font = egui::FontId::proportional(TYPE.body);
    let prefix_width = ui
        .painter()
        .layout_no_wrap(prefix.to_owned(), font.clone(), palette.text.into())
        .size()
        .x;
    let left = (12.0 + prefix_width + 6.0).round().clamp(0.0, 120.0) as i8;
    scope_field(ui, |ui| {
        let response = ui.add_sized(
            [width, MAIN],
            egui::TextEdit::singleline(text)
                .hint_text(hint)
                .margin(Margin {
                    left,
                    right: SPACING.md as i8,
                    top: SPACING.sm as i8,
                    bottom: SPACING.sm as i8,
                }),
        );
        ui.painter().text(
            egui::pos2(response.rect.min.x + 12.0, response.rect.center().y),
            egui::Align2::LEFT_CENTER,
            prefix,
            font,
            palette.text_muted.into(),
        );
        response
    })
}

/// A validation message directly under the control it describes (POS
/// `inline_error`): drawn right after the field, where the eye already is
/// when a save is refused. `None` draws nothing.
pub fn inline_error(ui: &mut Ui, message: Option<&str>) {
    if let Some(message) = message {
        ui.add_space(SPACING.xs);
        ui.label(
            RichText::new(message)
                .size(TYPE.small)
                .color(theme::current(ui.ctx()).danger),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every input draws without panicking at a narrow width, warning shown,
    /// no focus — the layout path most likely to clip or overflow.
    #[test]
    fn inputs_draw_at_narrow_width_with_warning() {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx, &crate::palette::Palette::default(), false);
        let mut name = String::new();
        let mut secret = "1234".to_owned();
        let mut amount = "12x".to_owned();
        let mut notes = String::new();
        let mut prefixed = String::new();
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(280.0, 600.0),
                )),
                ..Default::default()
            },
            |ui| {
                ui.vertical(|ui| {
                    let _ = text_field(ui, &mut name, "Name", 200.0);
                    let _ = secret_field(ui, &mut secret, "PIN", 160.0);
                    let _ = unit_input(
                        ui,
                        "Amount",
                        &mut amount,
                        "0",
                        "UGX",
                        Some("Digits only"),
                        160.0,
                    );
                    let _ = prefixed_field(ui, &mut prefixed, "UGX", "0", 200.0);
                    let _ = text_area(ui, &mut notes, "Notes", 72.0);
                    inline_error(ui, Some("first_name is required"));
                    inline_error(ui, None);
                });
            },
        );
        output.drop_without_applying_deltas();
    }
}
