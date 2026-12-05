use crate::{camera::CameraPlugin, interface::InterfacePlugin, lighting::LightingPlugin};
use anyhow::{Result, ensure};
use bevy::prelude::*;

pub fn run() -> Result<()> {
    let crate_version = env!("CARGO_PKG_VERSION");

    let window = Window {
        title: format!("Editor v{crate_version}"),
        resizable: true,
        ..default()
    };

    let exit = App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(window),
            ..default()
        }))
        .add_plugins((InterfacePlugin, CameraPlugin, LightingPlugin))
        .run();

    ensure!(exit.is_success(), "Application exited with {exit:?}");
    Ok(())
}
