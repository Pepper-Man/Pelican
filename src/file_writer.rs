use std::collections::HashSet;
use std::fs::{self, File};
use std::path::PathBuf;
use std::io::Write;

pub fn write_deps_to_txt(root_tag_name: &str, dependencies: &HashSet<PathBuf>, tags_folder_path: &PathBuf, modified_only: bool) -> std::io::Result<PathBuf> {
    let out_dir = PathBuf::from("output");
    fs::create_dir_all(&out_dir)?;

    let deps_type = if modified_only { "modified" } else { "all" };

    let filename = out_dir.join(format!("{root_tag_name} - {deps_type}_dependencies.txt"));
    let mut file = File::create(&filename)?;

    for dep in dependencies {
        let rel_path = dep.strip_prefix(tags_folder_path).unwrap_or(dep);
        writeln!(&mut file, "{}", rel_path.display())?;
    }

    Ok(filename)
}