use blam_tags::{TagField, TagFieldData, TagFieldType, TagFile, TagLayout, TagReadError, TagSchemaError, classic::ClassicError};
use std::{collections::HashSet, ffi::OsStr, path::{Path, PathBuf}};
use thiserror::Error;

use crate::{group_map::GroupMap, HaloEngine};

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

    #[error("Failed to load schema '{}': {source}", path.display())]
    Schema { 
        path: PathBuf,
        #[source] source: TagSchemaError 
    },

    #[error("Failed to read '{}': {source}", path.display())]
    Io { path: PathBuf,
        #[source] source: std::io::Error
    },

    #[error("Failed to parse '{}': {source}", path.display())]
    Json {
        path: PathBuf,
        #[source]
        source: serde_json::Error
    }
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
const ODST_FF_GLOBALS_PATH: &str = r"firefight\survival_mode_globals.survival_mode_globals";
const REACH_FF_GLOBALS_PATH: &str = r"firefight\firefight_globals.survival_mode_globals";
const H4_FF_GLOBALS_PATH: &str = r"firefight\firefight_globals.firefight_globals";
const MP_GLOBALS_PATH: &str = r"multiplayer\multiplayer_globals.multiplayer_globals";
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

pub fn get_all_dependencies(root_tag_path: &PathBuf, tags_folder: &PathBuf, engine: &HaloEngine, defs_root: &PathBuf, groups: &GroupMap) -> Result<(HashSet<PathBuf>, Vec<String>), DependencyError> {
    let mut dependencies: HashSet<PathBuf> = HashSet::new();
    let mut visited_tags: HashSet<String> = HashSet::new();
    let mut warnings: Vec<String> = Vec::new();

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
                .and_then(|f| f.flag("survival"))
                .map(|f| f.is_set())
                .unwrap_or_else(|| {
                    warnings.push("Couldn't find the 'survival' flag in the scenario; treating it as non-survival".to_string());
                    false
                });
        }   

        if matches!(scen_type, ScenarioType::Solo) && survival_checked {
            scen_type = ScenarioType::Survival;
        }
    }

    collect_dependencies_recursive(&root_tag_path, &tags_folder, &groups, &mut dependencies, &mut visited_tags, &mut warnings, &scen_type, &engine, &defs_root, true);

    // Grab globals/ff globals/mp globals tags
    if is_scenario {
        let full_globals_path = tags_folder.join(GLOBALS_PATH);
        collect_dependencies_recursive(&full_globals_path, &tags_folder, &groups, &mut dependencies, &mut visited_tags, &mut warnings, &scen_type, &engine, &defs_root, false);

        if matches!(scen_type, ScenarioType::Survival) {
            // Collect firefight globals
            let ff_globals_rel_path = match engine {
                HaloEngine::Halo3ODST => ODST_FF_GLOBALS_PATH,
                HaloEngine::HaloReach => REACH_FF_GLOBALS_PATH,
                _ => H4_FF_GLOBALS_PATH,
            };

            let ff_globals_path = tags_folder.join(ff_globals_rel_path);

            collect_dependencies_recursive(&ff_globals_path, &tags_folder, &groups, &mut dependencies, &mut visited_tags, &mut warnings, &scen_type, &engine, &defs_root, false);
        } else if matches!(scen_type, ScenarioType::Multiplayer) {
            // Collect multiplayer globals
            if !matches!(engine, HaloEngine::Halo1) {
                let mp_globals_path = tags_folder.join(MP_GLOBALS_PATH);

                collect_dependencies_recursive(&mp_globals_path, &tags_folder, &groups, &mut dependencies, &mut visited_tags, &mut warnings, &scen_type, &engine, &defs_root, false);
            }
        }
    }

    Ok((dependencies, warnings))
}

fn collect_dependencies_recursive(tag_path: &PathBuf, tags_folder: &PathBuf, groups: &GroupMap, dependencies: &mut HashSet<PathBuf>, visited_tags: &mut HashSet<String>, warnings: &mut Vec<String>, scen_type: &ScenarioType, engine: &HaloEngine, defs_root: &PathBuf, is_root: bool) {
    if !tag_path.exists() {
        warnings.push(format!("Referenced tag not found on disk: {}", tag_path.display()));
        return;
    }

    // Skip secondary scenario references
    if !is_root && tag_path.extension() == Some(OsStr::new("scenario")) {
        return;
    }

    // Skip if tag is in ignored folder
    let rel_path_str = tag_path
        .strip_prefix(tags_folder)
        .unwrap_or(tag_path)
        .to_string_lossy()
        .replace('/', "\\");
    if IGNORED_DIRECTORY_PREFIXES.iter().any(|prefix| {
        rel_path_str.get(..prefix.len()).is_some_and(|head| head.eq_ignore_ascii_case(prefix))
    }) {
        return;
    }

    // Let's not get into an infinite loop if there are circular refs
    if !visited_tags.insert(tag_path.to_string_lossy().replace('/', "\\").to_ascii_lowercase()) {
        return;
    }

    // Some tag types, like bitmaps, don't contain any references, so
    // skip loading them to save performance
    if TAG_TYPES_WITHOUT_REFS.iter().any(|group| {
        tag_path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case(group))
    }) {
        dependencies.insert(tag_path.to_path_buf());
        return;
    }

    // If a tag fails to be read, record it then exit early
    let Ok(tag_file) = load_tag(&tag_path, &engine, &defs_root) else {
        warnings.push(format!("Couldn't read '{}' to find its references!", tag_path.display()));
        dependencies.insert(tag_path.to_path_buf());
        return;
    };

    dependencies.insert(tag_path.to_path_buf());

    walk_fields(tag_file.root().fields(), tags_folder, groups, dependencies, visited_tags, warnings, tag_path, scen_type, engine, defs_root);
}

fn should_follow_reference(parent_tag_path: &PathBuf, tags_folder: &PathBuf, child_group: &str) -> bool {
    // generic.character is shared by everything, so we'll be in heaps of trouble if we try to follow it
    if tag_path_matches(parent_tag_path, tags_folder, AI_GENERIC_PATH) {
        return false;
    }

    match parent_tag_path.extension().and_then(|extension| extension.to_str()) {
        Some("model_animation_graph") => ANIM_GRAPH_ALLOWED_CHILDREN.contains(&child_group),
        Some("character") => !CHARACTER_BLOCKED_CHILDREN.contains(&child_group),
        Some("ai_globals") => false, // Need to exclude this tag, as it contains refs to every squad template, and thus every AI
        Some("globals") => !GLOBALS_BLOCKED_CHILDREN.contains(&child_group),
        Some("wave_template") => !WAVE_TEMPL_BLOCKED_CHILDREN.contains(&child_group),
        Some(_) => true,
        None => false,
    }
}

fn tag_path_matches(candidate: &Path, tags_folder: &Path, expected_rel_path: &str) -> bool {
    candidate
        .strip_prefix(tags_folder)
        .unwrap_or(candidate)
        .to_string_lossy()
        .replace('/', "\\")
        .eq_ignore_ascii_case(expected_rel_path)
}

fn walk_fields<'a>(fields: impl Iterator<Item = TagField<'a>>, tags_folder: &PathBuf, groups: &GroupMap, dependencies: &mut HashSet<PathBuf>, visited_tags: &mut HashSet<String>, warnings: &mut Vec<String>, parent_tag_path: &PathBuf, scen_type: &ScenarioType, engine: &HaloEngine, defs_root: &PathBuf) {
    let is_globals = tag_path_matches(parent_tag_path, tags_folder, GLOBALS_PATH);
    let is_h4_chief_model = matches!(engine, HaloEngine::Halo4 | HaloEngine::Halo2AMP) 
        && (tag_path_matches(parent_tag_path, tags_folder, H4_CHIEF_MODEL_PATH) 
                || tag_path_matches(parent_tag_path, tags_folder, H4_CHIEF_HOLOGRAM_PATH));

    for field in fields {
        if let Some(TagFieldData::TagReference(r)) = field.value() {
            if let Some((group, name)) = r.group_tag_and_name {
                if name.is_empty() {
                    continue;
                }

                // Convert u32 tag group to file extension, using this engine's own table.
                let Some(group_extension) = groups.extension(group).map(str::to_owned) else {
                    warnings.push(format!("Unknown group '{}' for reference '{name}'", blam_tags::fields::format_group_tag(group)));
                    continue;
                };

                if should_follow_reference(parent_tag_path, tags_folder, &group_extension) {
                    let full_child_path = tags_folder.join(format!("{name}.{group_extension}"));
                    collect_dependencies_recursive(&full_child_path, tags_folder, groups, dependencies, visited_tags, warnings, scen_type, engine, defs_root, false);
                }
            }
        } else if field.field_type() == TagFieldType::Block {
            // Filter player rep in globals.globals depending on scenario type
            let Some(b) = field.as_block() else {
                warnings.push(format!("Tag '{}' field '{}' has TagFieldType 'Block' but field.as_block() failed!", parent_tag_path.display(), field.display_name()));
                continue;
            };

            // Filter player rep in globals.globals depending on scenario type
            if is_globals && b.definition().name().eq_ignore_ascii_case("player_representation_block") {
                if matches!(engine, HaloEngine::Halo3) {
                    // 0 = SP Chief, 1 = SP Dervish, 2 = MP Chief, 3 = MP Elite, 4 = Co-op Elite, 5 = MP Monitor
                    for (idx, element) in b.iter().enumerate() {
                        let is_sp_element = matches!(idx, 0 | 1 | 4);
                        let is_mp_element = matches!(idx, 2 | 3 | 5);

                        if matches!(scen_type, ScenarioType::Multiplayer) && !is_mp_element {
                            continue;
                        }

                        if !matches!(scen_type, ScenarioType::Multiplayer) && !is_sp_element {
                            continue;
                        }

                        walk_fields(element.fields(), tags_folder, groups, dependencies, visited_tags, warnings, parent_tag_path, scen_type, engine, defs_root);
                    }
                } else if matches!(engine, HaloEngine::HaloReach) {
                    // 0 = Spartan (Both), 1 = Elite (MP only), 2 = Monitor (MP only)
                    for (idx, element) in b.iter().enumerate() {
                        // Skip elite+monitor if SP
                        if matches!(scen_type, ScenarioType::Solo) && idx > 0 {
                            continue; 
                        }

                        // Skip spartan if MP (TODO: check this)
                        if !matches!(scen_type, ScenarioType::Solo) && idx == 0 {
                            continue;
                        }

                        walk_fields(element.fields(), tags_folder, groups, dependencies, visited_tags, warnings, parent_tag_path, scen_type, engine, defs_root);
                    }
                }
            }

            // Ignore SP or MP chief render model depending on scenario type
            else if is_h4_chief_model && b.definition().name().eq_ignore_ascii_case("game_mode_render_model_override") {
                for (idx, element) in b.iter().enumerate() {
                    // 0 = campaign, 1 = multiplayer, 2 = firefight, 3 = main menu
                    // Only campaign uses SP masterchief
                    let Some(game_mode_field) = element.field("game mode") else {
                        warnings.push(format!("H4/2A render model override: failed to find 'game mode' field for element index {idx}!"));
                        continue;
                    };

                    let game_mode_val = match game_mode_field.value() {
                        Some(TagFieldData::ShortEnum { value, .. }) => value,
                        _ => {
                            warnings.push(format!("H4/2A render model override: failed to get value from 'game mode' field for element index {idx}!"));
                            continue;
                        }
                    };

                    let campaign_entry = game_mode_val == 0;

                    if matches!(scen_type, ScenarioType::Multiplayer) && campaign_entry {
                        continue;
                    }

                    walk_fields(element.fields(), tags_folder, groups, dependencies, visited_tags, warnings, parent_tag_path, scen_type, engine, defs_root);
                }
            }
            else {
                for element in b.iter() {
                    walk_fields(element.fields(), tags_folder, groups, dependencies, visited_tags, warnings, parent_tag_path, scen_type, engine, defs_root);
                }
            }

        } else if field.field_type() == TagFieldType::Struct {
            let Some(s) = field.as_struct() else {
                warnings.push(format!("Tag '{}' field '{}' has TagFieldType 'Struct' but field.as_struct() failed!", parent_tag_path.display(), field.display_name()));
                continue;
            };

            walk_fields(s.fields(), tags_folder, groups, dependencies, visited_tags, warnings, parent_tag_path, scen_type, engine, defs_root);
        }
    }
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