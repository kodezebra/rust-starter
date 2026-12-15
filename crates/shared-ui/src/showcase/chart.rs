//! The reference screenshot's line chart, painter-drawn (egui maps would be
//! a dependency for one chart; this is ~40 lines of segments).
//!
//! Colours are parameters: the orange series carries no state, so the caller
//! passes the product's chart hue, not the accent (POS `chart_hue` rule).

use crate::theme;
use crate::tokens::{Rgb, TYPE};
use egui::{Color32, Pos2, Rect, Stroke, Ui};

const MONTHS: [&str; 5] = ["Jan", "Feb", "Mar", "Apr", "May"];

/// Draw a two-series line chart into the available width. Height is fixed;
/// the caller sizes the card.
pub fn line_chart(ui: &mut Ui, orange: Rgb, grey: Rgb) {
    let palette = theme::current(ui.ctx());
    let width = ui.available_width();
    let height = 168.0;
    let (rect, _) = ui.allocate_exact_size(egui::Vec2::new(width, height), egui::Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter();
    let label_w = 26.0;
    let bottom = 18.0;
    let plot = Rect::from_min_max(
        Pos2::new(rect.min.x + label_w, rect.min.y + 4.0),
        Pos2::new(rect.max.x - 4.0, rect.max.y - bottom),
    );

    // Horizontal gridlines + y labels (0..100 step 20).
    for value in [0.0_f32, 20.0, 40.0, 60.0, 80.0, 100.0] {
        let y = plot.max.y - (value / 100.0) * plot.height();
        painter.line_segment(
            [Pos2::new(plot.min.x, y), Pos2::new(plot.max.x, y)],
            Stroke::new(1.0, palette.border),
        );
        painter.text(
            Pos2::new(rect.min.x, y),
            egui::Align2::LEFT_CENTER,
            format!("{value:.0}"),
            egui::FontId::proportional(TYPE.small - 1.5),
            palette.text_muted.into(),
        );
    }

    // Series data (0..=100), one point per month, matching the screenshot.
    let orange_series = [8.0, 34.0, 27.0, 52.0, 93.0];
    let grey_series = [32.0, 44.0, 20.0, 58.0, 56.0];
    let point = |series: &[f32], i: usize, v: f32| {
        Pos2::new(
            plot.min.x + (i as f32 / (series.len() - 1) as f32) * plot.width(),
            plot.max.y - (v / 100.0) * plot.height(),
        )
    };

    // Soft fill under the orange series: one convex quad per segment, so
    // the fill follows the polyline (a single fan triangulation would cut
    // across it).
    let fill = Color32::from(orange).gamma_multiply(0.18);
    for i in 0..orange_series.len() - 1 {
        let a = point(&orange_series, i, orange_series[i]);
        let b = point(&orange_series, i + 1, orange_series[i + 1]);
        painter.add(egui::epaint::PathShape::convex_polygon(
            vec![a, b, Pos2::new(b.x, plot.max.y), Pos2::new(a.x, plot.max.y)],
            fill,
            Stroke::NONE,
        ));
    }

    draw_series(ui, &orange_series, plot, Color32::from(orange), point);
    draw_series(ui, &grey_series, plot, Color32::from(grey), point);

    for (i, month) in MONTHS.iter().enumerate() {
        let x = plot.min.x + (i as f32 / (MONTHS.len() - 1) as f32) * plot.width();
        painter.text(
            Pos2::new(x, rect.max.y - 6.0),
            egui::Align2::CENTER_CENTER,
            *month,
            egui::FontId::proportional(TYPE.small - 1.5),
            palette.text_muted.into(),
        );
    }
}

fn draw_series(
    ui: &Ui,
    series: &[f32],
    plot: Rect,
    color: Color32,
    point: impl Fn(&[f32], usize, f32) -> Pos2,
) {
    let painter = ui.painter();
    let _ = plot;
    // Segments by index (values can repeat, so no value lookup).
    for i in 0..series.len() - 1 {
        painter.line_segment(
            [
                point(series, i, series[i]),
                point(series, i + 1, series[i + 1]),
            ],
            Stroke::new(2.0, color),
        );
    }
    let last = point(series, series.len() - 1, *series.last().unwrap());
    painter.circle_filled(last, 4.0, color);
}
