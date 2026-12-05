mod startup;
mod update;

use bevy::prelude::*;
use editor_shared::prelude::TimeOfDay;
use startup::startup_lighting;
use update::update_time_of_day;

pub struct LightingPlugin;

impl Plugin for LightingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TimeOfDay>()
            .add_systems(Startup, startup_lighting)
            .add_systems(Update, update_time_of_day);
    }
}
