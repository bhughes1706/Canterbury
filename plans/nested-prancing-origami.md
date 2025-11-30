# Canterbury Project Management & Persistence System - Planning Document

## Context

Canterbury currently has no project saving/loading functionality. All work is ephemeral - closing the app loses all boards and arrangements. This planning document explores adding:
1. Local project file management
2. Project browser/switcher UI
3. Auto-save functionality
4. Cloud storage (stretch goal)

## Current State Analysis

### What Exists
- **Board data**: name, dimensions (length/width/thickness), wood_species enum
- **Transform data**: position (Vec3), rotation (Quat) - stored in Bevy Transform component
- **UI state**: panel layout, section states, display preferences, filters
- **Resources**: BoardCounter (tracks count for naming)

### What Doesn't Exist
- No serialization code (no serde derives)
- No file I/O (no save/load functions)
- No project metadata (name, description, created date)
- No "current project" concept
- No "New Project" / "Open Project" workflow

## Data to Save - Core Questions

### Question 1: Project Data Scope
**What should be included in a "project file"?**

**Must Save (Project-Specific)**:
- List of boards with:
  - name, length, width, thickness, wood_species
  - position (x, y, z)
  - rotation (quaternion or euler angles)
- Units system (Inches vs Millimeters) - defines measurement system for all dimensions

**Should NOT Save (User Preferences)**:
- Panel widths, open/closed states
- Section expanded/collapsed states
- Display toggles (grid, ground plane, dimensions)
- Camera sensitivity
- Wood species filters/search state
- Selected/hovered board markers

**Optional/Debatable**:
- Current camera position/focus (could restore view or reset to default)
- Lighting setup (main/fill light positions/intensities)
- BoardCounter value (for naming continuity vs just reconstruct)

### Question 2: Project Metadata
**What metadata should we track per project?**

Potential fields:
- Project name (required)
- Description (optional)
- Created date/time
- Last modified date/time
- Author/creator name (optional)
- Tags/categories (optional)
- Thumbnail/preview image (future)

### Question 3: File Format
**What serialization format should we use?**

**Option A: RON (Rusty Object Notation)**
- Pros: Human-readable, Rust-native, supports comments
- Cons: Less universal than JSON
- Example: `.canterbury` or `.cby` extension

**Option B: JSON**
- Pros: Universal format, many tools can read it
- Cons: No comments, verbose
- Example: `.json` extension

**Option C: Binary (bincode)**
- Pros: Smallest file size, fastest
- Cons: Not human-readable, harder to debug
- Example: `.cby` extension

**Recommendation**: Start with RON for development (readable debugging), potentially add JSON export later for interoperability.

---

## DRAFT PLAN - Awaiting User Input

## Project File Structure (RON Format)

```ron
ProjectFile(
    version: "1.0",
    metadata: ProjectMetadata(
        name: "Kitchen Table",
        description: Some("Farmhouse-style dining table with breadboard ends"),
        created_at: "2025-11-30T14:23:00Z",
        last_modified: "2025-11-30T16:45:00Z",
        author: None,
    ),
    settings: ProjectSettings(
        units: Inches,
        // Optional: preserve camera view
        // camera_position: Some((x, y, z)),
        // camera_focus: Some((x, y, z)),
    ),
    boards: [
        SavedBoard(
            name: "Top Board 1",
            length: 72.0,
            width: 8.0,
            thickness: 1.0,
            wood_species: WhiteOak,
            position: (0.0, 0.5, 0.0),
            rotation: (0.0, 0.0, 0.0, 1.0),  // quaternion (x, y, z, w)
        ),
        SavedBoard(
            name: "Leg 1",
            length: 29.0,
            width: 3.5,
            thickness: 3.5,
            wood_species: WhiteOak,
            position: (-30.0, 0.0, -15.0),
            rotation: (0.7071, 0.0, 0.0, 0.7071),  // 90° rotation
        ),
        // ... more boards
    ],
    board_counter: 12,
)
```

## File Management Strategy

### Local Storage Locations

**Primary Proposal**:
```
~/.canterbury/
├── projects/
│   ├── kitchen-table.cby
│   ├── bookshelf.cby
│   ├── workbench.cby
│   └── ...
├── autosave/
│   └── unsaved-project-2025-11-30.cby
└── preferences.ron  (user preferences - panel layout, display settings)
```

**Alternative - OS-Specific**:
- macOS: `~/Library/Application Support/Canterbury/projects/`
- Linux: `~/.local/share/canterbury/projects/`
- Windows: `%APPDATA%/Canterbury/projects/`

### Project Lifecycle

1. **New Project**
   - Starts with "Untitled Project"
   - Auto-saved to `autosave/` until explicitly saved
   - Prompts for name on first explicit save

2. **Open Existing Project**
   - Browse projects in `~/.canterbury/projects/`
   - Deserialize boards, spawn entities
   - Set as "current project"

3. **Save Project**
   - Ctrl+S or File → Save
   - Serialize all boards + metadata
   - Update last_modified timestamp
   - If "Untitled", prompt for name first

4. **Save As**
   - Creates new file with different name
   - Switches current project to new file

5. **Auto-Save**
   - Every 60 seconds (configurable)
   - If project has name, save to main file
   - If "Untitled", save to `autosave/`
   - Non-blocking (background thread)

## UI Integration

### File Menu (New Top Menu Bar)
```
File
├── New Project        (Ctrl+N)
├── Open Project...    (Ctrl+O)
├── Save               (Ctrl+S)
├── Save As...         (Ctrl+Shift+S)
├── Recent Projects    ▶
│   ├── Kitchen Table
│   ├── Bookshelf
│   └── Workbench
├── ───────────
└── Quit               (Ctrl+Q)
```

### Project Browser UI (Modal Dialog)

**Triggered by**: File → Open Project, or startup if no recent projects

**Layout**:
```
┌─────────────────────────────────────────────────┐
│ Open Project                              [X]   │
├─────────────────────────────────────────────────┤
│  Search: [____________]                         │
│                                                 │
│  ┌────────────────────────────────────────────┐│
│  │ ○ Kitchen Table          Modified: Today   ││
│  │   12 boards, White Oak & Walnut            ││
│  │                                             ││
│  │ ○ Bookshelf             Modified: 2 days   ││
│  │   8 boards, Pine                            ││
│  │                                             ││
│  │ ○ Workbench             Modified: 1 week   ││
│  │   16 boards, Maple & Birch                  ││
│  └────────────────────────────────────────────┘│
│                                                 │
│            [Cancel]  [Open Selected]            │
└─────────────────────────────────────────────────┘
```

### Status Bar (Bottom of Window)

```
┌────────────────────────────────────────────────────┐
│ Project: Kitchen Table  •  12 boards  •  Auto-save│
└────────────────────────────────────────────────────┘
```

Shows:
- Current project name
- Board count
- Save status (saved, unsaved changes, auto-saving...)

## Implementation Phases

### Phase 5A: Core Serialization (Foundation)
**Estimated Time**: 2-3 days

**Tasks**:
- [ ] Add dependencies: `serde`, `ron`, `chrono`
- [ ] Add serde derives to WoodSpecies enum
- [ ] Create `src/project/` module structure
- [ ] Define SavedBoard, ProjectMetadata, ProjectSettings, ProjectFile structs
- [ ] Implement serialize/deserialize for all types
- [ ] Handle Transform (Vec3, Quat) serialization
- [ ] Write unit tests for serialization round-trip

**Files to Create**:
- `src/project/mod.rs`
- `src/project/file_format.rs` (data structures)
- `src/project/persistence.rs` (save/load functions)

**Files to Modify**:
- `Cargo.toml` (add serde, ron, chrono)
- `src/wood_definitions/wood_species.rs` (add serde derive)
- `src/main.rs` (add project module)

### Phase 5B: File I/O & Storage (Backend)
**Estimated Time**: 2-3 days

**Tasks**:
- [ ] Implement `save_project()` function
- [ ] Implement `load_project()` function
- [ ] Create project directory structure (`~/.canterbury/projects/`)
- [ ] Handle file existence checks, error handling
- [ ] Implement project listing (scan directory)
- [ ] Add event-driven auto-save system:
  - [ ] Create `ProjectDirty` event (fired on board changes)
  - [ ] Debounce system (500ms after last change)
  - [ ] Save on: board add/delete, property change, transform change
- [ ] Add "saved/unsaved" status tracking

**Files to Create**:
- `src/project/storage.rs` (file system operations)
- `src/project/events.rs` (ProjectDirty event, debounce logic)

**Files to Modify**:
- `src/main.rs` (add CurrentProject resource, auto-save system, event handlers)

### Phase 5C: Project Management UI (Frontend)
**Estimated Time**: 2-3 days

**Tasks**:
- [ ] Create File menu with egui MenuBar
- [ ] Implement "New Project" flow (clear boards, reset state)
- [ ] Create project browser modal dialog
- [ ] Implement project list with search/filter
- [ ] Add "Save" / "Save As" functionality
- [ ] Create status bar showing current project
- [ ] Add keyboard shortcuts (Ctrl+N, Ctrl+O, Ctrl+S)
- [ ] Handle unsaved changes warning on quit/new

**Files to Create**:
- `src/ui/dialogs/project_browser.rs`
- `src/ui/components/file_menu.rs`
- `src/ui/components/status_bar.rs`

**Files to Modify**:
- `src/ui/mod.rs` (add dialogs module)
- `src/main.rs` (integrate file menu, status bar)

### Phase 5D: Polish & Edge Cases (Quality)
**Estimated Time**: 1-2 days

**Tasks**:
- [ ] Add "Recent Projects" to File menu
- [ ] Implement project name validation (no special chars in filename)
- [ ] Handle duplicate project names
- [ ] Add error dialogs for load/save failures
- [ ] Test with large projects (100+ boards)
- [ ] Add migration for future version changes
- [ ] Document file format in master plan

**Total Estimated Time**: 7-11 days (1.5 - 2 weeks)

---

## Cloud Storage (Stretch Goal)

**Not included in MVP - future consideration**

Potential approaches:
1. **Cloud Sync Services** (easiest)
   - User puts `~/.canterbury/projects/` in Dropbox/iCloud/Google Drive
   - No code changes needed
   - Relies on external service

2. **Built-in Cloud Backend** (complex)
   - Add authentication (email/password or OAuth)
   - Backend API (REST or GraphQL)
   - Database storage (PostgreSQL, MongoDB)
   - Sync conflicts resolution
   - Estimated effort: 4-6 weeks

**Recommendation**: Start with local files. Users can manually use cloud sync if desired. Evaluate cloud backend after MVP based on user demand.

---

## Critical Files Reference

### To Create:
1. `src/project/mod.rs`
2. `src/project/file_format.rs`
3. `src/project/persistence.rs`
4. `src/project/storage.rs`
5. `src/project/events.rs` (ProjectDirty event, debounce)
6. `src/ui/dialogs/mod.rs`
7. `src/ui/dialogs/project_browser.rs`
8. `src/ui/components/file_menu.rs`
9. `src/ui/components/status_bar.rs`

### To Modify:
1. `Cargo.toml` (add dependencies)
2. `src/main.rs` (add project module, CurrentProject resource, systems)
3. `src/wood_definitions/wood_species.rs` (add serde derive)
4. `src/ui/mod.rs` (add dialogs module)

---

## Design Decisions (Finalized)

### 1. Project Metadata - STANDARD
- Project name (required)
- Description (optional)
- Created date/time
- Last modified date/time
- ~~Author name~~ (not needed)
- ~~Tags/categories~~ (future feature)

### 2. Camera/View Preservation - RESET TO DEFAULT
- Do NOT save camera position/focus
- Always reset to default view on project load
- Simpler UX, less confusion when switching projects

### 3. Auto-Save Strategy - EVENT-DRIVEN (No Timer)
- Save automatically when:
  - Board added/deleted
  - Board properties changed (dimensions, wood species, name)
  - Board transform changed (position, rotation)
  - Project metadata changed (name, description)
- No background timer needed
- Debounce rapid changes (e.g., dragging slider) - save 500ms after last change

**Rationale**: More responsive than timer-based. User sees immediate "saved" feedback. No wasted saves when idle.

### 4. File Location - SIMPLE
- `~/.canterbury/projects/` for all platforms
- Easy for users to find and backup
- Simple implementation (no platform-specific logic)

### 5. File Format - RON
- `.cby` extension (Canterbury project file)
- Human-readable for debugging
- Rust-native with excellent serde support

### 6. Implementation Priority - PHASE 4 FIRST, THEN PHASE 5
**Sequencing**:
1. Phase 4: Project Information (cut lists, materials, totals)
2. Phase 5A-D: Project Management & Persistence

**Rationale**: Cut lists provide immediate practical value for woodworkers. Save/load builds on top of that foundation.

---

**Status**: Plan finalized and ready for implementation.
**Created**: 2025-11-30
**Finalized**: 2025-11-30
