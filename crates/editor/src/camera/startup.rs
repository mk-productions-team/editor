use bevy::prelude::*;
use bevy_egui::PrimaryEguiContext;

pub(super) fn startup_camera(mut commands: Commands) {
    commands.spawn((Camera3d::default(), PrimaryEguiContext));
}
