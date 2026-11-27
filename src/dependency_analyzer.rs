use blam_tags::{TagFieldData, TagFile, TagLayout, TagReadError, TagSchemaError, classic::ClassicError};
use std::{collections::HashSet, ffi::OsStr, path::{Path, PathBuf}};
use thiserror::Error;

use crate::HaloEngine;

#[derive(Debug, Error)]
pub enum DependencyError {
    #[error("Failed to read tag '{}': {source}", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: TagReadError,
    },

    #[error("Tag '{}' has no '{field}' field", path.display())]
    MissingField {
        path: PathBuf,
        field: &'static str,
    },

    #[error("Field '{field}' in '{}' has unexpected type/value: {found}", path.display())]
    UnexpectedField {
        path: PathBuf,
        field: &'static str,
        found: String,
    },

    #[error("Failed to read classic tag '{}': {source}", path.display())]
    ReadClassic {
        path: PathBuf,
        #[source] source: ClassicError,
    },

    #[error("failed to load schema '{}': {source}", path.display())]
    Schema { 
        path: PathBuf,
        #[source] source: TagSchemaError 
    },

    #[error("failed to read '{}': {source}", path.display())]
    Io { path: PathBuf,
        #[source] source: std::io::Error
    },
}

#[derive(Debug)]
enum ScenarioType {
    Solo,
    Multiplayer,
    Survival
}

pub fn get_all_dependencies(root_tag_path: &PathBuf, engine: HaloEngine, defs_root: &PathBuf) -> Result<HashSet<PathBuf>, DependencyError> {
    let mut dependencies: HashSet<PathBuf> = HashSet::new();
    let mut visited_tags: HashSet<PathBuf> = HashSet::new();

    let mut is_scenario = false;

    // Get the tag open
    
    let tag_file = load_tag(&root_tag_path, &engine, defs_root)?;

    if root_tag_path.extension() == Some(OsStr::new("scenario")) {
         // Read scenario tag and determine if SP or MP
        is_scenario = true;

        // Firefight/Spops are Solo with the "survival" flag checked
        let mut scen_type = read_scenario_type(&tag_file, root_tag_path)?;
        let mut survival_checked = false;

        // Only these engines have survival; wont find the "survival" flag on engines pre-odst
        if matches!(engine, HaloEngine::Halo3ODST | HaloEngine::HaloReach | HaloEngine::Halo4) {
            survival_checked = tag_file.root().field_path("flags")
                .ok_or_else(|| DependencyError::MissingField { path: root_tag_path.to_path_buf(), field: "flags" })?
                .flag("survival")
                .ok_or_else(|| DependencyError::MissingField { path: root_tag_path.to_path_buf(), field: "flags/survival" })?
                .is_set();
        }   

        if matches!(scen_type, ScenarioType::Solo) && survival_checked {
            scen_type = ScenarioType::Survival;
        }

        println!("Scenario tag gamemode type: {:#?}", scen_type);
    }

    Ok(dependencies)
}

fn read_scenario_type(tag_file: &TagFile, path: &Path) -> Result<ScenarioType, DependencyError> {
    let field = tag_file.root().field_path("type").ok_or_else(|| DependencyError::MissingField { path: path.to_path_buf(), field: "type" })?;

    // 'value()' is Option<TagFieldData> - None = container/padding field
    match field.value() {
        Some(TagFieldData::CharEnum { value: 0 | 2 | 4, .. }) => Ok(ScenarioType::Solo),
        Some(TagFieldData::CharEnum { value: 1 | 3 | 5, .. }) => Ok(ScenarioType::Multiplayer),
        Some(TagFieldData::ShortEnum { value: 0 | 2 | 4, .. }) => Ok(ScenarioType::Solo),
        Some(TagFieldData::ShortEnum { value: 1 | 3 | 5, .. }) => Ok(ScenarioType::Multiplayer),
        other => Err(DependencyError::UnexpectedField { path:path.to_path_buf(), field: "type", found: format!("{other:?}") })
    }
}

pub fn load_tag(tag_path: &PathBuf, engine: &HaloEngine, defs_root: &PathBuf) -> Result<TagFile, DependencyError> {
    match engine {
        HaloEngine::Halo1 => {
            let group = tag_path.extension().and_then(OsStr::to_str).unwrap_or_default();
            let schema_path = defs_root.join("haloce_mcc").join(format!("{group}.json"));

            let layout = TagLayout::from_json(&schema_path).map_err(|source| DependencyError::Schema { path: schema_path.clone(), source })?;
            let bytes = std::fs::read(tag_path).map_err(|source| DependencyError::Io { path: tag_path.to_path_buf(), source })?;

            blam_tags::classic::read_classic_tag_file(&bytes, layout).map_err(|source| DependencyError::ReadClassic { path: tag_path.to_path_buf(), source })
        },
        HaloEngine::Halo2 => {
            let group = tag_path.extension().and_then(OsStr::to_str).unwrap_or_default();
            let schema_path = defs_root.join("halo2_mcc").join(format!("{group}.json"));

            let layout = TagLayout::from_json(&schema_path).map_err(|source| DependencyError::Schema { path: schema_path.clone(), source })?;
            let bytes = std::fs::read(tag_path).map_err(|source| DependencyError::Io { path: tag_path.to_path_buf(), source })?;

            blam_tags::classic::read_classic_tag_file(&bytes, layout).map_err(|source| DependencyError::ReadClassic { path: tag_path.to_path_buf(), source })
        },
        _ => {
            TagFile::read(tag_path).map_err(|source| DependencyError::Read { path: tag_path.to_path_buf(), source })
        }
    }
}