use bevy_egui::egui;
use crate::wood_definitions::WoodSpecies;
use crate::ui::state::UiState;
use crate::ui::components;

/// Renders the wood species selector (left panel)
pub fn wood_species_section(
    ui: &mut egui::Ui,
    ui_state: &mut UiState,
    current_species: WoodSpecies,
    species_changed: &mut Option<WoodSpecies>,
) {
    components::wood_grid_section(ui, ui_state, current_species, species_changed);
}
