use bevy::prelude::*;

pub(super) fn startup_lighting(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(0.75, 0.85, 1.0),
            illuminance: 4_500.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(25.0, 35.0, 18.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
