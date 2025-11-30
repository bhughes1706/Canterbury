# Canterbury Board Shaping System - Curves & Contoured Pieces

## Vision

Enable woodworkers to create realistic furniture with curved and contoured elements - dished chair seats, arched drawer fronts, curved back slats - using an **intuitive parametric interface**.

**Key Principle**: Woodworkers think in terms like "dish this seat 1/2 inch deep" not "apply Bézier surface deformation".

---

## Shaping Priorities

### Priority 1: Dish Seat ⭐⭐⭐⭐⭐ (MVP - Phase Shape-2)
- **Use Case**: Windsor chairs, dining chairs, stools (95% of chairs)
- **Woodworker Term**: "Dishing" or "scooping" a seat
- **Complexity**: Moderate (parabolic surface deformation)
- **Implementation**: Grid mesh with z-displacement formula

### Priority 2: Arched Face ⭐⭐⭐⭐ (Phase Shape-3)
- **Use Case**: Drawer fronts, cabinet doors, raised panels
- **Woodworker Term**: "Arching" or "crowning" the face
- **Complexity**: Low-Medium (circular arc)
- **Implementation**: Circular arc along top edge

### Priority 3: Curved Slat ⭐⭐⭐⭐ (Phase Shape-3)
- **Use Case**: Chair backs (comfort + aesthetics)
- **Woodworker Term**: "Bent" or "curved" slat
- **Complexity**: Moderate (single-axis bend)
- **Implementation**: Cylindrical bend of entire board

### Future: Turned Legs ⭐⭐⭐ (Phase Shape-6+)
- **Use Case**: Decorative table/chair legs
- **Complexity**: High (2D profile editor + revolution)
- **Defer**: Can use separate primitives initially

---

## Architecture: Non-Destructive Overlay Pattern

### Current State (Rectangular Boards Only)
```
Board Entity
├─ Board component (dimensions, wood species)
├─ Mesh3d(Cuboid)
├─ MeshMaterial3d(wood texture)
└─ Transform
```

### Proposed State (With Shaping)
```
Board Entity (PRISTINE - never modified)
├─ Board component (original dimensions)
├─ Mesh3d(Cuboid) ← HIDDEN when shaped
├─ MeshMaterial3d(wood texture)
├─ Transform
├─ ShapedBoard component ← NEW (list of modifiers)
│
└─ Child Entities (overlays):
   │
   ├─ ShapedOverlay 1: Dish Seat
   │  ├─ ShapedOverlay component
   │  ├─ Mesh3d(dished mesh)
   │  ├─ MeshMaterial3d(same wood as parent)
   │  └─ Transform (positioned on top face)
   │
   └─ ShapedOverlay 2: Arched Front
      ├─ ShapedOverlay component
      ├─ Mesh3d(arched mesh)
      ├─ MeshMaterial3d(same wood)
      └─ Transform (positioned on front face)
```

**Benefits**:
- Base cuboid preserved → cut lists use original dimensions
- Multiple modifiers per board (dish + arch simultaneously)
- Enable/disable without data loss
- Material sharing (overlays clone parent's wood texture)

---

## Component Definitions

```rust
// src/shaping/components.rs

#[derive(Component, Clone, Debug, Reflect)]
pub struct ShapedBoard {
    pub modifiers: Vec<ShapingModifier>,
}

#[derive(Clone, Debug, Reflect, Serialize, Deserialize)]
pub enum ShapingModifier {
    DishSeat {
        depth: f32,           // inches - how deep to scoop
        radius: f32,          // inches - size of dished area
        center_offset_x: f32, // inches from board center
        center_offset_y: f32,
        face: BoardFace,      // Top or Bottom
        enabled: bool,
    },
    ArchedFace {
        arc_height: f32,      // inches - peak above flat
        arc_span_percent: f32,// 0.0-1.0 - width coverage
        face: BoardFace,      // Front/Back/Left/Right
        segments: u32,        // mesh subdivision (8-32)
        enabled: bool,
    },
    CurvedSlat {
        bend_depth: f32,      // inches
        bend_radius: f32,     // inches
        axis: BendAxis,       // X/Y/Z
        enabled: bool,
    },
}

#[derive(Clone, Copy, Debug, Reflect, Serialize, Deserialize, PartialEq)]
pub enum BoardFace {
    Top, Bottom,    // ±Y (thickness)
    Front, Back,    // ±Z (width)
    Left, Right,    // ±X (length)
}

#[derive(Component)]
pub struct ShapedOverlay {
    pub parent_board: Entity,
    pub modifier_index: usize,
}
```

---

## Mesh Generation Mathematics

### Dish Seat (Parabolic Surface)

**Formula**: `z = -depth * (1 - (dist/radius)²)` where `dist = √(x² + y²)`

**Pseudocode**:
```rust
pub fn dish_seat(
    board_length: f32,
    board_width: f32,
    depth: f32,
    radius: f32,
    center_offset_x: f32,
    center_offset_y: f32,
    subdivisions: u32, // 16-32 typical
) -> Mesh {
    // 1. Create grid of vertices (subdivisions × subdivisions)
    // 2. For each vertex:
    //    - Calculate distance from dish center
    //    - If within radius: apply parabolic depth formula
    //    - If outside radius: keep flat (z = 0)
    // 3. Calculate normals (finite differences for accuracy)
    // 4. Generate triangle indices (quad grid pattern)
    // 5. Create Bevy Mesh with positions, normals, UVs
}
```

**Normal Calculation** (for proper lighting):
- At center: straight up [0, 1, 0]
- At edges: angled based on slope
- Formula: Use finite differences (central difference method)

**Alternatives**:
- Gaussian: `depth * exp(-(dist/radius)²)` - smoother falloff
- Spherical: `depth * sqrt(1 - (dist/radius)²)` - true sphere segment

### Arched Face (Circular Arc)

**Formula**: Circular segment where `radius = (h² + w²) / (2h)`
- h = arc_height
- w = span/2

**Pseudocode**:
```rust
pub fn arched_face(
    face_width: f32,
    face_height: f32,
    arc_height: f32,
    arc_span_percent: f32,
    segments: u32,
) -> Mesh {
    // 1. Calculate circular arc radius
    // 2. Create grid mesh
    // 3. Top rows: follow circular arc
    // 4. Bottom rows: flat
    // 5. Interpolate middle rows for smooth transition
    // 6. Generate triangles
}
```

### Curved Slat (Cylindrical Bend)

**Concept**: Bend entire board along one axis (defer to Phase Shape-3)

---

## UI Design - Parametric Modifiers

### Right Panel Section (When Board Selected)

```
▼ Board Shaping

  Transform this board with curves and contours

  [+ Add Shaping ▼]

  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

  ▼ 🪑 Dish Seat (Top Face)

    Scoop out a curved surface (common for chair seats)

    Depth:      [====○====] 0.5"  ← How deep to scoop
    Radius:     [======○==] 12"   ← Size of dished area
    Center X:   [====○====] 0.0"  ← Left/right offset
    Center Y:   [====○====] 0.0"  ← Front/back offset
    Face:       [Top ▼]

    [✓ Enabled]  [🗑 Remove]

  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

  ▼ 🏛 Arched Front (Front Face)

    Add an arched crown (drawer fronts, doors)

    Arc Height: [===○=====] 1.5"  ← Peak of arch
    Arc Span:   [=======○=] 90%   ← Width coverage
    Smoothness: [====○====] 16    ← Mesh detail
    Face:       [Front ▼]

    [✓ Enabled]  [🗑 Remove]
```

### Template Library (Left Panel - Future)

```
▼ Shaping Templates (Collapsed by default)

  Quick Presets:

  ○ Windsor Chair Seat
    → Dish Seat (depth: 0.625", radius: 10.5")

  ○ Shaker Door Panel
    → Arched Face (height: 1.5", span: 85%)

  ○ Curved Back Slat
    → Curved Slat (bend: 2", radius: 24")
```

---

## Core System

```rust
// src/shaping/systems.rs

/// Watches for ShapedBoard changes, spawns/updates overlay meshes
pub fn update_shaped_overlays(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    materials: Res<Assets<StandardMaterial>>,

    // Boards with changed shaping
    boards_query: Query<
        (Entity, &Board, &ShapedBoard, &MeshMaterial3d<StandardMaterial>),
        Changed<ShapedBoard>
    >,

    // Existing overlays (to remove/update)
    overlay_query: Query<(Entity, &ShapedOverlay)>,
) {
    for (board_entity, board, shaped_board, material_handle) in boards_query.iter() {
        // 1. Remove old overlays for this board
        for (overlay_entity, overlay) in overlay_query.iter() {
            if overlay.parent_board == board_entity {
                commands.entity(overlay_entity).despawn();
            }
        }

        // 2. Generate new overlays for enabled modifiers
        for (index, modifier) in shaped_board.modifiers.iter().enumerate() {
            if !modifier.is_enabled() {
                continue;
            }

            // Generate mesh based on modifier type
            let mesh = match modifier {
                ShapingModifier::DishSeat { depth, radius, center_offset_x, center_offset_y, .. } => {
                    mesh_generators::dish_seat(
                        board.length,
                        board.width,
                        *depth,
                        *radius,
                        *center_offset_x,
                        *center_offset_y,
                        16, // subdivisions
                    )
                },
                ShapingModifier::ArchedFace { arc_height, arc_span_percent, segments, .. } => {
                    mesh_generators::arched_face(
                        board.length,
                        board.width,
                        board.thickness,
                        *arc_height,
                        *arc_span_percent,
                        *segments,
                    )
                },
                _ => continue, // Not implemented yet
            };

            let mesh_handle = meshes.add(mesh);

            // Calculate transform relative to board
            let transform = calculate_overlay_transform(board, modifier);

            // Spawn overlay entity as child of board
            commands.spawn((
                ShapedOverlay {
                    parent_board: board_entity,
                    modifier_index: index,
                },
                Mesh3d(mesh_handle),
                MeshMaterial3d(material_handle.0.clone()), // Clone parent's material
                transform,
            )).set_parent(board_entity); // Child entity
        }
    }
}
```

---

## MCP Integration

### Tool Definition

```json
{
  "name": "apply_board_shaping",
  "description": "Apply shaping to create curved/contoured furniture elements like dished chair seats or arched drawer fronts",
  "inputSchema": {
    "type": "object",
    "properties": {
      "board_id": {
        "type": "string",
        "description": "ID of the board to shape"
      },
      "modifier_type": {
        "type": "string",
        "enum": ["dish_seat", "arched_face", "curved_slat"],
        "description": "Type of shaping"
      },
      "parameters": {
        "type": "object",
        "properties": {
          "depth": {"type": "number"},
          "radius": {"type": "number"},
          "center_offset_x": {"type": "number"},
          "center_offset_y": {"type": "number"},
          "arc_height": {"type": "number"},
          "arc_span_percent": {"type": "number"},
          "face": {"type": "string"},
          "segments": {"type": "integer"}
        }
      }
    },
    "required": ["board_id", "modifier_type", "parameters"]
  }
}
```

### Example AI Usage

```json
// Windsor chair with dished seat
{
  "tool": "create_furniture_template",
  "arguments": {
    "template": "dining_chair",
    "style": "windsor",
    "wood_species": "Maple"
  }
}
// Returns: { boards: [...], seat_board_id: "seat_123" }

{
  "tool": "apply_board_shaping",
  "arguments": {
    "board_id": "seat_123",
    "modifier_type": "dish_seat",
    "parameters": {
      "depth": 0.625,
      "radius": 10.5,
      "center_offset_x": 0.0,
      "center_offset_y": -1.0,
      "face": "Top"
    }
  }
}
```

---

## Implementation Phases

### Phase Shape-1: Foundation (3 days)
**Goal**: Infrastructure without actual shaping

**Tasks**:
- [ ] Create `src/shaping/` module structure
- [ ] Define ShapedBoard, ShapingModifier components
- [ ] Create update_shaped_overlays system skeleton
- [ ] Test with simple cube overlays (no deformation)
- [ ] Wire into main.rs as ShapingPlugin

**Files to Create**:
- `src/shaping/mod.rs`
- `src/shaping/components.rs`
- `src/shaping/systems.rs`
- `src/shaping/mesh_generators/mod.rs`

**Success**: Can add ShapedBoard component, overlays spawn as child entities

---

### Phase Shape-2: Dish Seat Implementation (4 days)
**Goal**: Complete dish seat modifier with quality mesh generation

**Tasks**:
- [ ] Implement dish_seat() mesh generator
- [ ] Parabolic depth formula with smooth falloff
- [ ] Proper normal calculation (finite differences)
- [ ] UV mapping for wood texture
- [ ] Performance optimization (mesh caching)
- [ ] Visual quality testing (lighting, smoothness)

**Files to Create**:
- `src/shaping/mesh_generators/dish_seat.rs`
- `src/shaping/mesh_generators/utils.rs` (normal calculation, etc.)

**Success**: Dish seat looks smooth, lights properly, texture maps correctly

---

### Phase Shape-3: Additional Modifiers (4 days)
**Goal**: Arched face and curved slat

**Tasks**:
- [ ] Implement arched_face() mesh generator
- [ ] Implement curved_slat() mesh generator
- [ ] Test modifier combinations (dish + arch on same board)
- [ ] Edge case handling (invalid parameters)

**Files to Create**:
- `src/shaping/mesh_generators/arched_face.rs`
- `src/shaping/mesh_generators/curved_slat.rs`

**Success**: All 3 modifiers work, can combine multiple per board

---

### Phase Shape-4: UI Integration (5 days)
**Goal**: Woodworker-friendly interface

**Tasks**:
- [ ] Create board_shaping.rs UI section
- [ ] Modifier selection dropdown
- [ ] Parameter sliders with woodworker terminology
- [ ] Enable/disable toggles
- [ ] Remove modifier buttons
- [ ] Real-time updates (slider drag → instant mesh update)
- [ ] Integrate into right panel
- [ ] User testing with sample furniture

**Files to Create**:
- `src/ui/sections/board_shaping.rs`

**Files to Modify**:
- `src/ui/sections/mod.rs`
- `src/ui/panels/right_panel.rs`
- `src/ui/state.rs` (add board_shaping_open: bool)

**Success**: Can add/configure/remove modifiers without code, feels intuitive

---

### Phase Shape-5: MCP Integration (4 days)
**Goal**: AI can shape boards programmatically

**Tasks**:
- [ ] Define apply_board_shaping MCP tool
- [ ] Implement MCP command handler
- [ ] Add to MCP bridge system
- [ ] Test AI workflows (Windsor chair creation)
- [ ] Documentation for AI usage

**Files to Modify**:
- `src/mcp/tools.rs`
- `src/mcp/commands.rs`
- `src/mcp/bridge.rs`

**Success**: AI can create dished chair seat via MCP, parameters work correctly

---

### Phase Shape-6: Persistence & Polish (3 days)
**Goal**: Production-ready feature

**Tasks**:
- [ ] Serialize/deserialize ShapingModifier
- [ ] Save shaping data to .cby project file
- [ ] Load shaping data, regenerate overlays
- [ ] Add to undo/redo system
- [ ] Performance profiling (60fps with shaped boards)
- [ ] Documentation and examples

**Files to Modify**:
- `src/project/file_format.rs` (add shaping to SavedBoard)
- `src/project/persistence.rs`

**Success**: Shaped boards save/load correctly, undo works, performs well

---

### Phase Shape-7: Templates & Advanced (Future)
**Goal**: Pre-built shapes and advanced features

**Tasks**:
- [ ] Template library UI (left panel)
- [ ] Windsor chair seat template
- [ ] Shaker door panel template
- [ ] Turned leg profiles (2D editor + revolution)
- [ ] User-submitted template sharing

**Estimated**: 2+ weeks (lower priority)

---

**Total MVP Time**: ~4 weeks (Phases 1-6)

---

## Integration with Existing Systems

### Joinery System (Phase 6+ of Master Plan)
- **Current Plan**: Joinery references base cuboid only
- **With Shaping**: Joinery still uses original dimensions
- **Rationale**: Real woodworkers cut joinery on flat stock before shaping
- **Future**: Advanced - joinery on curved surfaces (complex, Phase 10+)

### Router Bits (Phase 10 of Master Plan)
- **Current Plan**: Router bits apply to cuboid edges
- **With Shaping**: Router profiles only on straight edges
- **Limitation**: Can't route along curved edge contour
- **Acceptable**: Most furniture has straight routed edges, curved faces

### Project Persistence (Phase 5)
- **Integration**: ShapingModifier is Serialize/Deserialize
- **File Format**: Add `shaping: Vec<ShapingModifier>` to SavedBoard
- **On Load**: Regenerate overlay meshes from saved parameters

### Undo/Redo System
- **Events**:
  - AddShapingModifier
  - ModifyShapingParameters
  - RemoveShapingModifier
  - ToggleShapingEnabled
- **All undoable** with parameter history

---

## File Structure

```
src/
├── main.rs                       # Add ShapingPlugin
├── shaping/                      # NEW MODULE
│   ├── mod.rs                    # Re-exports
│   ├── components.rs             # ShapedBoard, ShapingModifier, BoardFace
│   ├── systems.rs                # update_shaped_overlays, hide_base_mesh
│   └── mesh_generators/
│       ├── mod.rs
│       ├── dish_seat.rs          # Parabolic surface deformation
│       ├── arched_face.rs        # Circular arc crown
│       ├── curved_slat.rs        # Cylindrical bend
│       └── utils.rs              # Normal calculation, UV mapping
├── ui/
│   ├── sections/
│   │   ├── mod.rs
│   │   └── board_shaping.rs      # NEW - Shaping UI section
│   └── panels/
│       └── right_panel.rs        # MODIFY - Add shaping section
├── mcp/
│   ├── tools.rs                  # MODIFY - Add apply_board_shaping
│   ├── commands.rs               # MODIFY - Handle shaping commands
│   └── bridge.rs                 # MODIFY - Route shaping commands
└── project/
    ├── file_format.rs            # MODIFY - Add shaping to SavedBoard
    └── persistence.rs            # MODIFY - Save/load shaping data
```

---

## Success Criteria

### Functional Requirements
- ✅ User can add dish seat modifier in <3 clicks
- ✅ Parameter changes update mesh in real-time (<100ms)
- ✅ Multiple modifiers per board work correctly
- ✅ Enable/disable without data loss
- ✅ Wood texture maps to shaped surface
- ✅ AI can create shaped boards via MCP
- ✅ Shaped boards save/load with projects

### Quality Requirements
- ✅ 60fps with typical projects (10 shaped boards)
- ✅ Smooth surfaces (no visible faceting at default quality)
- ✅ Correct lighting (proper normals, no dark patches)
- ✅ Intuitive for non-technical woodworkers
- ✅ Woodworking terminology (not CAD jargon)

### Performance Targets
- Dish seat mesh generation: <50ms (16×16 grid)
- Overlay spawn: <10ms per modifier
- Real-time slider drag: <16ms per frame
- Memory: <5MB per shaped board

---

## Design Decisions (Finalized)

### 1. UI Paradigm - PARAMETRIC MODIFIERS
- Sliders with inch values (not vertices/control points)
- Predictable and repeatable
- AI-compatible (JSON parameters)
- Woodworker-friendly terminology

### 2. Architecture - NON-DESTRUCTIVE OVERLAYS
- Base cuboid never modified
- Shaped overlays are child entities
- Multiple modifiers stackable
- Material sharing for consistency

### 3. Mesh Quality - BALANCED
- Default subdivisions: 16×16 (256 quads = 512 triangles)
- User can adjust via "Smoothness" slider (8-32)
- Good lighting with proper normals
- Performance acceptable on typical hardware

### 4. Priority Order - COMMON FIRST
1. Dish Seat (95% of chairs need this)
2. Arched Face (very common decorative)
3. Curved Slat (chair backs)
4. Turned Legs (defer to Phase 7+)

### 5. Integration Timing - AFTER PHASE 4
- Implement after Project Information (cut lists)
- Before or parallel with Phase 5 (Persistence)
- Enables shaped pieces in MCP workflows

---

**Status**: Plan finalized and ready for implementation
**Created**: 2025-11-30
**Priority**: HIGH - Critical for realistic furniture modeling
