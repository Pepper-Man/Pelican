use std::{path::PathBuf, sync::mpsc::{self, Receiver, TryRecvError}};
use eframe::egui;

use crate::{HaloEngine, base_dir, get_tag_engine, pipeline};

#[derive(Default)]
pub struct CollectorApp {
    selected_engine: HaloEngine,
    ek_folder: String,
    root_tag_files: Vec<String>,
    out_name: String,
    collect_all: bool,
    status_message: String,
    warnings: Vec<String>,
    rx: Option<Receiver<Result<pipeline::CollectResult, String>>>,
}

impl CollectorApp {
    fn build_request(&self) -> pipeline::CollectRequest {
        pipeline::CollectRequest {
            ek_root: PathBuf::from(self.ek_folder.trim().trim_matches('"')),
            root_tags: self.root_tag_files.join("\n"),
            out_name: self.out_name.trim().to_string(),
            collect_all: self.collect_all,
            engine: self.selected_engine,
            defs_root: base_dir().join("definitions"),
        }
    }

    // Make room for results area, but don't shrink if the user has manually enlarged the window
    fn ensure_room(ctx: &egui::Context) {
        const TALL: f32 = 550.0;
        if let Some(rect) = ctx.input(|i| i.viewport().inner_rect) {
            if rect.height() < TALL {
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(rect.width(), TALL)));
            }
        }
    }

    fn start_collect(&mut self, req: pipeline::CollectRequest, ctx: egui::Context) {
        Self::ensure_room(&ctx);

        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.status_message = "Collecting...".to_string();
        self.warnings.clear();

        std::thread::Builder::new()
            .stack_size(32 * 1024 * 1024) // 32 MB instead of default 2 MB, just in case
            .spawn(move || {
                let result = std::panic::catch_unwind(|| pipeline::run(&req))
                    .unwrap_or_else(|_| Err("Internal error while collecting (please report this).".to_string()));
                let _ = tx.send(result);
                ctx.request_repaint();// Wake up the UI so it notices the result
            })
            .expect("Couldn't start worker thread!");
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
                self.warnings = result.warnings;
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

        // Allow drag-n-drop of tag files
        
        let dropped: Vec<PathBuf> = ui.ctx().input(|i| {
            i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| p.is_file()).collect()
        });
        add_picked_files(&mut self.root_tag_files, dropped);
        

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

                        // Auto-select engine if possible
                        if let Some(engine) = get_tag_engine(&folder) {
                            self.selected_engine = engine;
                        }
                    }
                }
            });

            ui.add_space(8.0);

            // Root tags
            ui.horizontal_top(|ui| {
                row_label(ui, "Root tags:");
                let w = field_width(ui, true);

                let mut remove: Option<usize> = None;
                let ek = self.ek_folder.clone();

                egui::Frame::new()
                    .fill(ui.visuals().extreme_bg_color)
                    .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
                    .corner_radius(4)
                    .inner_margin(egui::Margin::same(6))
                    .show(ui, |ui| {
                        ui.set_width(w - 14.0); // inner margins (12) + stroke (2)

                        egui::ScrollArea::vertical()
                            .id_salt("root_tags")
                            .max_height(104.0)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    if self.root_tag_files.is_empty() {
                                        ui.add_space(30.0);
                                        ui.vertical_centered(|ui| {
                                            ui.weak("No root tags yet");
                                            ui.weak("Click Add... or drag tag files here");
                                        });
                                    }

                                    for (i, path) in self.root_tag_files.iter().enumerate() {
                                        ui.horizontal(|ui| {
                                            let h = ui.spacing().interact_size.y;
                                            let x_w = 22.0;
                                            let label_w =
                                                (ui.available_width() - x_w - ui.spacing().item_spacing.x - 6.0).max(40.0);

                                            ui.allocate_ui_with_layout(
                                                egui::vec2(label_w, h),
                                                egui::Layout::left_to_right(egui::Align::Center),
                                                |ui| {
                                                    ui.add(egui::Label::new(display_path(path, &ek)).truncate())
                                                        .on_hover_text(path);
                                                },
                                            );

                                            if ui
                                                .add_sized([x_w, h], egui::Button::new("×").frame(false))
                                                .on_hover_text("Remove")
                                                .clicked()
                                            {
                                                remove = Some(i);
                                            }
                                        });
                                    }
                                })
                            });
                    });

                if let Some(i) = remove {
                    self.root_tag_files.remove(i);
                }

                let btn_h = ui.spacing().interact_size.y;
                ui.vertical(|ui| {
                    if ui.add_sized([BUTTON_W, btn_h], egui::Button::new("Add...")).clicked() {
                        let mut dialog = rfd::FileDialog::new();
                        if !self.ek_folder.is_empty() && self.root_tag_files.is_empty() {
                            dialog = dialog.set_directory(PathBuf::from(&self.ek_folder).join("tags"));
                        }
                        if let Some(files) = dialog.pick_files() {
                            add_picked_files(&mut self.root_tag_files, files);
                        }
                    }

                    let clear_clicked = ui
                        .add_enabled_ui(!self.root_tag_files.is_empty(), |ui| {
                            ui.add_sized([BUTTON_W, btn_h], egui::Button::new("Clear all"))
                        })
                        .inner
                        .clicked();

                    if clear_clicked {
                        self.root_tag_files.clear();
                    }
                });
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

            ui.add_space(8.0);

            // Collect all tags checkbox
            ui.horizontal(|ui| {
                row_label(ui, "Include unmodified (stock) tags in zip:");
                ui.add(egui::Checkbox::without_text(&mut self.collect_all));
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
                let req = self.build_request();
                let problems = pipeline::validate(&req);

                if problems.is_empty() {
                    self.start_collect(req, ctx);
                } else {
                    self.status_message = format!("Can't start yet:\n{}", problems.iter().map(|p| format!("• {p}")).collect::<Vec<_>>().join("\n"));
                    Self::ensure_room(&ctx);
                }
            }

            if !self.status_message.is_empty() {
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);

                // Wraps at the area's width
                egui::ScrollArea::vertical()
                    .id_salt("status")
                    .auto_shrink([false, false]) // fill whole remaining area
                    .show(ui, |ui| {
                        ui.label(&self.status_message);

                        if !self.warnings.is_empty() {
                            ui.add_space(8.0);
                            egui::CollapsingHeader::new(format!("Warnings ({})", self.warnings.len()))
                                .show(ui, |ui| {
                                    for warning in &self.warnings {
                                        ui.label(warning);
                                    }
                                });
                        }
                    });
            }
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

fn add_picked_files(existing: &mut Vec<String>, files: Vec<PathBuf>) {
    for file in files {
        let path_str = file.display().to_string();
        if path_str.is_empty() || existing.iter().any(|e| e.eq_ignore_ascii_case(&path_str)) {
            continue; // skip blanks and duplicates
        }

        existing.push(path_str);
    }
}

// Show "tags\vehicles\..." instead of the full path
fn display_path(full: &str, ek_folder: &str) -> String {
    let tags_dir = PathBuf::from(ek_folder.trim()).join("tags");
    std::path::Path::new(full)
        .strip_prefix(&tags_dir)
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| full.to_string())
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