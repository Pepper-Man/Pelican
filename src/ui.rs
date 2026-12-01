use std::{path::PathBuf, sync::mpsc::{self, Receiver, TryRecvError}};
use eframe::egui;

use crate::{HaloEngine, pipeline};

#[derive(Default)]
pub struct CollectorApp {
    selected_engine: HaloEngine,
    ek_folder: String,
    root_tag_files: String,
    out_name: String,
    status_message: String,
    rx: Option<Receiver<Result<pipeline::CollectResult, String>>>,
}

impl CollectorApp {
    fn start_collect(&mut self, ctx: egui::Context) {
        let req = pipeline::CollectRequest {
            ek_root: PathBuf::from(self.ek_folder.trim()),
            root_tags: self.root_tag_files.trim().to_string(),
            out_name: self.out_name.trim().to_string(),
            engine: self.selected_engine,
            defs_root: PathBuf::from("definitions"),
        };

        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.status_message = "Collecting...".to_string();

        std::thread::spawn(move || {
            let result = pipeline::run(&req);
            let _ = tx.send(result);
            ctx.request_repaint(); // Wake up the UI so it notices the result
        });
    }

    fn poll_result(&mut self) {
        let Some(rx) = &self.rx else { return };
        let outcome = rx.try_recv();

        match outcome {
            Ok(Ok(result)) => {
                let mut msg = format!("Done! Processed {} root tag(s).\n", result.root_tag_count);

                msg.push_str(&format!(
                        "\n{} dependencies ({} modified)\nAll dependencies log: \"{}\"\nModified dependencies log: \"{}\"\nZip: \"{}\"\n",
                        result.all_count,
                        result.modified_count,
                        result.all_txt.display(),
                        result.modified_txt.display(),
                        result.zip.display(),
                    ));

                self.status_message = msg;
                self.rx = None;
            }
            Ok(Err(e)) => {
                self.status_message = format!("Error: {e}");
                self.rx = None;
            }
            Err(TryRecvError::Empty) => {} // still working
            Err(TryRecvError::Disconnected) => {
                self.status_message = "The worker thread crashed.".to_string();
                self.rx = None;
            }
        }
    }
}

impl eframe::App for CollectorApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_result();
        let running = self.rx.is_some();

        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_space(4.0);
            ui.heading("Pelican");
            ui.separator();
            ui.add_space(12.0);

            egui::Grid::new("inputs")
                .num_columns(2)
                .spacing([12.0, 14.0])
                .show(ui, |ui| {
                    // Engine dropdown selection
                    ui.label("Engine:");
                    egui::ComboBox::from_id_salt("engine")
                        .selected_text(self.selected_engine.label())
                        .show_ui(ui, |ui| {
                            for engine in HaloEngine::ALL {
                                ui.selectable_value(&mut self.selected_engine, engine, engine.label());
                            }
                        });
                    ui.end_row();

                    // EK Folder
                    ui.label("EK folder:");
                    
                    ui.horizontal_top(|ui| {
                        let ek_folder_text = egui::TextEdit::singleline(&mut self.ek_folder)
                            .desired_width(100.0)
                            .hint_text("Root editing kit folder...");

                        ui.add(ek_folder_text);

                        if ui.button("Browse...").clicked() {
                            let mut dialog = rfd::FileDialog::new();
                            if !self.ek_folder.is_empty() {
                                dialog = dialog.set_directory(PathBuf::from(&self.ek_folder));
                            }
                            if let Some(folder) = dialog.pick_folder() {
                                self.ek_folder = folder.display().to_string();
                            }
                        }
                    });

                    ui.end_row();

                    // Root tags
                    ui.label("Root tags:");

                    ui.horizontal_top(|ui| {
                        let text_edit = egui::TextEdit::multiline(&mut self.root_tag_files)
                            .desired_width(100.0)
                            .hint_text("One tag path per line...");

                        ui.add(text_edit);

                        if ui.button("Add...").clicked() {
                            let mut dialog = rfd::FileDialog::new();
                            if !self.ek_folder.is_empty() && self.root_tag_files.is_empty() {
                                dialog = dialog.set_directory(PathBuf::from(&self.ek_folder).join("tags"));
                            }
                            if let Some(files) = dialog.pick_files() {
                                append_picked_files(&mut self.root_tag_files, files);
                            }
                        }
                    });

                    // Output name
                    ui.label("Output name:");
                    let output_text_edit = egui::TextEdit::singleline(&mut self.out_name)
                        .desired_width(100.0)
                        .hint_text("Name for output files...");
                    ui.add(output_text_edit);

                    ui.end_row();
                });

            ui.add_space(12.0);

            let clicked = ui
                .add_enabled_ui(!running, |ui| {
                    ui.add_sized([ui.available_width(), 36.0], egui::Button::new("Collect"))
                })
                .inner
                .clicked();
            if clicked {
                let ctx = ui.ctx().clone();
                self.start_collect(ctx);
            }

            ui.add_space(12.0);
            ui.separator();
            ui.add_space(8.0);

            // Long paths wrap; the scroll area stops the message getting cut off when the window is small
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.label(&self.status_message);
            });
        });
    }
}

pub fn load_embedded_png_icon(bytes: &[u8]) -> Result<egui::IconData, String> {
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .map_err(|e| format!("Failed to decode embedded PNG icon: {e}"))?
        .into_rgba8();

    let (width, height) = img.dimensions();
    Ok(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn append_picked_files(existing: &mut String, files: Vec<PathBuf>) {
    for file in files {
        let path_str = file.display().to_string();

        if path_str.is_empty() {
            continue;
        }

        if !existing.is_empty() && !existing.ends_with('\n') {
            existing.push('\n');
        }

        existing.push_str(&path_str);
        existing.push('\n');
    }
}