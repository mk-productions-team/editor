use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};

pub(super) fn draw(mut contexts: EguiContexts, mut commands: Commands) {
    let Ok(context) = contexts.ctx_mut() else {
        return;
    };

    egui::Window::new("Tools").show(context, |ui| {
        ui.heading("Tool Options");
    });
}
