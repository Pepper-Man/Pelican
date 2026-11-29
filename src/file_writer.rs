use std::collections::HashSet;
use std::fs::{self, File};
use std::path::PathBuf;
use std::io::Write;

pub fn write_all_deps_to_txt(root_tag_name: &str, dependencies: &HashSet<PathBuf>, tags_folder_path: &PathBuf) -> std::io::Result<PathBuf> {
    let out_dir = PathBuf::from("output");
    fs::create_dir_all(&out_dir)?;

    let filename = out_dir.join(format!("{root_tag_name} - dependencies.txt"));
    let mut file = File::create(&filename)?;

    for dep in dependencies {
        let rel_path = dep.strip_prefix(tags_folder_path).unwrap_or(dep);
        writeln!(&mut file, "{}", rel_path.display())?;
    }

    Ok(filename)
}