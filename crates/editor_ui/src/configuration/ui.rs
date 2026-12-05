use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use editor_shared::prelude::TimeOfDay;

pub(super) fn draw(mut contexts: EguiContexts, mut time_of_day: ResMut<TimeOfDay>) {
    let Ok(context) = contexts.ctx_mut() else {
        return;
    };

    egui::Window::new("Configuration").show(context, |ui| {
        ui.heading("Lighting");

        let mut hours = time_of_day.hours;
        if ui
            .add(
                egui::Slider::new(&mut hours, 0.0..=24.0)
                    .text("Time of day")
                    .suffix(" h"),
            )
            .changed()
        {
            time_of_day.hours = hours;
        }

        ui.separator();

        ui.heading("Map Import & Exporting");

        ui.horizontal(|ui| {
            if ui.button("Import map").clicked() {
                todo!("Implement map importing");
            }

            if ui.button("Export map").clicked() {
                todo!("Implement map export");
            }
        });

        ui.separator();

        ui.heading("Asset Import");

        if ui.button("Import Asset").clicked() {
            todo!("Implement asset importing");
        }

        ui.label("Assets");

        /*
        if let Some(selected_index) = draw_asset_grid(
            ui,
            &[
                "assets/asset1.glb".to_string(),
                "assets/asset2.glb".to_string(),
                "assets/asset3.glb".to_string(),
            ],
        ) {
            println!("Selected asset index: {}", selected_index);
        }
        */

        ui.separator();
    });
}

const CELL_WIDTH: f32 = 132.0;
const CELL_SPACING: f32 = 8.0;
const CELL_HEIGHT: f32 = 56.0;

/// Renders a grid of assets in the UI. Returns the index of the selected asset, if any.
fn draw_asset_grid(ui: &mut egui::Ui, assets: &[String]) -> Option<usize> {
    let mut selected_asset = None;

    egui::ScrollArea::vertical()
        .id_salt("models")
        .max_height(240.0)
        .show(ui, |ui| {
            let columns = ((ui.available_width() + CELL_SPACING) / (CELL_WIDTH + CELL_SPACING))
                .floor()
                .max(1.0) as usize;

            egui::Grid::new("model_grid")
                .num_columns(columns)
                .spacing([CELL_SPACING, CELL_SPACING])
                .show(ui, |ui| {
                    for (index, asset) in assets.iter().enumerate() {
                        let label = asset
                            .rsplit_once('/')
                            .map_or(asset.as_str(), |(_, name)| name);
                        let response = ui
                            .push_id(asset, |ui| {
                                ui.add_sized(
                                    [CELL_WIDTH, CELL_HEIGHT],
                                    egui::Button::new(label).wrap(),
                                )
                            })
                            .inner;

                        if (index + 1) % columns == 0 {
                            ui.end_row();
                        }

                        if response.clicked() {
                            selected_asset = Some(index);
                        }
                    }
                });
        });

    selected_asset
}
