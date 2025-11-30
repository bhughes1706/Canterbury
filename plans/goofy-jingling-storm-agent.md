# Rust Units-of-Measure Library Research for Bevy 3D Woodworking Application

## Executive Summary

**Recommendation: Use Custom Newtype Wrapper**

After evaluating existing libraries and use case requirements, a lightweight custom newtype wrapper is the best choice for this Bevy woodworking application. Here's why:

1. **Simplicity**: Only need length (inches) and angle (degrees/radians) - not comprehensive physics
2. **EGUI Integration**: Direct f32 access is trivial with newtypes, complex with uom
3. **Zero Dependencies**: No external crates needed
4. **Compile Speed**: No macro-heavy libraries slowing builds
5. **Migration Path**: Easy to migrate existing Board f32 fields gradually

---

## Library Evaluation

### 1. uom (Units of Measurement)

**Status**: ✅ Actively Maintained
- Latest version: 0.37.0 (May 16, 2025)
- 54 contributors, 1.2k stars
- Active development in 2024-2025

**Pros**:
- Comprehensive unit support (SI, length, angles, etc.)
- Type-safe zero-cost abstractions
- Explicit f32 support (`use uom::si::f32::*`)
- Well-documented with game dev examples (Rapier physics integration)
- Automatic unit conversions

**Cons**:
- **Heavy for simple use case**: Designed for comprehensive physics/engineering
- **Awkward EGUI integration**: Requires extracting values constantly
- **Compilation overhead**: Macro-heavy, slower builds
- **API verbosity**: `Length::new::<inch>(5.0)` vs `Inches(5.0)`

**Code Examples**:

```rust
use uom::si::f32::*;
use uom::si::length::inch;
use uom::si::angle::degree;

struct MortiseTenonParams {
    tenon_thickness: Length,
    tenon_width: Length,
    mortise_depth: Length,
    shoulder_angle: Angle,
}

// Creating values
let thickness = Length::new::<inch>(0.75);
let angle = Angle::new::<degree>(90.0);

// Extracting for EGUI - AWKWARD
let mut thickness_inches = thickness.get::<inch>();
ui.add(egui::Slider::new(&mut thickness_inches, 0.25..=2.0));
self.tenon_thickness = Length::new::<inch>(thickness_inches); // Must reconstruct

// Or using .value field (gets base SI unit - meters for length!)
let thickness_meters = thickness.value; // Wrong unit for woodworking!

// Custom unit definition needed for inches
unit! {
    system: uom::si;
    quantity: uom::si::length;
    @inch: 0.0254; "in", "inch", "inches";
}
```

**Dependency Weight**: Moderate - requires `uom` crate + macros

---

### 2. dimensioned

**Status**: ⚠️ **NOT Maintained**
- Last release: April 29, 2022 (2.5+ years old)
- 313 stars, 10 contributors
- No recent activity

**Pros**:
- Compile-time dimensional analysis
- Zero-cost abstractions
- Can work in no_std environments

**Cons**:
- **Abandoned**: No maintenance since 2022
- **Poor error messages**: Acknowledged in docs as "gobbly-guck"
- **Unclear f32 support**: Documentation doesn't specify
- **Type complexity**: Heavy use of typenum for type-level arithmetic
- **Not suitable for production use**: Unmaintained code is risky

**Verdict**: ❌ **Do not use** - abandoned project

---

### 3. Custom Newtype Wrapper

**Status**: ✅ Recommended

**Pros**:
- **Zero dependencies**: Just Rust standard library
- **Perfect EGUI integration**: Direct field access
- **Lightweight**: Minimal code, fast compilation
- **Flexible**: Easy to customize for exact needs
- **Clear**: Explicit conversions where needed
- **Bevy-friendly**: Derive Component, Reflect, etc. easily

**Cons**:
- **Manual conversions**: Must write conversion logic yourself
- **No automatic dimensional analysis**: Can still mix Inches + Degrees (though unlikely in practice)
- **More boilerplate**: Need to implement traits manually

---

## Recommended Implementation: Custom Newtype Wrapper

### Core Types

```rust
use bevy::prelude::*;
use std::ops::{Add, Sub, Mul, Div};

/// Length in inches
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Component, Reflect)]
#[reflect(Component)]
pub struct Inches(pub f32);

/// Length in millimeters
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Component, Reflect)]
#[reflect(Component)]
pub struct Millimeters(pub f32);

/// Angle in degrees
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Component, Reflect)]
#[reflect(Component)]
pub struct Degrees(pub f32);

/// Angle in radians
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Component, Reflect)]
#[reflect(Component)]
pub struct Radians(pub f32);

// Implement basic arithmetic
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

// Conversions
impl From<Millimeters> for Inches {
    fn from(mm: Millimeters) -> Self {
        Inches(mm.0 / 25.4)
    }
}

impl From<Inches> for Millimeters {
    fn from(inches: Inches) -> Self {
        Millimeters(inches.0 * 25.4)
    }
}

impl From<Degrees> for Radians {
    fn from(deg: Degrees) -> Self {
        Radians(deg.0.to_radians())
    }
}

impl From<Radians> for Degrees {
    fn from(rad: Radians) -> Self {
        Degrees(rad.0.to_degrees())
    }
}

// Helper methods
impl Inches {
    pub const ZERO: Self = Inches(0.0);

    pub fn new(value: f32) -> Self {
        Inches(value)
    }

    pub fn to_mm(self) -> Millimeters {
        self.into()
    }

    pub fn to_bevy_units(self) -> f32 {
        // If using 1 Bevy unit = 1 inch
        self.0
    }
}

impl Degrees {
    pub const ZERO: Self = Degrees(0.0);
    pub const RIGHT_ANGLE: Self = Degrees(90.0);

    pub fn new(value: f32) -> Self {
        Degrees(value)
    }

    pub fn to_radians(self) -> Radians {
        self.into()
    }

    pub fn normalize(self) -> Self {
        let mut angle = self.0 % 360.0;
        if angle < 0.0 {
            angle += 360.0;
        }
        Degrees(angle)
    }
}

impl Radians {
    pub const ZERO: Self = Radians(0.0);
    pub const PI: Self = Radians(std::f32::consts::PI);

    pub fn new(value: f32) -> Self {
        Radians(value)
    }

    pub fn to_degrees(self) -> Degrees {
        self.into()
    }
}
```

### Usage Examples

```rust
// Joint parameters with units
#[derive(Component, Reflect)]
struct MortiseTenonParams {
    tenon_thickness: Inches,
    tenon_width: Inches,
    mortise_depth: Inches,
    shoulder_angle: Degrees,
}

impl Default for MortiseTenonParams {
    fn default() -> Self {
        Self {
            tenon_thickness: Inches(0.75),
            tenon_width: Inches(2.0),
            mortise_depth: Inches(1.5),
            shoulder_angle: Degrees(90.0),
        }
    }
}

// EGUI integration - PERFECT ergonomics!
fn joint_parameters_ui(ui: &mut egui::Ui, params: &mut MortiseTenonParams) {
    ui.label("Tenon Thickness (inches)");
    ui.add(egui::Slider::new(&mut params.tenon_thickness.0, 0.25..=2.0)
        .suffix(" in"));

    ui.label("Tenon Width (inches)");
    ui.add(egui::Slider::new(&mut params.tenon_width.0, 0.5..=6.0)
        .suffix(" in"));

    ui.label("Mortise Depth (inches)");
    ui.add(egui::Slider::new(&mut params.mortise_depth.0, 0.5..=3.0)
        .suffix(" in"));

    ui.label("Shoulder Angle (degrees)");
    ui.add(egui::Slider::new(&mut params.shoulder_angle.0, 0.0..=180.0)
        .suffix("°"));
}

// Arithmetic operations
fn calculate_tenon_length(params: &MortiseTenonParams, board_thickness: Inches) -> Inches {
    params.mortise_depth + board_thickness * 0.1
}

// Unit conversions
fn export_to_metric(params: &MortiseTenonParams) -> MetricParams {
    MetricParams {
        tenon_thickness: params.tenon_thickness.to_mm(),
        tenon_width: params.tenon_width.to_mm(),
        mortise_depth: params.mortise_depth.to_mm(),
        shoulder_angle: params.shoulder_angle,
    }
}

// Bevy mesh generation
fn create_tenon_mesh(params: &MortiseTenonParams) -> Mesh {
    let thickness = params.tenon_thickness.to_bevy_units();
    let width = params.tenon_width.to_bevy_units();
    let angle_rad = params.shoulder_angle.to_radians().0;

    // Use in Bevy Vec3, Quat, etc.
    let rotation = Quat::from_rotation_z(angle_rad);
    // ... mesh generation
}
```

### Migration Strategy for Existing Board Component

```rust
// Current Board (keep as-is for now)
#[derive(Component)]
struct Board {
    length: f32,  // inches
    width: f32,
    thickness: f32,
}

// New typed version (introduce gradually)
#[derive(Component)]
struct TypedBoard {
    length: Inches,
    width: Inches,
    thickness: Inches,
}

// Conversion helpers
impl From<Board> for TypedBoard {
    fn from(board: Board) -> Self {
        TypedBoard {
            length: Inches(board.length),
            width: Inches(board.width),
            thickness: Inches(board.thickness),
        }
    }
}

impl From<TypedBoard> for Board {
    fn from(typed: TypedBoard) -> Self {
        Board {
            length: typed.length.0,
            width: typed.width.0,
            thickness: typed.thickness.0,
        }
    }
}

// Or add methods to Board without breaking changes
impl Board {
    fn length_typed(&self) -> Inches {
        Inches(self.length)
    }

    fn width_typed(&self) -> Inches {
        Inches(self.width)
    }

    fn thickness_typed(&self) -> Inches {
        Inches(self.thickness)
    }
}
```

---

## Detailed Comparison Table

| Feature | uom | dimensioned | Custom Newtype |
|---------|-----|-------------|----------------|
| **Maintained** | ✅ Yes (2025) | ❌ No (2022) | ✅ You control |
| **f32 Support** | ✅ Explicit | ⚠️ Unclear | ✅ Native |
| **EGUI Ergonomics** | ❌ Poor (extract/reconstruct) | ❌ Unknown | ✅ Perfect (.0 access) |
| **Dependencies** | ⚠️ Moderate | ⚠️ Heavy (typenum) | ✅ Zero |
| **Compile Time** | ⚠️ Slower (macros) | ⚠️ Slower (type-level) | ✅ Fast |
| **Learning Curve** | ⚠️ Moderate | ❌ Steep | ✅ Minimal |
| **Flexibility** | ⚠️ Rigid API | ⚠️ Rigid API | ✅ Full control |
| **Type Safety** | ✅ Excellent | ✅ Excellent | ⚠️ Good (manual) |
| **Bevy Integration** | ⚠️ Okay | ❌ Unknown | ✅ Excellent |
| **Unit Coverage** | ✅ Comprehensive | ✅ Good | ⚠️ Only what you build |

---

## Integration Considerations

### 1. Bevy Reflect Integration
Newtype wrappers work perfectly with Bevy's reflection system:

```rust
#[derive(Component, Reflect)]
#[reflect(Component)]
struct JointParams {
    thickness: Inches,  // Fully reflectable
    angle: Degrees,
}
```

### 2. Serialization (if needed)
Add serde support easily:

```rust
#[derive(Serialize, Deserialize)]
struct Inches(pub f32);
```

### 3. Display/Debug
Implement Display for better ergonomics:

```rust
impl std::fmt::Display for Inches {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:.3}\"", self.0)
    }
}

impl std::fmt::Display for Degrees {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}°", self.0)
    }
}

// Usage
println!("Thickness: {}", Inches(0.75)); // "Thickness: 0.750""
```

### 4. Optional: Deref for Seamless Access
**Note**: Controversial in Rust community, but pragmatic for game dev:

```rust
use std::ops::{Deref, DerefMut};

impl Deref for Inches {
    type Target = f32;
    fn deref(&self) -> &f32 {
        &self.0
    }
}

impl DerefMut for Inches {
    fn deref_mut(&mut self) -> &mut f32 {
        &mut self.0
    }
}

// Enables direct slider usage without .0
ui.add(egui::Slider::new(&mut *thickness, 0.25..=2.0));
```

**Recommendation**: Skip Deref - explicit .0 is clearer and only marginally more verbose.

---

## Final Recommendation

**Use Custom Newtype Wrapper** for these reasons:

1. **Simplicity**: Your use case (inches, angles) doesn't need comprehensive physics units
2. **EGUI Integration**: Direct `.0` access is simple and clear
3. **Performance**: Zero dependencies, fast compilation, zero runtime cost
4. **Maintainability**: Full control over the API, no external library churn
5. **Gradual Migration**: Can coexist with existing Board f32 fields
6. **Bevy-Native**: Works perfectly with Component, Reflect, serialization

### When to Consider uom Instead

Only if you later need:
- Complex physics calculations (forces, velocities, accelerations)
- Many different unit systems (metric, imperial, custom)
- Automatic dimensional analysis (preventing inches + degrees mistakes)
- Existing ecosystem integration (physics engines with uom support)

For a woodworking app focused on inches and basic angles, the custom wrapper is the sweet spot of simplicity and safety.

---

## Implementation Checklist

- [ ] Create `units.rs` module with Inches, Millimeters, Degrees, Radians
- [ ] Implement arithmetic ops (Add, Sub, Mul, Div) for each type
- [ ] Implement conversions (From/Into) between unit pairs
- [ ] Add helper methods (new, to_mm, to_radians, etc.)
- [ ] Derive Component, Reflect for Bevy integration
- [ ] Add Display implementations for debugging
- [ ] Update MortiseTenonParams to use typed units
- [ ] Update EGUI code to use .0 field access
- [ ] Add unit tests for conversions and arithmetic
- [ ] (Optional) Add conversion helpers for Board migration

### Sample File Structure

```
src/
├── main.rs
├── units.rs          # New: Inches, Degrees, etc.
├── joints/
│   ├── mod.rs
│   ├── mortise_tenon.rs  # Update to use Inches/Degrees
│   └── params.rs
└── ui/
    └── joint_editor.rs    # Update sliders to use .0
```

---

## Sources

- [uom - Rust](https://docs.rs/uom/latest/uom/)
- [uom - crates.io](https://crates.io/crates/uom)
- [GitHub - iliekturtles/uom](https://github.com/iliekturtles/uom)
- [Rapier Physics with Units of Measurement](https://rodneylab.com/rapier-physics-with-units-of-measurement/)
- [dimensioned - GitHub](https://github.com/paholg/dimensioned)
- [dimensioned - crates.io](https://crates.io/crates/dimensioned/)
- [Newtype - Rust Design Patterns](https://rust-unofficial.github.io/patterns/patterns/behavioural/newtype.html)
- [Bevy Math Documentation](https://docs.rs/bevy/latest/bevy/math/)
- [egui Slider Documentation](https://docs.rs/egui/latest/egui/widgets/struct.Slider.html)
