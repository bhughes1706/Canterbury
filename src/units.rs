use bevy::prelude::*;
use std::ops::{Add, Sub, Mul, Div};

/// Length measurement in inches
#[derive(Debug, Clone, Copy, PartialEq, Component, Reflect)]
pub struct Inches(pub f32);

/// Length measurement in millimeters
#[derive(Debug, Clone, Copy, PartialEq, Component, Reflect)]
pub struct Millimeters(pub f32);

/// Angle measurement in degrees
#[derive(Debug, Clone, Copy, PartialEq, Component, Reflect)]
pub struct Degrees(pub f32);

/// Angle measurement in radians
#[derive(Debug, Clone, Copy, PartialEq, Component, Reflect)]
pub struct Radians(pub f32);

// Arithmetic operations for Inches
impl Add for Inches {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Inches(self.0 + other.0)
    }
}

impl Sub for Inches {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Inches(self.0 - other.0)
    }
}

impl Mul<f32> for Inches {
    type Output = Self;
    fn mul(self, scalar: f32) -> Self {
        Inches(self.0 * scalar)
    }
}

impl Div<f32> for Inches {
    type Output = Self;
    fn div(self, scalar: f32) -> Self {
        Inches(self.0 / scalar)
    }
}

// Conversions between Inches and Millimeters
impl From<Inches> for Millimeters {
    fn from(inches: Inches) -> Self {
        Millimeters(inches.0 * 25.4)
    }
}

impl From<Millimeters> for Inches {
    fn from(mm: Millimeters) -> Self {
        Inches(mm.0 / 25.4)
    }
}

// Conversions between Degrees and Radians
impl From<Degrees> for Radians {
    fn from(degrees: Degrees) -> Self {
        Radians(degrees.0.to_radians())
    }
}

impl From<Radians> for Degrees {
    fn from(radians: Radians) -> Self {
        Degrees(radians.0.to_degrees())
    }
}

// Helper methods for Inches
impl Inches {
    /// Convert to Bevy units (meters for consistency with physics)
    pub fn to_bevy_units(self) -> f32 {
        self.0 * 0.0254 // inches to meters
    }

    /// Create from Bevy units (meters)
    pub fn from_bevy_units(meters: f32) -> Self {
        Inches(meters / 0.0254)
    }

    /// Calculate board feet from dimensions
    pub fn board_feet(length: Inches, width: Inches, thickness: Inches) -> f32 {
        (length.0 * width.0 * thickness.0) / 144.0
    }
}

// Display implementations
impl std::fmt::Display for Inches {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}\"", self.0)
    }
}

impl std::fmt::Display for Millimeters {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}mm", self.0)
    }
}

impl std::fmt::Display for Degrees {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}°", self.0)
    }
}

impl std::fmt::Display for Radians {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} rad", self.0)
    }
}
