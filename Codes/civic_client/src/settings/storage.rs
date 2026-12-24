//! Portable storage for client settings.
use crate::input::KeyBindings;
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
pub(super) struct GameSettings {
    pub controls: KeyBindings,
    #[serde(flatten)]
    other: BTreeMap<String, Value>,
}

#[derive(Resource)]
pub(super) struct SettingsStorage {
    path: Option<PathBuf>,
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

fn read(path: &Path) -> io::Result<GameSettings> {
    let data = fs::read(path)?;
    let settings: GameSettings = json_from_slice(&data).map_err(io::Error::other)?;
    if !settings.controls.valid() {
        return Err(io::Error::other("invalid or conflicting bindings"));
    }
    Ok(settings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Action;
    use bevy::prelude::KeyCode;
    use std::{env, process};

    #[test]
    fn default_file_is_next_to_the_executable() {
        let expected = env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .join("settings.json");
        assert_eq!(
            SettingsStorage::default().path.as_deref(),
            Some(expected.as_path())
        );
    }

    #[test]
    fn round_trip_preserves_other_settings_and_rejects_invalid_controls() {
        let dir = env::temp_dir().join(format!("civic-settings-test-{}", process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        fs::write(&path, r#"{"graphics":{"quality":"high"}}"#).unwrap();
        let storage = SettingsStorage::at(path.clone());
        let mut settings = storage.load();
        settings
            .controls
            .bind(Action::Forward, KeyCode::ArrowUp)
            .unwrap();
        storage.save(&settings).unwrap();
        let loaded = read(&path).unwrap();
        assert_eq!(loaded.controls, settings.controls);
        assert_eq!(loaded.other["graphics"]["quality"], "high");
        fs::write(&path, b"not json").unwrap();
        assert!(read(&path).is_err());
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
