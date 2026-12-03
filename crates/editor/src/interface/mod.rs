use bevy::prelude::*;
use bevy_egui::EguiPlugin;
use editor_ui::prelude::*;

pub struct InterfacePlugin;

impl Plugin for InterfacePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            EguiPlugin::default(),
            ExplorerPlugin,
            PropertiesPlugin,
            ToolsPlugin,
            ConfigurationPlugin,
        ));
    }
}
