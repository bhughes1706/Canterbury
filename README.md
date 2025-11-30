# Canterbury - 3D Furniture Sketcher

A desktop application for designing furniture in 3D, aimed at woodworkers who want to visualize projects before building them.

## Tech Stack

- **Language**: Rust
- **Graphics Engine**: Bevy (ECS game engine)
- **UI Framework**: egui (via bevy_egui)

## Features

### Current
- Basic 3D board rendering
- Interactive dimension controls (length, width, thickness)
- Real-time board feet calculation
- Wood-colored material rendering

### Planned
- Multiple shape primitives (panels, cylinders for turned legs)
- Snapping and alignment
- Precise dimensioning with real-time updates
- Multiple views (perspective, front, side, top)
- Cut list export
- Wood grain/texture preview
- Joinery visualization
- Exploded view for assembly planning
- Bill of materials with board feet calculations

## Setup

### Prerequisites
- Rust 1.85+ (install via [rustup](https://rustup.rs/))
- Xcode Command Line Tools (macOS)

### Installation

```bash
# Install Xcode Command Line Tools (macOS)
xcode-select --install

# Update Rust to latest stable
rustup update stable

# Build and run
cargo run
```

## Architecture

The application uses Bevy's Entity Component System (ECS) architecture:

- **Entities**: 3D objects like boards, lights, and cameras
- **Components**: Data attached to entities (Board dimensions, Transform, Mesh, Material)
- **Systems**: Functions that operate on entities with specific components (setup, ui_panel)

### Key Components

- `Board`: Stores lumber dimensions (length, width, thickness in inches)
- UI Panel: egui-based interface for adjusting dimensions
- Camera: 3D perspective view with configurable position

## Development

The project is structured as a single binary application with potential future expansion to include:
- API server for AI woodworking assistant
- Shared types/models library
- Export functionality for cut lists and BOMs

## Usage

Once running, you'll see:
- A 3D view of a board (represented as a cuboid)
- A "Board Dimensions" panel with sliders for:
  - Length (1-120 inches)
  - Width (0.5-24 inches)
  - Thickness (0.25-3 inches)
- Real-time board feet calculation

Adjust the sliders to see the board update in real-time.
