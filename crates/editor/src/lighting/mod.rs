mod startup;
mod update;

use bevy::prelude::*;
use startup::startup_lighting;
use update::update_time_of_day;

/// Current time of day in hours (`0.0..=24.0`).
#[derive(Resource, Debug, Clone, Copy)]
pub struct TimeOfDay {
    pub hours: f32,
}

impl Default for TimeOfDay {
    fn default() -> Self {
        Self { hours: 12.0 }
    }
}

pub struct LightingPlugin;

impl Plugin for LightingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TimeOfDay>()
            .add_systems(Startup, startup_lighting)
            .add_systems(Update, update_time_of_day);
    }
}
