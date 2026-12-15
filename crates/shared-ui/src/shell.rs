//! Named shell regions for products that arrange their own frame.
//!
//! Draw pinned edges first, workspace last — every region claims space from
//! the same root `Ui` (egui 0.36 hands the app a `Ui`, not a `Context`):
//!
//! ```ignore
//! regions::status(ui, |ui| { /* left cluster, then regions::status_end */ });
//! if let Some(next) = regions::rail(ui, &RAIL, selected) { select(next); }
//! regions::sidebar(ui, Sidebar::default(), &mut open, |ui| { ... });
//! regions::workspace(ui, |ui| { ... });
//! ```
//!
//! This module owns no entry point: no `run_native`, no renderer choice.
//! The app decides those (lego: `app-egui/src/main.rs`).

#[cfg(feature = "icons")]
use crate::icons::Icon;
use crate::theme;
use crate::tokens::{RADII, SPACING, TYPE};

/// Fixed geometry, in points, so products align content to chrome exactly.
pub mod size {
    pub const RAIL: f32 = 64.0;
    pub const RAIL_ROW: f32 = 52.0;
    pub const RAIL_ICON: f32 = 24.0;
    pub const STATUS: f32 = 36.0;
    pub const STATUS_ICON: f32 = 18.0;
    pub const SIDEBAR: f32 = 228.0;
    pub const SIDEBAR_MIN: f32 = 180.0;
    pub const SIDEBAR_MAX: f32 = 320.0;
    pub const NAV_ROW: f32 = 36.0;
    /// Let expanded sidebar navigation match the reference screenshot.
    pub const NAV_ICON: f32 = 18.0;
}

// ---------------------------------------------------------------------------
// Activity rail (icon-only, fixed width)
// ---------------------------------------------------------------------------

#[cfg(feature = "icons")]
pub struct RailItem {
    pub icon: Icon,
    pub label: &'static str,
    pub hotkey: &'static str,
}

#[cfg(feature = "icons")]
pub fn rail(ui: &mut egui::Ui, items: &[RailItem], selected: usize) -> Option<usize> {
    let mut clicked = None;
    egui::Panel::left("shared_rail")
        .exact_size(size::RAIL)
        .resizable(false)
        .show_separator_line(false)
        .show(ui, |ui| {
            ui.add_space(4.0);
            for (index, item) in items.iter().enumerate() {
                if rail_entry(ui, item, index == selected) {
                    clicked = Some(index);
                }
            }
        });
    clicked
}

#[cfg(feature = "icons")]
fn rail_entry(ui: &mut egui::Ui, item: &RailItem, selected: bool) -> bool {
    let palette = theme::current(ui.ctx());
    let accent_ink: egui::Color32 = palette.accent_ink().into();
    let (full, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), size::RAIL_ROW),
        egui::Sense::click(),
    );
    let rect = full.shrink2(egui::vec2(8.0, 2.0));
    if ui.is_rect_visible(full) {
        let fill = if selected {
            palette.accent_soft.into()
        } else if response.hovered() {
            ui.visuals().widgets.hovered.bg_fill
        } else {
            egui::Color32::TRANSPARENT
        };
        let painter = ui.painter();
        painter.rect_filled(rect, egui::CornerRadius::same(RADII.md as u8), fill);
        if selected {
            let edge = egui::Rect::from_min_size(rect.left_top(), egui::vec2(3.0, rect.height()));
            painter.rect_filled(edge, egui::CornerRadius::same(2), accent_ink);
        }
        let color = if selected {
            accent_ink
        } else {
            ui.visuals().text_color()
        };
        item.icon.image(size::RAIL_ICON, color).paint_at(
            ui,
            egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(size::RAIL_ICON)),
        );
    }
    let tip = if item.hotkey.is_empty() {
        item.label.to_owned()
    } else {
        format!("{}  ({})", item.label, item.hotkey)
    };
    response.on_hover_text(tip).clicked()
}

// ---------------------------------------------------------------------------
// Contextual sidebar
// ---------------------------------------------------------------------------

pub struct Sidebar {
    width: f32,
    resizable: bool,
}

impl Sidebar {
    pub fn new(width: f32) -> Self {
        Self {
            width,
            resizable: true,
        }
    }
    /// Fixed width, no drag handle (a resize miss on a nav row is a mistake
    /// the user pays for).
    pub fn fixed(mut self) -> Self {
        self.resizable = false;
        self
    }
}

impl Default for Sidebar {
    fn default() -> Self {
        Self::new(size::SIDEBAR)
    }
}

/// Draw the sidebar, sliding with `open` (`show_collapsible` flips it when
/// dragged shut; the caller persists the flag).
pub fn sidebar(ui: &mut egui::Ui, spec: Sidebar, open: &mut bool, add: impl FnOnce(&mut egui::Ui)) {
    egui::Panel::left("shared_sidebar")
        .default_size(spec.width)
        .size_range(size::SIDEBAR_MIN..=size::SIDEBAR_MAX)
        .resizable(spec.resizable)
        .frame(
            // Fill is explicit: a transparent frame over the panel paints
            // black on some backends. Products that want padding add their
            // own margin inside the closure.
            egui::Frame::new()
                .fill(crate::theme::current(ui.ctx()).bg.into())
                .inner_margin(egui::Margin::symmetric(SPACING.lg as i8, SPACING.md as i8)),
        )
        .show_collapsible(ui, open, add);
}

// ---------------------------------------------------------------------------
// Status bar
// ---------------------------------------------------------------------------

pub fn status(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::Panel::bottom("shared_status")
        .exact_size(size::STATUS)
        .resizable(false)
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = SPACING.lg;
                add(ui);
            });
        });
}

#[cfg(feature = "icons")]
pub fn status_item(ui: &mut egui::Ui, icon: Icon, text: &str, color: egui::Color32) {
    // In right-to-left layout paint order must be reversed (label first).
    let rtl = ui.layout().main_dir() == egui::Direction::RightToLeft;
    ui.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing.x = SPACING.sm;
        if rtl {
            ui.label(egui::RichText::new(text).size(TYPE.status).color(color));
        }
        let (rect, _) =
            ui.allocate_exact_size(egui::Vec2::splat(size::STATUS_ICON), egui::Sense::hover());
        icon.image(size::STATUS_ICON, color).paint_at(ui, rect);
        if !rtl {
            ui.label(egui::RichText::new(text).size(TYPE.status).color(color));
        }
    });
}

/// Right-aligned tail; register segments in reverse visual order.
pub fn status_end(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), add);
}

// ---------------------------------------------------------------------------
// Navigation rows
// ---------------------------------------------------------------------------

/// One sidebar row: full-width, inset, rounded, accent wash when active.
/// Custom-allocated because `selectable_label` paints edge-to-edge and
/// cannot take a height. Long labels truncate; the tooltip carries the rest.
pub fn nav_item(ui: &mut egui::Ui, selected: bool, text: &str) -> egui::Response {
    nav_row(ui, selected, None, text)
}

/// As [`nav_item`], with a leading icon (the reference-screenshot sidebar).
#[cfg(feature = "icons")]
pub fn nav_item_icon(ui: &mut egui::Ui, selected: bool, icon: Icon, text: &str) -> egui::Response {
    nav_row(ui, selected, Some(icon), text)
}

#[cfg(feature = "icons")]
fn nav_row(ui: &mut egui::Ui, selected: bool, icon: Option<Icon>, text: &str) -> egui::Response {
    let palette = theme::current(ui.ctx());
    let accent_ink: egui::Color32 = palette.accent_ink().into();
    let (full, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), size::NAV_ROW),
        egui::Sense::click(),
    );
    let rect = full.shrink2(egui::vec2(2.0, 1.0));
    let icon_w = if icon.is_some() {
        size::NAV_ICON + SPACING.sm
    } else {
        0.0
    };
    let max_text = (rect.width() - 2.0 * SPACING.md - icon_w).max(0.0);
    let full_width = ui
        .painter()
        .layout_no_wrap(
            text.to_owned(),
            egui::FontId::proportional(TYPE.body),
            ui.visuals().text_color(),
        )
        .size()
        .x;
    let truncated = full_width > max_text;
    if ui.is_rect_visible(full) {
        let fill = if selected {
            palette.accent_soft.into()
        } else if response.hovered() {
            ui.visuals().widgets.hovered.bg_fill
        } else {
            egui::Color32::TRANSPARENT
        };
        let color = if selected {
            accent_ink
        } else {
            ui.visuals().text_color()
        };
        let painter = ui.painter();
        painter.rect_filled(rect, egui::CornerRadius::same(RADII.sm as u8), fill);
        if let Some(icon) = icon {
            let c = egui::pos2(
                rect.min.x + SPACING.md + size::NAV_ICON / 2.0,
                rect.center().y,
            );
            icon.image(size::NAV_ICON, color).paint_at(
                ui,
                egui::Rect::from_center_size(c, egui::Vec2::splat(size::NAV_ICON)),
            );
        }
        let galley = egui::WidgetText::from(egui::RichText::new(text).size(TYPE.body).color(color))
            .into_galley(
                ui,
                Some(egui::TextWrapMode::Truncate),
                max_text,
                egui::TextStyle::Body,
            );
        painter.galley(
            egui::pos2(
                rect.min.x + SPACING.md + icon_w,
                rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            color,
        );
    }
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if truncated {
        response.on_hover_text(text)
    } else {
        response
    }
}

#[cfg(not(feature = "icons"))]
fn nav_row(ui: &mut egui::Ui, selected: bool, _icon: Option<()>, text: &str) -> egui::Response {
    // Text-only twin when the icons feature is off (shell implies icons in
    // practice; this keeps `cargo check` green for every feature combo).
    let _ = (selected, text);
    ui.label(egui::RichText::new(text).size(TYPE.body))
}

// ---------------------------------------------------------------------------
// Workspace
// ---------------------------------------------------------------------------

/// The central panel. Widest spacing step horizontally so right-aligned
/// actions never land against the scrollbar.
pub fn workspace(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::CentralPanel::default()
        .frame(
            egui::Frame::central_panel(ui.style())
                .inner_margin(egui::Margin::symmetric(SPACING.xl as i8, SPACING.lg as i8)),
        )
        .show(ui, add);
}
