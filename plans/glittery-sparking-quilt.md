# Canterbury UI/UX Architecture Plan

## Overview

Canterbury needs a clean, scalable UI to handle multiple feature areas (router bits, joints, wood species, boards, settings, project info) without clutter. This plan outlines a **side panel architecture** inspired by professional CAD applications (Fusion 360, Blender) while remaining accessible to woodworkers.

**Recommended Approach**: Left panel for tools/libraries + Right panel for properties/info + Central 3D viewport. Uses egui's built-in `SidePanel` and `CollapsingHeader` - **NO egui_dock** (unnecessarily complex).

---

## Layout Architecture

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

**Workflow**: Select tool/library from left → View in center → Adjust parameters on right

**Technical**:
- `egui::SidePanel::left()` - 280-320px, resizable
- `egui::SidePanel::right()` - 280-320px, resizable
- `egui::CentralPanel::default()` - transparent (3D shows through)

---

## Left Panel: Tools & Libraries

All sections use `ui.collapsing()` for organization:

### 1. Router Bits (collapsed by default)
```
▼ Router Bits
  Search: [_____________]

  ○ Roundover
    • 1/8" radius
    • 1/4" radius
    • 3/8" radius
  ○ Chamfer (22.5°, 45°)
  ○ Cove
  ○ Ogee
  ○ Beading
```
**Interaction**: Click to select profile → parameters appear in right panel

### 2. Joints (collapsed by default)
```
▼ Joints
  [Filter: All Types   ▼]

  ○ Mortise & Tenon
  ○ Dovetail
    • Through dovetail
    • Half-blind
  ○ Box Joint
  ○ Dado
  ○ Lap Joint
  ○ Miter
  ○ Butt Joint
```
**Filter dropdown**: All, Strong, Decorative, Beginner-Friendly

### 3. Wood Species (OPEN by default)
```
▼ Wood Species
  Filter: [Beginner-Friendly ▼]
  Search: [_____________]

  Grid layout with color swatches:
  ┌──┐ ┌──┐ ┌──┐ ┌──┐
  │WO│ │RO│ │Ma│ │Pi│  (Wood colors)
  └──┘ └──┘ └──┘ └──┘
  Oak  Oak  Maple Pine

  [▼ Show Details] (toggle)
```
**Improvements over current**:
- Filter: All, Beginner-Friendly, Hardwood, Softwood, Exotic, Affordable
- Search box for filtering by name
- Grid layout with color swatches (more visual than buttons)
- "Show Details" expands to show Janka, cost, workability

### 4. Board Manager (open by default)
```
▼ Boards
  [+ New Board]

  ● Board 1 (White Oak)
    48" × 6" × 0.75"
    2.0 bf

  ○ Board 2 (Walnut)
    24" × 8" × 1.0"
    1.33 bf
```
**Interaction**:
- Click to select (● = selected, ○ = unselected)
- Right-click: Duplicate, Delete, Rename
- Keyboard: Tab/Shift+Tab to cycle, Delete to remove

---

## Right Panel: Properties & Information

Context-sensitive sections (show/hide based on selection):

### 1. Joint Parameters (only when joint selected)
```
▼ Joint Parameters (Mortise & Tenon)
  Tenon Thickness:
  [========○=====] 0.25"

  Mortise Depth:
  [==========○===] 1.5"

  Shoulder Width:
  [=======○======] 0.125"

  Count: [2▼]  per board

  ☐ Center automatically
  ☐ Show construction lines

  [Apply to Selected Edge]
```
Parameters change based on selected joint type.

### 2. Board Dimensions (OPEN by default)
```
▼ Board Dimensions
  Board: "Board 1"
  Species: White Oak

  Dimensions (inches):
  Length:
  [========○=======] 48.0

  Width:
  [====○===========]  6.0

  Thickness:
  [==○=============] 0.75

  ───────────────────────
  Board Feet: 2.00
  Weight: 6.27 lbs      (NEW)
  Est. Cost: $17.00     (NEW)
```
**This is the current UI**, moved to right panel with added calculated fields using `WoodSpecies::board_weight()` and `WoodSpecies::board_cost()`.

### 3. Project Information (collapsed by default)
```
▼ Project Information
  Total Boards: 3
  Total Board Feet: 3.83
  Total Weight: 15.4 lbs
  Estimated Cost: $48.50

  ▼ Cut List
    • 1× 48" White Oak
    • 1× 24" Walnut
    • 1× 36" Pine

  ▼ Materials List
    • White Oak: 2.0 bf
    • Walnut: 1.33 bf
    • Pine: 0.5 bf

  [Export to PDF]
```
Auto-calculated from all boards in scene.

### 4. Settings (collapsed by default)
```
▼ Settings
  Units:
  ● Inches
  ○ Millimeters

  Display:
  ☑ Show grid
  ☑ Show ground plane
  ☑ Show dimensions
  ☐ Show wood grain (alternate)

  Camera:
  Sensitivity:
  [======○=========] 1.0

  [Reset Camera]
  [Reset All Settings]
```

---

## Keyboard Shortcuts

```
Existing (from camera/board):
  W/A/S/D       - Move board
  Q/E           - Move up/down
  Arrow Keys    - Rotate board
  Mouse Drag    - Orbit camera
  Mouse Scroll  - Zoom

New shortcuts:
  Ctrl+N        - New board
  Ctrl+D        - Duplicate selected board
  Delete        - Delete selected board
  Tab           - Cycle through boards
  Shift+Tab     - Cycle backward

  [ / ]         - Collapse/expand left panel
  ; / '         - Collapse/expand right panel

  Ctrl+F        - Focus search
  Esc           - Clear selection
  F1            - Help/shortcuts
```

---

## State Management & Persistence

### UiState Resource
```rust
#[derive(Resource, Default, Serialize, Deserialize)]
pub struct UiState {
    // Panel states
    left_panel_open: bool,
    right_panel_open: bool,
    left_panel_width: f32,
    right_panel_width: f32,

    // Section states (which CollapsingHeaders are open)
    router_bits_open: bool,
    joints_open: bool,
    wood_species_open: bool,
    boards_open: bool,
    board_dimensions_open: bool,
    project_info_open: bool,
    settings_open: bool,

    // Settings
    units: Units,
    show_grid: bool,
    show_ground_plane: bool,
    show_dimensions: bool,
    camera_sensitivity: f32,

    // Selection state
    selected_board_id: Option<Entity>,
    selected_joint_type: Option<JointType>,
    selected_router_bit: Option<RouterBitType>,
}
```

**Persistence**: Save to `~/.config/canterbury/ui_state.ron` on close, load on startup.

### Default States
- Left panel: **Open**
- Right panel: **Open**
- Wood Species section: **Open** (most used initially)
- Boards section: **Open**
- Board Dimensions section: **Open**
- All others: **Collapsed**

### Context-Sensitive Behavior
- Select joint → Joint Parameters auto-expands
- Select board → Board Dimensions auto-expands if collapsed
- Deselect → Sections stay visible but can be manually collapsed

---

## Code Organization

New module structure:

```
src/
├── main.rs
├── ui/
│   ├── mod.rs                 # Re-exports
│   ├── state.rs               # UiState resource
│   ├── panels/
│   │   ├── mod.rs
│   │   ├── left_panel.rs      # Tools & Libraries
│   │   └── right_panel.rs     # Properties & Info
│   ├── sections/
│   │   ├── mod.rs
│   │   ├── router_bits.rs     # Router bit browser
│   │   ├── joints.rs          # Joint selector
│   │   ├── wood_species.rs    # Wood species grid
│   │   ├── board_manager.rs   # Board list
│   │   ├── board_dimensions.rs # Dimension sliders (current)
│   │   ├── joint_params.rs    # Joint parameter editor
│   │   ├── project_info.rs    # Cut list, materials
│   │   └── settings.rs        # App settings
│   └── components/
│       ├── mod.rs
│       ├── wood_grid.rs       # Reusable wood species grid widget
│       ├── dimension_slider.rs # Consistent slider helper
│       └── board_list_item.rs # Board entry widget
├── wood_definitions/ (existing)
├── router_bits/ (NEW - future)
└── joints/ (NEW - future)
```

### Reusable Components

```rust
// components/dimension_slider.rs
pub fn dimension_slider(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f32,
    range: RangeInclusive<f32>,
    suffix: &str,
) -> bool {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.add(egui::Slider::new(value, range).suffix(suffix))
    }).inner.changed()
}

// components/wood_grid.rs
pub fn wood_species_grid(
    ui: &mut egui::Ui,
    selected: &mut WoodSpecies,
    filter: WoodFilter,
    show_details: bool,
) -> bool {
    // Grid layout with swatches + optional details
}
```

---

## Implementation Phases

### Phase 1: Foundation (Week 1)
- [ ] Create `ui/` module structure
- [ ] Move existing UI to `ui/sections/board_dimensions.rs`
- [ ] Implement `UiState` resource
- [ ] Create basic left/right panel layout
- [ ] Move wood species selector to left panel with collapsible header
- [ ] Move dimension sliders to right panel

**Milestone**: Application works with new layout, feature parity with current.

### Phase 2: Board Management (Week 2)
- [ ] Implement multi-board support
- [ ] Create `ui/sections/board_manager.rs`
- [ ] Add board selection system
- [ ] Add "Current Board" indicator in right panel
- [ ] Implement keyboard shortcuts (Tab to cycle)
- [ ] Add board weight and cost calculations

**Milestone**: Can create, select, and manage multiple boards.

### Phase 3: Enhanced Wood Species (Week 3)
- [ ] Create `ui/components/wood_grid.rs`
- [ ] Implement grid layout with color swatches
- [ ] Add filter dropdown
- [ ] Add search box
- [ ] Add "Show Details" toggle
- [ ] Use `WoodSpecies::properties()` for data

**Milestone**: Wood selection is visual, filterable, informative.

### Phase 4: Project Information (Week 4)
- [ ] Create `ui/sections/project_info.rs`
- [ ] Implement cut list generation
- [ ] Implement materials list generation
- [ ] Calculate totals across all boards
- [ ] Add export functionality (text format initially)

**Milestone**: Users can see and export project summaries.

### Phase 5: Settings & Persistence (Week 5)
- [ ] Create `ui/sections/settings.rs`
- [ ] Implement units toggle (inches/mm)
- [ ] Add display toggles
- [ ] Implement persistence system (save/load UiState)
- [ ] Add camera sensitivity slider
- [ ] Implement keyboard shortcuts for panel toggling

**Milestone**: Fully functional settings and state persistence.

### Phase 6+: Future Features
- Router Bits library and application
- Joints library and parameter editor
- Joint geometry generation

---

## Dependencies

**Keep current dependencies** - no new ones needed:
```toml
[dependencies]
bevy = "0.17"
bevy_egui = "0.38"
bevy_panorbit_camera = "0.33"
noise = "0.9"

# Add later for persistence:
serde = { version = "1.0", features = ["derive"] }
ron = "0.8"
```

**NO egui_dock** - unnecessary complexity. Built-in `SidePanel` + `CollapsingHeader` provide all needed organization.

---

## Why This Approach

### ✅ Advantages
1. **Familiar to CAD users**: Mirrors Fusion 360, Blender layouts
2. **Simple for woodworkers**: No complex window management
3. **Scalable**: Easy to add new sections
4. **Maintainable**: Clean module structure, reusable components
5. **Performant**: egui + Bevy handle this easily
6. **No new dependencies**: Uses built-in egui features

### ❌ Alternatives Rejected

**Tabbed Interface**: Can't see multiple sections at once, more clicks
**Multiple Floating Windows**: Window management nightmare, not beginner-friendly
**egui_dock**: Over-engineered for this application's needs
**Bottom Panel**: Wastes vertical space, unconventional for CAD apps

---

## Design Guidelines

### Visual
- Use egui's default dark theme
- Subtle customization: slightly darker panel backgrounds
- Minimal icons (use text labels primarily)
- Medium information density

### Accessibility
- Large click targets (30px+ buttons)
- Clear labels (no abbreviations)
- Visible selection feedback (color + shape indicators)
- Tooltips for technical terms
- Full keyboard navigation

### Performance
- egui is extremely fast for this use case
- Use `ScrollArea` for long lists (100+ boards)
- Pre-create wood swatches if needed
- Profile before optimizing

---

## Critical Files to Modify

1. `/Users/Brian/Documents/Woodworking/Canterbury/src/main.rs` - Add ui module, restructure
2. `/Users/Brian/Documents/Woodworking/Canterbury/src/ui/mod.rs` (NEW) - Module root
3. `/Users/Brian/Documents/Woodworking/Canterbury/src/ui/state.rs` (NEW) - UiState resource
4. `/Users/Brian/Documents/Woodworking/Canterbury/src/ui/panels/left_panel.rs` (NEW) - Left panel
5. `/Users/Brian/Documents/Woodworking/Canterbury/src/ui/panels/right_panel.rs` (NEW) - Right panel
