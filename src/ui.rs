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

const LABEL_W: f32 = 100.0;
const BUTTON_W: f32 = 84.0;

impl eframe::App for CollectorApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_result();
        let running = self.rx.is_some();

        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_space(4.0);
            ui.heading("Pelican");
            ui.separator();
            ui.add_space(12.0);

            let btn_h = ui.spacing().interact_size.y;

            // Engine
            ui.horizontal(|ui| {
                row_label(ui, "Engine:");
                egui::ComboBox::from_id_salt("engine")
                    .selected_text(self.selected_engine.label())
                    .show_ui(ui, |ui| {
                        for engine in HaloEngine::ALL {
                            ui.selectable_value(&mut self.selected_engine, engine, engine.label());
                        }
                    });
            });

            ui.add_space(8.0);

            // EK folder
            ui.horizontal(|ui| {
                row_label(ui, "EK folder:");
                let w = field_width(ui, true);
                ui.add(
                    egui::TextEdit::singleline(&mut self.ek_folder)
                        .desired_width(w)
                        .hint_text("Root editing kit folder..."),
                );

                if ui.add_sized([BUTTON_W, btn_h], egui::Button::new("Browse...")).clicked() {
                    let mut dialog = rfd::FileDialog::new();
                    if !self.ek_folder.is_empty() {
                        dialog = dialog.set_directory(PathBuf::from(&self.ek_folder));
                    }
                    if let Some(folder) = dialog.pick_folder() {
                        self.ek_folder = folder.display().to_string();
                    }
                }
            });

            ui.add_space(8.0);

            // Root tags
            ui.horizontal_top(|ui| {
                row_label(ui, "Root tags:");
                let w = field_width(ui, true);

                // Scroll area so a long list of roots doesn't push everything else off screen
                egui::ScrollArea::vertical()
                    .id_salt("root_tags")
                    .max_width(w)
                    .max_height(110.0)
                    .auto_shrink([false, true]) // full width, shrink in height if few lines
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut self.root_tag_files)
                                .desired_width(w) 
                                .desired_rows(4)
                                .hint_text("One tag path per line..."),
                        );
                    });

                if ui.add_sized([BUTTON_W, btn_h], egui::Button::new("Add...")).clicked() {
                    let mut dialog = rfd::FileDialog::new();
                    if !self.ek_folder.is_empty() && self.root_tag_files.is_empty() {
                        dialog = dialog.set_directory(PathBuf::from(&self.ek_folder).join("tags"));
                    }
                    if let Some(files) = dialog.pick_files() {
                        append_picked_files(&mut self.root_tag_files, files);
                    }
                }
            });

            ui.add_space(8.0);

            // Output name
            ui.horizontal(|ui| {
                row_label(ui, "Output name:");
                let w = field_width(ui, true);
                ui.add(
                    egui::TextEdit::singleline(&mut self.out_name)
                        .desired_width(w)
                        .hint_text("Name for output files..."),
                );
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

            // Wraps at the area's width
            egui::ScrollArea::vertical()
                .id_salt("status")
                .auto_shrink([false, false]) // fill whole remaining area
                .show(ui, |ui| {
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

// Fixed width, left-aligned label
fn row_label(ui: &mut egui::Ui, text: &str) {
    let height = ui.spacing().interact_size.y;

    ui.allocate_ui_with_layout(
        egui::vec2(LABEL_W, height), 
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_min_width(LABEL_W);
            ui.label(text);
        },
    );
}

// Width for a text field; everything left in the row, minus a button (if it exists)
fn field_width(ui: &egui::Ui, has_button: bool) -> f32 {
    let spacing = ui.spacing().item_spacing.x;
    let reserved = if has_button { BUTTON_W + spacing } else { 0.0 };
    (ui.available_width() - reserved).max(80.0)
}