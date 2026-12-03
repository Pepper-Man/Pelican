#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use std::path::{Path, PathBuf};

mod dependency_analyzer;
mod file_writer;
mod group_map;
mod modified_time_checker;
mod pipeline;
mod ui;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HaloEngine {
    Halo1,
    Halo2,
    #[default]
    Halo3,
    Halo3ODST,
    HaloReach,
    Halo4,
    Halo2AMP
}

impl HaloEngine {
    pub const ALL: [HaloEngine; 7] = [
        HaloEngine::Halo1, HaloEngine::Halo2, HaloEngine::Halo3, HaloEngine::Halo3ODST,
        HaloEngine::HaloReach, HaloEngine::Halo4, HaloEngine::Halo2AMP,
    ];

    // Nice display names for UI
    pub fn label(&self) -> &'static str {
        match self {
            HaloEngine::Halo1 => "Halo CE",
            HaloEngine::Halo2 => "Halo 2",
            HaloEngine::Halo3 => "Halo 3",
            HaloEngine::Halo3ODST => "Halo 3: ODST",
            HaloEngine::HaloReach => "Halo: Reach",
            HaloEngine::Halo4 => "Halo 4",
            HaloEngine::Halo2AMP => "Halo 2: Anniversary MP",
        }
    }

    // Folder name under "definitions/" for this engine
    pub fn game_dir(&self) -> &'static str {
        match self {
            HaloEngine::Halo1 => "haloce_mcc",
            HaloEngine::Halo2 => "halo2_mcc",
            HaloEngine::Halo3 => "halo3_mcc",
            HaloEngine::Halo3ODST => "halo3odst_mcc",
            HaloEngine::HaloReach => "haloreach_mcc",
            HaloEngine::Halo4 => "halo4_mcc",
            HaloEngine::Halo2AMP => "halo2amp_mcc",
        }
    }
}

fn main() -> eframe::Result {
    const ICON_PNG: &[u8] = include_bytes!("../icon/pelican.png");

    let mut options = eframe::NativeOptions::default();
    let mut viewport = egui::ViewportBuilder::default().with_inner_size([660.0, 360.0]).with_min_inner_size([480.0, 360.0]);

    if let Ok(icon) = ui::load_embedded_png_icon(ICON_PNG) {
        viewport = viewport.with_icon(icon);
    }

    options.viewport = viewport;

    eframe::run_native("Pelican", options, Box::new(|_cc| Ok(Box::new(ui::CollectorApp::default()))))
}

pub fn get_tag_engine(ek_root_path: &PathBuf) -> Option<HaloEngine> {
    match ek_root_path.file_name().and_then(|name| name.to_str()) {
        Some("HCEEK") => Some(HaloEngine::Halo1),
        Some("Chelan_1") => Some(HaloEngine::Halo1),
        Some("H2EK") => Some(HaloEngine::Halo2),
        Some("H3EK") => Some(HaloEngine::Halo3),
        Some("H3ODSTEK") => Some(HaloEngine::Halo3ODST),
        Some("HREK") => Some(HaloEngine::HaloReach),
        Some("H4EK") => Some(HaloEngine::Halo4),
        Some("H2AMPEK") => Some(HaloEngine::Halo2AMP),
        _ => None
    }
}

// Only use exe's folder when 'definitions' is present - so this still works in cargo run
pub fn base_dir() -> PathBuf {
    match std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)) {
        Some(dir) if dir.join("definitions").is_dir() => dir,
        _ => PathBuf::from("."),
    }
}