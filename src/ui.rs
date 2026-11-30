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
                    "Done! {} dependencies ({} modified).\n\nAll dependencies log: \"{}\"\n\n Modified dependencies log: \"{}\"\n\nZip: \"{}\"",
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
                ui.text_edit_singleline(&mut self.ek_folder);
            });

            ui.horizontal(|ui| {
                ui.label("Root tag:");
                ui.text_edit_singleline(&mut self.root_tag_file);
            });

            if ui.add_enabled(!running, egui::Button::new("Collect")).clicked() {
                let ctx = ui.ctx().clone();
                self.start_collect(ctx);
            }

            ui.add_space(8.0);
            ui.separator();
            ui.label(&self.status_message);
        });
    }
}