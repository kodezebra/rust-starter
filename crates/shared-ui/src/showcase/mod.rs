//! Development showcase: the reference dashboard rendered with real egui
//! widgets through `shared-ui` primitives. Demo data only — no domain logic.

mod chart;
mod dashboard;

use crate::components as ui_kit;
use crate::icons::Icon;
use crate::shell::{self, Sidebar};
use crate::theme;
use crate::tokens::{Rgb, SPACING, TYPE};
use egui::{RichText, Ui};

const NAV: [(Icon, &str); 5] = [
    (Icon::DASHBOARD, "Dashboard"),
    (Icon::FOLDER, "Projects"),
    (Icon::USERS, "Team"),
    (Icon::CHART, "Reports"),
    (Icon::SETTINGS, "Settings"),
];

#[derive(Debug)]
pub struct Showcase {
    selected: usize,
    sidebar_open: bool,
    search: String,
    clicks: usize,
    trend_idx: usize,
    chart_orange: Rgb,
    chart_grey: Rgb,
    draft_name: String,
    draft_secret: String,
    draft_amount: String,
    draft_notes: String,
}

impl Default for Showcase {
    fn default() -> Self {
        Self {
            selected: 0,
            sidebar_open: true,
            search: String::new(),
            clicks: 0,
            trend_idx: 0,
            chart_orange: Rgb::hex(0xEA7B32),
            chart_grey: Rgb::hex(0xA8_A2_9E),
            draft_name: String::new(),
            draft_secret: String::new(),
            draft_amount: String::new(),
            draft_notes: String::new(),
        }
    }
}

impl Showcase {
    /// Product chart hues (decorative series, not the accent).
    pub fn with_chart_colors(mut self, orange: Rgb, grey: Rgb) -> Self {
        self.chart_orange = orange;
        self.chart_grey = grey;
        self
    }

    pub fn show(&mut self, ui: &mut Ui) {
        let palette = theme::current(ui.ctx());

        shell::status(ui, |ui| {
            shell::status_item(
                ui,
                Icon::WIFI,
                "Local only · working",
                palette.text_muted.into(),
            );
            shell::status_end(ui, |ui| {
                shell::status_item(ui, Icon::USER, "Administrator", palette.text_muted.into());
            });
        });

        shell::sidebar(
            ui,
            Sidebar::new(shell::size::SIDEBAR).fixed(),
            &mut self.sidebar_open,
            |ui| {
                ui.vertical(|ui| {
                    ui.add_space(SPACING.sm);
                    ui.label(ui_kit::semibold("Your App").size(19.0));
                    ui.add_space(SPACING.xl);
                    ui.label(
                        RichText::new("WORKSPACE")
                            .size(10.0)
                            .color(palette.text_muted)
                            .strong(),
                    );
                    ui.add_space(SPACING.sm);
                    for (i, (icon, label)) in NAV.iter().enumerate() {
                        if shell::nav_item_icon(ui, i == self.selected, *icon, label).clicked() {
                            self.selected = i;
                        }
                    }
                    let spare = (ui.available_height() - 48.0 - SPACING.lg).max(8.0);
                    ui.add_space(spare);
                    let cta_width = ui.available_width();
                    if ui_kit::primary_sized(ui, "New Project", egui::vec2(cta_width, 44.0))
                        .clicked()
                    {
                        self.clicks += 1;
                    }
                });
            },
        );

        egui::Panel::top("showcase_topbar")
            .exact_size(56.0)
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add_space(SPACING.xs);
                    ui.label(
                        ui_kit::semibold(NAV[self.selected].1)
                            .size(TYPE.heading)
                            .color(palette.text),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        self.avatar(ui, "Administrator");
                        let bell = ui_kit::icon_button(ui, Icon::BELL, 36.0)
                            .on_hover_text("Notifications");
                        // Unread dot, painted over the button corner.
                        ui.painter().circle_filled(
                            bell.rect.right_top() + egui::vec2(-8.0, 8.0),
                            4.0,
                            palette.accent,
                        );
                        let _ = bell.clicked();
                        ui_kit::icon_button(ui, Icon::PALETTE, 36.0)
                            .on_hover_text("Command palette");
                    });
                });
            });

        shell::workspace(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("showcase_workspace")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    self.dashboard(ui);
                    ui.add_space(SPACING.xl);
                    self.activity(ui);
                    ui.add_space(SPACING.xl);
                    self.components_demo(ui);
                });
        });
    }

    fn avatar(&self, ui: &mut Ui, name: &str) {
        let palette = theme::current(ui.ctx());
        let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(34.0), egui::Sense::hover());
        let painter = ui.painter();
        painter.circle_filled(rect.center(), 17.0, palette.accent_soft);
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            crate::text::initials(name),
            egui::FontId::new(TYPE.small, theme::semibold()),
            palette.accent_ink().into(),
        );
    }

    fn activity(&mut self, ui: &mut Ui) {
        let palette = theme::current(ui.ctx());
        ui_kit::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(ui_kit::semibold("Recent activity").size(TYPE.body));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let _ = ui_kit::secondary_button(ui, "View all");
                });
            });
            ui.add_space(SPACING.md);
            ui.horizontal(|ui| {
                ui_kit::search_field_sized(ui, &mut self.search, "Search…", 260.0, 40.0);
                let _ = ui_kit::primary_button(ui, "Add new");
            });
            ui.add_space(SPACING.md);
            let needle = self.search.trim().to_lowercase();
            let rows = [
                ("John Smith", "TRX-001", "UGX 250,000", "Completed"),
                ("Mary Jones", "TRX-002", "UGX 180,000", "Completed"),
                ("Peter Brown", "TRX-003", "UGX 95,000", "Pending"),
            ];
            egui::Grid::new("showcase_activity")
                .num_columns(4)
                .striped(true)
                .spacing([SPACING.xl, SPACING.md])
                .show(ui, |ui| {
                    for h in ["CUSTOMER", "REFERENCE", "AMOUNT", "STATUS"] {
                        ui_kit::table_header(ui, h);
                    }
                    ui.end_row();
                    for (name, reference, amount, status) in rows {
                        if !needle.is_empty()
                            && !name.to_lowercase().contains(&needle)
                            && !reference.to_lowercase().contains(&needle)
                        {
                            continue;
                        }
                        ui.label(name);
                        ui.label(RichText::new(reference).color(palette.text_muted));
                        ui.label(ui_kit::numeric(amount));
                        let (word, color) = if status == "Completed" {
                            (status, palette.success)
                        } else {
                            (status, palette.warning)
                        };
                        ui_kit::badge(ui, word, color);
                        ui.end_row();
                    }
                });
        });
    }

    fn components_demo(&mut self, ui: &mut Ui) {
        let palette = theme::current(ui.ctx());
        ui_kit::card(ui, |ui| {
            ui.label(ui_kit::semibold("Components").size(TYPE.body));
            ui_kit::caption(
                ui,
                "Button tiers and fields, POS/Clinic style — presentation only, no domain logic.",
            );
            ui.add_space(SPACING.md);
            ui.horizontal_wrapped(|ui| {
                let _ = ui_kit::primary_button(ui, "Primary action");
                let _ = ui_kit::secondary_button(ui, "Secondary");
                let _ = ui_kit::quiet_button(ui, "Quiet");
                let _ = ui_kit::danger_button(ui, "Waive");
            });
            ui.add_space(SPACING.sm);
            ui.horizontal_wrapped(|ui| {
                ui_kit::badge(ui, "Completed", palette.success);
                ui_kit::badge(ui, "Pending", palette.warning);
                ui_kit::badge(ui, "Failed", palette.danger);
            });
            ui.add_space(SPACING.sm);
            ui.horizontal_wrapped(|ui| {
                let _ = ui_kit::primary_compact(ui, "Primary compact");
                let _ = ui_kit::secondary_compact(ui, "Secondary compact");
                let _ = ui_kit::quiet_compact(ui, "Quiet compact");
            });
            ui.add_space(SPACING.sm);
            ui.horizontal_wrapped(|ui| {
                let _ = ui_kit::destructive_compact(ui, "Delete");
                if ui_kit::quiet_compact(ui, "Click me").clicked() {
                    self.clicks += 1;
                }
                ui.label(format!("Clicked {} times", self.clicks));
            });
            ui.add_space(SPACING.md);
            ui.horizontal_wrapped(|ui| {
                ui_kit::search_field_sized(ui, &mut self.search, "Search\u{2026}", 240.0, 40.0);
                if ui_kit::icon_button(ui, Icon::PLUS, 40.0).clicked() {
                    self.clicks += 1;
                }
            });
            ui_kit::caption(ui, "Search shares this state with the table above.");
            ui.add_space(SPACING.md);
            ui.horizontal_wrapped(|ui| {
                ui.vertical(|ui| {
                    ui_kit::unit_input(
                        ui,
                        "Name",
                        &mut self.draft_name,
                        "Ada Lovelace",
                        "",
                        None,
                        190.0,
                    );
                    ui.add_space(SPACING.sm);
                    ui_kit::field_label(ui, "Secret");
                    ui_kit::secret_field(ui, &mut self.draft_secret, "PIN", 190.0);
                });
                ui.add_space(SPACING.lg);
                ui.vertical(|ui| {
                    let warning = (!self.draft_amount.is_empty()
                        && self.draft_amount.chars().any(|c| c.is_alphabetic()))
                    .then_some("Digits only");
                    ui_kit::unit_input(
                        ui,
                        "Amount",
                        &mut self.draft_amount,
                        "0",
                        "UGX",
                        warning,
                        190.0,
                    );
                    ui.add_space(SPACING.sm);
                    ui_kit::prefixed_field(ui, &mut self.draft_amount, "UGX", "0", 190.0);
                });
            });
            ui.add_space(SPACING.md);
            ui_kit::field_label(ui, "Notes");
            ui_kit::text_area(ui, &mut self.draft_notes, "Write here\u{2026}", 72.0);
            ui.add_space(SPACING.md);
            ui.horizontal(|ui| {
                ui_kit::field_label(ui, "Field");
                ui_kit::numeric("UGX 1,284");
                ui.label(ui_kit::semibold("Semibold").size(TYPE.body));
                ui.label(ui_kit::medium("Medium").size(TYPE.body));
            });
            let mut saved = false;
            ui_kit::footer(ui, |ui| {
                if ui_kit::primary_button(ui, "Save changes").clicked() {
                    saved = true;
                }
                let _ = ui_kit::secondary_button(ui, "Cancel");
            });
            if saved {
                self.clicks += 1;
            }
        });
    }
}
