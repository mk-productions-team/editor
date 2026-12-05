use bevy::prelude::*;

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
