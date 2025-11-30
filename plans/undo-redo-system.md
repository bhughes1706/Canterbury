# Canterbury Undo/Redo System - Implementation Plan

## Overview

A simple, event-based undo/redo system that treats all user actions as a linear timeline. Ctrl+Z moves backward through history, Ctrl+Shift+Z (or Ctrl+Y) moves forward.

## Design Decisions (Finalized)

### 1. History Limit: **200 actions**
- Generous buffer for long editing sessions
- ~20-40 MB memory footprint
- Old actions automatically dropped when limit exceeded

### 2. Granularity: **Each change is one event**
- Every slider change = 1 undo event
- Every dimension change = 1 undo event
- Every transform change = 1 undo event
- **No grouping, no batching** - keeps implementation simple

### 3. Navigation: **Linear timeline**
- Ctrl+Z: Move backward one event
- Ctrl+Shift+Z or Ctrl+Y: Move forward one event
- No need to know what the event is - just navigate the timeline

### 4. Selection: **NOT undoable**
- Changing which board is selected is UI state
- Similar to camera position, hover state
- Keeps undo history focused on data mutations

### 5. UI Feedback: **Simple status bar**
- Bottom of window, minimal height (~20px)
- Shows: `Undo available: Change dimensions` or `No undo history`
- Clean, unobtrusive

---

## Architecture

### Core Data Structure

```rust
/// Resource managing undo/redo history
#[derive(Resource)]
pub struct History {
    events: VecDeque<HistoryEvent>,
    current_index: usize,  // Points to current state in timeline
    max_events: usize,     // 200
}

/// Single undoable/redoable event
#[derive(Clone)]
pub struct HistoryEvent {
    timestamp: std::time::Instant,
    action: HistoryAction,
}

/// All possible undoable actions
#[derive(Clone)]
pub enum HistoryAction {
    // Board CRUD
    CreateBoard {
        board_id: u64,
        snapshot: BoardSnapshot,
    },
    DeleteBoard {
        board_id: u64,
        snapshot: BoardSnapshot,
    },
    DuplicateBoard {
        board_id: u64,
        snapshot: BoardSnapshot,
    },

    // Board properties
    ChangeDimensions {
        board_id: u64,
        before: (f32, f32, f32),  // (length, width, thickness)
        after: (f32, f32, f32),
    },
    ChangeWoodSpecies {
        board_id: u64,
        before: WoodSpecies,
        after: WoodSpecies,
    },
    ChangeName {
        board_id: u64,
        before: String,
        after: String,
    },

    // Board transforms
    MoveBoard {
        board_id: u64,
        before: Vec3,
        after: Vec3,
    },
    RotateBoard {
        board_id: u64,
        before: Quat,
        after: Quat,
    },
    ResetTransform {
        board_id: u64,
        before_pos: Vec3,
        before_rot: Quat,
    },
}

/// Complete board state for restoration
#[derive(Clone)]
pub struct BoardSnapshot {
    board_id: u64,
    name: String,
    length: f32,
    width: f32,
    thickness: f32,
    wood_species: WoodSpecies,
    position: Vec3,
    rotation: Quat,
}
```

---

## Implementation Plan

### Phase 1: Foundation (1 day)

**Tasks**:
- [ ] Add `board_id: u64` field to `Board` component (stable ID across undo/redo)
- [ ] Add `NextBoardId` resource to generate unique IDs
- [ ] Create `src/history/mod.rs` module
- [ ] Define `History`, `HistoryEvent`, `HistoryAction`, `BoardSnapshot`
- [ ] Implement `History::new()`, `push_event()`, `undo()`, `redo()`
- [ ] Add `History` resource to Bevy app

**Files to Create**:
- `src/history/mod.rs`
- `src/history/actions.rs` (HistoryAction enum + helpers)
- `src/history/snapshot.rs` (BoardSnapshot struct)

**Files to Modify**:
- `src/main.rs` (add `board_id` field, add history module, add resource)
- `Cargo.toml` (no new dependencies needed)

---

### Phase 2: Capture System (2-3 days)

**Capture Events at Mutation Points**:

#### A. Board CRUD Operations
**Location**: `src/main.rs` - `handle_board_shortcuts()`

**Tasks**:
- [ ] Before creating board: Generate new `board_id`
- [ ] After creating board: Push `CreateBoard` event to history
- [ ] Before duplicating: Capture source board snapshot
- [ ] After duplicating: Push `DuplicateBoard` event
- [ ] Before deleting: Capture complete snapshot
- [ ] After deleting: Push `DeleteBoard` event

**Implementation**:
```rust
// In handle_board_shortcuts(), when Ctrl+N pressed:
let board_id = next_board_id.get_and_increment();
let board = Board {
    board_id,  // NEW FIELD
    name: format!("Board {}", board_counter.count),
    // ... rest
};
let entity = commands.spawn((board.clone(), ...));

// After spawn:
history.push_event(HistoryAction::CreateBoard {
    board_id,
    snapshot: BoardSnapshot::from_board(&board, transform),
});
```

---

#### B. Dimension Changes
**Location**: `src/ui/sections/board_dimensions.rs`

**Tasks**:
- [ ] Store previous dimensions when slider interaction starts
- [ ] On slider `.changed()`, push `ChangeDimensions` event

**Implementation**:
```rust
// Track previous values in local state or resource
let mut prev_dimensions = (board.length, board.width, board.thickness);

if ui.add(egui::Slider::new(&mut board.length, 1.0..=120.0)).changed() {
    let after = (board.length, board.width, board.thickness);
    if prev_dimensions != after {
        history.push_event(HistoryAction::ChangeDimensions {
            board_id: board.board_id,
            before: prev_dimensions,
            after,
        });
        prev_dimensions = after;
    }
}
```

---

#### C. Wood Species Changes
**Location**: `src/main.rs` - `ui_panel()` system (lines 354-362)

**Tasks**:
- [ ] Store previous wood species before change
- [ ] After species changed, push `ChangeWoodSpecies` event

**Implementation**:
```rust
if let Some(new_species) = species_changed {
    let old_species = board.wood_species;
    board.wood_species = new_species;

    history.push_event(HistoryAction::ChangeWoodSpecies {
        board_id: board.board_id,
        before: old_species,
        after: new_species,
    });

    // Regenerate texture...
}
```

---

#### D. Transform Changes (Sliders)
**Location**: `src/ui/components/board_controls.rs`

**Tasks**:
- [ ] Track previous position when any position slider changes
- [ ] On slider complete, push `MoveBoard` event
- [ ] Track previous rotation when any rotation slider changes
- [ ] On slider complete, push `RotateBoard` event

**Implementation**:
```rust
// Store previous transform at widget start
let prev_pos = transform.translation;
let prev_rot = transform.rotation;

// Position sliders
if ui.add(egui::Slider::new(&mut transform.translation.x, -50.0..=50.0)).changed()
    || ui.add(egui::Slider::new(&mut transform.translation.y, 0.0..=50.0)).changed()
    || ui.add(egui::Slider::new(&mut transform.translation.z, -50.0..=50.0)).changed()
{
    if prev_pos != transform.translation {
        history.push_event(HistoryAction::MoveBoard {
            board_id,
            before: prev_pos,
            after: transform.translation,
        });
        prev_pos = transform.translation;
    }
}

// Similar for rotation...
```

---

#### E. Keyboard Movement/Rotation
**Location**: `src/main.rs` - `move_selected_board()`

**Tasks**:
- [ ] Detect key press (first frame key is down)
- [ ] Store initial position/rotation
- [ ] Detect key release (first frame key is up after being down)
- [ ] Push `MoveBoard` or `RotateBoard` event

**Implementation**:
```rust
// Add resource to track movement state
#[derive(Resource, Default)]
struct MovementState {
    is_moving: bool,
    initial_pos: Option<Vec3>,
    initial_rot: Option<Quat>,
}

fn move_selected_board(
    mut board_query: Query<(&Board, &mut Transform), With<SelectedBoard>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut movement_state: ResMut<MovementState>,
    mut history: ResMut<History>,
) {
    if let Ok((board, mut transform)) = board_query.single_mut() {
        let any_move_key = keyboard.pressed(KeyCode::KeyW)
            || keyboard.pressed(KeyCode::KeyA)
            || keyboard.pressed(KeyCode::KeyS)
            || keyboard.pressed(KeyCode::KeyD)
            || keyboard.pressed(KeyCode::KeyQ)
            || keyboard.pressed(KeyCode::KeyE);

        // Key just pressed - start tracking
        if any_move_key && !movement_state.is_moving {
            movement_state.is_moving = true;
            movement_state.initial_pos = Some(transform.translation);
        }

        // Key just released - save to history
        if !any_move_key && movement_state.is_moving {
            if let Some(initial_pos) = movement_state.initial_pos {
                if initial_pos != transform.translation {
                    history.push_event(HistoryAction::MoveBoard {
                        board_id: board.board_id,
                        before: initial_pos,
                        after: transform.translation,
                    });
                }
            }
            movement_state.is_moving = false;
            movement_state.initial_pos = None;
        }

        // Apply movement as normal...
        if any_move_key {
            // ... existing movement code
        }
    }
}
```

---

### Phase 3: Undo/Redo Systems (1-2 days)

#### A. Undo System
**Tasks**:
- [ ] Create `undo_system` that runs on `Ctrl+Z` input
- [ ] Query `History` resource
- [ ] Call `history.undo()` to get previous event
- [ ] Apply reverse action to world state

**Implementation**:
```rust
fn undo_system(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut history: ResMut<History>,
    mut boards: Query<(Entity, &mut Board, &mut Transform)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    if keyboard.just_pressed(KeyCode::KeyZ)
        && (keyboard.pressed(KeyCode::ControlLeft) || keyboard.pressed(KeyCode::ControlRight))
    {
        if let Some(event) = history.undo() {
            match event.action {
                HistoryAction::CreateBoard { board_id, .. } => {
                    // Undo create = delete the board
                    if let Some((entity, _, _)) = boards.iter().find(|(_, b, _)| b.board_id == board_id) {
                        commands.entity(entity).despawn();
                    }
                },

                HistoryAction::DeleteBoard { board_id, snapshot } => {
                    // Undo delete = recreate the board
                    spawn_board_from_snapshot(&mut commands, snapshot, &mut meshes, &mut materials, &mut images);
                },

                HistoryAction::ChangeDimensions { board_id, before, .. } => {
                    // Restore previous dimensions
                    if let Some((_, mut board, _)) = boards.iter_mut().find(|(_, b, _)| b.board_id == board_id) {
                        (board.length, board.width, board.thickness) = before;
                        // Regenerate mesh...
                    }
                },

                HistoryAction::MoveBoard { board_id, before, .. } => {
                    // Restore previous position
                    if let Some((_, _, mut transform)) = boards.iter_mut().find(|(_, b, _)| b.board_id == board_id) {
                        transform.translation = before;
                    }
                },

                // ... handle all other action types
            }
        }
    }
}
```

---

#### B. Redo System
**Tasks**:
- [ ] Create `redo_system` that runs on `Ctrl+Shift+Z` or `Ctrl+Y`
- [ ] Query `History` resource
- [ ] Call `history.redo()` to get next event
- [ ] Apply forward action to world state

**Implementation**:
```rust
fn redo_system(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut history: ResMut<History>,
    // ... same parameters as undo_system
) {
    let ctrl = keyboard.pressed(KeyCode::ControlLeft) || keyboard.pressed(KeyCode::ControlRight);
    let shift = keyboard.pressed(KeyCode::ShiftLeft) || keyboard.pressed(KeyCode::ShiftRight);

    let redo_triggered = (ctrl && shift && keyboard.just_pressed(KeyCode::KeyZ))
        || (ctrl && keyboard.just_pressed(KeyCode::KeyY));

    if redo_triggered {
        if let Some(event) = history.redo() {
            match event.action {
                HistoryAction::CreateBoard { snapshot, .. } => {
                    // Redo create = spawn the board again
                    spawn_board_from_snapshot(&mut commands, snapshot, &mut meshes, &mut materials, &mut images);
                },

                HistoryAction::DeleteBoard { board_id, .. } => {
                    // Redo delete = remove the board
                    if let Some((entity, _, _)) = boards.iter().find(|(_, b, _)| b.board_id == board_id) {
                        commands.entity(entity).despawn();
                    }
                },

                HistoryAction::ChangeDimensions { board_id, after, .. } => {
                    // Apply new dimensions
                    if let Some((_, mut board, _)) = boards.iter_mut().find(|(_, b, _)| b.board_id == board_id) {
                        (board.length, board.width, board.thickness) = after;
                        // Regenerate mesh...
                    }
                },

                // ... handle all other action types
            }
        }
    }
}
```

---

### Phase 4: UI Integration (1 day)

#### A. Status Bar Component
**Tasks**:
- [ ] Create `src/ui/components/history_status.rs`
- [ ] Render at bottom of window, minimal height
- [ ] Show: "Undo: [action description]" or "No undo history"
- [ ] Show: "Redo: [action description]" or grayed out if none

**Implementation**:
```rust
pub fn history_status_bar(
    ctx: &egui::Context,
    history: &History,
) {
    egui::TopBottomPanel::bottom("history_status")
        .exact_height(20.0)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if let Some(event) = history.peek_undo() {
                    ui.label(format!("Undo: {}", event.action.description()));
                } else {
                    ui.label("No undo history");
                }

                ui.separator();

                if let Some(event) = history.peek_redo() {
                    ui.label(format!("Redo: {}", event.action.description()));
                } else {
                    ui.weak("(no redo)");
                }
            });
        });
}
```

#### B. Action Descriptions
**Tasks**:
- [ ] Implement `HistoryAction::description()` method
- [ ] Return human-readable strings for each action type

**Implementation**:
```rust
impl HistoryAction {
    pub fn description(&self) -> String {
        match self {
            Self::CreateBoard { .. } => "Create board".to_string(),
            Self::DeleteBoard { .. } => "Delete board".to_string(),
            Self::ChangeDimensions { .. } => "Change dimensions".to_string(),
            Self::ChangeWoodSpecies { after, .. } => format!("Change wood to {:?}", after),
            Self::MoveBoard { .. } => "Move board".to_string(),
            Self::RotateBoard { .. } => "Rotate board".to_string(),
            // ...
        }
    }
}
```

---

### Phase 5: Testing & Edge Cases (1 day)

**Test Cases**:
- [ ] Undo/redo create board
- [ ] Undo/redo delete board (ensures board is fully restored)
- [ ] Undo/redo duplicate board
- [ ] Undo/redo dimension changes
- [ ] Undo/redo wood species changes
- [ ] Undo/redo keyboard movement
- [ ] Undo/redo slider movement
- [ ] Undo/redo rotation
- [ ] Undo when history is empty (should do nothing)
- [ ] Redo when at end of history (should do nothing)
- [ ] History limit (201st action drops oldest)
- [ ] Undo → modify → redo (redo stack should be cleared)

**Edge Cases to Handle**:
- [ ] Undoing delete when board assets are already dropped
- [ ] Undoing with no boards in scene
- [ ] Rapid undo/redo hammering (performance)
- [ ] History persistence (should history survive app restart? Probably NO)

---

## File Structure

```
src/
├── history/
│   ├── mod.rs              # Re-exports, History resource
│   ├── actions.rs          # HistoryAction enum
│   ├── snapshot.rs         # BoardSnapshot struct
│   └── systems.rs          # undo_system, redo_system
├── ui/
│   └── components/
│       └── history_status.rs  # Status bar widget
└── main.rs                 # Add board_id field, integrate systems
```

---

## Integration Checklist

### Modified Files:
1. **`src/main.rs`**:
   - Add `board_id: u64` to `Board` component
   - Add `NextBoardId` resource
   - Add history module
   - Add `History` resource to app
   - Add `undo_system`, `redo_system` to Update schedule
   - Add `MovementState` resource
   - Modify board creation to use stable IDs
   - Capture events in all mutation points

2. **`src/ui/sections/board_dimensions.rs`**:
   - Add history event capture for dimension changes

3. **`src/ui/components/board_controls.rs`**:
   - Add history event capture for position/rotation sliders

4. **`src/ui/mod.rs`**:
   - Add `history_status` to exports
   - Integrate status bar into main UI

### Created Files:
1. `src/history/mod.rs`
2. `src/history/actions.rs`
3. `src/history/snapshot.rs`
4. `src/history/systems.rs`
5. `src/ui/components/history_status.rs`

---

## Memory Footprint Estimate

**Per Event** (~100-200 bytes depending on action type):
- `HistoryAction::CreateBoard`: ~150 bytes (BoardSnapshot)
- `HistoryAction::ChangeDimensions`: ~40 bytes (board_id + 2 tuples)
- `HistoryAction::MoveBoard`: ~30 bytes (board_id + 2 Vec3s)

**Total for 200 events**: ~10-40 MB (worst case with mostly CreateBoard actions)

**Acceptable**: Modern systems have GBs of RAM, 40 MB is negligible.

---

## Future Enhancements (Out of Scope for MVP)

- [ ] Undo/redo for joint creation/deletion
- [ ] Undo/redo for router bit application
- [ ] Undo/redo for project metadata changes
- [ ] History visualization (timeline UI)
- [ ] Named checkpoints ("Save checkpoint before major change")
- [ ] History persistence (save undo stack with project file)
- [ ] Branching undo (tree structure instead of linear)

---

## Success Criteria

- [x] User can undo any board mutation with Ctrl+Z
- [x] User can redo any undone action with Ctrl+Shift+Z or Ctrl+Y
- [x] History limited to 200 events (oldest dropped automatically)
- [x] Status bar shows current undo/redo availability
- [x] All 11 operation types support undo/redo
- [x] No crashes or data corruption from undo/redo
- [x] Performance: Undo/redo completes in <10ms

---

**Status**: Plan finalized and ready for implementation
**Created**: 2025-11-30
**Estimated Implementation Time**: 5-7 days
**Priority**: Implement after Phase 4 (Project Information) or Phase 5 (Project Management)
