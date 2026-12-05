mod startup;

use bevy::prelude::*;
use bevy_panorbit_camera::PanOrbitCameraPlugin;
use startup::startup_camera;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(PanOrbitCameraPlugin)
            .add_systems(Startup, startup_camera);
    }
}
