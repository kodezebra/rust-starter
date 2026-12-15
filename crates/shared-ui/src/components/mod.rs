//! Reusable widget primitives: building blocks, not a framework.
//!
//! Rules everywhere: colours come from [`crate::theme::current`], sizes from
//! [`TYPE`]/[`SPACING`]/[`RADII`], and components carry no business logic —
//! they return normal egui responses and the caller owns the domain rule.

pub mod buttons;
pub mod inputs;
#[cfg(feature = "icons")]
pub use buttons::{choice_card, icon_button};
pub use buttons::{
    danger_action, danger_button, danger_compact, destructive_action, destructive_button,
    destructive_compact, end, footer, primary_action, primary_button, primary_compact,
    primary_sized, quiet_action, quiet_button, quiet_compact, secondary_action, secondary_button,
    secondary_compact, secondary_sized,
};
pub use inputs::{inline_error, prefixed_field, secret_field, text_area, text_field, unit_input};

use crate::theme;
use crate::tokens::{Rgb, RADII, SPACING, TYPE};
use egui::{Color32, CornerRadius, FontId, RichText, Stroke, Ui};

/// Medium-weight text in the UI face.
pub fn medium(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).family(theme::medium())
}

/// Semibold text in the UI face.
pub fn semibold(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).family(theme::semibold())
}

/// Monospaced numeric text (money, quantities): digits line up in a column.
pub fn numeric(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).family(theme::numeric())
}

/// A section heading with the spacing that should follow it.
pub fn section_title(ui: &mut Ui, text: &str) {
    ui.add_space(SPACING.md);
    ui.label(
        semibold(text)
            .size(TYPE.heading)
            .color(theme::current(ui.ctx()).text),
    );
    ui.add_space(SPACING.xs);
}

/// A raised surface. Contents lay out top-to-bottom even in a row; rows
/// inside a card ask for `ui.horizontal` explicitly.
pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let palette = theme::current(ui.ctx());
    egui::Frame::NONE
        .fill(palette.surface.into())
        .stroke(Stroke::new(1.0, palette.border))
        .corner_radius(CornerRadius::same(RADII.md as u8))
        .inner_margin(egui::Margin::same(SPACING.lg as i8))
        .show(ui, |ui| ui.vertical(add).inner)
        .inner
}

/// Caption above a control: muted, small, medium-weight.
pub fn field_label(ui: &mut Ui, text: &str) {
    ui.label(
        medium(text)
            .size(TYPE.small)
            .color(theme::current(ui.ctx()).text_muted),
    );
}

/// Small muted line: secondary information under a title or table.
pub fn caption(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .size(TYPE.small)
            .color(theme::current(ui.ctx()).text_muted),
    );
}

/// A table column heading.
pub fn table_header(ui: &mut Ui, text: &str) {
    ui.label(
        medium(text)
            .size(TYPE.small)
            .color(theme::current(ui.ctx()).text_muted),
    );
}

/// A dashboard figure: caption, KPI number, optional delta line.
pub fn stat_card(ui: &mut Ui, label: &str, value: &str, delta: Option<&str>) {
    card(ui, |ui| {
        ui.set_min_width(150.0);
        field_label(ui, label);
        ui.add_space(SPACING.xs);
        ui.label(semibold(value).size(TYPE.kpi));
        if let Some(delta) = delta {
            ui.add_space(SPACING.xxs);
            let color = if delta.starts_with('+') {
                theme::current(ui.ctx()).success
            } else {
                theme::current(ui.ctx()).text_muted
            };
            ui.label(RichText::new(delta).size(TYPE.small).color(color));
        }
    });
}

/// A rule between groups inside a card.
pub fn divider(ui: &mut Ui) {
    let palette = theme::current(ui.ctx());
    ui.add_space(SPACING.sm);
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::Vec2::new(width, 1.0), egui::Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(1.0, palette.border),
    );
    ui.add_space(SPACING.sm);
}

/// 2px accent focus ring for the current scope. Scoped because egui shares
/// `selection.stroke` with text selection globally.
pub fn focus_ring(ui: &mut Ui) {
    let ink = theme::current(ui.ctx()).accent_ink();
    ui.visuals_mut().selection.stroke = Stroke::new(2.0, Color32::from(ink));
}

/// Full-width search field at desktop height, strong border + focus ring.
pub fn search_field(ui: &mut Ui, text: &mut String, hint: &str) -> egui::Response {
    let palette = theme::current(ui.ctx());
    let width = ui.available_width();
    ui.scope(|ui| {
        ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1.0, palette.border_strong);
        focus_ring(ui);
        ui.add_sized(
            [width, 40.0],
            egui::TextEdit::singleline(text)
                .hint_text(hint)
                .margin(egui::Margin::symmetric(12, 12)),
        )
    })
    .inner
}

/// Search at an explicit width for a bar that also holds actions: magnifier
/// inside the left gutter, clear button inside the right (keeps focus).
#[cfg(feature = "icons")]
pub fn search_field_sized(
    ui: &mut Ui,
    text: &mut String,
    hint: &str,
    width: f32,
    height: f32,
) -> egui::Response {
    let palette = theme::current(ui.ctx());
    let clearable = !text.is_empty();
    let glyph = 16.0;
    let gutter = 30_i8;
    let right = if clearable { gutter } else { SPACING.md as i8 };
    let vertical = ((height - 20.0) * 0.5).clamp(2.0, 12.0) as i8;
    let response = ui
        .scope(|ui| {
            ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1.0, palette.border_strong);
            focus_ring(ui);
            ui.add_sized(
                [width, height],
                egui::TextEdit::singleline(text)
                    .hint_text(hint)
                    .margin(egui::Margin {
                        left: gutter,
                        right,
                        top: vertical,
                        bottom: vertical,
                    }),
            )
        })
        .inner;
    let rect = response.rect;
    crate::icons::Icon::SEARCH
        .image(glyph, palette.text_muted.into())
        .paint_at(
            ui,
            egui::Rect::from_center_size(
                egui::pos2(rect.left() + 10.0 + glyph / 2.0, rect.center().y),
                egui::Vec2::splat(glyph),
            ),
        );
    if clearable {
        let target = egui::Rect::from_center_size(
            egui::pos2(rect.right() - 10.0 - glyph / 2.0, rect.center().y),
            egui::Vec2::splat(glyph + 8.0),
        );
        let clear = ui
            .interact(target, response.id.with("clear"), egui::Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text("Clear search");
        let color = if clear.hovered() {
            palette.text
        } else {
            palette.text_muted
        };
        crate::icons::Icon::CLOSE
            .image(14.0, color.into())
            .paint_at(ui, target);
        if clear.clicked() {
            text.clear();
            response.request_focus();
        }
    }
    response
}

/// The one pill. State is carried by its word first; colour reinforces it.
pub fn badge(ui: &mut Ui, text: &str, color: Rgb) {
    let palette = theme::current(ui.ctx());
    let foreground = Color32::from(color);
    let background = mix(palette.surface.into(), foreground, 0.14);
    const PAD_X: i8 = 8;
    const PAD_Y: i8 = 3;
    let row = ui.ctx().fonts_mut(|fonts| {
        fonts.row_height(&FontId::new(TYPE.small, egui::FontFamily::Proportional))
    });
    let height = row + f32::from(PAD_Y) * 2.0 + 1.0;
    // Measured floor: in a wrapping row a squeezed badge otherwise stacks
    // its label one glyph per line instead of dropping whole (clinic lesson).
    let text_w = ui
        .painter()
        .layout_no_wrap(
            text.to_owned(),
            FontId::new(TYPE.small, egui::FontFamily::Proportional),
            foreground,
        )
        .size()
        .x;
    ui.scope(|ui| {
        ui.set_height(height);
        ui.set_min_width(text_w + f32::from(PAD_X) * 2.0);
        egui::Frame::NONE
            .fill(background)
            .corner_radius(CornerRadius::same(u8::MAX))
            .inner_margin(egui::Margin::symmetric(PAD_X, PAD_Y))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                ui.label(RichText::new(text).size(TYPE.small).color(foreground));
            });
    });
}

/// Empty-state block at the top of a section: what is missing, what to do.
pub fn empty_state(ui: &mut Ui, title: &str, hint: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space(SPACING.xl * 2.0);
        ui.label(semibold(title).size(TYPE.heading));
        ui.add_space(SPACING.xs);
        ui.label(RichText::new(hint).weak());
    });
}

/// The same message centred in the space given (the pane *is* the emptiness).
pub fn empty_state_fill(ui: &mut Ui, title: &str, hint: &str) {
    let rect = ui.available_rect_before_wrap();
    let title_h = ui
        .ctx()
        .fonts_mut(|f| f.row_height(&FontId::new(TYPE.heading, theme::semibold())));
    let hint_h = ui.text_style_height(&egui::TextStyle::Body);
    let block = title_h + ui.spacing().item_spacing.y + SPACING.xs + hint_h;
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Center)),
    );
    child.add_space(((rect.height() - block) * 0.5).max(0.0));
    child.label(semibold(title).size(TYPE.heading));
    child.add_space(SPACING.xs);
    child.label(RichText::new(hint).weak());
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgb(lerp(a.r(), b.r()), lerp(a.g(), b.g()), lerp(a.b(), b.b()))
}
