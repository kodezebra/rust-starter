//! Small reusable egui widgets (feature `egui-ui`).
//! Products compose these into their own network screen.

use crate::connection::ConnectionState;
use crate::discovery::DiscoveredHost;

pub fn show_status(ui: &mut egui::Ui, state: &ConnectionState) {
    let (text, color) = match state {
        ConnectionState::Standalone => (state.label(), ui.visuals().strong_text_color()),
        ConnectionState::Connected { .. } => (state.label(), egui::Color32::DARK_GREEN),
        ConnectionState::Discovered { .. } => (state.label(), egui::Color32::DARK_BLUE),
        ConnectionState::Disconnected { .. } => (state.label(), ui.visuals().strong_text_color()),
    };
    ui.label(egui::RichText::new(text).color(color).strong());
}

pub fn pairing_code(ui: &mut egui::Ui, code: &str) {
    ui.vertical_centered(|ui| {
        ui.label("Ask the new computer to enter this code:");
        ui.label(egui::RichText::new(code).size(32.0).strong());
    });
}

/// Returns true when the user clicks this host. Does not connect —
/// authorization happens through pairing in the product/client.
pub fn discovered_host_button(ui: &mut egui::Ui, host: &DiscoveredHost) -> bool {
    ui.button(format!("{}  •  {}", host.host_name, host.base_url))
        .clicked()
}
