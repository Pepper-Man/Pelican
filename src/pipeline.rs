use std::path::PathBuf;

use crate::{dependency_analyzer, file_writer, modified_time_checker, HaloEngine};

pub struct CollectRequest {
    pub ek_root: PathBuf,
    pub root_tags: String,
    pub engine: HaloEngine,
    pub defs_root: PathBuf,
}

pub struct CollectResult {
    pub all_count: usize,
    pub modified_count: usize,
    pub all_txt: PathBuf,
    pub modified_txt: PathBuf,
    pub zip: PathBuf,
}

// Turn errors into Strings so the UI can show them easily
pub fn run(req: &CollectRequest) -> Result<Vec<CollectResult>, String> {
    let mut all_results: Vec<CollectResult> = Vec::new();
    let tags_folder = req.ek_root.join("tags");

    for root_tag_str in req.root_tags.lines().map(str::trim).filter(|s| !s.is_empty()) {
        let root_tag_pbuf = PathBuf::from(root_tag_str);

        let root_tag_name = root_tag_pbuf
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| format!("Couldn't determine file name from '{}'", root_tag_pbuf.display()))?;

        let all = dependency_analyzer::get_all_dependencies(&root_tag_pbuf, &tags_folder, &req.engine, &req.defs_root).map_err(|e| e.to_string())?;

        let modified = modified_time_checker::get_modified_dependencies(&all, &req.engine);

        let all_txt = file_writer::write_deps_to_txt(root_tag_name, &all, &tags_folder, false)
            .map_err(|e| format!("Failed to write 'all' txt: {e}"))?;

        let modified_txt = file_writer::write_deps_to_txt(root_tag_name, &modified, &tags_folder, true)
            .map_err(|e| format!("Failed to write 'modified' txt: {e}"))?;

        let zip = file_writer::write_deps_to_zip(root_tag_name, &modified, &tags_folder)
            .map_err(|e| format!("Failed to write zip: {e}"))?;

        let result = CollectResult {
            all_count: all.len(),
            modified_count: modified.len(),
            all_txt,
            modified_txt,
            zip
        };

        all_results.push(result);
    }

    Ok(all_results)
}