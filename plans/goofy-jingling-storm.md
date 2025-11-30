# Plan: Joinery System Architecture for Canterbury

## Overview
Design and implement a comprehensive joinery system for the 3D furniture sketcher that supports multiple joint types with detailed 3D geometry, full configurability, and intelligent application methods.

## Core Requirements
- **Framework**: Extensible system supporting all common woodworking joints
- **Application**: Both manual selection and automatic detection when boards overlap
- **Rendering**: Detailed 3D geometry with accurate boolean operations
- **Configuration**: All joint parameters user-adjustable
- **Stretch Goal**: Strength calculations based on wood species

## System Architecture

### 1. Module Structure: `src/joinery/`

```
src/joinery/
├── mod.rs                    # Module root, re-exports
├── joint_type.rs             # Joint type enum and trait definitions
├── parameters.rs             # Joint parameter specifications
├── application.rs            # Joint application logic (user selection + auto-detection)
├── geometry/
│   ├── mod.rs               # Geometry generation module
│   ├── mesh_builder.rs      # Helper for building joint meshes
│   ├── boolean_ops.rs       # Boolean operations (cut, union, subtract)
│   ├── butt_joint.rs        # Butt joint geometry
│   ├── mortise_tenon.rs     # Mortise & tenon geometry
│   ├── dovetail.rs          # Dovetail geometry
│   ├── box_joint.rs         # Box/finger joint geometry
│   ├── lap_joint.rs         # Lap joint geometry
│   ├── dado.rs              # Dado/groove joint geometry
│   └── miter.rs             # Miter joint geometry
├── detection.rs             # Auto-detection of joint opportunities
└── strength.rs              # Strength analysis (stretch goal)
```

### 2. Core Data Types

#### Joint Type Enum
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
```

#### Joint Component (ECS Component)
**Design Decision**: Joints are **separate entities** that reference the boards they connect. This follows Bevy best practices for many-to-many relationships and matches patterns used in physics engines (like Rapier's joint system).

```rust
#[derive(Component, Clone)]
#[component(on_remove = on_joint_removed)]  // Component hook for cleanup
pub struct Joint {
    pub joint_type: JointType,
    pub board_a: Entity,           // First board entity
    pub board_b: Entity,           // Second board entity
    pub parameters: JointParameters,
    pub transform: Transform,       // Joint location/orientation in world space
    pub geometry_dirty: bool,       // Needs mesh regeneration
}

// Add to Board component for efficient O(1) joint lookups
#[derive(Component, Default)]
pub struct ConnectedJoints(pub Vec<Entity>);

// Component hook for cascade deletion
fn on_joint_removed(mut world: DeferredWorld, context: HookContext) {
    let joint_entity = context.entity;
    // Remove joint reference from both connected boards
    // (Implementation details in joinery/application.rs)
}
```

**Benefits of this approach**:
- Clean separation: Each joint is a queryable entity
- Efficient queries: `ConnectedJoints` allows O(1) lookup of all joints for a board
- Safe deletion: Component hooks handle cascade cleanup when boards are deleted
- Matches Bevy conventions: Similar to how physics joints reference rigid bodies
- User interaction friendly: Joints can be selected, modified, deleted independently

#### Joint Parameters
```rust
#[derive(Clone, Debug)]
pub enum JointParameters {
    Butt(ButtParams),
    MortiseTenon(MortiseTenonParams),
    Dovetail(DovetailParams),
    BoxJoint(BoxJointParams),
    LapJoint(LapJointParams),
    Dado(DadoParams),
    Miter(MiterParams),
}

// Example for Dovetail
#[derive(Clone, Debug)]
pub struct DovetailParams {
    pub tail_count: usize,          // Number of tails
    pub tail_angle: f32,            // Angle in degrees (typically 1:6 to 1:8 slope)
    pub pin_size: f32,              // Pin width as ratio of spacing
    pub depth: f32,                 // How deep the joint goes
    pub offset: f32,                // Distance from edge
    pub half_blind: bool,           // Half-blind vs through dovetail
}

// Example for Mortise & Tenon
#[derive(Clone, Debug)]
pub struct MortiseTenonParams {
    pub tenon_thickness: f32,       // Tenon thickness (often 1/3 of stock)
    pub tenon_width: f32,
    pub tenon_length: f32,
    pub shoulder_offset: f32,       // Shoulder setback
    pub mortise_depth: f32,
    pub haunched: bool,             // Haunched tenon option
}
```

### 3. Joint Application System

#### Manual Selection Flow
1. User clicks on a board edge/face → highlights selection
2. User clicks on another board edge/face → shows joint options menu
3. User selects joint type → joint parameter panel appears
4. User adjusts parameters → live preview updates
5. User confirms → joint is created and geometry generated

#### Auto-Detection Flow
1. System detects when two boards are positioned close together
2. Analyzes relative orientation (T-joint, L-joint, edge-to-edge, etc.)
3. Suggests appropriate joint types with confidence scores
4. Shows visual indicators (highlight, overlay) on potential joint locations
5. User can click to accept suggestion or manually adjust

#### Selection Component
```rust
#[derive(Resource, Default)]
pub struct JointSelection {
    pub selected_faces: Vec<(Entity, FaceId)>,  // Selected board faces
    pub hovering_face: Option<(Entity, FaceId)>,
    pub pending_joint: Option<PendingJoint>,
}

#[derive(Clone)]
pub struct PendingJoint {
    pub board_a: Entity,
    pub face_a: FaceId,
    pub board_a: Entity,
    pub face_b: FaceId,
    pub suggested_types: Vec<(JointType, f32)>,  // Type with confidence score
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceId {
    Top,
    Bottom,
    Front,
    Back,
    Left,
    Right,
}
```

### 4. Joint Rendering & Visualization Strategy

**Critical Requirement**: Joints must be **selectable** while appearing as **cut-away material** from boards.

#### Non-Destructive Overlay Mesh Approach ✅

**Key Decision**: After researching CSG boolean operations, we've chosen a **non-destructive overlapping mesh** approach instead. This provides better reversibility, simpler implementation, and perfect integration with the router bit system.

**Architecture:**
```
Board Entity (pristine, never modified)
├── Original Mesh3d (base cuboid - remains intact)
├── ConnectedJoints component (references to joint entities)
│
Joint Entity 1 (child, overlapping mesh)
├── Joint component (data: joint_type, board_a, board_b, parameters)
├── JointCutMesh (overlay mesh showing mortise/dado/etc)
├── MeshMaterial3d (dark material to appear as "cut")
├── Transform (positioned at joint location)
├── Collider (for physics-based selection)
└── Parent(board_entity)

Joint Entity 2 (child, overlapping mesh)
├── Joint component
├── JointCutMesh
├── ...
└── Parent(board_entity)
```

#### Core Components

**1. Board Base Mesh (Preserved)**
- Original board cuboid mesh **never modified**
- Always intact regardless of joints applied
- Maintains original wood texture and material
- Simplifies undo/redo and joint removal

**2. Joint Overlay Meshes (Visual Cuts)**
- Each joint entity has child mesh positioned to overlap board
- Dark/black material to visually appear as "empty space" or shadow
- Same wood species material properties (roughness, metallic) but very dark base color
- Positioned precisely where cut would exist
- Independent entities - can be added/removed without affecting board

**3. Joint Selection (Physics-Based)**
- Each joint has `Collider` component (Rapier)
- Collider positioned exactly where cut appears
- Raycasting against colliders for selection
- Selection works on overlay mesh geometry

**4. Ghost Mesh Visualization (Optional)**
- Semi-transparent mesh showing joint volume
- Toggleable with keyboard shortcut ('G' key)
- Hidden by default (cleaner view)
- Uses `AlphaMode::Blend` for hologram effect
- Different color when selected/hovered

#### Making Overlays "Invisible" - Visual Techniques

**Challenge**: Make overlay meshes appear as cut-away material (dark/empty) rather than solid objects.

**Solutions:**
1. **Dark Material**: Use very dark (nearly black) base color with same roughness as wood
2. **Shadows**: Joint mesh casts shadows into its own "cavity" creating depth perception
3. **Slight Depth Offset**: Position overlay mesh 0.01 units inward to avoid z-fighting
4. **Ambient Occlusion**: Dark material simulates shadow in recessed areas
5. **Material Matching**: Same PBR properties (roughness, metallic) as parent board

```rust
fn create_joint_cut_material(wood_species: WoodSpecies) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(0.05, 0.05, 0.05),  // Very dark, almost black
        perceptual_roughness: wood_species.roughness(),  // Match parent
        metallic: 0.0,
        ..default()
    }
}
```

#### Visual Feedback for Selection

**Hover State:**
- Highlight joint outline using `bevy_mod_outline` plugin
- Or change overlay mesh to lighter color

**Selected State:**
- Bright outline on joint
- Ghost mesh becomes visible (if hidden)
- Ghost mesh changes to bright color
- UI panel shows joint parameters

**Visualization Modes:**
```rust
enum JointVisualizationMode {
    Hidden,     // Only dark overlay mesh visible
    Ghost,      // Add semi-transparent ghost mesh
    Outlined,   // Show edge lines of joint geometry
    Debug,      // Bright solid color for development
}
```

#### Performance Strategy

**Mesh Generation:**
- Generate joint geometry once when created
- Store in asset system for reuse
- Only regenerate when parameters change
- Use `Changed<Joint>` queries to detect modifications

**No CSG Operations:**
- Eliminates expensive boolean operations
- No mesh conversion overhead
- No UV preservation challenges
- Instant joint creation/deletion

**Caching:**
- Cache generated joint meshes by parameters
- Reuse identical joint configurations
- Store in `JointLibrary` resource

#### Mesh Generation Pattern
```rust
pub trait JointGeometry {
    /// Generate overlay mesh for board A (appears as cut)
    fn generate_overlay_a(&self, joint: &Joint, board_a: &Board) -> Mesh;

    /// Generate overlay mesh for board B (appears as cut)
    fn generate_overlay_b(&self, joint: &Joint, board_b: &Board) -> Mesh;

    /// Generate ghost visualization mesh (optional, for 'G' key toggle)
    fn generate_ghost_mesh(&self, joint: &Joint) -> Option<Mesh>;

    /// Get default parameters for this joint type
    fn default_params(&self, board_a: &Board, board_b: &Board) -> JointParameters;
}
```

### 5. Bevy Systems Architecture

#### System Organization
```rust
// Systems to add to main.rs:
.add_systems(Update, (
    // Input & Selection
    handle_board_selection,      // Ray-cast to select board faces
    highlight_selection,          // Visual feedback for selection

    // Joint Management
    detect_joint_opportunities,   // Auto-detection system
    update_joint_parameters,      // When user adjusts parameters

    // Overlay Mesh Management
    update_joint_overlays,        // Regenerate overlay meshes when joint params change
    toggle_ghost_visualization,   // Handle 'G' key toggle
    cleanup_orphaned_joints,      // Remove joints with deleted boards
).chain())

.add_systems(EguiPrimaryContextPass, (
    joint_ui_panel,              // Joint parameter editor
    joint_suggestion_ui,          // Auto-detection suggestions
))
```

#### Resource Management
```rust
#[derive(Resource)]
pub struct JointLibrary {
    // Pre-computed or cached joint data
    pub joint_registry: HashMap<JointType, Box<dyn JointGeometry>>,
}

#[derive(Resource, Default)]
pub struct JointSelection {
    pub selected_faces: Vec<(Entity, FaceId)>,
    pub pending_joint: Option<PendingJoint>,
}
```

### 6. UI Integration

#### Joint Panel (EGUI)
- Dropdown to select joint type
- Dynamic parameter sliders based on joint type
- Preview toggle (show/hide joint cuts)
- "Apply Joint" button
- "Auto-Detect Joints" button

#### Visual Indicators
- Hovering over board face: Highlight face edges
- Selected face: Different color highlight
- Pending joint: Show preview overlay with transparency
- Applied joints: Optionally show with colored material

### 7. Joint Ownership & Lifecycle Management

#### Ownership Model Summary
**Joints "belong" to boards through bidirectional references**:
- Each `Joint` entity stores `board_a` and `board_b` entity IDs
- Each `Board` entity has a `ConnectedJoints` component listing all joints that reference it
- Joints are independent entities that can be selected, modified, and deleted

#### Creation Workflow
1. User selects two board faces
2. System creates new Joint entity with references to both boards
3. System adds joint entity ID to both boards' `ConnectedJoints` lists
4. Geometry update system triggers mesh regeneration

#### Deletion Scenarios

**When a joint is deleted**:
```rust
fn delete_joint(
    mut commands: Commands,
    joint_entity: Entity,
    joint: &Joint,
    mut board_query: Query<&mut ConnectedJoints>,
) {
    // Remove from both boards' connected lists
    if let Ok(mut connected) = board_query.get_mut(joint.board_a) {
        connected.0.retain(|&e| e != joint_entity);
    }
    if let Ok(mut connected) = board_query.get_mut(joint.board_b) {
        connected.0.retain(|&e| e != joint_entity);
    }

    // Despawn the joint entity
    commands.entity(joint_entity).despawn();
}
```

**When a board is deleted** (cascade deletion):
```rust
// Option 1: Component hook (automatic)
#[component(on_remove = on_board_removed)]
fn on_board_removed(mut world: DeferredWorld, context: HookContext) {
    let board_entity = context.entity;

    // Get all connected joints
    if let Some(connected) = world.get::<ConnectedJoints>(board_entity) {
        let joint_entities: Vec<_> = connected.0.clone();

        // Despawn all joints connected to this board
        for joint_entity in joint_entities {
            world.commands().entity(joint_entity).despawn();
        }
    }
}

// Option 2: Cleanup system (runs periodically)
fn cleanup_orphaned_joints(
    mut commands: Commands,
    boards: Query<Entity, With<Board>>,
    joints: Query<(Entity, &Joint)>,
) {
    let valid_boards: HashSet<_> = boards.iter().collect();

    for (joint_entity, joint) in joints.iter() {
        if !valid_boards.contains(&joint.board_a)
            || !valid_boards.contains(&joint.board_b) {
            commands.entity(joint_entity).despawn();
        }
    }
}
```

#### Synchronization Strategy

**Problem**: Joints need to update their overlay meshes when parameters change.

**Solution**: Use `Changed<Joint>` queries to regenerate overlay meshes independently:

```rust
// Regenerate overlay meshes when joint parameters change
fn update_joint_overlays(
    changed_joints: Query<(Entity, &Joint), Changed<Joint>>,
    mut commands: Commands,
    boards: Query<&Board>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (joint_entity, joint) in changed_joints.iter() {
        // Get board data for geometry generation
        let Ok(board_a) = boards.get(joint.board_a) else { continue; };
        let Ok(board_b) = boards.get(joint.board_b) else { continue; };

        // Generate new overlay meshes
        let overlay_a = joint.joint_type.generate_overlay_a(joint, board_a);
        let overlay_b = joint.joint_type.generate_overlay_b(joint, board_b);

        // Update or create overlay mesh entities
        // Each joint has two child entities (one overlay per board)
        update_or_create_overlay(
            &mut commands,
            &mut meshes,
            &mut materials,
            joint_entity,
            overlay_a,
            board_a.wood_species,
        );
    }
}
```

**Key Simplifications vs CSG Approach:**
- No board mesh modification needed
- No dirty flagging on Board component
- Each joint independently manages its own overlay meshes
- Board base mesh never changes (stays pristine cuboid)

### 8. Coordinate System & Transforms

#### Board Coordinate Space
Each board has its own local coordinate system:
- **Length**: X-axis (longest dimension)
- **Width**: Z-axis
- **Thickness**: Y-axis (smallest dimension)

#### Joint Placement
Joints are positioned in world space but need to:
1. Calculate relative positions between boards
2. Transform joint geometry to board local space for boolean ops
3. Handle board rotations correctly

### 8. Phased Implementation Plan

#### Phase 1: Foundation - Basic Structure (Week 1)
- [x] Units library decision: Custom newtype wrapper (zero dependencies)
- [ ] Create `src/units.rs` module
  - Implement Inches, Millimeters, Degrees, Radians types
  - Add arithmetic operations (Add, Sub, Mul, Div)
  - Implement conversions (From/Into traits)
  - Add helper methods and Display traits
  - Derive Component, Reflect for Bevy
- [ ] Create module structure (`src/joinery/`)
- [ ] Define core types using custom units
  - JointType enum
  - Joint component with typed dimensions
  - Parameter structs with Inches/Degrees types
- [ ] Add `ConnectedJoints` component to Board in main.rs
- [ ] Add Rapier physics dependency to Cargo.toml
- [ ] Implement ghost mesh visualization system
  - JointVisualizationMode enum
  - Toggle system ('G' key, hidden by default)
  - Semi-transparent material setup
- [ ] Basic joint entity creation with overlay meshes
- [ ] Rapier-based selection via colliders and raycasting
- [ ] Basic UI panel showing selected joint info

#### Phase 2: Overlay Mesh System & Basic Joints (Week 2)
- [ ] Implement dark material generation for joint overlays
  - Match wood species PBR properties
  - Very dark base color (0.05, 0.05, 0.05)
  - Test visual appearance of "cuts"
- [ ] Implement JointGeometry trait with overlay mesh methods
- [ ] Build butt joint as proof-of-concept
  - Generate simple overlay geometry
  - Position correctly relative to boards
  - Test parent-child entity relationships
- [ ] Complete basic joint types with overlays:
  - Mortise & Tenon (rectangular cavity overlay)
  - Dado/Groove (channel overlay)
  - Lap Joint (half-thickness overlay)

#### Phase 3: Advanced Joints & Visual Polish (Week 3)
- [ ] Box/Finger joints (repeating pattern overlays)
- [ ] Dovetail joints (most complex geometry - tapered overlays)
- [ ] Miter joints (angled overlays)
- [ ] Parameter validation and constraints
- [ ] Add `bevy_mod_outline` for selection highlighting
- [ ] Implement multiple visualization modes
- [ ] Performance optimization:
  - Mesh caching by parameters
  - Reuse identical overlay geometries

#### Phase 4: Auto-Detection (Week 4)
- [ ] Proximity detection between boards
- [ ] Orientation analysis (T, L, flat, etc.)
- [ ] Joint type suggestions with confidence scoring
- [ ] Visual suggestion indicators

#### Phase 5: Polish & Stretch Goals
- [ ] Undo/redo for joint operations
- [ ] Joint library presets (common configurations)
- [ ] Strength calculation system
- [ ] Glue surface area calculation
- [ ] Export cut lists with joint details

## Technical Considerations

### Performance
- **Mesh Caching**: Cache generated joint meshes, only regenerate when parameters change
- **LOD**: Consider simplified geometry for distant joints
- **Lazy Evaluation**: Only compute boolean operations when necessary

### Validation
- **Geometric Constraints**: Ensure joint dimensions fit within board dimensions
- **Collision Detection**: Warn if joints overlap or conflict
- **Material Removal**: Track how much material is removed (can't remove more than exists)

### Testing Strategy
- **Unit Tests**: Each joint type's geometry generation
- **Visual Tests**: Render test scenes with all joint types
- **Integration Tests**: Full workflow from selection to geometry

## Files to Create

### Initial Files (Phase 1)
1. `src/joinery/mod.rs` - Module root
2. `src/joinery/joint_type.rs` - Core types
3. `src/joinery/parameters.rs` - Parameter definitions
4. `src/joinery/geometry/mod.rs` - Geometry module
5. `src/joinery/geometry/butt_joint.rs` - First implementation
6. `src/joinery/application.rs` - Selection & application logic

### Files to Modify
1. `src/main.rs` - Add joinery module, systems, and UI integration
   - Add `ConnectedJoints` component to Board (or move Board to separate module)
   - Import and register joinery systems
   - Add joinery UI to the EGUI panel
2. Potentially `src/ui/` - If we create separate UI module for complex joint editor

## Required Dependencies

```toml
# Add to Cargo.toml
[dependencies]
bevy = "0.17"
bevy_egui = "0.38"
noise = "0.9"

# Physics for selection raycasting (CONFIRMED: Rapier)
bevy_rapier3d = "0.29"

# Units library (TBD - research options)
# Candidates: uom, dimensioned, or custom wrapper
# Need to evaluate ergonomics with Bevy and EGUI

# Visual selection feedback (optional, phase 3)
bevy_mod_outline = "0.9"
```

**Note**: No CSG library needed! Non-destructive overlay mesh approach eliminates boolean operations dependency.

### Units Solution: Custom Newtype Wrapper ✅

**Decision**: After evaluating `uom` (actively maintained but overkill) and `dimensioned` (abandoned since 2022), we're implementing a **custom newtype wrapper** for optimal EGUI integration and simplicity.

**Core Types** (`src/units.rs`):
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

**Key Benefits**:
- **Perfect EGUI**: Direct `.0` field access for sliders
- **Zero Dependencies**: Pure Rust, fast compilation
- **Bevy Native**: Full Component/Reflect support
- **Clear API**: Explicit conversions when needed

**EGUI Integration Example**:
```rust
// Clean and simple!
ui.add(egui::Slider::new(&mut params.tenon_thickness.0, 0.25..=2.0)
    .suffix(" in"));

// vs uom's awkward extract/reconstruct:
// let mut value = thickness.get::<inch>();
// ui.add(egui::Slider::new(&mut value, ...));
// thickness = Length::new::<inch>(value);
```

**Implementation**: Complete implementation provided in research, includes:
- Arithmetic operations (Add, Sub, Mul, Div)
- Unit conversions (Inches ↔ Millimeters, Degrees ↔ Radians)
- Helper methods (to_bevy_units(), normalize(), etc.)
- Display traits for debugging

## Design Decisions

1. **Selection Method**: ✅ Physics-based raycasting using Rapier
   - Precise selection via colliders
   - Works with invisible/cut-away geometry
   - Industry-standard physics integration

2. **Ghost Mesh Default State**: ✅ Hidden by default (Option A)
   - Board shows only cuts on load
   - Press 'G' key to toggle ghost visualization
   - Cleaner default view, less visual clutter

3. **Measurement Units**: ✅ Custom newtype wrapper
   - Lightweight Inches, Millimeters, Degrees, Radians types
   - Perfect EGUI integration via direct `.0` field access
   - Zero dependencies, Bevy Component/Reflect support
   - Complete implementation ready (see Units Solution section)

## Open Questions for User

1. **Joint Library Storage**: Should we support:
   - Saving/loading joint presets?
   - User-defined custom joints?
   - Import from external libraries?

2. **Units - Resolved**: Custom newtype wrapper selected
   - Inches, Millimeters for length
   - Degrees, Radians for angles
   - User display preferences can be added later if needed

## Implementation Summary

### Confirmed Approach ✅

**Rendering Strategy**: Non-destructive overlay mesh system
- Board base mesh **always pristine** (never modified)
- Joint entities add dark overlay meshes that appear as "cuts"
- Optional ghost meshes (hidden by default, toggle with 'G' key) for visualization
- **No CSG operations needed** - major simplification!

**Selection**: Physics-based raycasting with Rapier
- Precise selection via colliders on overlay meshes
- Colliders positioned where cuts appear visually

**Units**: Custom newtype wrapper (zero dependencies)
- Inches, Millimeters, Degrees, Radians types
- Perfect EGUI integration with `.0` field access
- Full Bevy Component/Reflect support

**Entity Architecture**: Separate joint entities with bidirectional board references
- Clean ECS design following Bevy best practices
- Efficient O(1) joint lookups via `ConnectedJoints` component
- Automatic cascade deletion via component hooks
- Parent-child relationships (joints are children of boards)

### Key Technical Challenges

1. **Visual Realism**: Making overlay meshes convincingly appear as "cuts" using dark materials
2. **Mesh Generation**: Creating accurate joint geometry (mortises, dovetails, etc.) as overlays
3. **Material Matching**: PBR properties that blend with parent wood while appearing dark/empty
4. **Rapier Integration**: Setting up physics-based raycasting for selection

### Major Benefits vs CSG Approach

1. **Simpler**: No boolean operations library or bridge code
2. **Faster**: Instant joint creation/deletion (no mesh recalculation)
3. **Reversible**: Everything fully undoable, boards never modified
4. **Flexible**: Can easily show/hide joints, preview before apply
5. **Compatible**: Works seamlessly with router bit system (Phase 6)

### Success Criteria

- [x] Joint ownership model defined (separate entities with references)
- [x] Rendering strategy chosen (non-destructive overlay meshes)
- [x] Selection method confirmed (Rapier physics raycasting)
- [x] Visualization approach locked (ghost meshes hidden by default)
- [x] Non-destructive approach confirmed (board mesh never modified)
- [x] Units solution selected (custom newtype wrapper with zero dependencies)
- [ ] Proof-of-concept butt joint working with overlay meshes (Phase 2 deliverable)

## Router Bit System (Phase 6 - Future Feature)

### Overview
Decorative edge profiling system using **non-destructive overlay meshes** that work independently from the joinery system.

### Key Design Decisions

**1. Separate Module**: `src/router_bits/` - Independent from `src/joinery/`
**2. Non-Destructive**: Original board mesh remains intact, profiles are overlay meshes
**3. Overlapping Meshes**: Router profiles rendered as child entities sharing wood material
**4. Direct Edge Selection**: Click edges in 3D view (cross-section view in later phase)
**5. MVP Scope**: 3-5 common edge profiles (Roundover, Chamfer, Cove, Ogee, Beading)

### Technical Approach

**Architecture**:
```rust
Board Entity (original mesh intact - pristine cuboid)
├── Original Mesh3d (NEVER modified, stays pristine)
├── RouteredEdges component (tracks which edges have profiles)
│
Router Profile Entity 1 (child, overlapping mesh)
├── RouterProfile component
├── Mesh3d (profile geometry - overlay)
├── MeshMaterial3d (same wood material as parent)
├── Transform (positioned at board edge)
└── Parent(board_entity)
```

**Perfect Integration with Joints:**
- Joints add dark overlay meshes (appear as cuts)
- Router profiles add wood-colored overlay meshes (decorative edges)
- Both independent, both non-destructive
- Can apply router profile to edge that also has joint
- Board base mesh completely untouched by both systems

**Profile Representation**:
- 2D parametric curves (Vec<Vec2>)
- Extruded along selected edge path
- Separate mesh entity per profile

**Unified Overlay System**:
- **Joints**: Dark overlay meshes (visual cuts)
- **Router profiles**: Wood-colored overlay meshes (decorative)
- Both use same parent-child entity pattern
- Both fully independent and non-destructive
- Can combine: router profile on jointed edge works perfectly

### Implementation Phases (Future)

**Phase 6A: Foundation**
- Define RouterBitProfile data structure
- Create library of 5 common profiles (parametric)
- Edge detection/highlighting in 3D view
- UI panel for router bit selection

**Phase 6B: Basic Application**
- Roundover proof-of-concept using overlay meshes
- Apply to single edge
- Preview system
- Operations list (add/remove profiles)

**Phase 6C: Expansion**
- Multiple edge selection
- Additional router bit types
- Parameter adjustment sliders
- UV mapping for wood grain continuity

**Phase 6D: Advanced (Optional)**
- Cross-section 2D view for precise selection
- Custom profile import
- Profile library expansion

### Deferred to Phase 6
Router bits are a **post-joinery feature**. The joinery plan (Phases 1-5) proceeds without consideration for router bits, as they operate independently via overlay meshes.

---

## Next Steps

Once plan is approved:
1. ✅ Units decision made: Custom newtype wrapper
2. Create `src/units.rs` with Inches, Millimeters, Degrees, Radians
3. Add Rapier dependency to Cargo.toml (no CSG library needed!)
4. Create the `src/joinery/` directory structure
5. Implement core types with custom units
6. Build ghost mesh visualization system
7. Implement Rapier-based selection with colliders
8. Create dark material generation for joint overlays
9. Implement JointGeometry trait with overlay mesh methods
10. Build butt joint as proof-of-concept using overlay meshes

**Router Bits**: Addressed in Phase 6 after joinery system is proven and stable. Uses identical overlay mesh pattern.

**Units Implementation**: Complete code provided in research - ready to copy into `src/units.rs`.
