use bevy::prelude::*;
use bevy_egui::egui;
use crate::Board;
use crate::ui::state::UiState;
use crate::ui::sections;

/// Renders the right panel containing properties and information
pub fn render_right_panel(
    ctx: &egui::Context,
    ui_state: &mut UiState,
    board: &mut Board,
    mesh_changed: &mut bool,
) {
    egui::SidePanel::right("right_panel")
        .resizable(true)
        .default_width(ui_state.right_panel_width)
        .width_range(200.0..=400.0)
        .show(ctx, |ui| {
            ui.heading("Properties & Information");
            ui.separator();

            // Board Dimensions (OPEN by default)
            egui::CollapsingHeader::new("Board Dimensions")
                .default_open(ui_state.board_dimensions_open)
                .show(ui, |ui| {
                    sections::board_dimensions_section(ui, board, ui_state, mesh_changed);
                });

            ui.separator();

            // Project Information (collapsed by default) - placeholder
            egui::CollapsingHeader::new("Project Information")
                .default_open(ui_state.project_info_open)
                .show(ui, |ui| {
                    ui.label("Project summaries coming in Phase 4");
                });

            ui.separator();

            // Settings (collapsed by default) - placeholder
            egui::CollapsingHeader::new("Settings")
                .default_open(ui_state.settings_open)
                .show(ui, |ui| {
                    ui.label("Settings coming in Phase 5");
                });
        });
}
