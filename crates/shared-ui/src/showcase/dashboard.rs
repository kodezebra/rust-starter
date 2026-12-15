//! Dashboard sections of the showcase: chart/KPI row, startup skeleton,
//! alerts. Split from `mod.rs` to keep files single-purpose.

use super::chart;
use crate::components as ui_kit;
use crate::icons::Icon;
use crate::showcase::Showcase;
use crate::theme;
use crate::tokens::{RADII, SPACING, TYPE};
use egui::{Color32, CornerRadius, Rect, RichText, Stroke, Ui};

impl Showcase {
    pub(crate) fn dashboard(&mut self, ui: &mut Ui) {
        let avail = ui.available_width();
        // Two columns at desktop width; stacked full-width below it, so the
        // minimum window (880) never clips a card (clinic's wide pattern).
        // `avail` is workspace width after the 228px sidebar: the default
        // 1180px window gives ~904, hence the 840 threshold.
        let wide = avail >= 840.0;
        if wide {
            ui.horizontal(|ui| {
                self.chart_card(ui, avail * 0.55);
                ui.add_space(SPACING.lg);
                stats_grid(ui, avail * 0.45 - SPACING.lg);
            });
        } else {
            self.chart_card(ui, avail);
            ui.add_space(SPACING.lg);
            stats_grid(ui, avail);
        }

        ui.add_space(SPACING.xl);
        if wide {
            ui.horizontal(|ui| {
                self.startup_card(ui, avail * 0.55);
                ui.add_space(SPACING.lg);
                self.alerts_card(ui);
            });
        } else {
            self.startup_card(ui, avail);
            ui.add_space(SPACING.lg);
            self.alerts_card(ui);
        }
    }

    fn chart_card(&mut self, ui: &mut Ui, width: f32) {
        ui.allocate_ui_with_layout(
            egui::Vec2::new(width, 264.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui_kit::card(ui, |ui| {
                    ui.set_min_width(width - 2.0 * SPACING.lg);
                    ui.horizontal(|ui| {
                        ui.label(ui_kit::semibold("Project Progress").size(TYPE.body));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let trends = ["Current trend", "Last period"];
                            if ui_kit::secondary_action(ui, trends[self.trend_idx], 30.0).clicked()
                            {
                                self.trend_idx = (self.trend_idx + 1) % trends.len();
                            }
                        });
                    });
                    ui.add_space(SPACING.md);
                    chart::line_chart(ui, self.chart_orange, self.chart_grey);
                });
            },
        );
    }

    fn startup_card(&self, ui: &mut Ui, width: f32) {
        ui.allocate_ui_with_layout(
            egui::Vec2::new(width, 190.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui_kit::card(ui, |ui| {
                    ui.set_width(width - 2.0 * SPACING.lg);
                    ui.label(ui_kit::semibold("Project Startup").size(TYPE.body));
                    ui.add_space(SPACING.md);
                    for i in 0..3 {
                        skeleton_row(ui, i);
                        ui.add_space(SPACING.md);
                    }
                });
            },
        );
    }

    fn alerts_card(&self, ui: &mut Ui) {
        let palette = theme::current(ui.ctx());
        ui_kit::card(ui, |ui| {
            ui.set_min_width(220.0);
            ui.label(ui_kit::semibold("Recent Alerts").size(TYPE.body));
            ui.add_space(SPACING.md);
            for (title, when) in [
                ("Notification alert! Project project", "1 minutes ago"),
                ("Notification updated Team project", "1 minutes ago"),
                (
                    "Notification identified Issues as an\u{2026}",
                    "15 minutes ago",
                ),
            ] {
                ui.horizontal(|ui| {
                    let (dot, _) =
                        ui.allocate_exact_size(egui::Vec2::new(14.0, 18.0), egui::Sense::hover());
                    ui.painter()
                        .circle_filled(dot.center(), 3.5, palette.accent);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(title).size(TYPE.body - 2.0));
                        ui_kit::caption(ui, when);
                    });
                });
                ui.add_space(SPACING.sm);
            }
        });
    }
}

fn stats_grid(ui: &mut Ui, width: f32) {
    let col_w = (width - SPACING.lg) / 2.0;
    ui.allocate_ui_with_layout(
        egui::Vec2::new(width, 264.0),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            egui::Grid::new("showcase_stats")
                .num_columns(2)
                .spacing([SPACING.lg, SPACING.lg])
                .show(ui, |ui| {
                    stat(ui, "Tasks Complete", "30", None, col_w);
                    stat(ui, "Revenue", "$520K", Some("Revenue"), col_w);
                    ui.end_row();
                    stat(ui, "Team Velocity", "15", Some("Velocity"), col_w);
                    issues_card(ui, col_w);
                    ui.end_row();
                });
        },
    );
}

/// One KPI card in the dashboard grid. `delta` doubles as the sub-caption
/// under the figure (screenshot style) except where the grid passes text.
fn stat(ui: &mut Ui, label: &str, value: &str, delta: Option<&str>, width: f32) {
    ui_kit::card(ui, |ui| {
        // `width` is the outer cell width; the card frame adds its margins.
        ui.set_min_width(width - 2.0 * SPACING.lg);
        ui.label(ui_kit::semibold(label).size(TYPE.body - 1.0));
        ui.add_space(SPACING.xs);
        ui.label(ui_kit::semibold(value).size(TYPE.kpi - 4.0));
        // Tasks card carries a progress bar instead of a word caption.
        let palette = theme::current(ui.ctx());
        if label == "Tasks Complete" {
            ui.add_space(SPACING.sm);
            progress_bar(
                ui,
                0.72,
                palette.text_muted.into(),
                palette.surface_alt.into(),
            );
        } else if let Some(sub) = delta {
            ui_kit::caption(ui, sub);
        }
    });
}

fn issues_card(ui: &mut Ui, width: f32) {
    let palette = theme::current(ui.ctx());
    egui::Frame::NONE
        .fill(palette.accent_soft.into())
        .stroke(Stroke::new(1.0, palette.border))
        .corner_radius(CornerRadius::same(RADII.md as u8))
        .inner_margin(egui::Margin::same(SPACING.lg as i8))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_min_width(width - 2.0 * SPACING.lg);
                ui.horizontal(|ui| {
                    ui.label(ui_kit::semibold("Issues").size(TYPE.body - 1.0));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let ink = palette.accent_ink();
                        Icon::WARNING.paint_colored(ui, 16.0, ink.into());
                        Icon::WARNING.paint_colored(ui, 16.0, ink.into());
                    });
                });
                ui.add_space(SPACING.xs);
                ui.label(ui_kit::semibold("0").size(TYPE.kpi - 4.0));
                ui_kit::caption(ui, "Alerts");
            });
        });
}

fn progress_bar(ui: &mut Ui, fraction: f32, fill: Color32, track: Color32) {
    let width = ui.available_width().min(160.0);
    let (rect, _) = ui.allocate_exact_size(egui::Vec2::new(width, 6.0), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(3), track);
    let filled = Rect::from_min_max(
        rect.min,
        egui::pos2(
            rect.min.x + rect.width() * fraction.clamp(0.0, 1.0),
            rect.max.y,
        ),
    );
    painter.rect_filled(filled, CornerRadius::same(3), fill);
}

fn skeleton_row(ui: &mut Ui, i: usize) {
    let palette = theme::current(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(
        egui::Vec2::new(ui.available_width(), 36.0),
        egui::Sense::hover(),
    );
    let painter = ui.painter();
    let grey: Color32 = palette.surface_alt.into();
    painter.circle_filled(egui::pos2(rect.min.x + 18.0, rect.center().y), 16.0, grey);
    // Two text skeleton lines, widths varying per row.
    let line1 = 90.0 + (i as f32) * 26.0;
    let line2 = line1 * 0.55;
    painter.rect_filled(
        Rect::from_min_size(
            egui::pos2(rect.min.x + 44.0, rect.min.y + 4.0),
            egui::vec2(line1, 9.0),
        ),
        CornerRadius::same(4),
        grey,
    );
    painter.rect_filled(
        Rect::from_min_size(
            egui::pos2(rect.min.x + 44.0, rect.min.y + 19.0),
            egui::vec2(line2, 8.0),
        ),
        CornerRadius::same(4),
        grey,
    );
    // Right cluster: orange dot, overlapping avatar discs, action line.
    // Skipped on narrow cards, where it would sit on the text lines.
    if rect.width() < 420.0 {
        return;
    }
    let cx = rect.max.x - 150.0;
    painter.circle_filled(egui::pos2(cx, rect.center().y), 3.5, palette.accent);
    painter.circle_filled(egui::pos2(cx + 26.0, rect.center().y), 11.0, grey);
    painter.circle_filled(egui::pos2(cx + 42.0, rect.center().y), 11.0, grey);
    painter.rect_filled(
        Rect::from_min_size(
            egui::pos2(cx + 62.0, rect.center().y - 4.0),
            egui::vec2(56.0, 8.0),
        ),
        CornerRadius::same(4),
        grey,
    );
}
