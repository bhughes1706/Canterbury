// Wood definitions module - contains all wood-related types and functionality

// Declare sub-modules
mod wood_species;
mod texture;

// Re-export public items from wood_species
pub use wood_species::{
    WoodSpecies,
    WoodProperties,
    Hardness,
    GrainPattern,
    Difficulty,
};

// Re-export public items from texture
pub use texture::{
    TextureConfig,
    generate_wood_texture,
    generate_wood_texture_with_config,
    generate_solid_color_texture,
    generate_wood_normal_map,
};
