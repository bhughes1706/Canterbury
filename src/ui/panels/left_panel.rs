use bevy::prelude::*;
use bevy_egui::egui;
use crate::wood_definitions::WoodSpecies;
use crate::ui::state::UiState;
use crate::ui::sections::{self, BoardAction};
use crate::{Board, SelectedBoard};

/// Renders the left panel containing tools and libraries
pub fn render_left_panel(
    ctx: &egui::Context,
    ui_state: &mut UiState,
    current_species: WoodSpecies,
    species_changed: &mut Option<WoodSpecies>,
    boards: &Query<(Entity, &Board), Without<SelectedBoard>>,
    selected_entity: Entity,
    selected_board_name: &str,
    selected_board_species: WoodSpecies,
    selected_board_length: f32,
    selected_board_width: f32,
    selected_board_thickness: f32,
    selected_board_feet: f32,
) -> Option<BoardAction> {
    let mut board_action = None;

    egui::SidePanel::left("left_panel")
        .resizable(true)
        .default_width(ui_state.left_panel_width)
        .width_range(200.0..=400.0)
        .show(ctx, |ui| {
            ui.heading("Tools & Libraries");
            ui.separator();

            // Router Bits (collapsed by default) - placeholder for future
            ui.collapsing("Router Bits", |ui| {
                ui.label("Coming soon...");
            });

            ui.separator();

            // Joints (collapsed by default) - placeholder for future
            ui.collapsing("Joints", |ui| {
                ui.label("Coming soon...");
            });

            ui.separator();

            // Wood Species (OPEN by default)
            egui::CollapsingHeader::new("Wood Species")
                .default_open(ui_state.wood_species_open)
                .show(ui, |ui| {
                    sections::wood_species_section(ui, ui_state, current_species, species_changed);
                });

            ui.separator();

            // Boards (OPEN by default)
            egui::CollapsingHeader::new("Boards")
                .default_open(ui_state.boards_open)
                .show(ui, |ui| {
                    board_action = sections::board_manager_section(
                        ui,
                        boards,
                        selected_entity,
                        selected_board_name,
                        selected_board_species,
                        selected_board_length,
                        selected_board_width,
                        selected_board_thickness,
                        selected_board_feet,
                    );
                });
        });

    board_action
}
