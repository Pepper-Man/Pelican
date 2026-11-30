use std::{path::PathBuf, sync::mpsc::{self, Receiver, TryRecvError}};
use eframe::egui;

use crate::{HaloEngine, pipeline};

#[derive(Default)]
pub struct CollectorApp {
    selected_engine: HaloEngine,
    ek_folder: String,
    root_tag_file: String,
    status_message: String,
    rx: Option<Receiver<Result<pipeline::CollectResult, String>>>,
}

impl CollectorApp {
    fn start_collect(&mut self, ctx: egui::Context) {
        let req = pipeline::CollectRequest {
            ek_root: PathBuf::from(self.ek_folder.trim()),
            root_tag: PathBuf::from(self.root_tag_file.trim()),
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
            Ok(Ok(res)) => {
                self.status_message = format!(
                    "Done! {} dependencies ({} modified).\n\nAll dependencies log: \"{}\"\n\nModified dependencies log: \"{}\"\n\nZip: \"{}\"",
                    res.all_count, res.modified_count, res.all_txt.display(), res.modified_txt.display(), res.zip.display(),
                );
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
                    ui.label("Engine:");
                    egui::ComboBox::from_id_salt("engine")
                        .selected_text(self.selected_engine.label())
                        .show_ui(ui, |ui| {
                            for engine in HaloEngine::ALL {
                                ui.selectable_value(&mut self.selected_engine, engine, engine.label());
                            }
                        });
                    ui.end_row();

                    ui.label("EK folder:");
                    path_field(ui, &mut self.ek_folder);
                    ui.end_row();

                    ui.label("Root tag:");
                    path_field(ui, &mut self.root_tag_file);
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

fn path_field(ui: &mut egui::Ui, text: &mut String) {
    let output = egui::TextEdit::singleline(text)
        .desired_width(ui.available_width())
        .show(ui);

    // Lil hack to show end of path rather than start
    if !output.response.has_focus() {
        let mut state = output.state;
        let end = egui::text::CCursor::new(text.chars().count());
        state.cursor.set_char_range(Some(egui::text::CCursorRange::one(end)));
        state.store(ui.ctx(), output.response.id);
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