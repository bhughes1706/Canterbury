use bevy::prelude::*;
use bevy_egui::egui;
use bevy_panorbit_camera::PanOrbitCamera;

/// Renders the viewport overlay with camera and lighting controls
pub fn viewport_overlay(
    ctx: &egui::Context,
    camera_query: &mut Query<(&mut Transform, &mut PanOrbitCamera), (With<Camera3d>, Without<crate::SelectedBoard>)>,
    main_light_query: &mut Query<(&mut DirectionalLight, &mut Transform), (With<crate::MainLight>, Without<Camera3d>, Without<crate::FillLight>, Without<crate::SelectedBoard>)>,
    fill_light_query: &mut Query<(&mut PointLight, &mut Transform), (With<crate::FillLight>, Without<Camera3d>, Without<crate::MainLight>, Without<crate::SelectedBoard>)>,
) {
    // Position overlay in bottom-right corner of viewport
    egui::Window::new("View Controls")
        .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-10.0, -10.0))
        .resizable(false)
        .collapsible(true)
        .default_open(false)
        .show(ctx, |ui| {
            ui.set_width(250.0);

            // Camera section
            ui.heading("Camera");
            ui.separator();

            if let Ok((transform, mut pan_orbit)) = camera_query.single_mut() {
                let pos = transform.translation;
                ui.label(format!("Position: ({:.1}, {:.1}, {:.1})", pos.x, pos.y, pos.z));

                // Camera distance info
                ui.label(format!("Distance: {:.1}", pan_orbit.focus.distance(Vec3::ZERO)));

                ui.add_space(5.0);

                // Focus point (orbit center) controls
                ui.label("Focus Point (Orbit Center):");
                ui.horizontal(|ui| {
                    ui.label("X:");
                    ui.add(egui::Slider::new(&mut pan_orbit.focus.x, -50.0..=50.0));
                });

                ui.horizontal(|ui| {
                    ui.label("Y:");
                    ui.add(egui::Slider::new(&mut pan_orbit.focus.y, 0.0..=50.0));
                });

                ui.horizontal(|ui| {
                    ui.label("Z:");
                    ui.add(egui::Slider::new(&mut pan_orbit.focus.z, -50.0..=50.0));
                });

                ui.add_space(5.0);

                if ui.button("Reset Camera").clicked() {
                    // Reset to default view (center at origin)
                    pan_orbit.focus = Vec3::ZERO;
                }
            }

            ui.add_space(10.0);

            // Lighting section
            ui.heading("Lighting");
            ui.separator();

            // Main light (directional)
            ui.label("Main Light (Sun):");
            if let Ok((mut light, mut transform)) = main_light_query.single_mut() {
                ui.horizontal(|ui| {
                    ui.label("Intensity:");
                    ui.add(egui::Slider::new(&mut light.illuminance, 1000.0..=20000.0)
                        .suffix(" lux"));
                });

                // Get current rotation angles
                let (mut x, mut y, mut z) = transform.rotation.to_euler(EulerRot::XYZ);

                let mut changed = false;
                ui.horizontal(|ui| {
                    ui.label("Angle X:");
                    changed |= ui.add(egui::Slider::new(&mut x, -std::f32::consts::PI..=std::f32::consts::PI)
                        .suffix(" rad")).changed();
                });

                ui.horizontal(|ui| {
                    ui.label("Angle Y:");
                    changed |= ui.add(egui::Slider::new(&mut y, -std::f32::consts::PI..=std::f32::consts::PI)
                        .suffix(" rad")).changed();
                });

                if changed {
                    transform.rotation = Quat::from_euler(EulerRot::XYZ, x, y, z);
                }

                ui.checkbox(&mut light.shadows_enabled, "Shadows");
            }

            ui.add_space(5.0);

            // Fill light (point)
            ui.label("Fill Light:");
            if let Ok((mut light, mut transform)) = fill_light_query.single_mut() {
                ui.horizontal(|ui| {
                    ui.label("Intensity:");
                    ui.add(egui::Slider::new(&mut light.intensity, 0.0..=10000.0)
                        .suffix(" cd"));
                });

                ui.horizontal(|ui| {
                    ui.label("Position X:");
                    ui.add(egui::Slider::new(&mut transform.translation.x, -100.0..=100.0));
                });

                ui.horizontal(|ui| {
                    ui.label("Position Y:");
                    ui.add(egui::Slider::new(&mut transform.translation.y, 0.0..=100.0));
                });

                ui.horizontal(|ui| {
                    ui.label("Position Z:");
                    ui.add(egui::Slider::new(&mut transform.translation.z, -100.0..=100.0));
                });
            }

            ui.add_space(5.0);

            if ui.button("Reset Lighting").clicked() {
                // Reset lights to defaults
                if let Ok((mut light, mut transform)) = main_light_query.single_mut() {
                    light.illuminance = 10000.0;
                    light.shadows_enabled = true;
                    transform.rotation = Quat::from_euler(EulerRot::XYZ, -0.8, 0.5, 0.0);
                }

                if let Ok((mut light, mut transform)) = fill_light_query.single_mut() {
                    light.intensity = 3000.0;
                    transform.translation = Vec3::new(-30.0, 20.0, 30.0);
                }
            }
        });
}
