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

const IGNORED_DIRECTORY_PREFIXES: &[&str] = &[
    r"bink\",
    r"rasterizer\",
    r"shaders\",
];

const TAG_TYPES_WITHOUT_REFS: &[&str] = &[
    "bitmap",
    "sound",
    "text_value_pair_definition",
    "simulated_input",
    "spring_acceleration",
    "camo",
    "collision_model",
    "physics_model",
    "structure_seams",
    "multilingual_unicode_string_list",
    "scenario_lightmap_bsp_data",
    "probestore",
    "scenario_faux_data",
    "camera_track",
    "imposter_model",
    "performance_throttles",
    "damage_response_definition",
    "collision_damage",
    "formation",
    "fragment",
    "achievements",
    "effect_global_force",
    "game_completion_rewards_globals",
    "hsc",
    "particleman",
    "player_enlistment_globals_definition",
    "player_grade_globals_definition",
    "polyart_asset",
    "render_model_lightmap_atlas",
    "reward_globals_definition",
    "silent_assist_globals",
    "soundbank",
];

const GLOBALS_PATH: &str = r"globals\globals.globals";
const AI_GENERIC_PATH: &str = r"ai\generic.character";
const H4_CHIEF_MODEL_PATH: &str = r"objects\characters\storm_masterchief\storm_masterchief.model";
const H4_CHIEF_HOLOGRAM_PATH: &str = r"objects\equipment\storm_hologram\bipeds\storm_hologram_storm_masterchief.model";

// Anim graph references other bipeds/vehicles/etc through their mode-n-state graph sync actions.
// Following these references would pull in half the damn tagset, so we only follow these specific
// types from outside the mode-n-state graph
const ANIM_GRAPH_ALLOWED_CHILDREN: &[&str] = &[
    "model_animation_graph",
    "effect",
    "sound",
    "sound_combiner",
    "frame_event_list",
];

// Characters reference their weapons and vehicles, but we only want to grab references to ones used
// by the scenario, so we don't follow these from a character tag
const CHARACTER_BLOCKED_CHILDREN: &[&str] = &[
    "weapon",
    "vehicle",
];

// The globals.globals tag references a lot of crap, so we need to be choosy about what child references we
// follow
const GLOBALS_BLOCKED_CHILDREN: &[&str] = &[
    "player_model_customization_globals",
    "multiplayer_object_type_list",
    "multiplayer_globals",
    "survival_mode_globals",
    "firefight_globals",
];

// Not 100% sure about this decision, but if we don't do this, then any scenario marked as survival/firefight
// will automatically include literally every enemy and weapon even if not referenced directly by the scenario
const WAVE_TEMPL_BLOCKED_CHILDREN: &[&str] = &[
    "squad_template",
];

pub fn get_all_dependencies(root_tag_path: &PathBuf, engine: HaloEngine, defs_root: &PathBuf) -> Result<HashSet<PathBuf>, DependencyError> {
    let mut dependencies: HashSet<PathBuf> = HashSet::new();
    let mut visited_tags: HashSet<PathBuf> = HashSet::new();

    let mut is_scenario = false;
    let mut scen_type = ScenarioType::Solo;

    // Get the tag open
    
    let tag_file = load_tag(&root_tag_path, &engine, &defs_root)?;

    if root_tag_path.extension() == Some(OsStr::new("scenario")) {
         // Read scenario tag and determine if SP or MP
        is_scenario = true;

        // Firefight/Spops are Solo with the "survival" flag checked
        scen_type = read_scenario_type(&tag_file, root_tag_path)?;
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

    // TODO: Walk the tag tree here
    collect_dependencies_recursive(&root_tag_path, &mut dependencies, &mut visited_tags, scen_type, &engine, &defs_root, true);

    // TODO: Manually walk implicity globals inclusion, if scenario
    if is_scenario {

    }

    Ok(dependencies)
}

fn collect_dependencies_recursive(tag_path: &PathBuf, dependencies: &mut HashSet<PathBuf>, visited_tags: &mut HashSet<PathBuf>, scen_type: ScenarioType, engine: &HaloEngine, defs_root: &PathBuf, is_root: bool) {
    if !tag_path.exists() {
        return;
    }

    // Skip secondary scenario references
    if !is_root && tag_path.extension() == Some(OsStr::new("scenario")) {
        return;
    }

    // Skip if tag is in ignored folder
    let path_str = tag_path.to_string_lossy();
    if IGNORED_DIRECTORY_PREFIXES.iter().any(|prefix| {
        path_str.get(..prefix.len()).is_some_and(|head| head.eq_ignore_ascii_case(prefix))
    }) {
        return;
    }

    // Let's not get into an infinite loop if there are circular refs
    if !visited_tags.insert(tag_path.to_path_buf()) {
        return;
    }

    // Some tag types, like bitmaps, don't contain any references, so
    // skip loading them to save performance
    if TAG_TYPES_WITHOUT_REFS.iter().any(|group| {
        tag_path.extension().is_some_and(|guh| guh.eq_ignore_ascii_case(group))
    }) {
        dependencies.insert(tag_path.to_path_buf());
        return;
    }

    // If a tag fails to be read, record it then exit early
    if load_tag(&tag_path, &engine, &defs_root).is_err() {
        dependencies.insert(tag_path.to_path_buf());
        return;
    }

    dependencies.insert(tag_path.to_path_buf());

    // TODO: Walk the fields of the tag to find child references
    // walk_fields();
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
        HaloEngine::Halo1 | HaloEngine::Halo2 => {
            // Get definition folder
            let engine_def = if matches!(engine, HaloEngine::Halo1) {
                "haloce_mcc"
            } else {
                "halo2_mcc"
            };

            // Tag type, e.g. "scenario" or "biped"
            let group = tag_path.extension().and_then(OsStr::to_str).unwrap_or_default();
            // Schema path from tag type, e.g. "definitions\\haloce_mcc\\scenario.json"
            let schema_path = defs_root.join(engine_def).join(format!("{group}.json"));

            let layout = TagLayout::from_json(&schema_path).map_err(|source| DependencyError::Schema { path: schema_path.clone(), source })?;
            let bytes = std::fs::read(tag_path).map_err(|source| DependencyError::Io { path: tag_path.to_path_buf(), source })?;

            blam_tags::classic::read_classic_tag_file(&bytes, layout).map_err(|source| DependencyError::ReadClassic { path: tag_path.to_path_buf(), source })
        },
        _ => {
            TagFile::read(tag_path).map_err(|source| DependencyError::Read { path: tag_path.to_path_buf(), source })
        }
    }
}