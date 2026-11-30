use std::path::PathBuf;

mod blam_tags_helpers;
mod dependency_analyzer;
mod file_writer;
mod group_map;
mod input_handler;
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
    let mut options = eframe::NativeOptions::default();
    options.viewport = options.viewport.with_inner_size([620.0, 380.0]).with_min_inner_size([420.0, 300.0]);

    eframe::run_native("Pelican", options, Box::new(|_cc| Ok(Box::new(ui::CollectorApp::default()))))

    
    /*
    // TEMPORARY HARDCODING
    let ek_root_path = PathBuf::from(r"G:\Steam\steamapps\common\H2EK");
    let root_tag_path = PathBuf::from(r"G:\Steam\steamapps\common\H2EK\tags\objects\vehicles\uberchassis\uberchassis.crate");

    // Definitions for CE/H2 MCC are stored here
    let definitions_path = PathBuf::from(r"definitions");

    // Get root tag file name with extension (e.g. "pelican.vehicle")
    let Some(root_tag_name) = &root_tag_path.file_name().and_then(|name| name.to_str()) else {
        eprintln!("Couldn't determine file name from '{}'", root_tag_path.display());
        wait_for_enter();
        std::process::exit(1);
    };
    
    // Determine engine from root ek path as we don't really have a better way
    let Some(engine) = get_tag_engine(&ek_root_path) else {
        eprintln!("Couldn't determine engine from '{}'", ek_root_path.display());
        wait_for_enter();
        std::process::exit(2);
    };

    let tags_folder_path = ek_root_path.join("tags");

    println!("EK path: {}", ek_root_path.display());
    println!("Root tag: {}", root_tag_path.display());
    println!("Determined engine: {:#?}", engine);

    let all_dependencies = dependency_analyzer::get_all_dependencies(&root_tag_path, &tags_folder_path, &engine, &definitions_path).unwrap();
    let modified_dependencies = modified_time_checker::get_modified_dependencies(&all_dependencies, &engine);

    let Ok(all_output_txt) = file_writer::write_deps_to_txt(root_tag_name, &all_dependencies, &tags_folder_path, false) else {
        eprintln!("Unable to determine 'all' output txt name! Writing may have failed...");
        wait_for_enter();
        std::process::exit(3);
    };

    let Ok(modified_output_txt) = file_writer::write_deps_to_txt(root_tag_name, &modified_dependencies, &tags_folder_path, true) else {
        eprintln!("Unable to determine 'modified' output txt name! Writing may have failed...");
        wait_for_enter();
        std::process::exit(4);
    };

    let Ok(modified_output_zip) = file_writer::write_deps_to_zip(root_tag_name, &modified_dependencies, &tags_folder_path) else {
        eprintln!("Unable to determine output zip name! Writing may have failed...");
        wait_for_enter();
        std::process::exit(5);
    };

    println!("Success!");
    println!("ALL dependencies have been logged to \"{}\"", all_output_txt.display());
    println!("MODIFIED-ONLY dependencies have been logged to \"{}\"", modified_output_txt.display());
    println!("MODIFIED-ONLY dependencies have been zipped up in \"{}\"", modified_output_zip.display());
    wait_for_enter();
    */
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

fn wait_for_enter() {
    println!("\nPress Enter to exit...");
    let mut input = String::new();
    let _ = std::io::stdin().read_line(&mut input);
}