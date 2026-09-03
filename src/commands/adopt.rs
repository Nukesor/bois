use std::path::PathBuf;

use anyhow::{Result, bail};

use crate::config::bois::Configuration;

pub fn adopt(
    config: &Configuration,
    paths: &Vec<PathBuf>,
    base_dir: Option<&PathBuf>,
    trait_target: Option<&String>,
) -> Result<()> {
    // Figure out which directory to use
    let target_dir = if let Some(trait_name) = trait_target {
        config.bois_dir.join("traits").join(trait_name)
    } else {
        config.bois_dir.join("hosts").join(config.name)
    };

    if !target_dir.exists() {
        bail!("Couldn't find target directory at {target_dir:?}. Aborting.");
    }


    for path in paths {

    }

    let target_path =

    Ok(())
}
