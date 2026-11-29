use std::path::PathBuf;

mod blam_tags_helpers;
mod file_writer;
mod input_handler;
mod dependency_analyzer;

#[derive(Debug)]
pub enum HaloEngine {
    Halo1,
    Halo2,
    Halo3,
    Halo3ODST,
    HaloReach,
    Halo4,
    Halo2AMP
}

fn main() {
    /* 
    let ek_root_path = PathBuf::from(input_handler::get_path_from_user("Please enter path to editing kit root folder:"));

    let root_tag_path = loop {
        let candidate = input_handler::get_path_from_user("Please enter path to the tag you want to collect references for:");
        let candidate_path = PathBuf::from(candidate);

        match input_handler::validate_tag_path(&candidate_path) {
            Ok(_) => break candidate_path,
            Err(_) => {} // validate_tag_path already printed error
        }
    };
    */

    // TEMPORARY HARDCODING
    let ek_root_path = PathBuf::from(r"C:\Program Files (x86)\Steam\steamapps\common\H3EK");
    let root_tag_path = PathBuf::from(r"C:\Program Files (x86)\Steam\steamapps\common\H3EK\tags\objects\vehicles\pelican\pelican.vehicle");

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

    let all_dependencies = dependency_analyzer::get_all_dependencies(&root_tag_path, &tags_folder_path, engine, &definitions_path).unwrap();

    let Ok(output_txt) = file_writer::write_all_deps_to_txt(root_tag_name, &all_dependencies, &tags_folder_path) else {
        eprintln!("Unable to determine output txt name! Writing may have failed...");
        wait_for_enter();
        std::process::exit(3);
    };

    println!("Success! Dependencies have been logged to \"{}\"", output_txt.display());
    wait_for_enter();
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