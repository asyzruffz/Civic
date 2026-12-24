//! Application configuration is separate from the selected content pack.
use super::{AssetRoot, manifest::read_ron};
use serde::Deserialize;
use std::{
    env,
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    asset_root: PathBuf,
}

impl AssetRoot {
    pub fn configured() -> Result<Self, String> {
        let executable = env::current_exe().map_err(|e| e.to_string())?;
        let local = executable.with_file_name("civic.ron");
        if local.try_exists().map_err(|e| e.to_string())? {
            return Self::from_config(&local);
        }
        if cfg!(debug_assertions) {
            return Self::from_config(
                &Path::new(env!("CARGO_MANIFEST_DIR"))
                    .parent()
                    .unwrap()
                    .join("civic.ron"),
            );
        }
        Ok(Self::new(executable.with_file_name("Assets")))
    }

    pub fn from_config(path: &Path) -> Result<Self, String> {
        let config: Config = read_ron(path)?;
        if config.asset_root.as_os_str().is_empty() {
            return Err(format!("{}: empty asset_root", path.display()));
        }
        Ok(Self::new(path.with_file_name(config.asset_root)))
    }
}

impl Default for AssetRoot {
    fn default() -> Self {
        Self::configured().expect("Invalid Civic configuration")
    }
}
