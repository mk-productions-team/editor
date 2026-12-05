use bevy::prelude::*;
use editor_shared::prelude::TimeOfDay;
use std::f32::consts::TAU;

pub(super) fn update_time_of_day(
    time_of_day: Res<TimeOfDay>,
    mut lights: Query<(&mut DirectionalLight, &mut Transform)>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut clear_color: ResMut<ClearColor>,
) {
    if !time_of_day.is_changed() {
        return;
    }

    let angle = ((time_of_day.hours - 6.0) / 24.0) * TAU;
    let sun_dir = Vec3::new(angle.cos(), angle.sin(), 0.35).normalize();
    let elevation = sun_dir.y.max(0.0);

    for (mut light, mut transform) in &mut lights {
        *transform = Transform::from_translation(sun_dir * 50.0).looking_at(Vec3::ZERO, Vec3::Y);
        light.illuminance = 10_000.0 * elevation;
        light.color = Color::srgb(1.0, 0.55 + 0.43 * elevation, 0.25 + 0.75 * elevation);
    }

    ambient.brightness = 40.0 + 220.0 * elevation;
    clear_color.0 = Color::srgb(
        0.02 + 0.40 * elevation,
        0.03 + 0.63 * elevation,
        0.08 + 0.84 * elevation,
    );
}
