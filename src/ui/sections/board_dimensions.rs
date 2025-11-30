use bevy::prelude::*;
use bevy_egui::egui;
use crate::Board;
use crate::ui::state::UiState;

/// Renders the board dimensions panel (right panel)
pub fn board_dimensions_section(
    ui: &mut egui::Ui,
    board: &mut Board,
    ui_state: &UiState,
    mesh_changed: &mut bool,
) {
    ui.label(format!("Board: \"{}\"", board.name));
    ui.label(format!("Species: {}", board.wood_species.name()));
    ui.separator();

    ui.label(format!("Dimensions ({}):", if ui_state.units == crate::ui::state::Units::Inches { "inches" } else { "millimeters" }));

    ui.horizontal(|ui| {
        ui.label("Length:");
        *mesh_changed |= ui.add(egui::Slider::new(&mut board.length, 1.0..=120.0)).changed();
    });

    ui.horizontal(|ui| {
        ui.label("Width:");
        *mesh_changed |= ui.add(egui::Slider::new(&mut board.width, 0.5..=24.0)).changed();
    });

    ui.horizontal(|ui| {
        ui.label("Thickness:");
        *mesh_changed |= ui.add(egui::Slider::new(&mut board.thickness, 0.25..=3.0)).changed();
    });

    ui.separator();
    ui.label(format!("Board Feet: {:.2}", board.board_feet()));
    ui.label(format!("Weight: {:.2} lbs", board.weight_lbs()));
    ui.label(format!("Est. Cost: ${:.2}", board.estimated_cost()));
}
