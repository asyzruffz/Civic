//! Portable storage for client settings.
use crate::{input::KeyBindings, settings::preferences::Preferences};
use bevy::{log::warn, prelude::Resource};
use serde::{Deserialize, Serialize};
use serde_json::{Value, from_slice as json_from_slice, to_vec_pretty as json_to_vec_pretty};
use std::{
    collections::BTreeMap,
    env, fs, io,
    path::{Path, PathBuf},
};

#[derive(Resource, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct GameSettings {
    pub preferences: Preferences,
    pub controls: KeyBindings,
    #[serde(flatten)]
    pub(super) other: BTreeMap<String, Value>,
}

#[derive(Resource)]
pub(super) struct SettingsStorage {
    pub(super) path: Option<PathBuf>,
}

impl Default for SettingsStorage {
    fn default() -> Self {
        Self {
            path: env::current_exe()
                .ok()
                .and_then(|exe| exe.parent().map(|dir| dir.join("settings.json"))),
        }
    }
}

impl SettingsStorage {
    #[cfg(test)]
    pub fn at(path: PathBuf) -> Self {
        Self { path: Some(path) }
    }

    pub fn load(&self) -> GameSettings {
        let Some(path) = &self.path else {
            return GameSettings::default();
        };
        match read(path) {
            Ok(settings) => settings,
            Err(error) if error.kind() == io::ErrorKind::NotFound => GameSettings::default(),
            Err(error) => {
                warn!("Could not load settings from {}: {error}", path.display());
                GameSettings::default()
            }
        }
    }

    pub fn save(&self, settings: &GameSettings) -> Result<(), String> {
        let path = self
            .path
            .as_ref()
            .ok_or("Could not locate the executable directory")?;
        let data = json_to_vec_pretty(settings).map_err(|error| error.to_string())?;
        fs::write(path, data).map_err(|error| error.to_string())
    }
}

pub(super) fn read(path: &Path) -> io::Result<GameSettings> {
    let data = fs::read(path)?;
    let settings: GameSettings = json_from_slice(&data).map_err(io::Error::other)?;
    if !settings.controls.valid() {
        return Err(io::Error::other("invalid or conflicting bindings"));
    }
    Ok(settings)
}
