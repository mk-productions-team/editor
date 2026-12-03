mod ui;

use bevy::prelude::*;
use bevy_egui::EguiPrimaryContextPass;
use ui::draw;

pub struct ExplorerPlugin;

impl Plugin for ExplorerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(EguiPrimaryContextPass, draw);
    }
}
