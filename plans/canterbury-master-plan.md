# Canterbury Master Development Plan

**3D Furniture Sketcher for Woodworkers**

Built with Bevy 0.17, bevy_egui 0.38, bevy_panorbit_camera 0.33

---

## Table of Contents

1. [Project Overview](#project-overview)
2. [Architecture Decisions](#architecture-decisions)
3. [UI/UX Design](#uiux-design)
4. [Joinery System](#joinery-system)
5. [Router Bit System](#router-bit-system)
6. [Units System](#units-system)
7. [Camera System](#camera-system)
8. [Implementation Roadmap](#implementation-roadmap)
9. [Technical Dependencies](#technical-dependencies)

---

## Project Overview

Canterbury is a 3D furniture design tool for woodworkers that allows them to:
- Design furniture with accurate board dimensions (in inches or mm)
- Apply realistic wood species with procedural grain textures
- Create woodworking joints (mortise & tenon, dovetails, etc.)
- Apply router bit profiles for decorative edges
- Generate cut lists and materials estimates
- Export designs for project planning

**Target Audience**: Woodworkers (hobbyists to professionals) - not software engineers. UI must be intuitive and visually clear.

---

## Architecture Decisions

### Core Rendering Strategy: Non-Destructive Overlay Meshes ✅

**Decision**: Use overlay meshes instead of CSG boolean operations for all modifications (joints, router profiles).

**Architecture**:
```
Board Entity (pristine, never modified)
├── Original Mesh3d (base cuboid - remains intact)
├── ConnectedJoints component (references)
│
Joint Entity 1 (child, overlapping mesh)
├── Joint component (data)
├── JointCutMesh (dark overlay to appear as cut)
├── MeshMaterial3d (very dark material)
├── Transform (positioned at joint location)
├── Collider (Rapier - for selection)
└── Parent(board_entity)

Router Profile Entity 1 (child, overlapping mesh)
├── RouterProfile component
├── Mesh3d (profile geometry)
├── MeshMaterial3d (wood-colored, same as parent)
├── Transform (positioned at edge)
└── Parent(board_entity)
```

**Benefits**:
- Board base mesh never modified (fully reversible)
- Instant creation/deletion (no mesh recalculation)
- Joints and router profiles completely independent
- Easy undo/redo support
- Simpler than CSG (no boolean library needed)

**Trade-offs**:
- Overlapping meshes require careful material setup (dark for joints, matching for router bits)
- Need to ensure visual realism (joints appear as "cut-away" space, not solid dark objects)

---

## UI/UX Design

### Layout: Side Panel Architecture

```
┌──────────────┬────────────────────────────┬─────────────────┐
│  Left Panel  │                            │  Right Panel    │
│  (Tools &    │    3D Viewport             │  (Properties &  │
│   Library)   │    (Central Area)          │   Info)         │
│              │                            │                 │
│  ▼ Router    │                            │  ▼ Board        │
│    Bits      │                            │    Dimensions   │
│  ▼ Joints    │    [Wood visualization]    │  ▼ Joint        │
│  ▼ Wood      │                            │    Parameters   │
│    Species   │                            │  ▼ Project      │
│  ▼ Boards    │                            │    Info         │
│              │                            │  ▼ Settings     │
└──────────────┴────────────────────────────┴─────────────────┘
```

**Workflow**: Select from left → View in center → Adjust on right

**Technical**:
- `egui::SidePanel::left()` - **300px default** (balanced), resizable 200-400px ✅
- `egui::SidePanel::right()` - **300px default** (balanced), resizable 200-400px ✅
- `egui::CentralPanel::default()` - transparent (3D viewport shows through)
- **NO egui_dock** - built-in panels sufficient, simpler to maintain

### Left Panel: Tools & Libraries

All sections collapsible with `ui.collapsing()`:

1. **Router Bits** (collapsed by default)
   - Search box
   - Roundover, Chamfer, Cove, Ogee, Beading profiles
   - Click to select → parameters appear in right panel

2. **Joints** (collapsed by default)
   - Filter dropdown: All, Strong, Decorative, Beginner-Friendly
   - Mortise & Tenon, Dovetail (through/half-blind), Box Joint, Dado, Lap, Miter, Butt
   - Click to select → parameters appear in right panel

3. **Wood Species** (OPEN by default) ✅
   - Filter dropdown: All, Beginner-Friendly, Hardwood, Softwood, Exotic, Affordable
   - Search box
   - **Grid layout with color swatches** (confirmed - more visual than horizontal buttons)
   - "Show Details" toggle (shows Janka, cost, workability)

4. **Board Manager** (OPEN by default)
   - "+ New Board" button
   - **Detailed format**: Board name, species, dimensions on separate line, board feet (confirmed)
   - Click to select, right-click for context menu (Duplicate, Delete, Rename)
   - Keyboard: Tab/Shift+Tab to cycle, Delete to remove

### Right Panel: Properties & Information

Context-sensitive sections:

1. **Joint Parameters** (only when joint selected)
   - Sliders for joint-specific parameters (thickness, depth, count, angles)
   - Checkboxes for options (center automatically, show construction lines)
   - "Apply to Selected Edge" button

2. **Board Dimensions** (OPEN by default)
   - Board name and species
   - Length, Width, Thickness sliders
   - Auto-calculated: Board Feet, Weight, Est. Cost

3. **Project Information** (collapsed by default)
   - Totals: boards count, board feet, weight, cost
   - Cut list (expandable)
   - Materials list (expandable)
   - Export to PDF button

4. **Settings** (collapsed by default)
   - Units toggle (Inches/Millimeters)
   - Display toggles (grid, ground plane, dimensions)
   - Camera sensitivity slider
   - Reset buttons

### Keyboard Shortcuts

```
Camera & Navigation:
  Mouse Drag      - Orbit camera (bevy_panorbit)
  Scroll Wheel    - Zoom
  W/A/S/D         - Move board
  Q/E             - Move board up/down
  Arrow Keys      - Rotate board

Board Management:
  Ctrl+N          - New board
  Ctrl+D          - Duplicate selected
  Delete          - Delete selected
  Tab/Shift+Tab   - Cycle through boards

UI:
  [ / ]           - Toggle left panel
  ; / '           - Toggle right panel
  Ctrl+F          - Focus search
  Esc             - Clear selection
  F1              - Help/shortcuts
```

### State Persistence

**UiState Resource**:
```rust
#[derive(Resource, Default, Serialize, Deserialize)]
pub struct UiState {
    // Panel visibility/sizes
    left_panel_open: bool,
    right_panel_open: bool,
    left_panel_width: f32,
    right_panel_width: f32,

    // Section states
    router_bits_open: bool,
    joints_open: bool,
    wood_species_open: bool,
    boards_open: bool,
    // ... etc

    // Settings
    units: Units,
    show_grid: bool,
    show_ground_plane: bool,
    camera_sensitivity: f32,

    // Selection
    selected_board_id: Option<Entity>,
    selected_joint_type: Option<JointType>,
    selected_router_bit: Option<RouterBitType>,
}
```

Save to `~/.config/canterbury/ui_state.ron` on close, load on startup.

---

## Joinery System

### Module Structure

```
src/joinery/
├── mod.rs                # Re-exports
├── joint_type.rs         # JointType enum
├── parameters.rs         # Parameter structs
├── application.rs        # Selection & application logic
├── geometry/
│   ├── mod.rs
│   ├── mesh_builder.rs   # Overlay mesh helpers
│   ├── butt_joint.rs
│   ├── mortise_tenon.rs
│   ├── dovetail.rs
│   ├── box_joint.rs
│   ├── lap_joint.rs
│   ├── dado.rs
│   └── miter.rs
├── detection.rs          # Auto-detection of joint opportunities
└── strength.rs           # Strength calculations (stretch goal)
```

### Core Types

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JointType {
    Butt,
    MortiseTenon,
    Dovetail,
    BoxJoint,
    LapJoint,
    Dado,
    Miter,
}

#[derive(Component, Clone)]
#[component(on_remove = on_joint_removed)]
pub struct Joint {
    pub joint_type: JointType,
    pub board_a: Entity,
    pub board_b: Entity,
    pub parameters: JointParameters,
    pub transform: Transform,
}

#[derive(Component, Default)]
pub struct ConnectedJoints(pub Vec<Entity>);
```

### Joint Geometry Trait

```rust
pub trait JointGeometry {
    /// Generate overlay mesh for board A (appears as cut)
    fn generate_overlay_a(&self, joint: &Joint, board_a: &Board) -> Mesh;

    /// Generate overlay mesh for board B (appears as cut)
    fn generate_overlay_b(&self, joint: &Joint, board_b: &Board) -> Mesh;

    /// Generate ghost visualization mesh (optional, 'G' key toggle)
    fn generate_ghost_mesh(&self, joint: &Joint) -> Option<Mesh>;

    /// Get default parameters for this joint type
    fn default_params(&self, board_a: &Board, board_b: &Board) -> JointParameters;
}
```

### Visual Techniques for "Invisible" Cuts

```rust
fn create_joint_cut_material(wood_species: WoodSpecies) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(0.05, 0.05, 0.05),  // Very dark
        perceptual_roughness: wood_species.roughness(),  // Match parent
        metallic: 0.0,
        ..default()
    }
}
```

**Techniques**:
1. Very dark base color (0.05, 0.05, 0.05)
2. Match PBR properties to parent wood (roughness, metallic)
3. Position overlay slightly inward (0.01 units) to avoid z-fighting
4. Let mesh cast shadows into "cavity" for depth
5. Use Rapier colliders for selection (works even when visually "empty")

---

## Router Bit System

### Module Structure (Phase 6+)

```
src/router_bits/
├── mod.rs
├── bit_types.rs          # Roundover, Chamfer, Cove, Ogee, Beading
└── bit_profiles.rs       # 2D parametric curves
```

### Core Concept

Router bits use **overlay meshes** with **wood-colored materials** (vs joints which use dark materials).

```rust
Router Profile Entity (child of board)
├── RouterProfile component
├── Mesh3d (2D profile extruded along edge)
├── MeshMaterial3d (same wood as parent board)
├── Transform (positioned at board edge)
└── Parent(board_entity)
```

**Unified System**: Both joints and router bits use overlay meshes, completely independent of each other.

---

## Units System

### Custom Newtype Wrapper (Zero Dependencies) ✅

**Decision**: Build custom units types instead of using `uom` or `dimensioned`.

**Rationale**:
- Perfect EGUI integration (direct `.0` field access)
- Zero compile-time overhead
- Full Bevy Component/Reflect support
- Simpler than external libraries

```rust
#[derive(Debug, Clone, Copy, PartialEq, Component, Reflect)]
pub struct Inches(pub f32);

#[derive(Debug, Clone, Copy, PartialEq, Component, Reflect)]
pub struct Millimeters(pub f32);

#[derive(Debug, Clone, Copy, PartialEq, Component, Reflect)]
pub struct Degrees(pub f32);

#[derive(Debug, Clone, Copy, PartialEq, Component, Reflect)]
pub struct Radians(pub f32);
```

**Implementation**: Includes arithmetic ops (Add, Sub, Mul, Div), conversions (From/Into), helpers (to_bevy_units(), normalize()), Display traits.

**EGUI Integration**:
```rust
ui.add(egui::Slider::new(&mut params.tenon_thickness.0, 0.25..=2.0)
    .suffix(" in"));
```

---

## Camera System

### bevy_panorbit_camera ✅

**Replaced custom orbit camera** with `bevy_panorbit_camera v0.33`.

**Features**:
- Left mouse drag: Orbit
- Right/middle mouse drag: Pan
- Scroll wheel: Zoom
- Built-in egui integration (camera doesn't move when using UI)
- Touch support

**Setup**:
```rust
.add_plugins(PanOrbitCameraPlugin)

commands.spawn((
    Camera3d::default(),
    Transform::from_xyz(-50.0, 30.0, 80.0).looking_at(Vec3::ZERO, Vec3::Y),
    PanOrbitCamera::default(),
));
```

---

## Implementation Roadmap

### Phase 0: Foundation (COMPLETED)
- [x] Camera system (bevy_panorbit_camera)
- [x] Units library decision (custom newtype wrapper)
- [x] Rendering strategy (non-destructive overlay meshes)

### Phase 1: UI Restructure (Week 1) - PRIORITY ✅
- [ ] Create `src/ui/` module structure
- [ ] Create `UiState` resource (default units: **Inches**)
- [ ] Implement left/right panel layout (**300px default**, balanced)
- [ ] Move existing UI to `ui/sections/board_dimensions.rs`
- [ ] Move wood species to left panel (collapsible)
- [ ] Move board dimensions to right panel

**Milestone**: New layout working, feature parity with current version

### Phase 2: Multi-Board Support (Week 2) - PRIORITY ✅
- [ ] Create `src/units.rs` with Inches, Millimeters, Degrees, Radians
- [ ] Update Board component to support multiple boards
- [ ] Create `ui/sections/board_manager.rs` (**detailed format** confirmed)
- [ ] Implement board selection system
- [ ] Add keyboard shortcuts (Tab, Ctrl+N, Ctrl+D, Delete)
- [ ] Add weight/cost calculations to Board Dimensions

**Milestone**: Can create, select, manage multiple boards

### Phase 3: Enhanced Wood Species UI ✅ COMPLETED
- [x] Create `ui/components/wood_grid.rs`
- [x] Implement **grid layout with color swatches** (3-column layout)
- [x] Add filter dropdown (All, Beginner-Friendly, Hardwood, Softwood, Exotic, Affordable)
- [x] Add search box
- [x] Add "Show Details" toggle (shows Janka, cost, workability)

**Milestone**: Visual, filterable wood selection ✅

### Phase 3.5: Interactive Board Selection ✅ COMPLETED
**Added between Phase 3 and Phase 4 - not in original plan**

Features implemented:
- [x] Mouse-based board hover detection using ray casting
- [x] Visual hover feedback (yellow outline via gizmos)
- [x] Click-to-select board functionality
- [x] Visual selection feedback (white outline via gizmos)
- [x] Ray-AABB intersection testing for accurate picking
- [x] Board outline rendering system (12 edges per board)

**Technical Implementation**:
- `HoveredBoard` marker component
- `board_hover_system()` - ray casting from camera through cursor
- `board_click_system()` - left-click selection
- `draw_board_outlines()` - gizmo rendering for visual feedback
- Ray-box intersection using board dimensions (not mesh AABB)

**Milestone**: Interactive board selection without keyboard ✅

### Phase 3.6: Viewport Controls ✅ COMPLETED
**UI enhancement for camera and lighting control**

Features implemented:
- [x] Viewport overlay widget (bottom-right corner)
- [x] Camera position display (X, Y, Z)
- [x] Camera distance from origin display
- [x] Camera focus point controls (X, Y, Z sliders) - **Known Issue: values snap back**
- [x] Main light (directional) controls - intensity and angle
- [x] Fill light (point) controls - intensity and position
- [x] Reset camera button
- [x] Collapsible window interface

**Technical Implementation**:
- `ui/components/viewport_overlay.rs`
- `MainLight` and `FillLight` marker components
- egui Window positioned in bottom-right
- Real-time slider updates for all controls

**Known Issue**:
- Camera focus point sliders change the value but it snaps back to (0,0,0)
- bevy_panorbit_camera appears to override manual focus changes
- Workaround: Use middle-mouse pan for camera positioning

**Milestone**: Full viewport controls with minor camera focus limitation ✅

### Phase 3.7: Board Transform Controls ✅ COMPLETED
**Mouse-based board manipulation without keyboard**

Features implemented:
- [x] Board transform controls widget (bottom-left corner)
- [x] Position sliders (X, Y, Z) for moving selected board
- [x] Rotation sliders (X, Y, Z) in degrees for rotating selected board
- [x] Reset position & rotation button
- [x] Only visible when board is selected
- [x] Shows selected board name in header

**Technical Implementation**:
- `ui/components/board_controls.rs`
- Uses `Mut<Transform>` with `reborrow()` to avoid borrow conflicts
- Position ranges: X/Z: -50" to +50", Y: 0" to +50" (keeps boards above ground)
- Rotation ranges: -180° to +180° on all axes

**Milestone**: Complete mouse-based board control ✅

### Phase 4: Project Information (Week 4)
- [ ] Create `ui/sections/project_info.rs`
- [ ] Calculate totals (board feet, weight, cost)
- [ ] Generate cut list
- [ ] Generate materials list
- [ ] Add export functionality (text initially, PDF later)

**Milestone**: Project summaries and export

### Phase 5: Settings & Persistence (Week 5)
- [ ] Create `ui/sections/settings.rs`
- [ ] Implement units toggle (**default: Inches** confirmed) ✅
- [ ] Add display toggles (grid, ground plane)
- [ ] Implement state persistence (save/load UiState)
- [ ] Add keyboard shortcuts for panel toggling

**Milestone**: Full settings and persistence

### Phase 6: Joinery Foundation (Week 6)
- [ ] Add Rapier physics dependency
- [ ] Create `src/joinery/` module structure
- [ ] Implement Joint component and ConnectedJoints
- [ ] Create JointType enum
- [ ] Implement dark material generation for overlays
- [ ] Create `ui/sections/joints.rs` selector

**Milestone**: Joint system foundation ready

### Phase 7: Basic Joints (Week 7-8)
- [ ] Implement JointGeometry trait
- [ ] Build butt joint (proof-of-concept)
- [ ] Implement mortise & tenon
- [ ] Implement dado/groove
- [ ] Implement lap joint
- [ ] Create `ui/sections/joint_params.rs` editor

**Milestone**: Basic joints functional with overlay meshes

### Phase 8: Advanced Joints (Week 9-10)
- [ ] Implement box/finger joints
- [ ] Implement dovetail joints (most complex)
- [ ] Implement miter joints
- [ ] Add ghost mesh visualization system ('G' key toggle)
- [ ] Add parameter validation

**Milestone**: All joint types implemented

### Phase 9: Joint Auto-Detection (Week 11)
- [ ] Proximity detection between boards
- [ ] Orientation analysis (T, L, flat)
- [ ] Joint type suggestions with confidence scoring
- [ ] Visual suggestion indicators

**Milestone**: Smart joint suggestions

### Phase 10: Router Bits (Week 12-13)
- [ ] Create `src/router_bits/` module
- [ ] Define router bit types and profiles
- [ ] Create `ui/sections/router_bits.rs` browser
- [ ] Implement profile preview icons
- [ ] Implement edge selection
- [ ] Generate overlay meshes (wood-colored)

**Milestone**: Router bit system functional

### Phase 11+: Polish & Stretch Goals
- [ ] Strength calculations for joints
- [ ] Undo/redo system
- [ ] Joint library presets
- [ ] Export CNC toolpaths
- [ ] Export cut diagrams

---

## Technical Dependencies

### Current Dependencies
```toml
[dependencies]
bevy = "0.17"
bevy_egui = "0.38"
bevy_panorbit_camera = "0.33"
noise = "0.9"
```

### To Add in Phases

**Phase 5** (Persistence):
```toml
serde = { version = "1.0", features = ["derive"] }
ron = "0.8"
```

**Phase 6** (Joinery):
```toml
bevy_rapier3d = "0.29"
```

**Phase 8** (Visual Polish):
```toml
bevy_mod_outline = "0.9"  # Optional, for selection highlighting
```

**NOT NEEDED**:
- ❌ `csgrs` - Non-destructive approach eliminates CSG boolean operations
- ❌ `egui_dock` - Built-in panels sufficient
- ❌ `uom` or `dimensioned` - Custom units wrapper is simpler

---

## Code Organization

### Final Structure

```
src/
├── main.rs
├── units.rs              # Inches, Millimeters, Degrees, Radians
├── ui/
│   ├── mod.rs
│   ├── state.rs
│   ├── panels/
│   │   ├── mod.rs
│   │   ├── left_panel.rs
│   │   └── right_panel.rs
│   ├── sections/
│   │   ├── mod.rs
│   │   ├── router_bits.rs
│   │   ├── joints.rs
│   │   ├── wood_species.rs
│   │   ├── board_manager.rs
│   │   ├── board_dimensions.rs
│   │   ├── joint_params.rs
│   │   ├── project_info.rs
│   │   └── settings.rs
│   └── components/
│       ├── mod.rs                ✅
│       ├── wood_grid.rs          ✅ (grid layout with color swatches)
│       ├── viewport_overlay.rs   ✅ (camera & lighting controls)
│       ├── board_controls.rs     ✅ (board transform controls)
│       ├── dimension_slider.rs   (future)
│       └── board_list_item.rs    (future)
├── wood_definitions/
│   ├── mod.rs
│   ├── wood_species.rs
│   └── texture.rs
├── joinery/
│   ├── mod.rs
│   ├── joint_type.rs
│   ├── parameters.rs
│   ├── application.rs
│   ├── geometry/
│   │   ├── mod.rs
│   │   ├── mesh_builder.rs
│   │   ├── butt_joint.rs
│   │   ├── mortise_tenon.rs
│   │   ├── dovetail.rs
│   │   ├── box_joint.rs
│   │   ├── lap_joint.rs
│   │   ├── dado.rs
│   │   └── miter.rs
│   ├── detection.rs
│   └── strength.rs
└── router_bits/
    ├── mod.rs
    ├── bit_types.rs
    └── bit_profiles.rs
```

---

## Design Principles

### For Woodworkers
1. **Visual over textual**: Color swatches for wood, icons for profiles
2. **Clear labels**: "Length" not "L", "Mortise & Tenon" not "M&T"
3. **Large targets**: Buttons 30px+ tall, easy to click
4. **Forgiving**: Undo support, non-destructive operations
5. **Informative tooltips**: Explain technical terms on hover

### For Developers
1. **Module isolation**: Each feature area is independent
2. **Reusable components**: UI helpers, geometry generators
3. **Type safety**: Units system prevents dimension errors
4. **ECS patterns**: Follow Bevy best practices
5. **Performance first**: Profile before optimizing, but design for scale

---

## Success Criteria

**Phase 1-5** (UI/UX):
- [x] Camera system operational (bevy_panorbit_camera)
- [x] Side panel layout implemented (300px balanced panels)
- [x] Multi-board management works (create, select, delete, duplicate)
- [x] Wood species grid is visual and filterable (3-column grid with swatches)
- [x] Interactive board selection (hover + click with visual outlines)
- [x] Viewport controls (camera + lighting controls widget)
- [x] Board transform controls (mouse-based position/rotation)
- [ ] Project information calculates correctly (Phase 4)
- [ ] Settings persist between sessions (Phase 5)

**Phase 6-9** (Joinery):
- [x] Rendering strategy confirmed (overlay meshes)
- [x] Units system selected (custom wrapper)
- [ ] All 7 joint types functional
- [ ] Joints visually appear as "cuts"
- [ ] Joint parameters adjustable via UI
- [ ] Selection works via Rapier raycasting

**Phase 10+** (Router Bits & Polish):
- [ ] Router bit profiles apply to edges
- [ ] Router bits and joints work together
- [ ] Export functionality operational
- [ ] Auto-detection suggests joints intelligently

---

## Router Bit System - Detailed Technical Plan

### Overview
Decorative edge profiling system using **non-destructive overlay meshes** (same pattern as joints). Users select board edges and apply router bit profiles that appear as wood-colored decorative shapes.

### Key Design Decisions ✅

1. **Profile Representation**: 2D parametric curves (Vec<Vec2>)
   - Simple mathematical definitions (arcs, lines)
   - Easy to parameterize (radius, depth, angle)
   - No external dependencies

2. **Rendering Strategy**: Non-destructive overlay meshes (matches joints)
   - Board base mesh NEVER modified (stays pristine cuboid)
   - Profile adds wood-colored overlay mesh as child entity
   - Perfectly compatible with joint system

3. **2D Preview**: egui custom painting with Painter API
   - Cross-section views in UI panels
   - Show dimensions on profile diagrams
   - Update in real-time as parameters change

4. **Edge Selection**: Ray-to-edge distance calculation
   - Hover highlights nearest edge (yellow outline)
   - Click to select, apply preview (semi-transparent)
   - Confirm to create permanent overlay entity

5. **MVP Scope**: 5 common profiles
   - Roundover (most common)
   - Chamfer (simple angle)
   - Cove (concave curve)
   - Ogee (S-curve, decorative)
   - Beading (half-round)

### Architecture

**Entity Structure**:
```rust
Board Entity (pristine cuboid - NEVER modified)
├── Original Mesh3d (base cuboid, stays intact)
├── RouteredEdges component (tracks which edges have profiles)
│
Router Profile Entity 1 (child, overlapping mesh)
├── RouterProfile component (profile_type, edge_id, parameters)
├── Mesh3d (profile geometry - wood-colored overlay)
├── MeshMaterial3d (SAME wood material as parent board)
├── Transform (positioned at board edge)
└── Parent(board_entity)
```

**Perfect Integration with Joints**:
- Joints: Dark overlay meshes (appear as cuts)
- Router profiles: Wood-colored overlay meshes (decorative edges)
- Both use same parent-child entity pattern
- Both fully independent and non-destructive
- Can apply router profile to edge that also has joint - **no conflicts!**

### Profile Representation

**2D Parametric Curves**:
```rust
#[derive(Debug, Clone)]
pub struct ProfileCurve {
    pub points: Vec<Vec2>,  // Sampled points defining profile shape
    pub params: ProfileParams,
}

#[derive(Debug, Clone)]
pub enum ProfileParams {
    Roundover { radius: Inches },
    Chamfer { depth: Inches, angle: Degrees },
    Cove { radius: Inches, depth: Inches },
    Ogee { upper_radius: Inches, lower_radius: Inches },
    Beading { radius: Inches },
}
```

**Mathematical Definitions** (5 profiles):

1. **Roundover** (quarter-circle arc):
   ```rust
   fn generate_roundover(radius: f32, sampling: u32) -> Vec<Vec2> {
       // Start at origin (0, 0)
       // Arc from 0° to 90°: x = R(1-cos(t)), y = R·sin(t)
       // 16-32 sample points sufficient for smooth curve
   }
   ```

2. **Chamfer** (simple 45° or custom angle):
   ```rust
   fn generate_chamfer(depth: f32, angle: f32) -> Vec<Vec2> {
       // Just 3 points: (0,0), (depth·tan(angle), 0), (0, depth)
       // Extremely simple - straight line bevel
   }
   ```

3. **Cove** (concave quarter-circle):
   ```rust
   fn generate_cove(radius: f32, depth: f32) -> Vec<Vec2> {
       // Inverse of roundover
       // Arc curves inward: x = R·sin(t), y = R(1-cos(t))
   }
   ```

4. **Ogee** (S-curve, two connected arcs):
   ```rust
   fn generate_ogee(upper_r: f32, lower_r: f32) -> Vec<Vec2> {
       // Upper convex arc + lower concave arc
       // Most complex profile - ~48 sample points
   }
   ```

5. **Beading** (semicircle):
   ```rust
   fn generate_beading(radius: f32) -> Vec<Vec2> {
       // Half-circle from 0° to 180°
       // Creates rounded decorative edge
   }
   ```

### Mesh Generation - Linear Extrusion

**Extrude 2D profile along board edge**:
```rust
pub fn extrude_profile_along_edge(
    profile: &ProfileCurve,
    edge_start: Vec3,
    edge_end: Vec3,
    segments: u32,  // Length divisions (24-48 typical)
) -> Mesh {
    // 1. Calculate edge direction and perpendicular axes
    let edge_dir = (edge_end - edge_start).normalize();
    let profile_x = edge_dir.cross(Vec3::Y).normalize();
    let profile_y = Vec3::Y.cross(edge_dir).normalize();

    // 2. Generate vertex ring at each segment
    for seg in 0..=segments {
        let t = seg as f32 / segments as f32;
        let position_along_edge = edge_start + (edge_end - edge_start) * t;

        for profile_point in &profile.points {
            let vertex = position_along_edge
                + profile_x * profile_point.x
                + profile_y * profile_point.y;
            positions.push([vertex.x, vertex.y, vertex.z]);
        }
    }

    // 3. Generate triangles connecting rings
    // Standard cylinder-like triangle strip

    mesh
}
```

**Triangle Count Analysis** (performance check):
- Chamfer: 2 profile points × 48 segments × 2 triangles = **~96 triangles**
- Roundover: 16 profile points × 48 segments × 2 = **~1,536 triangles**
- Ogee: 40 profile points × 48 segments × 2 = **~3,840 triangles**

**Conclusion**: No performance issues! Bevy handles millions of triangles. Max profile uses <0.001% of capacity.

### 2D Profile Preview in UI

**Use egui Painter API for cross-section diagrams**:
```rust
fn draw_profile_preview(
    ui: &mut egui::Ui,
    profile: &ProfileCurve,
    preview_size: f32,  // 200-300px typical
) {
    let (response, painter) = ui.allocate_painter(
        egui::Vec2::new(preview_size, preview_size),
        egui::Sense::hover(),
    );

    let rect = response.rect;
    let offset = rect.min;

    // Transform profile points to screen space
    let scale = preview_size / profile.bounds().max.y;
    let screen_points: Vec<egui::Pos2> = profile.points.iter()
        .map(|p| offset + egui::vec2(p.x * scale, preview_size - p.y * scale))
        .collect();

    // Draw profile outline (wood color)
    painter.add(egui::Shape::line(
        screen_points,
        egui::Stroke::new(2.0, egui::Color32::from_rgb(200, 100, 50)),
    ));

    // Draw dimension lines (optional)
    // Draw radius indicators (for roundover/cove)
}
```

**Where to show**:
- Left panel: Router Bits browser (grid of profile icons with cross-sections)
- Right panel: Selected profile parameters + live preview updates

### Edge Selection Mechanism

**Cuboid has 12 edges** (4 length edges, 4 width edges, 4 thickness edges):
```rust
#[derive(Component, Debug, Clone, Copy)]
pub struct EdgeId {
    pub board_entity: Entity,
    pub edge_index: u8,  // 0-11 for cuboid
}

const CUBOID_EDGES: [(Vec3, Vec3); 12] = [
    // 4 length edges (along X-axis)
    (Vec3::new(-L/2, -T/2, -W/2), Vec3::new(L/2, -T/2, -W/2)),  // bottom-front
    (Vec3::new(-L/2, -T/2,  W/2), Vec3::new(L/2, -T/2,  W/2)),  // bottom-back
    (Vec3::new(-L/2,  T/2, -W/2), Vec3::new(L/2,  T/2, -W/2)),  // top-front
    (Vec3::new(-L/2,  T/2,  W/2), Vec3::new(L/2,  T/2,  W/2)),  // top-back
    // ... 8 more edges
];
```

**Ray-to-Edge Distance** (for hover detection):
```rust
fn ray_to_segment_distance(
    ray_origin: Vec3,
    ray_dir: Vec3,
    segment_start: Vec3,
    segment_end: Vec3,
) -> f32 {
    // Standard line-to-line distance calculation
    // Returns minimum distance between ray and edge segment
    // Used to find which edge cursor is hovering over
}

fn edge_hover_system(
    camera: Query<(&Camera, &GlobalTransform)>,
    boards: Query<(Entity, &Transform, &Board)>,
    windows: Query<&Window>,
    mut gizmos: Gizmos,  // For visual feedback
) {
    // Get cursor ray
    let ray = camera.viewport_to_world(cursor_pos);

    // Find closest edge to cursor
    let mut closest_edge = None;
    let mut min_distance = f32::MAX;

    for (entity, transform, board) in boards.iter() {
        for (edge_index, (start, end)) in CUBOID_EDGES.iter().enumerate() {
            // Transform edge to world space
            let world_start = transform.transform_point(*start);
            let world_end = transform.transform_point(*end);

            let distance = ray_to_segment_distance(ray.origin, ray.direction, world_start, world_end);

            if distance < 2.0 && distance < min_distance {  // 2 inch threshold
                min_distance = distance;
                closest_edge = Some((entity, edge_index as u8));
            }
        }
    }

    // Highlight closest edge with yellow gizmo
    if let Some((entity, edge_idx)) = closest_edge {
        gizmos.line(world_start, world_end, Color::YELLOW);
    }
}
```

### Router Bit Library UI

**Left Panel Section** (collapsed by default):
```
▼ Router Bits
  Search: [_____________]

  Grid of profile types (visual cross-sections):
  ┌─────┬─────┬─────┐
  │  ╭─ │  ╱  │  ╮  │
  │  │  │     │  ╰─ │  (Simple ASCII art)
  └─────┴─────┴─────┘
  Round Cham  Cove

  ○ Roundover
    • 1/8" radius
    • 1/4" radius  ← Click selects this
    • 3/8" radius

  ○ Chamfer (22.5°, 45°)
  ○ Cove
  ○ Ogee
  ○ Beading
```

**Right Panel** (when router bit selected):
```
▼ Router Bit Parameters
  Profile: Roundover

  [Cross-section preview diagram - 200×200px]

  Radius:
  [======○=========] 0.25"

  Edge Segments (quality):
  [=========○======] 48

  Preview on edge: Edge #3 (top-front)

  [Apply to Edge]  [Cancel]
```

**Complete Workflow**:
1. User clicks "Router Bits" in left panel (expands)
2. Browses profiles, clicks "1/4 inch Roundover"
3. Right panel shows parameters + cross-section preview
4. User hovers mouse over board edge → edge highlights yellow
5. User clicks edge → semi-transparent blue preview appears
6. User adjusts radius slider → preview updates in real-time
7. User clicks "Apply" → creates permanent RouterProfile entity with wood-colored overlay mesh

### Joint Interaction Policy

**Question**: Can router profile be applied to edge that has a joint?

**Answer**: YES - no restrictions!
- Joints and router profiles are independent overlay meshes
- Both are child entities of the board
- Router profile adds decorative edge shape (wood-colored)
- Joint adds structural cut (dark-colored)
- Visual result: Decorative edge with joint cut visible
- Example: Mortise joint on board end + roundover on same edge = functional + decorative

**Rendering order**:
1. Board base mesh (wood texture, pristine)
2. Joint overlay meshes (dark, appear as cuts)
3. Router profile overlay meshes (wood-colored, decorative)

All three layers render correctly with depth testing - no z-fighting.

### Implementation Phases

**Phase 10A: Router Bit Foundation** (~2 days, 16 hours)
- [ ] Create `src/router_bits/mod.rs` module
- [ ] Define `ProfileCurve`, `ProfileParams`, `RouterProfile` component
- [ ] Implement 5 profile generation functions (parametric math)
- [ ] Create `RouteredEdges` component (track which edges have profiles)
- [ ] Add edge ID constants for cuboid (12 edges)

**Phase 10B: Edge Selection System** (~1.5 days, 12 hours)
- [ ] Implement `ray_to_segment_distance` function
- [ ] Create `edge_hover_system` with yellow highlight gizmos
- [ ] Add edge click detection (select edge)
- [ ] Store selected edge in resource/component

**Phase 10C: Mesh Extrusion** (~1 day, 8 hours)
- [ ] Implement `extrude_profile_along_edge` function
- [ ] Generate vertices along edge path
- [ ] Create triangle indices (strip pattern)
- [ ] Calculate normals and UVs
- [ ] Test with simple chamfer profile first

**Phase 10D: UI Integration** (~1 day, 8 hours)
- [ ] Create router bit browser in left panel
- [ ] Implement profile parameter editor in right panel
- [ ] Add egui cross-section preview rendering
- [ ] Wire up "Apply to Edge" button
- [ ] Add preview mode (semi-transparent before apply)

**Phase 10E: Polish & Testing** (~0.5 days, 4 hours)
- [ ] Test all 5 profiles on all 12 edge types
- [ ] Verify router + joint combination works
- [ ] Add material matching (same wood as parent board)
- [ ] Performance test with multiple profiles
- [ ] Add remove/edit profile functionality

**Total Implementation Time**: ~5 days (40 hours)

**Complexity**: ~40% of joinery system complexity
- Simpler because: single board operation, no structural constraints, basic linear extrusion
- Similar to joints: overlay mesh pattern, parameter UI, selection system

### Performance Expectations

**Triangle Budget per Profile**:
- Simple (Chamfer): ~96 triangles
- Medium (Roundover, Cove, Beading): ~1,536 triangles
- Complex (Ogee): ~3,840 triangles

**Worst Case Scenario**:
- 10 boards × 4 edges each × 3,840 triangles = 153,600 triangles
- Bevy supports 500+ million triangles
- Router profiles use **0.03%** of capacity
- **Conclusion: Zero performance concerns**

**Mesh Caching Strategy**:
- Cache generated meshes by (profile_type, params, edge_length)
- Reuse identical profiles
- Store in `RouterBitLibrary` resource
- Only regenerate when parameters change

### Success Criteria

**Phase 10 Complete When**:
- [x] Profile representation chosen (2D parametric curves)
- [x] Rendering strategy confirmed (non-destructive overlay meshes)
- [x] Performance verified (no issues - <4K triangles per profile)
- [x] Edge selection method designed (ray-to-edge distance)
- [x] 2D preview approach selected (egui custom painting)
- [x] Joint compatibility confirmed (fully compatible, no restrictions)
- [ ] All 5 profiles implemented and tested
- [ ] Edge selection works reliably (hover + click)
- [ ] Profiles apply to any of 12 board edges
- [ ] Router + joint combination renders correctly
- [ ] UI shows cross-section previews accurately

### Code Organization

```
src/
├── router_bits/
│   ├── mod.rs              # Re-exports
│   ├── profiles.rs         # ProfileCurve, parametric generation
│   ├── edge_selection.rs   # EdgeId, ray-to-segment, hover system
│   ├── extrusion.rs        # Mesh generation from profile curve
│   └── components.rs       # RouterProfile, RouteredEdges
├── ui/
│   └── sections/
│       ├── router_bits_browser.rs  # Left panel profile selection
│       └── router_params.rs        # Right panel parameters + preview
```

---

## Critical Files

**To Create**:
1. `src/units.rs`
2. `src/ui/mod.rs`
3. `src/ui/state.rs`
4. `src/ui/panels/left_panel.rs`
5. `src/ui/panels/right_panel.rs`
6. `src/joinery/mod.rs` (later)

**To Modify**:
1. `src/main.rs` - Add modules, restructure systems
2. `Cargo.toml` - Add dependencies as phases progress

---

## Additional Planning Documents

The following detailed planning documents have been created for upcoming features:

### Project Management & Persistence System
**Location**: `/Users/Brian/.claude/plans/nested-prancing-origami.md`

Comprehensive plan for project save/load functionality:
- Event-driven auto-save (500ms debounce on changes)
- RON file format with `.cby` extension
- Storage at `~/.canterbury/projects/`
- Project metadata (name, description, timestamps)
- File menu, project browser, and status bar UI
- 4 implementation phases (5A-5D) - estimated 1.5-2 weeks

**Key Decision**: Implement Phase 4 (Project Information) FIRST, then Phase 5 (Project Management)

### Undo/Redo System
**Location**: `/Users/Brian/.claude/plans/undo-redo-system.md`

Memento-based history system for all editing operations:
- Linear timeline approach (Ctrl+Z/Ctrl+Shift+Z)
- 200 action history limit with automatic pruning
- 11 undoable operation types (board CRUD, transforms, properties)
- Stable entity IDs for tracking across undo/redo
- Simple status bar UI showing history position
- 5 implementation phases - estimated 5-7 days

### Current Status Update
**Location**: `/Users/Brian/.claude/plans/canterbury-status-update.md`

Detailed status document tracking:
- Phases 0-3.7 completion status
- Interactive board selection implementation (Phase 3.5)
- Viewport controls implementation (Phase 3.6)
- Board transform controls implementation (Phase 3.7)
- Known issues (camera focus point reset)
- File structure and dependencies
- Recommendations for next phases

### MCP AI Integration System ⭐ PRIMARY GOAL
**Location**: `/Users/Brian/.claude/plans/mcp-ai-integration.md`

**This is the main goal of Canterbury** - Enable AI to create furniture from photos

Comprehensive plan for embedded MCP server:
- AI analyzes photos → generates furniture in Canterbury
- Embedded async MCP server (tokio + Bevy bridge)
- 8 MCP tools (create_board, templates, relative positioning, joinery suggestions)
- 3 furniture templates (chair, table, shelf) with customization
- Relative positioning API (attach boards to edges/faces)
- Joinery intelligence (suggest mortise-tenon, dovetails, etc.)
- 5 implementation phases (MCP-1 through MCP-5) - estimated 5 weeks

**Key Features**:
- User takes photo → AI creates complete furniture model
- Templates for common pieces (dining chair, table, bookshelf)
- Custom board-by-board creation for unique designs
- Moderate detail extraction (boards + joinery suggestions)
- Production-ready error handling and performance

---

## Technical Debt & Known Issues

1. **Camera Focus Point Reset** (Deferred - Medium Priority)
   - Camera focus point sliders in viewport controls work but values snap back to (0,0,0)
   - bevy_panorbit_camera appears to override manual focus changes
   - **Workaround**: Use middle-mouse pan (built into bevy_panorbit_camera)
   - May need custom camera solution or accept limitation

2. **Incomplete Board Manager** (Low Priority)
   - Board list exists but lacks right-click context menu
   - Missing: Rename functionality
   - Functional for current needs

3. **No State Persistence** (Phase 5)
   - UI state doesn't save between sessions
   - Board positions don't persist
   - Settings reset on app restart
   - **Solution**: Implement Phase 5 (Project Management & Persistence)

4. **No Undo/Redo** (Planned Feature)
   - All operations are currently destructive
   - **Solution**: Implement undo/redo system (separate plan created)

---

**Last Updated**: 2025-11-30
**Status**: Phases 0-3.7 complete (~40% of MVP), ready for Phase 4 or Phase 5
