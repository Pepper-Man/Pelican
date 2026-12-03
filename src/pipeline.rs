use std::{collections::{BTreeSet, HashSet}, path::{Path, PathBuf}};

use crate::{HaloEngine, dependency_analyzer, file_writer, get_tag_engine, group_map::GroupMap, modified_time_checker};

pub struct CollectRequest {
    pub ek_root: PathBuf,
    pub root_tags: String,
    pub engine: HaloEngine,
    pub defs_root: PathBuf,
    pub out_name: String,
    pub collect_all: bool,
}

pub struct CollectResult {
    pub root_tag_count: usize,
    pub all_count: usize,
    pub modified_count: usize,
    pub all_txt: PathBuf,
    pub modified_txt: PathBuf,
    pub zip: PathBuf,
    pub warnings: Vec<String>
}

// Turn errors into Strings so the UI can show them easily
pub fn run(req: &CollectRequest) -> Result<CollectResult, String> {
    // Sanity checks
    let problems = validate(req);
    if !problems.is_empty() {
        return Err(problems.join("\n"));
    }

    let mut all_dependencies: HashSet<PathBuf> = HashSet::new();
    let tags_folder = req.ek_root.join("tags");

    // Holds warnings from dependency_analyzer to be shown in the UI
    let mut warnings: BTreeSet<String> = BTreeSet::new();

    // Split request by lines, filter by emptiness, then convert to hashset to remove duplicates
    let root_tags: HashSet<&str> = HashSet::from_iter(req.root_tags.lines().map(str::trim).filter(|s| !s.is_empty()));

    let mut sorted_roots: Vec<&str> = root_tags.iter().copied().collect();
    sorted_roots.sort();

    let out_name = resolve_output_name(&req.out_name, &sorted_roots);

    let groups = GroupMap::load(&req.defs_root, &req.engine).map_err(|e| e.to_string())?;

    let mut failed_count = 0;
    for root_tag_str in &sorted_roots {
        let typed = PathBuf::from(root_tag_str);

        let root_tag_pbuf = match relative_to_tags(&typed, &tags_folder) {
            Some(rel) => tags_folder.join(rel),
            None => typed,
        };
        
        match dependency_analyzer::get_all_dependencies(&root_tag_pbuf, &tags_folder, &req.engine, &req.defs_root, &groups) {
            Ok((deps, warns)) => { 
                all_dependencies.extend(deps);
                warnings.extend(warns);
            }
            Err(e) => {
                warnings.insert(format!("Skipped root tags '{root_tag_str}': {e}"));
                failed_count += 1;
            }
        }

        if failed_count == sorted_roots.len() {
            return Err(warnings.into_iter().collect::<Vec<_>>().join("\n"));
        }
    }

    // Dedupe across all root tags case-insensitively before checking modified times
    let mut all_dep_vec: Vec<PathBuf> = all_dependencies.into_iter().collect();
    all_dep_vec.sort();
    let mut seen = HashSet::new();
    all_dep_vec.retain(|p| seen.insert(p.to_string_lossy().replace('/', "\\").to_ascii_lowercase()));
    all_dependencies = all_dep_vec.into_iter().collect();

    let modified = modified_time_checker::get_modified_dependencies(&all_dependencies, &req.engine);

    let all_txt = file_writer::write_deps_to_txt(&out_name, &sorted_roots, &all_dependencies, &tags_folder, false)
        .map_err(|e| format!("Failed to write 'all' txt: {e}"))?;

    let modified_txt = file_writer::write_deps_to_txt(&out_name, &sorted_roots, &modified, &tags_folder, true)
        .map_err(|e| format!("Failed to write 'modified' txt: {e}"))?;

    let deps_for_zip = if req.collect_all { &all_dependencies } else { &modified };

    if deps_for_zip.is_empty() {
        warnings.insert("No modified tags were found, so the zip is empty. Tick 'Include unmodified (stock) tags' to include everything.".to_string());
    }

    let zip = file_writer::write_deps_to_zip(&out_name, &deps_for_zip, &tags_folder, req.collect_all)
        .map_err(|e| format!("Failed to write zip: {e}"))?;

    let result = CollectResult {
        root_tag_count: root_tags.len(),
        all_count: all_dependencies.len(),
        modified_count: modified.len(),
        all_txt,
        modified_txt,
        zip,
        warnings: warnings.into_iter().collect(),
    };

    Ok(result)
}

// Need to make sure the user-entered string is safe to use as a file or folder name
fn sanitize_output_name(raw: &str) -> String {
    // Replace characters windows doesn't allow in file names, and control characters
    let replaced: String = raw.trim().chars().map(|c| if c.is_control() || r#"\/:*?"<>|"#.contains(c) { '_' } else { c }).collect();

    // Also can't have a name ending in '.' or ' '
    let cleaned = replaced.trim_matches(|c| c == '.' || c == ' ').to_string();
    if cleaned.is_empty() {
        return cleaned;
    }

    // Reserved names are invalid too
    let stem = cleaned.split('.').next().unwrap_or("").to_ascii_uppercase();
    let is_numbered_device = stem.len() == 4
        && (stem.starts_with("COM") || stem.starts_with("LPT"))
        && matches!(stem.chars().last(), Some('1'..='9'));
    let is_reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL") || is_numbered_device;

    if is_reserved {
        format!("_{cleaned}")
    }
    else {
        cleaned
    }
}

// Use the user-entered name if valid, otherwise default to the first root tag's file name
fn resolve_output_name(raw: &str, sorted_roots: &Vec<&str>) -> String {
    let name = sanitize_output_name(raw);
    if !name.is_empty() {
        return name;
    }

    let fallback = sorted_roots
        .first()
        .and_then(|p| Path::new(p).file_stem())
        .and_then(|s| s.to_str())
        .map(sanitize_output_name)
        .unwrap_or_default();

    if fallback.is_empty() {
        "pelican_output".to_string()
    }
    else {
        fallback
    }
}

// Get 'path' relative to 'tags_folder', comparing case-insensitively
// None if it isn't inside the tags folder, or if it IS the tags folder
fn relative_to_tags(path: &Path, tags_folder: &Path) -> Option<PathBuf> {
    let mut components = path.components();
    for t_comp in tags_folder.components() {
        let c = components.next()?;
        if !c.as_os_str().eq_ignore_ascii_case(t_comp.as_os_str()) {
            return None;
        }
    }

    let rest: PathBuf = components.collect();
    if rest.as_os_str().is_empty() {
        None
    }
    else {
        Some(rest)
    }
}

// Return everything wrong with the request, as user-readable lines.
// Empty means good to go!
pub fn validate(req: &CollectRequest) -> Vec<String> {
    let mut problems = Vec::new();

    // EK folder
    let tags_folder = req.ek_root.join("tags");
    if req.ek_root.as_os_str().is_empty() {
        problems.push("Choose an EK folder.".to_string());
    } else if !req.ek_root.is_dir() {
        problems.push(format!("EK folder doesn't exist: {}", req.ek_root.display()));
    } else if !tags_folder.is_dir() {
        problems.push(format!("No 'tags' folder inside EK folder: {}", req.ek_root.display()));
    }

    // Wrong engine selected?
    if let Some(detected) = get_tag_engine(&req.ek_root) {
        if detected != req.engine {
            problems.push(format!("This looks like a {} EK folder, but the engine is set to {}!", detected.label(), req.engine.label()));
        }
    }

    // Check defs available for the selected engine
    let meta = req.defs_root.join(req.engine.game_dir()).join("_meta.json");
    if !meta.is_file() {
        problems.push(format!("Missing definitions for {} (expected {}). Is the 'definitions' folder next to the program executable?", req.engine.label(), meta.display()));
    }

    // Check there's at least one root tag
    let roots: Vec<&str> = req.root_tags.lines().map(str::trim).filter(|s| !s.is_empty()).collect();
    if roots.is_empty() {
        problems.push("Add at least one root tag!".to_string());
    }

    // Check root tags exist and are in 'EK/tags'
    let tags_folder_ok = tags_folder.is_dir();
    for root in roots {
        let path = Path::new(root);

        if !path.is_file() {
            problems.push(format!("Root tag doesn't exist: {root}"));
        } else if tags_folder_ok && relative_to_tags(path, &tags_folder).is_none() {
            problems.push(format!("Root tag isn't inside the EK's tags folder: {root}"));
        }
    }

    problems
}