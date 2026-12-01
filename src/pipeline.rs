use std::{collections::HashSet, path::PathBuf};

use crate::{HaloEngine, dependency_analyzer, file_writer, group_map::GroupMap, modified_time_checker};

pub struct CollectRequest {
    pub ek_root: PathBuf,
    pub root_tags: String,
    pub engine: HaloEngine,
    pub defs_root: PathBuf,
    pub out_name: String,
}

pub struct CollectResult {
    pub root_tag_count: usize,
    pub all_count: usize,
    pub modified_count: usize,
    pub all_txt: PathBuf,
    pub modified_txt: PathBuf,
    pub zip: PathBuf,
}

// Turn errors into Strings so the UI can show them easily
pub fn run(req: &CollectRequest) -> Result<CollectResult, String> {
    let mut all_dependencies: HashSet<PathBuf> = HashSet::new();
    let tags_folder = req.ek_root.join("tags");

    // Split request by lines, filter by emptiness, then convert to hashset to remove duplicates
    let root_tags: HashSet<&str> = HashSet::from_iter(req.root_tags.lines().map(str::trim).filter(|s| !s.is_empty()));

    let Ok(groups) = GroupMap::load(&req.defs_root, &req.engine) else {
        return Err(format!("Couldn't get tag groups for engine '{}' - make sure the 'definitions' folder is present!", req.engine.label()));
    };

    for root_tag_str in &root_tags {
        let root_tag_pbuf = PathBuf::from(root_tag_str);
        println!("Getting dependencies for '{}'", root_tag_pbuf.display());
        all_dependencies.extend(dependency_analyzer::get_all_dependencies(&root_tag_pbuf, &tags_folder, &req.engine, &req.defs_root, &groups).map_err(|e| e.to_string())?);
    }

    let modified = modified_time_checker::get_modified_dependencies(&all_dependencies, &req.engine);

    let all_txt = file_writer::write_deps_to_txt(&req.out_name, &root_tags, &all_dependencies, &tags_folder, false)
        .map_err(|e| format!("Failed to write 'all' txt: {e}"))?;

    let modified_txt = file_writer::write_deps_to_txt(&req.out_name, &root_tags, &modified, &tags_folder, true)
        .map_err(|e| format!("Failed to write 'modified' txt: {e}"))?;

    let zip = file_writer::write_deps_to_zip(&req.out_name, &modified, &tags_folder)
        .map_err(|e| format!("Failed to write zip: {e}"))?;

    let result = CollectResult {
        root_tag_count: root_tags.len(),
        all_count: all_dependencies.len(),
        modified_count: modified.len(),
        all_txt,
        modified_txt,
        zip
    };

    Ok(result)
}