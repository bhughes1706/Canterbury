# Canterbury MCP Server Integration - AI-Driven Furniture Creation

## Vision & Purpose

**Primary Goal**: Enable AI to programmatically create furniture in Canterbury by analyzing photos. This is the **main goal** of Canterbury - bridging the gap between real-world furniture inspiration and 3D woodworking design.

**User Workflow**:
1. User takes photo of chair/table/cabinet
2. User sends photo to AI (Claude/GPT)
3. AI analyzes furniture structure → generates MCP commands
4. Canterbury receives commands → spawns boards with positions and joinery
5. User refines design in Canterbury UI

---

## Architecture Overview

### Embedded MCP Server (Decision: 1A)

**Pattern**: Async MCP server embedded in Bevy's sync event loop

```
┌─────────────────────────────────────────────────┐
│  Canterbury (Bevy 0.17 Application)             │
│                                                  │
│  ┌──────────────┐         ┌─────────────────┐  │
│  │ Bevy ECS     │◄────────│ MCP Bridge      │  │
│  │ (Sync)       │ Events  │ (Command Queue) │  │
│  │              │         │                 │  │
│  │ - Boards     │         │ tokio::mpsc     │  │
│  │ - Transforms │         │ channel         │  │
│  │ - Systems    │         │                 │  │
│  └──────────────┘         └─────────────────┘  │
│                                   ▲             │
│                                   │             │
│                            ┌──────┴──────┐     │
│                            │ MCP Server  │     │
│                            │ (Async)     │     │
│                            │             │     │
│                            │ tokio       │     │
│                            │ runtime     │     │
│                            └─────────────┘     │
│                                   ▲             │
└───────────────────────────────────┼─────────────┘
                                    │
                            Unix Socket / stdio
                                    │
                            ┌───────┴────────┐
                            │ AI Client      │
                            │ (Claude/GPT)   │
                            └────────────────┘
```

**Key Components**:

1. **MCP Server** (async tokio task)
   - Listens on Unix socket or stdio
   - Receives JSON-RPC 2.0 requests
   - Validates MCP tool calls
   - Sends commands to Bevy via channel

2. **MCP Bridge** (Bevy resource + system)
   - `McpCommandQueue` resource (tokio::mpsc receiver)
   - `process_mcp_commands` system (runs every frame)
   - Translates MCP commands → Bevy operations (spawn, modify, query)
   - Sends responses back to MCP server

3. **Command Channel**:
   - `tokio::mpsc::unbounded_channel<McpCommand>`
   - MCP server (sender) → Bevy system (receiver)
   - Non-blocking, thread-safe

---

## MCP Tool Definitions

### Tool 1: `create_board`

**Purpose**: Create a single board with dimensions and positioning

```json
{
  "name": "create_board",
  "description": "Create a new board (rectangular piece of wood) in the Canterbury project",
  "inputSchema": {
    "type": "object",
    "properties": {
      "name": { "type": "string", "description": "Board name (e.g., 'Left Leg', 'Top Rail')" },
      "wood_species": {
        "type": "string",
        "enum": ["WhiteOak", "RedOak", "Maple", "Pine", "Walnut", "Cherry", "Ash", "Birch", "Mahogany", "Teak", "Poplar", "Cedar", "Hickory", "Alder", "Beech", "Sapele", "Padauk", "Wenge", "Zebrawood", "Rosewood"],
        "description": "Type of wood for this board"
      },
      "length": { "type": "number", "minimum": 1.0, "maximum": 120.0, "description": "Length in inches" },
      "width": { "type": "number", "minimum": 0.5, "maximum": 24.0, "description": "Width in inches" },
      "thickness": { "type": "number", "minimum": 0.25, "maximum": 3.0, "description": "Thickness in inches" },
      "position": {
        "oneOf": [
          {
            "type": "object",
            "properties": {
              "type": { "const": "absolute" },
              "x": { "type": "number" },
              "y": { "type": "number" },
              "z": { "type": "number" }
            },
            "required": ["type", "x", "y", "z"]
          },
          {
            "type": "object",
            "properties": {
              "type": { "const": "relative" },
              "parent_board_id": { "type": "string", "description": "ID of board to attach to" },
              "edge": {
                "type": "string",
                "enum": ["top", "bottom", "front", "back", "left", "right"],
                "description": "Which edge/face of parent to attach to"
              },
              "alignment": {
                "type": "string",
                "enum": ["flush", "centered", "start", "end"],
                "default": "centered",
                "description": "How to align along the edge"
              },
              "offset": {
                "type": "number",
                "default": 0.0,
                "description": "Distance from edge in inches (positive = away from parent)"
              }
            },
            "required": ["type", "parent_board_id", "edge"]
          }
        ],
        "description": "Board position (absolute world coords or relative to another board)"
      },
      "rotation": {
        "type": "object",
        "properties": {
          "x": { "type": "number", "description": "Rotation around X axis (degrees)" },
          "y": { "type": "number", "description": "Rotation around Y axis (degrees)" },
          "z": { "type": "number", "description": "Rotation around Z axis (degrees)" }
        },
        "description": "Board rotation in degrees (optional)"
      }
    },
    "required": ["name", "wood_species", "length", "width", "thickness"]
  }
}
```

**Returns**:
```json
{
  "board_id": "uuid-string",
  "name": "Left Leg",
  "dimensions": { "length": 36, "width": 2, "thickness": 2 },
  "wood_species": "Walnut",
  "position": { "x": 0, "y": 0, "z": 0 },
  "board_feet": 1.0,
  "weight_lbs": 3.2,
  "cost_usd": 8.50,
  "suggested_joints": [
    {
      "with_board": "potential_seat_board",
      "joint_type": "MortiseTenon",
      "confidence": 0.85,
      "reason": "Perpendicular intersection at top of leg"
    }
  ]
}
```

---

### Tool 2: `create_furniture_template`

**Purpose**: Generate complete furniture from template with customization

```json
{
  "name": "create_furniture_template",
  "description": "Create a complete piece of furniture from a predefined template",
  "inputSchema": {
    "type": "object",
    "properties": {
      "template": {
        "type": "string",
        "enum": ["dining_chair", "armchair", "dining_table", "coffee_table", "bookshelf", "floating_shelf"],
        "description": "Type of furniture to create"
      },
      "style": {
        "type": "string",
        "enum": ["farmhouse", "modern", "traditional", "shaker", "contemporary"],
        "description": "Style variant of the furniture"
      },
      "wood_species": {
        "type": "string",
        "description": "Wood species for all boards (can override per-component)"
      },
      "dimensions": {
        "type": "object",
        "description": "Overall dimensions (template-specific)",
        "properties": {
          "height": { "type": "number" },
          "width": { "type": "number" },
          "depth": { "type": "number" },
          "seat_height": { "type": "number", "description": "For chairs (16-20 inches typical)" },
          "shelf_count": { "type": "integer", "description": "For shelves" }
        }
      },
      "joinery_style": {
        "type": "string",
        "enum": ["simple", "traditional", "advanced"],
        "default": "traditional",
        "description": "Complexity of joinery (affects joint suggestions)"
      }
    },
    "required": ["template", "wood_species"]
  }
}
```

**Returns**:
```json
{
  "furniture_id": "uuid-string",
  "template": "dining_chair",
  "style": "farmhouse",
  "boards": [
    { "board_id": "uuid1", "name": "Front Left Leg", "role": "leg" },
    { "board_id": "uuid2", "name": "Front Right Leg", "role": "leg" },
    { "board_id": "uuid3", "name": "Back Left Leg", "role": "leg" },
    { "board_id": "uuid4", "name": "Back Right Leg", "role": "leg" },
    { "board_id": "uuid5", "name": "Seat Front Rail", "role": "stretcher" },
    // ... 10-15 total boards
  ],
  "suggested_joints": [
    {
      "board_a": "uuid1",
      "board_b": "uuid5",
      "joint_type": "MortiseTenon",
      "location": "top_of_leg"
    }
    // ... all joints
  ],
  "total_board_feet": 12.5,
  "total_cost_usd": 156.25,
  "total_weight_lbs": 28.3
}
```

---

### Tool 3: `list_boards`

**Purpose**: Query all boards in current project

```json
{
  "name": "list_boards",
  "description": "List all boards in the current Canterbury project",
  "inputSchema": {
    "type": "object",
    "properties": {
      "filter": {
        "type": "object",
        "properties": {
          "wood_species": { "type": "string" },
          "min_length": { "type": "number" },
          "max_length": { "type": "number" }
        }
      }
    }
  }
}
```

**Returns**: Array of board objects

---

### Tool 4: `modify_board`

**Purpose**: Update existing board properties

```json
{
  "name": "modify_board",
  "description": "Modify an existing board's properties",
  "inputSchema": {
    "type": "object",
    "properties": {
      "board_id": { "type": "string" },
      "updates": {
        "type": "object",
        "properties": {
          "name": { "type": "string" },
          "length": { "type": "number" },
          "width": { "type": "number" },
          "thickness": { "type": "number" },
          "wood_species": { "type": "string" },
          "position": { "type": "object" },
          "rotation": { "type": "object" }
        }
      }
    },
    "required": ["board_id", "updates"]
  }
}
```

---

### Tool 5: `delete_board`

```json
{
  "name": "delete_board",
  "description": "Remove a board from the project",
  "inputSchema": {
    "type": "object",
    "properties": {
      "board_id": { "type": "string" }
    },
    "required": ["board_id"]
  }
}
```

---

### Tool 6: `suggest_joints`

**Purpose**: Get AI-suggested joints between two boards

```json
{
  "name": "suggest_joints",
  "description": "Get suggested joinery between two boards based on their positions and orientations",
  "inputSchema": {
    "type": "object",
    "properties": {
      "board_a_id": { "type": "string" },
      "board_b_id": { "type": "string" },
      "strength_requirement": {
        "type": "string",
        "enum": ["decorative", "medium", "structural"],
        "default": "medium"
      }
    },
    "required": ["board_a_id", "board_b_id"]
  }
}
```

**Returns**:
```json
{
  "suggestions": [
    {
      "joint_type": "MortiseTenon",
      "confidence": 0.92,
      "strength": "structural",
      "difficulty": "medium",
      "reason": "Perpendicular T-joint, 90° angle, leg supports horizontal member",
      "parameters": {
        "tenon_length": 2.0,
        "tenon_thickness": 0.5,
        "mortise_depth": 2.25
      }
    },
    {
      "joint_type": "Dado",
      "confidence": 0.65,
      "strength": "medium",
      "difficulty": "easy"
    }
  ]
}
```

---

### Tool 7: `get_wood_species_info`

```json
{
  "name": "get_wood_species_info",
  "description": "Get detailed information about a wood species",
  "inputSchema": {
    "type": "object",
    "properties": {
      "species": { "type": "string" }
    },
    "required": ["species"]
  }
}
```

**Returns**: Janka hardness, density, cost, workability, beginner-friendly rating

---

### Tool 8: `export_cut_list`

```json
{
  "name": "export_cut_list",
  "description": "Generate a cut list for all boards in the project",
  "inputSchema": {
    "type": "object",
    "properties": {
      "format": {
        "type": "string",
        "enum": ["json", "text", "csv"],
        "default": "json"
      }
    }
  }
}
```

---

## Furniture Template System

### Template: Dining Chair (Farmhouse Style)

**Parameters**:
- `seat_height`: 18" (default)
- `seat_width`: 16"
- `seat_depth`: 16"
- `back_height`: 36" (from floor)
- `wood_species`: Configurable

**Boards** (10 total):
1. **4 Legs**: 2" x 2" x 36" (front legs slightly shorter, 18" to seat)
2. **4 Stretchers**: 1.5" x 1.5" x 14" (connect legs, 6" from floor)
3. **1 Seat**: 16" x 16" x 0.75"
4. **2 Back Slats**: 3" x 0.75" x 18"

**Positioning Logic**:
```rust
// Front left leg at origin
create_board("Front Left Leg", walnut, 36, 2, 2, position: {x: 0, y: 0, z: 0})

// Front right leg (relative to left)
create_board("Front Right Leg", walnut, 36, 2, 2, position: {
  type: "relative",
  parent_board_id: "front_left_leg",
  edge: "right",
  offset: 16.0  // Seat width
})

// Front stretcher (connects two legs)
create_board("Front Stretcher", walnut, 14, 1.5, 1.5, position: {
  type: "relative",
  parent_board_id: "front_left_leg",
  edge: "bottom",
  offset: 6.0,  // Height from floor
  alignment: "centered"
})

// ... etc for all boards
```

**Joinery Suggestions**:
- Legs ↔ Stretchers: Mortise & Tenon
- Legs ↔ Seat: Mortise & Tenon (or dowels for simpler build)
- Back Slats ↔ Back Legs: Dado or mortise

---

### Template: Dining Table

**Parameters**:
- `table_height`: 30" (standard)
- `table_length`: 72" (seats 6-8)
- `table_width`: 36"
- `apron_height`: 6"

**Boards** (9 total):
1. **4 Legs**: 4" x 4" x 29.25" (height minus top thickness)
2. **4 Aprons**: 6" x 0.75" x (length/width minus leg thickness)
3. **1 Top**: 72" x 36" x 1.5" (could be multiple glued boards)

---

### Template: Bookshelf

**Parameters**:
- `height`: 72"
- `width`: 36"
- `depth`: 12"
- `shelf_count`: 4

**Boards** (9 total):
1. **2 Sides**: 72" x 12" x 0.75"
2. **1 Top**: 36" x 12" x 0.75"
3. **1 Bottom**: 36" x 12" x 0.75"
4. **4 Shelves**: 34.5" x 11.25" x 0.75" (adjustable with dado slots)
5. **1 Back Panel** (optional): 36" x 72" x 0.25" (plywood)

**Joinery**:
- Sides ↔ Top/Bottom: Dado or Rabbet
- Shelves: Dado slots every 2" for adjustability

---

## Relative Positioning API Design

### Edge/Face Identification System

Each board (cuboid) has 6 faces and 12 edges:

**Faces**:
- `top`: +Y face (thickness dimension)
- `bottom`: -Y face
- `front`: -Z face (width dimension)
- `back`: +Z face
- `left`: -X face (length dimension)
- `right`: +X face

**Edges** (12 total):
- 4 length edges (along X-axis)
- 4 width edges (along Z-axis)
- 4 thickness edges (along Y-axis)

### Attachment Logic

```rust
pub enum Attachment {
    Absolute { x: f32, y: f32, z: f32 },
    Relative {
        parent_board_id: String,
        face: Face,  // Which face of parent
        alignment: Alignment,
        offset: f32,
    },
}

pub enum Face {
    Top, Bottom, Front, Back, Left, Right
}

pub enum Alignment {
    Flush,      // New board flush with parent face
    Centered,   // Centered along the edge
    Start,      // Aligned to start of edge
    End,        // Aligned to end of edge
}
```

**Example**: Attach leg to table apron
```
parent: Apron (72" x 6" x 0.75")
child: Leg (4" x 4" x 29.25")

position: {
  type: "relative",
  parent_board_id: "front_apron",
  face: "bottom",      // Attach to bottom of apron
  alignment: "start",  // At left end
  offset: 0.0          // Flush with apron
}

Result: Leg positioned at left end of apron, extending downward
```

---

## Implementation Phases

### Phase MCP-1: Foundation & Basic Board Operations (1 week)

**Goal**: MCP server responds to basic board CRUD commands

**Tasks**:
- [ ] Add dependencies: `tokio`, `serde_json`, `uuid`
- [ ] Create `src/mcp/` module structure
- [ ] Implement async MCP server (stdio transport initially)
- [ ] Create `McpCommand` enum (Create, Delete, Modify, List, Query)
- [ ] Implement `McpCommandQueue` resource + bridge system
- [ ] Create `process_mcp_commands` Bevy system
- [ ] Implement `create_board` tool (absolute positioning only)
- [ ] Implement `list_boards` tool
- [ ] Implement `delete_board` tool
- [ ] Implement `modify_board` tool
- [ ] Write integration tests

**Files to Create**:
- `src/mcp/mod.rs`
- `src/mcp/server.rs` (async MCP server, tokio runtime)
- `src/mcp/tools.rs` (tool definitions and schemas)
- `src/mcp/commands.rs` (McpCommand enum, serialization)
- `src/mcp/bridge.rs` (Bevy resource + system for command processing)

**Files to Modify**:
- `Cargo.toml` (add dependencies)
- `src/main.rs` (spawn MCP server task, add bridge system)

**Success Criteria**:
- AI can create boards via MCP with absolute positions
- AI can list all boards and get their properties
- AI can modify board dimensions/positions
- AI can delete boards
- All operations return proper JSON-RPC responses

---

### Phase MCP-2: Relative Positioning & Spatial Reasoning (1 week)

**Goal**: Support relative board positioning and attachment

**Tasks**:
- [ ] Implement `Face` and `Alignment` enums
- [ ] Create relative positioning calculator
- [ ] Handle rotation relative to parent board
- [ ] Add constraint validation (prevent impossible positions)
- [ ] Update `create_board` tool to support relative positioning
- [ ] Implement spatial conflict detection (boards overlapping)
- [ ] Add `reposition_board` convenience function

**Files to Create**:
- `src/mcp/positioning.rs` (relative position calculations)
- `src/mcp/spatial.rs` (collision detection, spatial queries)

**Files to Modify**:
- `src/mcp/tools.rs` (update create_board schema)
- `src/mcp/bridge.rs` (add position calculation logic)

**Success Criteria**:
- AI can attach leg to table using `edge: "bottom"`
- AI can align stretcher between two legs using `alignment: "centered"`
- Invalid positions (e.g., offset into parent board) return errors
- Boards maintain relationships when parent moves (future: constraint system)

---

### Phase MCP-3: Furniture Templates (1 week)

**Goal**: Provide pre-built furniture templates with customization

**Tasks**:
- [ ] Define `FurnitureTemplate` trait
- [ ] Implement `dining_chair` template (farmhouse style)
- [ ] Implement `dining_table` template
- [ ] Implement `bookshelf` template
- [ ] Create template customization system (dimensions, wood, style variants)
- [ ] Implement `create_furniture_template` tool
- [ ] Generate joinery suggestions for templates
- [ ] Add template validation (dimensions in valid ranges)

**Files to Create**:
- `src/mcp/templates/mod.rs`
- `src/mcp/templates/chair.rs`
- `src/mcp/templates/table.rs`
- `src/mcp/templates/shelf.rs`

**Files to Modify**:
- `src/mcp/tools.rs` (add create_furniture_template)
- `src/mcp/bridge.rs` (handle template commands)

**Success Criteria**:
- AI can create `dining_chair` with `create_furniture_template("dining_chair", "farmhouse", "walnut")`
- Template spawns 10 boards in correct positions
- Customizing seat height adjusts all related boards proportionally
- Returns list of board IDs and suggested joints

---

### Phase MCP-4: Joinery Intelligence & Suggestions (1 week)

**Goal**: Analyze board relationships and suggest appropriate joints

**Tasks**:
- [ ] Implement spatial relationship detection (perpendicular, parallel, T-joint, L-joint)
- [ ] Create joinery rule engine (if perpendicular + structural → mortise-tenon)
- [ ] Implement `suggest_joints` tool
- [ ] Add confidence scoring for joint suggestions
- [ ] Generate joint parameters based on board dimensions
- [ ] Integrate with future joinery system (Phase 6+ of master plan)
- [ ] Store joinery intent metadata on boards

**Files to Create**:
- `src/mcp/joinery_advisor.rs` (spatial analysis + suggestion engine)

**Files to Modify**:
- `src/mcp/tools.rs` (add suggest_joints tool)
- `src/main.rs` (add JoineryIntent component to boards - future-proofing)

**Success Criteria**:
- AI gets correct joint suggestions for leg-to-apron connection (mortise-tenon)
- Confidence scores correlate with joint appropriateness
- Joint parameters (tenon thickness, mortise depth) are dimensionally valid
- Suggestions can be stored for later implementation when joinery system exists

---

### Phase MCP-5: Advanced Features & Polish (1 week)

**Goal**: Camera control, export, and production-ready features

**Tasks**:
- [ ] Implement `set_camera_view` tool (frame furniture, perspective angles)
- [ ] Implement `export_cut_list` tool
- [ ] Implement `get_wood_species_info` tool
- [ ] Add MCP server error handling and recovery
- [ ] Add request rate limiting (prevent AI from overwhelming Bevy)
- [ ] Add command batching (execute multiple board creates in one frame)
- [ ] Add MCP server logging and debugging
- [ ] Write comprehensive MCP tool documentation
- [ ] Add example AI prompts for common tasks

**Files to Create**:
- `src/mcp/camera.rs` (camera positioning logic)
- `src/mcp/export.rs` (cut list generation)

**Files to Modify**:
- `src/mcp/server.rs` (add rate limiting, batching)
- `src/mcp/tools.rs` (add camera, export, wood info tools)

**Success Criteria**:
- AI can frame created furniture with `set_camera_view("perspective", distance: 80)`
- AI can export cut list in JSON/CSV format
- AI can query wood species properties before choosing wood
- Server handles 50+ rapid commands without crashing Bevy
- Clear error messages for all failure modes

---

## Technical Architecture Details

### Async-Sync Bridge Pattern

**Problem**: Bevy runs on single-threaded event loop, MCP server needs async I/O

**Solution**: Tokio task + mpsc channel bridge

```rust
// src/mcp/server.rs
pub async fn run_mcp_server(command_tx: tokio::sync::mpsc::UnboundedSender<McpCommand>) {
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();

    loop {
        // Read JSON-RPC request from stdin
        let request = read_jsonrpc_request(&mut stdin).await?;

        // Parse MCP tool call
        let command = parse_mcp_tool_call(&request)?;

        // Send to Bevy (non-blocking)
        command_tx.send(command)?;

        // Wait for response from Bevy
        let response = command.response_receiver.await?;

        // Write JSON-RPC response to stdout
        write_jsonrpc_response(&mut stdout, response).await?;
    }
}
```

```rust
// src/mcp/bridge.rs
#[derive(Resource)]
pub struct McpCommandQueue {
    receiver: tokio::sync::mpsc::UnboundedReceiver<McpCommand>,
}

pub fn process_mcp_commands(
    mut queue: ResMut<McpCommandQueue>,
    mut commands: Commands,
    board_query: Query<(Entity, &Board, &Transform)>,
    // ... other queries
) {
    // Process up to 10 commands per frame (prevent frame drops)
    for _ in 0..10 {
        if let Ok(mcp_command) = queue.receiver.try_recv() {
            match mcp_command {
                McpCommand::CreateBoard { name, species, length, width, thickness, position, response_tx } => {
                    // Spawn board entity
                    let board_id = spawn_board(&mut commands, name, species, length, width, thickness, position);

                    // Send response back to MCP server
                    response_tx.send(CreateBoardResponse { board_id, ... })?;
                },
                McpCommand::ListBoards { filter, response_tx } => {
                    // Query all boards
                    let boards: Vec<_> = board_query.iter().collect();
                    response_tx.send(ListBoardsResponse { boards })?;
                },
                // ... handle other commands
            }
        } else {
            break; // No more commands this frame
        }
    }
}
```

### Board ID Management

**Challenge**: Bevy entities are ephemeral (Entity IDs not stable across sessions)

**Solution**: Add stable UUID to Board component

```rust
#[derive(Component)]
pub struct Board {
    pub id: Uuid,  // Stable ID for MCP references
    pub name: String,
    pub length: f32,
    pub width: f32,
    pub thickness: f32,
    pub wood_species: WoodSpecies,
}

// Add lookup resource
#[derive(Resource, Default)]
pub struct BoardRegistry {
    uuid_to_entity: HashMap<Uuid, Entity>,
}
```

### Error Handling

**MCP Server Errors** (JSON-RPC error codes):
- `-32600`: Invalid Request (malformed JSON)
- `-32601`: Method not found (unknown tool)
- `-32602`: Invalid params (dimension out of range, invalid wood species)
- `-32603`: Internal error (Bevy panic, resource not found)

**Bevy Command Errors**:
- Board not found (invalid UUID)
- Dimension out of range
- Invalid relative position (parent board doesn't exist)
- Spatial conflict (board overlaps existing board)
- Minimum board count violation (can't delete last board)

---

## Example AI Workflows

### Workflow 1: Create Farmhouse Chair from Photo

**User**: "Create this farmhouse dining chair" [photo attached]

**AI Analysis**:
- Detects 4 legs, seat, 2 back slats, 4 stretchers
- Estimates dimensions from photo (uses reference objects)
- Determines wood species from color/grain (suggests walnut)

**AI → MCP Commands**:

```json
// Use template for speed
{
  "tool": "create_furniture_template",
  "arguments": {
    "template": "dining_chair",
    "style": "farmhouse",
    "wood_species": "Walnut",
    "dimensions": {
      "seat_height": 18,
      "seat_width": 16,
      "seat_depth": 16,
      "back_height": 36
    },
    "joinery_style": "traditional"
  }
}
```

**MCP → Canterbury**: Spawns 10 boards with positions

**MCP → AI Response**:
```json
{
  "furniture_id": "chair-abc123",
  "boards": [
    { "board_id": "leg-fl", "name": "Front Left Leg" },
    // ... 9 more boards
  ],
  "suggested_joints": [
    {
      "board_a": "leg-fl",
      "board_b": "stretcher-front",
      "joint_type": "MortiseTenon",
      "confidence": 0.92
    }
    // ... 12 more joints
  ],
  "total_cost_usd": 156.25
}
```

**AI → User**: "I've created a farmhouse dining chair in walnut with traditional joinery. The design includes 4 legs, a seat, 2 back slats, and 4 stretchers. Total cost: $156. Would you like me to adjust any dimensions or change the wood species?"

---

### Workflow 2: Create Custom Table from Photo

**User**: "Recreate this dining table" [unusual design, non-standard dimensions]

**AI Analysis**:
- Detects custom proportions (78" long, 42" wide, 31" high)
- Sees decorative apron cutouts
- Notices chunky 5"x5" legs

**AI → MCP Commands** (manual board creation):

```json
// Leg 1 (absolute position)
{
  "tool": "create_board",
  "arguments": {
    "name": "Front Left Leg",
    "wood_species": "WhiteOak",
    "length": 30.5,
    "width": 5,
    "thickness": 5,
    "position": { "type": "absolute", "x": 0, "y": 0, "z": 0 }
  }
}

// Leg 2 (relative to Leg 1)
{
  "tool": "create_board",
  "arguments": {
    "name": "Front Right Leg",
    "wood_species": "WhiteOak",
    "length": 30.5,
    "width": 5,
    "thickness": 5,
    "position": {
      "type": "relative",
      "parent_board_id": "front_left_leg_id",
      "edge": "right",
      "offset": 37.0  // 42" width - 5" leg thickness
    }
  }
}

// Front apron (connects two legs)
{
  "tool": "create_board",
  "arguments": {
    "name": "Front Apron",
    "wood_species": "WhiteOak",
    "length": 78,
    "width": 8,
    "thickness": 1,
    "position": {
      "type": "relative",
      "parent_board_id": "front_left_leg_id",
      "edge": "top",
      "alignment": "centered",
      "offset": 0.5  // Small gap for joinery
    }
  }
}

// ... repeat for other legs, aprons, and table top
```

**AI → User**: "I've recreated your custom dining table with 78"×42" dimensions and 5"×5" legs in white oak. I've suggested mortise and tenon joints for the apron-to-leg connections. The table will cost approximately $425 in materials."

---

### Workflow 3: Quick Bookshelf

**User**: "Create a simple 5-shelf bookshelf, 72" tall, pine wood"

**AI → MCP**:
```json
{
  "tool": "create_furniture_template",
  "arguments": {
    "template": "bookshelf",
    "wood_species": "Pine",
    "dimensions": {
      "height": 72,
      "width": 36,
      "depth": 12,
      "shelf_count": 5
    },
    "joinery_style": "simple"
  }
}
```

**MCP → Canterbury**: Creates 9 boards (2 sides, top, bottom, 5 shelves)

**AI → User**: "Done! I've created a 72" tall pine bookshelf with 5 adjustable shelves. Total cost: $68. The shelves use dado joints for easy assembly."

---

## Dependencies & File Structure

### New Dependencies (Cargo.toml)

```toml
[dependencies]
# Existing
bevy = "0.17"
bevy_egui = "0.38"
bevy_panorbit_camera = "0.33"
noise = "0.9"

# NEW - MCP Integration
tokio = { version = "1.41", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
uuid = { version = "1.11", features = ["v4", "serde"] }
anyhow = "1.0"  # Error handling
thiserror = "2.0"  # Custom error types

# Future phases (joinery)
bevy_rapier3d = "0.29"  # Phase 6+
```

### Module Structure

```
src/
├── main.rs                     # Spawn MCP server, add bridge system
├── units.rs
├── mcp/                        # NEW MODULE
│   ├── mod.rs                  # Re-exports
│   ├── server.rs               # Async MCP server (tokio)
│   ├── tools.rs                # MCP tool definitions (JSON schemas)
│   ├── commands.rs             # McpCommand enum, serialization
│   ├── bridge.rs               # McpCommandQueue resource + system
│   ├── positioning.rs          # Relative position calculations
│   ├── spatial.rs              # Collision detection, spatial queries
│   ├── joinery_advisor.rs      # Joint suggestion engine
│   ├── camera.rs               # Camera positioning for AI
│   ├── export.rs               # Cut list generation
│   └── templates/
│       ├── mod.rs
│       ├── chair.rs            # Dining chair templates
│       ├── table.rs            # Table templates
│       └── shelf.rs            # Shelf templates
├── ui/
│   └── ... (existing)
├── wood_definitions/
│   └── ... (existing)
└── joinery/                    # Future (Phase 6+)
    └── ... (from master plan)
```

---

## Integration with Existing Canterbury Systems

### Integration Point 1: Board Component

**Add stable UUID**:
```rust
#[derive(Component, Serialize, Deserialize)]
pub struct Board {
    pub id: Uuid,  // NEW - stable ID for MCP
    pub name: String,
    pub length: f32,
    pub width: f32,
    pub thickness: f32,
    pub wood_species: WoodSpecies,
}
```

### Integration Point 2: Project Persistence (Phase 5)

When project save/load is implemented:
- Save board UUIDs in `.cby` file
- Restore UUID → Entity mapping on load
- MCP can reference boards across sessions

### Integration Point 3: Joinery System (Phase 6+)

When joinery is implemented:
- MCP's `suggest_joints` becomes `create_joint`
- JoineryIntent component → actual Joint entities
- Templates pre-create joints, not just suggestions

### Integration Point 4: Undo/Redo System

When undo/redo is implemented:
- MCP commands generate HistoryEvents
- AI can undo/redo its own operations
- Add `undo_last_operation` MCP tool

---

## Success Criteria

### Phase MCP-1 Success:
- ✅ AI can create boards via MCP with absolute positions
- ✅ AI can query board properties (dimensions, wood, cost)
- ✅ AI can modify boards (resize, reposition, change wood)
- ✅ AI can delete boards
- ✅ MCP server handles 100 requests without crash
- ✅ JSON-RPC responses are valid and complete

### Phase MCP-2 Success:
- ✅ AI can attach board to another board's edge (relative positioning)
- ✅ AI can align board (flush, centered, start, end)
- ✅ Invalid positions return clear error messages
- ✅ Boards maintain spatial relationships

### Phase MCP-3 Success:
- ✅ AI can create complete dining chair in 1 command
- ✅ Templates support customization (wood, dimensions, style)
- ✅ Template returns list of board IDs and joinery suggestions
- ✅ 3+ templates implemented (chair, table, shelf)

### Phase MCP-4 Success:
- ✅ AI gets appropriate joint suggestions for board pairs
- ✅ Confidence scores are accurate (tested against woodworking best practices)
- ✅ Joint parameters are dimensionally valid
- ✅ Suggestions integrate with future joinery system

### Phase MCP-5 Success:
- ✅ AI can position camera to frame furniture
- ✅ AI can export cut list in multiple formats
- ✅ AI can query wood species properties
- ✅ Server handles 50+ boards without performance issues
- ✅ Production-ready error handling and logging

---

## Timeline & Prioritization

**Total Estimated Time**: 5 weeks (200 hours)

**Priority Order**:
1. **Phase MCP-1** (Foundation) - Week 1
2. **Phase MCP-3** (Templates) - Week 2 *(moved up - provides immediate value)*
3. **Phase MCP-2** (Relative Positioning) - Week 3 *(templates can use absolute positions initially)*
4. **Phase MCP-4** (Joinery) - Week 4
5. **Phase MCP-5** (Polish) - Week 5

**Rationale**: Templates provide immediate value (AI can create furniture quickly). Relative positioning is important but can be added after templates work with absolute coords.

---

## Open Questions & Future Enhancements

### Questions:
1. **Transport**: Stdio (for Claude Desktop) or Unix socket (for flexibility)?
   - **Recommendation**: Start with stdio, add socket later
2. **Multi-user**: Should MCP support multiple concurrent AI clients?
   - **Recommendation**: No, Canterbury is single-user desktop app
3. **Undo via MCP**: Should AI be able to undo its own operations?
   - **Recommendation**: Yes, add in Phase MCP-5

### Future Enhancements:
- **AI-guided refinement**: AI iteratively improves design based on user feedback
- **Style transfer**: AI applies style from one piece of furniture to another
- **Dimensioned drawings**: AI generates 2D technical drawings with annotations
- **CNC export**: AI generates G-code for CNC machines
- **Photo-realistic rendering**: AI triggers ray-traced renders for marketing
- **Assembly instructions**: AI generates step-by-step assembly guide

---

**Status**: Plan complete and ready for implementation
**Created**: 2025-11-30
**Priority**: HIGH - This is the primary goal of Canterbury
