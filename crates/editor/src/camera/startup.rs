use bevy::prelude::*;
use bevy_egui::PrimaryEguiContext;
use bevy_panorbit_camera::PanOrbitCamera;

pub(super) fn startup_camera(mut commands: Commands) {
    let transform = Transform::from_xyz(8.0, 6.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y);
    commands.spawn((
        Camera3d::default(),
        PanOrbitCamera::default(),
        transform,
        PrimaryEguiContext,
    ));
}
