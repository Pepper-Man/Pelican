use eframe::egui;

use crate::HaloEngine;

#[derive(Default)]
pub struct CollectorApp {
    selected_engine: HaloEngine,
    tags_folder: String,
    root_tag_file: String,
    status_message: String,
}

impl eframe::App for CollectorApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Pelican");
            ui.separator();
            ui.add_space(8.0);

            egui::ComboBox::from_label("Engine")
                .selected_text(self.selected_engine.label())
                .show_ui(ui, |ui| {
                    for engine in HaloEngine::ALL {
                        ui.selectable_value(&mut self.selected_engine, engine, engine.label());
                    }
                });

            ui.horizontal(|ui| {
                ui.label("EK folder:");
                ui.text_edit_singleline(&mut self.tags_folder);
            });

            ui.horizontal(|ui| {
                ui.label("Root tag:");
                ui.text_edit_singleline(&mut self.root_tag_file);
            });

            if ui.button("Collect").clicked() {
                self.status_message = format!("Would collect '{}' for {}", self.root_tag_file, self.selected_engine.label());
            }

            ui.add_space(8.0);
            ui.separator();
            ui.label(&self.status_message);
        });
    }
}