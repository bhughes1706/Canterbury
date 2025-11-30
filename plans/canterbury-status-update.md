# Canterbury Master Plan - Status Update

## Current Implementation Status

### Phase 0: Foundation ✅ COMPLETED
- [x] Camera system (bevy_panorbit_camera)
- [x] Units library decision (custom newtype wrapper)
- [x] Rendering strategy (non-destructive overlay meshes)

### Phase 1: UI Restructure ✅ COMPLETED
- [x] Create `src/ui/` module structure
- [x] Create `UiState` resource (default units: Inches)
- [x] Implement left/right panel layout (300px default, balanced)
- [x] Move existing UI to `ui/sections/board_dimensions.rs`
- [x] Move wood species to left panel (collapsible)
- [x] Move board dimensions to right panel

### Phase 2: Multi-Board Support ✅ COMPLETED
- [x] Create `src/units.rs` with Inches, Millimeters, Degrees, Radians
- [x] Update Board component to support multiple boards
- [x] Create `ui/sections/board_manager.rs` (detailed format)
- [x] Implement board selection system
- [x] Add keyboard shortcuts (Tab, Ctrl+N, Ctrl+D, Delete)
- [x] Add weight/cost calculations to Board Dimensions

### Phase 3: Enhanced Wood Species UI ✅ COMPLETED
- [x] Create `ui/components/wood_grid.rs`
- [x] Implement grid layout with color swatches
- [x] Add filter dropdown (All, Beginner-Friendly, Hardwood, Softwood, Exotic, Affordable)
- [x] Add search box
- [x] Add "Show Details" toggle (Janka, cost, workability)

### Phase 3.5: Interactive Board Selection ✅ COMPLETED (Not in original plan)
**Added between Phase 3 and Phase 4**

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

**Files Created/Modified**:
- `src/main.rs`: Added hover/click systems, marker components, outline rendering
- Integration with existing board selection (works with keyboard shortcuts)

### Phase 3.6: Viewport Controls ✅ COMPLETED (Not in original plan)
**UI enhancement for camera and lighting control**

Features implemented:
- [x] Viewport overlay widget (bottom-right corner)
- [x] Camera position display (X, Y, Z)
- [x] Camera distance from origin display
- [x] Camera focus point controls (X, Y, Z sliders)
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
- Likely related to bevy_panorbit_camera internal state management
- Attempted fix: manage_camera_input system (disabled camera when egui wants input)
- Issue persists - may need alternative camera solution or workaround

### Phase 3.7: Board Transform Controls ✅ COMPLETED (Not in original plan)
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
- Integrated into `ui_panel` system with proper query filtering

**Files Created**:
- `src/ui/components/board_controls.rs`
- `src/ui/components/mod.rs` (updated)

**Query Conflicts Fixed**:
- Added `Without<SelectedBoard>` to camera and light queries in ui_panel
- Prevents Bevy ECS query conflicts when modifying board transform

### Current File Structure

```
src/
├── main.rs                    # Main app, systems, board interaction
├── units.rs                   # Inches, Millimeters, Degrees, Radians ✅
├── ui/
│   ├── mod.rs                 # UI module exports ✅
│   ├── state.rs               # UiState resource ✅
│   ├── panels/
│   │   ├── mod.rs             ✅
│   │   ├── left_panel.rs      # Tools & libraries panel ✅
│   │   └── right_panel.rs     # Properties panel ✅
│   ├── sections/
│   │   ├── mod.rs             ✅
│   │   ├── wood_species.rs    # Wood selector ✅
│   │   ├── board_manager.rs   # Board list (partial) ✅
│   │   └── board_dimensions.rs # Dimension controls (partial) ✅
│   └── components/
│       ├── mod.rs             ✅
│       ├── wood_grid.rs       # Wood species grid with filters ✅
│       ├── viewport_overlay.rs # Camera & lighting controls ✅
│       └── board_controls.rs  # Board transform controls ✅
└── wood_definitions/
    ├── mod.rs                 ✅
    ├── wood_species.rs        # Species enum & properties ✅
    └── texture.rs             # Procedural grain generation ✅
```

### Dependencies Status

**Currently in Cargo.toml**:
```toml
bevy = "0.17"
bevy_egui = "0.38"
bevy_panorbit_camera = "0.33"
noise = "0.9"
```

**To Add in Future Phases**:
- Phase 5: `serde`, `ron` (persistence)
- Phase 6: `bevy_rapier3d` (joinery collisions)

## Next Steps

### Immediate Next Phase Options:

**Option A: Phase 4 - Project Information**
- Calculate totals (board feet, weight, cost across all boards)
- Generate cut list
- Generate materials list
- Export functionality (text initially, PDF stretch goal)
- Estimated time: 1 week

**Option B: Phase 5 - Settings & Persistence**
- Complete settings panel
- Implement units toggle (Inches ↔ Millimeters)
- Add display toggles (grid, ground plane, dimensions)
- State persistence (save/load UiState to ~/.config/canterbury/ui_state.ron)
- Keyboard shortcuts for panel toggling
- Estimated time: 1 week

**Option C: Fix Camera Focus Control Issue**
- Investigate bevy_panorbit_camera limitations
- Possible solutions:
  - Workaround within plugin constraints
  - Custom camera control system
  - Accept limitation and move on
- Estimated time: 2-4 hours if workaround exists, 1-2 days for custom solution

**Option D: Phase 6+ - Begin Joinery System**
- Start foundation for joint system
- Add Rapier physics
- Create joinery module structure
- Estimated time: Multiple weeks (complex system)

## Technical Debt & Known Issues

1. **Camera Focus Point Reset** (Medium Priority)
   - Focus point sliders work but value snaps back to (0,0,0)
   - bevy_panorbit_camera appears to override manual focus changes
   - May need custom camera solution or accept limitation

2. **Incomplete Board Manager** (Low Priority)
   - Board list exists but lacks right-click context menu
   - Missing: Rename, visual improvements
   - Functional for current needs

3. **Missing State Persistence** (Phase 5)
   - UI state doesn't save between sessions
   - Board positions don't persist
   - Settings reset on app restart

4. **No Undo/Redo** (Stretch Goal)
   - All operations are destructive
   - Plan: Event-sourcing pattern in future

## Completion Metrics

**Phases 0-3 Complete**: ~40% of MVP functionality
- ✅ Foundation (rendering, camera, units)
- ✅ UI structure (panels, layout)
- ✅ Multi-board support
- ✅ Wood species selection
- ✅ Board interaction (hover, select, transform)
- ✅ Viewport controls (camera, lighting)

**Remaining for MVP**:
- ⏳ Project information (cut lists, totals)
- ⏳ Settings & persistence
- ⏳ Joinery system (largest remaining feature)
- ⏳ Router bits (after joinery)

## Recommendations

1. **Proceed to Phase 4 or 5** - Both are valuable next steps
   - Phase 4 adds practical woodworking features (cut lists)
   - Phase 5 improves UX (persistence, settings)

2. **Camera Focus Issue** - Defer unless critical
   - Current workaround: Use middle-mouse pan (built into bevy_panorbit_camera)
   - Can revisit if becomes blocking issue

3. **Documentation** - Update master plan with:
   - Phases 3.5, 3.6, 3.7 additions
   - Known camera focus issue
   - Updated completion status

---

**Last Updated**: 2025-11-30
**Current Status**: Phases 0-3 complete, evaluating Phase 4 vs 5 vs joinery
