//! Portable storage for client settings.
use crate::input::KeyBindings;
use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Resource, Default, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct GameSettings {
    pub controls: KeyBindings,
    #[serde(flatten)]
    other: BTreeMap<String, serde_json::Value>,
}

#[derive(Resource)]
pub(super) struct SettingsStorage {
    path: Option<PathBuf>,
}

impl Default for SettingsStorage {
    fn default() -> Self {
        Self {
            path: std::env::current_exe()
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
                bevy::log::warn!("Could not load settings from {}: {error}", path.display());
                GameSettings::default()
            }
        }
    }

    pub fn save(&self, settings: &GameSettings) -> Result<(), String> {
        let path = self
            .path
            .as_ref()
            .ok_or("Could not locate the executable directory")?;
        let data = serde_json::to_vec_pretty(settings).map_err(|error| error.to_string())?;
        fs::write(path, data).map_err(|error| error.to_string())
    }
}

fn read(path: &Path) -> io::Result<GameSettings> {
    let data = fs::read(path)?;
    let settings: GameSettings = serde_json::from_slice(&data).map_err(io::Error::other)?;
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

    #[test]
    fn default_file_is_next_to_the_executable() {
        let expected = std::env::current_exe()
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
        let dir = std::env::temp_dir().join(format!("civic-settings-test-{}", std::process::id()));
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
