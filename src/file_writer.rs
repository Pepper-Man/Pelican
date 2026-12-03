use std::collections::HashSet;
use std::fs::{self, File};
use std::path::PathBuf;
use std::io::{self, ErrorKind, Write};
use zip::result::ZipError;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

use crate::base_dir;

pub fn write_deps_to_txt(output_name: &str, root_tags: &Vec<&str>, dependencies: &HashSet<PathBuf>, tags_folder_path: &PathBuf, modified_only: bool) -> std::io::Result<PathBuf> {
    let out_dir = base_dir().join("output").join(output_name);
    fs::create_dir_all(&out_dir)?;

    let deps_type = if modified_only { "modified" } else { "all" };

    let filename = out_dir.join(format!("{output_name} - {deps_type}_dependencies.txt"));
    let mut file = File::create(&filename)?;

    let mut sorted: Vec<&PathBuf> = dependencies.iter().collect();
    sorted.sort();

    // Write list of root tags
    writeln!(&mut file, "Root tags:")?;
    for root_tag in root_tags {
        writeln!(&mut file, "{root_tag}")?;
    }

    // Write dependencies
    writeln!(&mut file, "\nDependencies:")?;
    for dep in sorted {
        let rel_path = dep.strip_prefix(tags_folder_path).unwrap_or(dep);
        writeln!(&mut file, "{}", rel_path.display())?;
    }

    Ok(filename)
}

pub fn write_deps_to_zip(output_name: &str, dependencies: &HashSet<PathBuf>, tags_folder_path: &PathBuf, all_deps: bool) -> zip::result::ZipResult<PathBuf> {
    let out_dir = base_dir().join("output").join(output_name);
    fs::create_dir_all(&out_dir)?;

    let deps_type = if all_deps { "all" } else { "modified" };

    let zip_path = out_dir.join(format!("{output_name} - {deps_type}_dependencies.zip"));

    let mut zip = ZipWriter::new(File::create(&zip_path)?);
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated) // Could make it Stored to save time, but eh this is fine
        .unix_permissions(0o644); // Owner can read/write, everyone else can read only

    // HashSet order is random every time, so lets sort it so the archive is reproducible
    let mut sorted: Vec<&PathBuf> = dependencies.iter().collect();
    sorted.sort();

    let mut missing: Vec<&PathBuf> = Vec::new();

    for dep in sorted {
        let rel = dep.strip_prefix(tags_folder_path).map_err(|_| {
            ZipError::Io(io::Error::new(
                ErrorKind::InvalidInput,
                format!("'{}' is not inside '{}'", dep.display(), tags_folder_path.display()),
            ))
        })?;

        let rel_str = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");

        let entry_name = format!("tags/{rel_str}");

        // Check we can open it so we don't write an empty entry
        let mut src = match File::open(dep) {
            Ok(f) => f,
            Err(e) if e.kind() == ErrorKind::NotFound => {
                missing.push(dep);
                continue;
            }
            Err(e) => return Err(e.into()),
        };

        zip.start_file(entry_name, options)?;
        io::copy(&mut src, &mut zip)?;
    }

    zip.finish()?;

    for m in &missing {
        eprintln!("Warning: referenced tag not found on disk, skipped: {}", m.display());
    }

    Ok(zip_path)
}