pub fn label_row(ui: &mut egui::Ui, label: &str, value: &mut String) -> egui::Response {
    ui.horizontal(|ui| {
        shared_ui::components::field_label(ui, label);
        shared_ui::components::text_field(ui, value, "", 220.0)
    })
    .inner
}

pub fn empty_hint(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).color(ui.visuals().weak_text_color()));
}
