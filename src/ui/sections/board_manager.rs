use bevy::prelude::*;
use bevy_egui::egui;
use crate::{Board, SelectedBoard, BoardCounter};
use crate::wood_definitions::{WoodSpecies, generate_wood_texture};

pub struct BoardAction {
    pub action_type: BoardActionType,
    pub board_entity: Option<Entity>,
}

pub enum BoardActionType {
    Select,
    New,
    Duplicate,
    Delete,
}

/// Renders the board manager section (left panel)
pub fn board_manager_section(
    ui: &mut egui::Ui,
    boards: &Query<(Entity, &Board), Without<SelectedBoard>>,
    selected_entity: Entity,
    selected_board_name: &str,
    selected_board_species: WoodSpecies,
    selected_board_length: f32,
    selected_board_width: f32,
    selected_board_thickness: f32,
    selected_board_feet: f32,
) -> Option<BoardAction> {
    let mut action = None;

    ui.horizontal(|ui| {
        if ui.button("+ New Board").clicked() {
            action = Some(BoardAction {
                action_type: BoardActionType::New,
                board_entity: None,
            });
        }
    });

    ui.separator();
    ui.label("Click to select:");
    ui.separator();

    // Show selected board (clickable for consistency)
    let selected_text = format!("● {} ({})\n   {:.1}\" × {:.1}\" × {:.2}\" - {:.2} bf",
        selected_board_name,
        selected_board_species.name(),
        selected_board_length,
        selected_board_width,
        selected_board_thickness,
        selected_board_feet
    );

    if ui.selectable_label(true, selected_text).clicked() {
        // Already selected, clicking does nothing
        // But makes the UI consistent - all boards are clickable
    }

    // Show other boards
    for (entity, board) in boards.iter() {
        let board_text = format!("○ {} ({})\n   {:.1}\" × {:.1}\" × {:.2}\" - {:.2} bf",
            board.name,
            board.wood_species.name(),
            board.length,
            board.width,
            board.thickness,
            board.board_feet()
        );

        if ui.selectable_label(false, board_text).clicked() {
            action = Some(BoardAction {
                action_type: BoardActionType::Select,
                board_entity: Some(entity),
            });
        }
    }

    action
}
