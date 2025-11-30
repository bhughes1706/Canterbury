use bevy::prelude::*;
use bevy_egui::egui;
use crate::wood_definitions::{WoodSpecies, Difficulty};
use crate::ui::state::{UiState, WoodFilter};

/// Renders the enhanced wood species grid with filters, search, and details
pub fn wood_grid_section(
    ui: &mut egui::Ui,
    ui_state: &mut UiState,
    current_species: WoodSpecies,
    species_changed: &mut Option<WoodSpecies>,
) {
    // Filter dropdown
    ui.horizontal(|ui| {
        ui.label("Filter:");
        egui::ComboBox::from_label("")
            .selected_text(format!("{:?}", ui_state.wood_species_filter))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut ui_state.wood_species_filter, WoodFilter::All, "All");
                ui.selectable_value(&mut ui_state.wood_species_filter, WoodFilter::BeginnerFriendly, "Beginner-Friendly");
                ui.selectable_value(&mut ui_state.wood_species_filter, WoodFilter::Hardwood, "Hardwood");
                ui.selectable_value(&mut ui_state.wood_species_filter, WoodFilter::Softwood, "Softwood");
                ui.selectable_value(&mut ui_state.wood_species_filter, WoodFilter::Exotic, "Exotic");
                ui.selectable_value(&mut ui_state.wood_species_filter, WoodFilter::Affordable, "Affordable");
            });
    });

    // Search box
    ui.horizontal(|ui| {
        ui.label("Search:");
        ui.text_edit_singleline(&mut ui_state.wood_species_search);
    });

    // Show Details toggle
    ui.checkbox(&mut ui_state.wood_species_show_details, "Show Details");

    ui.separator();

    // Get filtered species
    let filtered_species = filter_species(
        &ui_state.wood_species_filter,
        &ui_state.wood_species_search,
    );

    // Grid layout with color swatches
    let grid_cols = 3; // 3 columns for visual grid
    let mut current_row = Vec::new();

    for species in filtered_species {
        // Create color swatch button
        let color = species.color();
        let [r, g, b] = color.to_srgba().to_u8_array_no_alpha();
        let egui_color = egui::Color32::from_rgb(r, g, b);

        let is_selected = current_species == species;

        // Create button with color swatch
        let button_text = if ui_state.wood_species_show_details {
            let props = species.properties();
            format!(
                "{}  \n{:.0} Janka | ${:.2}/bf\n{}",
                species.name(),
                props.janka_hardness,
                props.cost_per_bf,
                props.workability
            )
        } else {
            species.name().to_string()
        };

        current_row.push((species, egui_color, button_text, is_selected));

        // Show row when we have enough columns
        if current_row.len() == grid_cols {
            show_grid_row(ui, &current_row, species_changed);
            current_row.clear();
        }
    }

    // Show remaining items in last row
    if !current_row.is_empty() {
        show_grid_row(ui, &current_row, species_changed);
    }
}

/// Helper to show a row of wood species buttons
fn show_grid_row(
    ui: &mut egui::Ui,
    row: &[(WoodSpecies, egui::Color32, String, bool)],
    species_changed: &mut Option<WoodSpecies>,
) {
    ui.horizontal(|ui| {
        for (species, color, text, is_selected) in row {
            ui.vertical(|ui| {
                // Color swatch (20x20 box)
                let (rect, response) = ui.allocate_exact_size(
                    egui::Vec2::new(60.0, 20.0),
                    egui::Sense::click(),
                );
                ui.painter().rect_filled(rect, 0.0, *color);

                // Add border for selected species
                if *is_selected {
                    ui.painter().rect_stroke(
                        rect,
                        0.0,
                        egui::Stroke::new(2.0, egui::Color32::WHITE),
                        egui::epaint::StrokeKind::Outside,
                    );
                }

                // Check if swatch was clicked
                if response.clicked() {
                    *species_changed = Some(*species);
                }

                // Button with species name/details
                if ui.selectable_label(*is_selected, text).clicked() {
                    *species_changed = Some(*species);
                }
            });
        }
    });
}

/// Filter species based on filter and search criteria
fn filter_species(filter: &WoodFilter, search: &str) -> Vec<WoodSpecies> {
    let all_species = WoodSpecies::all();
    let search_lower = search.to_lowercase();

    all_species
        .iter()
        .filter(|species| {
            // Apply search filter
            if !search.is_empty() && !species.name().to_lowercase().contains(&search_lower) {
                return false;
            }

            // Apply category filter
            match filter {
                WoodFilter::All => true,
                WoodFilter::BeginnerFriendly => {
                    matches!(species.beginner_friendly(), Difficulty::Easy)
                }
                WoodFilter::Hardwood => {
                    // Hardwoods have Janka > 1000
                    species.properties().janka_hardness > 1000.0
                }
                WoodFilter::Softwood => {
                    // Softwoods have Janka <= 1000
                    species.properties().janka_hardness <= 1000.0
                }
                WoodFilter::Exotic => {
                    // Exotic woods are expensive (> $10/bf)
                    species.properties().cost_per_bf > 10.0
                }
                WoodFilter::Affordable => {
                    // Affordable woods are cheap (<= $7/bf)
                    species.properties().cost_per_bf <= 7.0
                }
            }
        })
        .copied()
        .collect()
}
