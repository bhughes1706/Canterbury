use bevy::prelude::*;
use bevy_egui::egui;
use bevy::ecs::world::Mut;

/// Renders the board transform controls overlay
pub fn board_controls_overlay(
    ctx: &egui::Context,
    selected_board: Option<(Mut<Transform>, &str)>, // (transform, board_name)
) {
    // Only show if a board is selected
    let Some((mut transform, board_name)) = selected_board else {
        return;
    };

    // Position overlay in bottom-left corner of viewport
    egui::Window::new("Board Controls")
        .anchor(egui::Align2::LEFT_BOTTOM, egui::vec2(10.0, -10.0))
        .resizable(false)
        .collapsible(true)
        .default_open(true)
        .show(ctx, |ui| {
            ui.set_width(280.0);

            ui.heading(format!("Selected: {}", board_name));
            ui.separator();

            // Position section
            ui.heading("Position");
            ui.horizontal(|ui| {
                ui.label("X:");
                ui.add(egui::Slider::new(&mut transform.translation.x, -50.0..=50.0)
                    .suffix("\""));
            });

            ui.horizontal(|ui| {
                ui.label("Y:");
                ui.add(egui::Slider::new(&mut transform.translation.y, 0.0..=50.0)
                    .suffix("\""));
            });

            ui.horizontal(|ui| {
                ui.label("Z:");
                ui.add(egui::Slider::new(&mut transform.translation.z, -50.0..=50.0)
                    .suffix("\""));
            });

            ui.add_space(10.0);

            // Rotation section
            ui.heading("Rotation");

            // Get current rotation angles in degrees
            let (mut x, mut y, mut z) = transform.rotation.to_euler(EulerRot::XYZ);
            x = x.to_degrees();
            y = y.to_degrees();
            z = z.to_degrees();

            let mut changed = false;

            ui.horizontal(|ui| {
                ui.label("X:");
                changed |= ui.add(egui::Slider::new(&mut x, -180.0..=180.0)
                    .suffix("°")).changed();
            });

            ui.horizontal(|ui| {
                ui.label("Y:");
                changed |= ui.add(egui::Slider::new(&mut y, -180.0..=180.0)
                    .suffix("°")).changed();
            });

            ui.horizontal(|ui| {
                ui.label("Z:");
                changed |= ui.add(egui::Slider::new(&mut z, -180.0..=180.0)
                    .suffix("°")).changed();
            });

            if changed {
                transform.rotation = Quat::from_euler(
                    EulerRot::XYZ,
                    x.to_radians(),
                    y.to_radians(),
                    z.to_radians(),
                );
            }

            ui.add_space(10.0);

            // Reset button
            if ui.button("Reset Position & Rotation").clicked() {
                transform.translation = Vec3::new(0.0, 0.0, 0.0);
                transform.rotation = Quat::IDENTITY;
            }
        });
}
