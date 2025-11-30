use bevy::prelude::*;

/// UI state resource that persists panel and section states
#[derive(Resource, Default)]
pub struct UiState {
    // Panel states
    pub left_panel_open: bool,
    pub right_panel_open: bool,
    pub left_panel_width: f32,
    pub right_panel_width: f32,

    // Section states (which CollapsingHeaders are open)
    pub router_bits_open: bool,
    pub joints_open: bool,
    pub wood_species_open: bool,
    pub boards_open: bool,
    pub board_dimensions_open: bool,
    pub project_info_open: bool,
    pub settings_open: bool,

    // Settings
    pub units: Units,
    pub show_grid: bool,
    pub show_ground_plane: bool,
    pub show_dimensions: bool,
    pub camera_sensitivity: f32,

    // Wood species filter and search
    pub wood_species_filter: WoodFilter,
    pub wood_species_search: String,
    pub wood_species_show_details: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WoodFilter {
    #[default]
    All,
    BeginnerFriendly,
    Hardwood,
    Softwood,
    Exotic,
    Affordable,
}

impl UiState {
    pub fn new() -> Self {
        Self {
            // Panels open by default
            left_panel_open: true,
            right_panel_open: true,
            left_panel_width: 300.0,
            right_panel_width: 300.0,

            // Default section states
            router_bits_open: false,
            joints_open: false,
            wood_species_open: true,  // OPEN by default (most used initially)
            boards_open: true,         // OPEN by default
            board_dimensions_open: true, // OPEN by default
            project_info_open: false,
            settings_open: false,

            // Default settings
            units: Units::Inches,
            show_grid: true,
            show_ground_plane: true,
            show_dimensions: true,
            camera_sensitivity: 1.0,

            // Wood species defaults
            wood_species_filter: WoodFilter::All,
            wood_species_search: String::new(),
            wood_species_show_details: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Units {
    #[default]
    Inches,
    Millimeters,
}

impl Units {
    pub fn suffix(&self) -> &'static str {
        match self {
            Units::Inches => "\"",
            Units::Millimeters => "mm",
        }
    }
}
