use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

use chrono::{DateTime, Datelike, Utc};

use crate::HaloEngine;

fn stock_ek_year(engine: &HaloEngine) -> i32 {
    match engine {
        HaloEngine::Halo1 => 2001,
        HaloEngine::Halo2 => 2004,
        HaloEngine::Halo3 => 2007,
        HaloEngine::Halo3ODST => 2009,
        HaloEngine::HaloReach => 2010,
        HaloEngine::Halo4 => 2012,
        HaloEngine::Halo2AMP => 2014,
        _ => 0,
    }
}

pub fn get_modified_dependencies(all_dependencies: &HashSet<PathBuf>, engine: &HaloEngine) -> HashSet<PathBuf> {
    let mut modified_dependencies: HashSet<PathBuf> = HashSet::new();
    let stock_year = stock_ek_year(engine);

    for dep in all_dependencies {
        let Ok(meta) = fs::metadata(dep) else {
            continue;
        };

        let Ok(modified) = meta.modified() else {
            continue;
        };

        let dt: DateTime<Utc> = modified.into();
        if dt.year() != stock_year {
            modified_dependencies.insert(dep.clone());
        } 
    }


    modified_dependencies
}