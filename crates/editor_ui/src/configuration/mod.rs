mod ui;

use bevy::prelude::*;
use bevy_egui::EguiPrimaryContextPass;
use ui::draw;

pub struct ConfigurationPlugin;

impl Plugin for ConfigurationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(EguiPrimaryContextPass, draw);
    }
}
