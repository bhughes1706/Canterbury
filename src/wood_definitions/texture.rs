use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use noise::{NoiseFn, Perlin};
use super::WoodSpecies;

/// Configuration for wood texture generation
#[derive(Debug, Clone, Copy)]
pub struct TextureConfig {
    pub size: u32,              // Texture resolution (512, 1024, 2048)
    pub seed: u32,              // Random seed for variation
    pub grain_scale: f32,       // Scale factor for grain detail
    pub ring_noise_amount: f32, // How irregular the rings are
}

impl Default for TextureConfig {
    fn default() -> Self {
        Self {
            size: 512,
            seed: 42,
            grain_scale: 1.0,
            ring_noise_amount: 1.0,
        }
    }
}

/// Generate a procedural wood grain texture with default settings
pub fn generate_wood_texture(species: WoodSpecies, images: &mut ResMut<Assets<Image>>) -> Handle<Image> {
    generate_wood_texture_with_config(species, TextureConfig::default(), images)
}

/// Generate a procedural wood grain texture with custom configuration
pub fn generate_wood_texture_with_config(
    species: WoodSpecies,
    config: TextureConfig,
    images: &mut ResMut<Assets<Image>>,
) -> Handle<Image> {
    let size = config.size;
    let (ring_freq, grain_strength) = species.grain_params();
    let base_color = species.color();

    // Create Perlin noise generator for wood grain
    let perlin = Perlin::new(config.seed);

    let mut texture_data = Vec::with_capacity((size * size * 4) as usize);

    for y in 0..size {
        for x in 0..size {
            // Normalize coordinates to 0..1
            let nx = x as f64 / size as f64;
            let ny = y as f64 / size as f64;

            // Create wood rings using distance from center with noise
            let dx = nx - 0.5;
            let dy = ny - 0.5;
            let distance = (dx * dx + dy * dy).sqrt();

            // Add noise to create irregular rings (like real wood)
            let noise_val = perlin.get([nx * 10.0, ny * 10.0, 0.0]);
            let ring_pattern = ((distance * 20.0 * ring_freq as f64) +
                noise_val * 2.0 * config.ring_noise_amount as f64).sin();

            // Add directional grain (vertical streaks) - scaled by grain_scale
            let grain = perlin.get([
                nx * 50.0 * config.grain_scale as f64,
                ny * 5.0 * config.grain_scale as f64,
                1.0
            ]) * grain_strength as f64;

            // Combine patterns
            let pattern = (ring_pattern * 0.5 + grain * 0.5) * 0.3 + 0.85;
            let pattern = pattern.clamp(0.7, 1.0);

            // Apply pattern to base color
            let r = (base_color.to_srgba().red * pattern as f32 * 255.0) as u8;
            let g = (base_color.to_srgba().green * pattern as f32 * 255.0) as u8;
            let b = (base_color.to_srgba().blue * pattern as f32 * 255.0) as u8;

            texture_data.push(r);
            texture_data.push(g);
            texture_data.push(b);
            texture_data.push(255); // Alpha
        }
    }

    // Create the texture
    let texture = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        texture_data,
        TextureFormat::Rgba8UnormSrgb,
        Default::default(),
    );

    images.add(texture)
}

/// Generate a simple solid color texture (useful for testing or low-detail views)
pub fn generate_solid_color_texture(
    color: Color,
    size: u32,
    images: &mut ResMut<Assets<Image>>,
) -> Handle<Image> {
    let mut texture_data = Vec::with_capacity((size * size * 4) as usize);
    let color_srgba = color.to_srgba();
    let r = (color_srgba.red * 255.0) as u8;
    let g = (color_srgba.green * 255.0) as u8;
    let b = (color_srgba.blue * 255.0) as u8;

    for _ in 0..(size * size) {
        texture_data.push(r);
        texture_data.push(g);
        texture_data.push(b);
        texture_data.push(255);
    }

    let texture = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        texture_data,
        TextureFormat::Rgba8UnormSrgb,
        Default::default(),
    );

    images.add(texture)
}

/// Generate a normal map for wood texture (adds depth to the grain)
pub fn generate_wood_normal_map(
    species: WoodSpecies,
    config: TextureConfig,
    images: &mut ResMut<Assets<Image>>,
) -> Handle<Image> {
    let size = config.size;
    let (ring_freq, grain_strength) = species.grain_params();
    let perlin = Perlin::new(config.seed);

    let mut texture_data = Vec::with_capacity((size * size * 4) as usize);
    let strength = 0.5; // Normal map strength

    for y in 0..size {
        for x in 0..size {
            let nx = x as f64 / size as f64;
            let ny = y as f64 / size as f64;

            let dx = nx - 0.5;
            let dy = ny - 0.5;
            let distance = (dx * dx + dy * dy).sqrt();

            let noise_val = perlin.get([nx * 10.0, ny * 10.0, 0.0]);
            let ring_pattern = ((distance * 20.0 * ring_freq as f64) +
                noise_val * 2.0 * config.ring_noise_amount as f64).sin();

            let grain = perlin.get([
                nx * 50.0 * config.grain_scale as f64,
                ny * 5.0 * config.grain_scale as f64,
                1.0
            ]) * grain_strength as f64;

            let height = (ring_pattern * 0.5 + grain * 0.5) * strength;

            // Calculate normal from height gradient
            let normal_x = 0.5; // Simplified - could calculate actual gradient
            let normal_y = 0.5;
            let normal_z = 0.5 + height as f32 * 0.5;

            texture_data.push((normal_x * 255.0) as u8);
            texture_data.push((normal_y * 255.0) as u8);
            texture_data.push((normal_z * 255.0) as u8);
            texture_data.push(255);
        }
    }

    let texture = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        texture_data,
        TextureFormat::Rgba8UnormSrgb,
        Default::default(),
    );

    images.add(texture)
}

/// Presets for common texture quality levels
impl TextureConfig {
    /// Low quality - fast generation, less memory
    pub fn low_quality() -> Self {
        Self {
            size: 256,
            seed: 42,
            grain_scale: 0.8,
            ring_noise_amount: 0.8,
        }
    }

    /// Medium quality - balanced (default)
    pub fn medium_quality() -> Self {
        Self::default()
    }

    /// High quality - detailed textures
    pub fn high_quality() -> Self {
        Self {
            size: 1024,
            seed: 42,
            grain_scale: 1.2,
            ring_noise_amount: 1.2,
        }
    }

    /// Ultra quality - maximum detail
    pub fn ultra_quality() -> Self {
        Self {
            size: 2048,
            seed: 42,
            grain_scale: 1.5,
            ring_noise_amount: 1.5,
        }
    }

    /// Generate a random variation of the current config
    pub fn with_random_seed(mut self) -> Self {
        use std::time::{SystemTime, UNIX_EPOCH};
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        self.seed = now as u32;
        self
    }
}