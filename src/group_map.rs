use std::{collections::HashMap, fs, path::Path};

use crate::{dependency_analyzer::DependencyError, HaloEngine};

/// Per-engine map of tag group FOURCC -> on-disk file extension, built from
/// `definitions/<game>/_meta.json` (`tag_index`).
///
/// `blam_tags::paths::group_tag_to_extension` is one merged table across all games
/// (H3 wins collisions), so e.g. Halo 1's `coll` comes back as `collision_model`
/// instead of `model_collision_geometry`. Using the engine's own table avoids that.
pub struct GroupMap {
    by_group: HashMap<u32, String>,
}

impl GroupMap {
    pub fn load(defs_root: &Path, engine: &HaloEngine) -> Result<Self, DependencyError> {
        let path = defs_root.join(engine.game_dir()).join("_meta.json");

        let text = fs::read_to_string(&path)
            .map_err(|source| DependencyError::Io { path: path.clone(), source })?;

        let json: serde_json::Value = serde_json::from_str(&text)
            .map_err(|source| DependencyError::Json { path: path.clone(), source })?;

        let index = json
            .get("tag_index")
            .and_then(|v| v.as_object())
            .ok_or_else(|| DependencyError::MissingField { path: path.clone(), field: "tag_index" })?;

        let mut by_group = HashMap::with_capacity(index.len());
        for (fourcc, ext) in index {
            // Keys like "sky " / "fog " are space padded; parse_group_tag handles that
            let (Some(group), Some(ext)) = (blam_tags::fields::parse_group_tag(fourcc), ext.as_str()) else {
                eprintln!("Warning: skipping unparseable tag_index entry '{fourcc}' in '{}'", path.display());
                continue;
            };
            by_group.insert(group, ext.to_string());
        }

        Ok(Self { by_group })
    }

    /// Extension for a group in this engine. Falls back to blam-tags' merged table
    /// for anything missing from the engine's own index.
    pub fn extension(&self, group: u32) -> Option<&str> {
        self.by_group
            .get(&group)
            .map(String::as_str)
            .or_else(|| blam_tags::paths::group_tag_to_extension(group))
    }
}
