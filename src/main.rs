// Module declarations
mod wood_definitions;
mod ui;
mod units;

// Imports from our modules
use wood_definitions::{WoodSpecies, generate_wood_texture};
use ui::UiState;
use units::Inches;

// External crate imports
use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};
use bevy_panorbit_camera::{PanOrbitCamera, PanOrbitCameraPlugin};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(EguiPlugin::default())
        .add_plugins(PanOrbitCameraPlugin)
        .init_resource::<UiState>()
        .init_resource::<BoardCounter>()
        .add_systems(Startup, setup)
        .add_systems(Update, (move_selected_board, handle_board_shortcuts, board_hover_system, board_click_system, draw_board_outlines))
        .add_systems(EguiPrimaryContextPass, ui_panel)
        .run();
}

#[derive(Component)]
pub struct Board {
    pub name: String,
    pub length: f32,
    pub width: f32,
    pub thickness: f32,
    pub wood_species: WoodSpecies,
}

impl Board {
    pub fn new(name: String, wood_species: WoodSpecies) -> Self {
        Self {
            name,
            length: 48.0,
            width: 6.0,
            thickness: 0.75,
            wood_species,
        }
    }

    pub fn board_feet(&self) -> f32 {
        (self.length * self.width * self.thickness) / 144.0
    }

    pub fn weight_lbs(&self) -> f32 {
        self.wood_species.board_weight(self.length, self.width, self.thickness)
    }

    pub fn estimated_cost(&self) -> f32 {
        self.wood_species.board_cost(self.length, self.width, self.thickness)
    }
}

/// Marker component for the currently selected board
#[derive(Component)]
pub struct SelectedBoard;

/// Marker component for the currently hovered board
#[derive(Component)]
pub struct HoveredBoard;

/// Resource tracking board counter for naming
#[derive(Resource, Default)]
pub struct BoardCounter {
    pub count: usize,
}

/// Marker component for the main directional light
#[derive(Component)]
pub struct MainLight;

/// Marker component for the fill light
#[derive(Component)]
pub struct FillLight;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut board_counter: ResMut<BoardCounter>,
) {
    // Create initial board
    board_counter.count += 1;
    let board = Board::new(format!("Board {}", board_counter.count), WoodSpecies::WhiteOak);

    // Generate wood grain texture
    let wood_texture = generate_wood_texture(board.wood_species, &mut images);

    // Create a cube mesh representing the board
    // Spawn with SelectedBoard marker (first board is selected)
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(board.length, board.thickness, board.width))),
        MeshMaterial3d(materials.add(board.wood_species.material_with_texture(wood_texture))),
        Transform::from_xyz(0.0, 0.0, 0.0),
        board,
        SelectedBoard,
    ));

    // Main directional light (like sunlight) - much brighter and more even
    commands.spawn((
        DirectionalLight {
            illuminance: 10000.0,  // Bright sunlight
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(
            EulerRot::XYZ,
            -0.8,  // Angle down
            0.5,   // Angle from side
            0.0,
        )),
        MainLight,
    ));

    // Fill light - softer, no shadows, fills in dark areas
    commands.spawn((
        PointLight {
            intensity: 3000.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(-30.0, 20.0, 30.0),
        FillLight,
    ));

    // Camera with PanOrbitCamera for orbit, pan, and zoom controls
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-50.0, 30.0, 80.0).looking_at(Vec3::ZERO, Vec3::Y),
        PanOrbitCamera {
            focus: Vec3::ZERO,
            enabled: true,
            allow_upside_down: true,
            ..default()
        },
    ));

    // Ground plane for reference
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(200.0, 200.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.5, 0.5, 0.55),
            perceptual_roughness: 0.8,
            metallic: 0.0,
            ..default()
        })),
        Transform::from_xyz(0.0, -0.5, 0.0), // Slightly below origin
    ));
}

// System to move the selected board with keyboard
fn move_selected_board(
    mut board_query: Query<&mut Transform, (With<Board>, With<SelectedBoard>)>,
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
) {
    // Movement speed in units per second
    let speed = 30.0 * time.delta_secs();
    let rotation_speed = 2.0 * time.delta_secs();

    for mut transform in board_query.iter_mut() {
        // WASD for movement
        if keyboard.pressed(KeyCode::KeyW) {
            transform.translation.z -= speed;
        }
        if keyboard.pressed(KeyCode::KeyS) {
            transform.translation.z += speed;
        }
        if keyboard.pressed(KeyCode::KeyA) {
            transform.translation.x -= speed;
        }
        if keyboard.pressed(KeyCode::KeyD) {
            transform.translation.x += speed;
        }

        // QE for up/down
        if keyboard.pressed(KeyCode::KeyQ) {
            transform.translation.y += speed;
        }
        if keyboard.pressed(KeyCode::KeyE) {
            transform.translation.y -= speed;
        }

        // Arrow keys for rotation
        if keyboard.pressed(KeyCode::ArrowLeft) {
            transform.rotate_y(rotation_speed);
        }
        if keyboard.pressed(KeyCode::ArrowRight) {
            transform.rotate_y(-rotation_speed);
        }
    }
}

// System to handle board management keyboard shortcuts
fn handle_board_shortcuts(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut board_counter: ResMut<BoardCounter>,
    boards: Query<(Entity, &Board, &Transform, &Mesh3d, &MeshMaterial3d<StandardMaterial>), With<SelectedBoard>>,
    all_boards: Query<Entity, With<Board>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    // Ctrl+N - New board
    if keyboard.just_pressed(KeyCode::KeyN) && (keyboard.pressed(KeyCode::ControlLeft) || keyboard.pressed(KeyCode::ControlRight)) {
        board_counter.count += 1;
        let board = Board::new(format!("Board {}", board_counter.count), WoodSpecies::WhiteOak);
        let wood_texture = generate_wood_texture(board.wood_species, &mut images);

        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(board.length, board.thickness, board.width))),
            MeshMaterial3d(materials.add(board.wood_species.material_with_texture(wood_texture))),
            Transform::from_xyz(0.0, 0.0, 0.0),
            board,
        ));
    }

    // Ctrl+D - Duplicate selected board
    if keyboard.just_pressed(KeyCode::KeyD) && (keyboard.pressed(KeyCode::ControlLeft) || keyboard.pressed(KeyCode::ControlRight)) {
        if let Ok((_, board, transform, mesh_handle, material_handle)) = boards.single() {
            board_counter.count += 1;
            let new_board = Board {
                name: format!("Board {} (copy)", board_counter.count),
                length: board.length,
                width: board.width,
                thickness: board.thickness,
                wood_species: board.wood_species,
            };

            // Offset the duplicate slightly
            let mut new_transform = *transform;
            new_transform.translation.x += 10.0;

            commands.spawn((
                Mesh3d(mesh_handle.0.clone()),
                MeshMaterial3d(material_handle.0.clone()),
                new_transform,
                new_board,
            ));
        }
    }

    // Delete - Delete selected board (if more than one exists)
    if keyboard.just_pressed(KeyCode::Delete) {
        if all_boards.iter().count() > 1 {
            if let Ok((entity, _, _, _, _)) = boards.single() {
                commands.entity(entity).despawn();
            }
        }
    }
}

fn ui_panel(
    mut commands: Commands,
    mut contexts: EguiContexts,
    mut ui_state: ResMut<UiState>,
    mut board_counter: ResMut<BoardCounter>,
    mut selected_board_query: Query<(Entity, &mut Board, &mut Transform, &Mesh3d, &MeshMaterial3d<StandardMaterial>), With<SelectedBoard>>,
    boards_query: Query<(Entity, &Board), Without<SelectedBoard>>,
    mut camera_query: Query<(&mut Transform, &mut PanOrbitCamera), (With<Camera3d>, Without<SelectedBoard>)>,
    mut main_light_query: Query<(&mut DirectionalLight, &mut Transform), (With<MainLight>, Without<Camera3d>, Without<FillLight>, Without<SelectedBoard>)>,
    mut fill_light_query: Query<(&mut PointLight, &mut Transform), (With<FillLight>, Without<Camera3d>, Without<MainLight>, Without<SelectedBoard>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) -> Result<()> {
    let ctx = contexts.ctx_mut()?;

    // Render viewport overlay (camera and lighting controls)
    ui::components::viewport_overlay(
        ctx,
        &mut camera_query,
        &mut main_light_query,
        &mut fill_light_query,
    );

    if let Ok((selected_entity, mut board, mut board_transform, mesh_handle, material_handle)) = selected_board_query.single_mut() {
        // Render board controls overlay (position and rotation)
        let board_name = board.name.clone();
        ui::components::board_controls_overlay(ctx, Some((board_transform.reborrow(), &board_name)));
        let mut species_changed: Option<WoodSpecies> = None;
        let mut mesh_changed = false;

        // Get selected board info for the UI (clone the data we need)
        let selected_entity_id = selected_entity;
        let selected_board_name = board.name.clone();
        let selected_board_species = board.wood_species;
        let selected_board_length = board.length;
        let selected_board_width = board.width;
        let selected_board_thickness = board.thickness;
        let selected_board_feet = board.board_feet();

        // Render left panel (tools & libraries)
        let board_action = ui::render_left_panel(
            ctx,
            &mut ui_state,
            board.wood_species,
            &mut species_changed,
            &boards_query,
            selected_entity_id,
            &selected_board_name,
            selected_board_species,
            selected_board_length,
            selected_board_width,
            selected_board_thickness,
            selected_board_feet,
        );

        // Render right panel (properties & information)
        ui::render_right_panel(
            ctx,
            &mut ui_state,
            &mut board,
            &mut mesh_changed,
        );

        // Handle board action from UI
        if let Some(action) = board_action {
            match action.action_type {
                ui::sections::BoardActionType::Select => {
                    if let Some(new_selection) = action.board_entity {
                        // Remove SelectedBoard from current
                        commands.entity(selected_entity).remove::<SelectedBoard>();
                        // Add SelectedBoard to new selection
                        commands.entity(new_selection).insert(SelectedBoard);
                    }
                }
                ui::sections::BoardActionType::New => {
                    board_counter.count += 1;
                    let new_board = Board::new(format!("Board {}", board_counter.count), WoodSpecies::WhiteOak);
                    let wood_texture = generate_wood_texture(new_board.wood_species, &mut images);

                    commands.spawn((
                        Mesh3d(meshes.add(Cuboid::new(new_board.length, new_board.thickness, new_board.width))),
                        MeshMaterial3d(materials.add(new_board.wood_species.material_with_texture(wood_texture))),
                        Transform::from_xyz(0.0, 0.0, 0.0),
                        new_board,
                    ));
                }
                _ => {}
            }
        }

        // Handle wood species change
        if let Some(new_species) = species_changed {
            board.wood_species = new_species;
            // Generate new texture and update material
            let new_texture = generate_wood_texture(new_species, &mut images);
            if let Some(material) = materials.get_mut(&material_handle.0) {
                *material = new_species.material_with_texture(new_texture);
            }
        }

        // Update mesh if dimensions changed
        if mesh_changed {
            if let Some(mesh) = meshes.get_mut(&mesh_handle.0) {
                *mesh = Cuboid::new(board.length, board.thickness, board.width).into();
            }
        }
    } else {
        // No board selected - show empty board controls
        ui::components::board_controls_overlay(ctx, None);
    }

    Ok(())
}

/// System to detect which board the mouse is hovering over
fn board_hover_system(
    mut commands: Commands,
    camera_query: Query<(&Camera, &GlobalTransform)>,
    board_query: Query<(Entity, &GlobalTransform, &Board)>,
    mut previously_hovered: Query<Entity, With<HoveredBoard>>,
    windows: Query<&Window>,
) {
    // Clear previous hover state
    for entity in previously_hovered.iter_mut() {
        commands.entity(entity).remove::<HoveredBoard>();
    }

    let Ok(window) = windows.single() else {
        return;
    };

    let Some(cursor_position) = window.cursor_position() else {
        return;
    };

    let Ok((camera, camera_transform)) = camera_query.single() else {
        return;
    };

    // Calculate ray from camera through cursor
    let Ok(ray) = camera.viewport_to_world(camera_transform, cursor_position) else {
        return;
    };

    let mut closest_board: Option<(Entity, f32)> = None;

    // Check all boards for intersection
    for (entity, transform, board) in board_query.iter() {
        // Calculate AABB from board dimensions (centered at origin)
        let half_length = board.length / 2.0;
        let half_width = board.width / 2.0;
        let half_thickness = board.thickness / 2.0;

        let local_min = Vec3::new(-half_length, -half_thickness, -half_width);
        let local_max = Vec3::new(half_length, half_thickness, half_width);

        // Transform AABB to world space
        let world_aabb_min = transform.transform_point(local_min);
        let world_aabb_max = transform.transform_point(local_max);

        // Simple ray-box intersection test
        if let Some(distance) = ray_box_intersection(ray.origin, ray.direction.normalize(), world_aabb_min, world_aabb_max) {
            if let Some((_, current_closest)) = closest_board {
                if distance < current_closest {
                    closest_board = Some((entity, distance));
                }
            } else {
                closest_board = Some((entity, distance));
            }
        }
    }

    // Add HoveredBoard to the closest board
    if let Some((entity, _)) = closest_board {
        commands.entity(entity).insert(HoveredBoard);
    }
}

/// System to handle board click selection
fn board_click_system(
    mut commands: Commands,
    mouse_button: Res<ButtonInput<MouseButton>>,
    hovered_query: Query<Entity, With<HoveredBoard>>,
    selected_query: Query<Entity, With<SelectedBoard>>,
) {
    if mouse_button.just_pressed(MouseButton::Left) {
        if let Ok(hovered_entity) = hovered_query.single() {
            // Remove SelectedBoard from current selection
            for entity in selected_query.iter() {
                commands.entity(entity).remove::<SelectedBoard>();
            }

            // Add SelectedBoard to hovered board
            commands.entity(hovered_entity).insert(SelectedBoard);
        }
    }
}

/// Ray-box intersection test (simple AABB test)
fn ray_box_intersection(ray_origin: Vec3, ray_direction: Vec3, box_min: Vec3, box_max: Vec3) -> Option<f32> {
    let inv_dir = Vec3::new(
        1.0 / ray_direction.x,
        1.0 / ray_direction.y,
        1.0 / ray_direction.z,
    );

    let t1 = (box_min.x - ray_origin.x) * inv_dir.x;
    let t2 = (box_max.x - ray_origin.x) * inv_dir.x;
    let t3 = (box_min.y - ray_origin.y) * inv_dir.y;
    let t4 = (box_max.y - ray_origin.y) * inv_dir.y;
    let t5 = (box_min.z - ray_origin.z) * inv_dir.z;
    let t6 = (box_max.z - ray_origin.z) * inv_dir.z;

    let tmin = t1.min(t2).max(t3.min(t4)).max(t5.min(t6));
    let tmax = t1.max(t2).min(t3.max(t4)).min(t5.max(t6));

    // If tmax < 0, ray is intersecting AABB, but whole AABB is behind us
    if tmax < 0.0 {
        return None;
    }

    // If tmin > tmax, ray doesn't intersect AABB
    if tmin > tmax {
        return None;
    }

    // Return the closest intersection distance
    Some(if tmin < 0.0 { tmax } else { tmin })
}

/// System to draw outlines around hovered and selected boards
fn draw_board_outlines(
    mut gizmos: Gizmos,
    hovered_query: Query<(&Transform, &Board), With<HoveredBoard>>,
    selected_query: Query<(&Transform, &Board), (With<SelectedBoard>, Without<HoveredBoard>)>,
) {
    // Draw yellow outline for hovered boards
    for (transform, board) in hovered_query.iter() {
        draw_box_outline(&mut gizmos, transform, board, Color::srgb(1.0, 1.0, 0.0)); // Yellow
    }

    // Draw white outline for selected boards (only if not also hovered)
    for (transform, board) in selected_query.iter() {
        draw_box_outline(&mut gizmos, transform, board, Color::srgb(1.0, 1.0, 1.0)); // White
    }
}

/// Helper to draw a box outline for a board
fn draw_box_outline(gizmos: &mut Gizmos, transform: &Transform, board: &Board, color: Color) {
    let half_length = board.length / 2.0;
    let half_width = board.width / 2.0;
    let half_thickness = board.thickness / 2.0;

    // Define the 8 corners of the box in local space
    let corners = [
        Vec3::new(-half_length, -half_thickness, -half_width),
        Vec3::new(half_length, -half_thickness, -half_width),
        Vec3::new(half_length, -half_thickness, half_width),
        Vec3::new(-half_length, -half_thickness, half_width),
        Vec3::new(-half_length, half_thickness, -half_width),
        Vec3::new(half_length, half_thickness, -half_width),
        Vec3::new(half_length, half_thickness, half_width),
        Vec3::new(-half_length, half_thickness, half_width),
    ];

    // Transform corners to world space
    let world_corners: Vec<Vec3> = corners
        .iter()
        .map(|&corner| transform.transform_point(corner))
        .collect();

    // Draw bottom face edges
    gizmos.line(world_corners[0], world_corners[1], color);
    gizmos.line(world_corners[1], world_corners[2], color);
    gizmos.line(world_corners[2], world_corners[3], color);
    gizmos.line(world_corners[3], world_corners[0], color);

    // Draw top face edges
    gizmos.line(world_corners[4], world_corners[5], color);
    gizmos.line(world_corners[5], world_corners[6], color);
    gizmos.line(world_corners[6], world_corners[7], color);
    gizmos.line(world_corners[7], world_corners[4], color);

    // Draw vertical edges connecting top and bottom
    gizmos.line(world_corners[0], world_corners[4], color);
    gizmos.line(world_corners[1], world_corners[5], color);
    gizmos.line(world_corners[2], world_corners[6], color);
    gizmos.line(world_corners[3], world_corners[7], color);
}

/// System to disable camera controls when egui is capturing input
fn manage_camera_input(
    mut camera_query: Query<&mut PanOrbitCamera>,
    mut contexts: bevy_egui::EguiContexts,
) {
    if let Ok(mut pan_orbit) = camera_query.single_mut() {
        if let Ok(ctx) = contexts.ctx_mut() {
            // Only disable camera input when egui is actively being used
            // This prevents the camera from interfering with UI sliders
            let egui_wants_input = ctx.wants_pointer_input() || ctx.wants_keyboard_input();

            // If egui wants input, disable camera. Otherwise enable it.
            // IMPORTANT: We don't modify the focus here to prevent reset
            pan_orbit.enabled = !egui_wants_input;
        }
    }
}
