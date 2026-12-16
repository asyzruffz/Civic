use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Forward,
    Backward,
    Left,
    Right,
    Run,
}

impl Action {
    pub const ALL: [Self; 5] = [
        Self::Forward,
        Self::Backward,
        Self::Left,
        Self::Right,
        Self::Run,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Forward => "Move forward",
            Self::Backward => "Move backward",
            Self::Left => "Move left",
            Self::Right => "Move right",
            Self::Run => "Run",
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Forward => 0,
            Self::Backward => 1,
            Self::Left => 2,
            Self::Right => 3,
            Self::Run => 4,
        }
    }
}

#[derive(Resource, Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct KeyBindings {
    keys: [Vec<KeyCode>; 5],
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self {
            keys: [
                vec![KeyCode::KeyW],
                vec![KeyCode::KeyS],
                vec![KeyCode::KeyA],
                vec![KeyCode::KeyD],
                vec![KeyCode::ShiftLeft, KeyCode::ShiftRight],
            ],
        }
    }
}

impl KeyBindings {
    pub fn pressed(&self, action: Action, keys: &ButtonInput<KeyCode>) -> bool {
        self.keys[action.index()]
            .iter()
            .any(|key| keys.pressed(*key))
    }

    pub fn label(&self, action: Action) -> String {
        self.keys[action.index()]
            .iter()
            .map(|key| key_name(*key))
            .collect::<Vec<_>>()
            .join(" / ")
    }

    pub fn bind(&mut self, action: Action, key: KeyCode) -> Result<(), String> {
        if reserved(key) {
            return Err("That key is reserved for menus or the console.".into());
        }
        if let Some(other) = Action::ALL
            .into_iter()
            .find(|other| *other != action && self.keys[other.index()].contains(&key))
        {
            return Err(format!(
                "{} is already used for {}.",
                key_name(key),
                other.label()
            ));
        }
        self.keys[action.index()] = vec![key];
        Ok(())
    }

    pub fn valid(&self) -> bool {
        let mut seen = HashSet::new();
        self.keys.iter().all(|keys| {
            !keys.is_empty() && keys.iter().all(|key| !reserved(*key) && seen.insert(*key))
        })
    }

    pub fn reset(&mut self, action: Action) -> Result<(), String> {
        let defaults = Self::default();
        for key in &defaults.keys[action.index()] {
            if let Some(other) = Action::ALL
                .into_iter()
                .find(|other| *other != action && self.keys[other.index()].contains(key))
            {
                return Err(format!(
                    "{} is already used for {}.",
                    key_name(*key),
                    other.label()
                ));
            }
        }
        self.keys[action.index()] = defaults.keys[action.index()].clone();
        Ok(())
    }
}

fn reserved(key: KeyCode) -> bool {
    matches!(
        key,
        KeyCode::Escape
            | KeyCode::Tab
            | KeyCode::Enter
            | KeyCode::NumpadEnter
            | KeyCode::Space
            | KeyCode::Backquote
            | KeyCode::Unidentified(_)
    )
}

pub(crate) fn key_name(key: KeyCode) -> String {
    let name = format!("{key:?}");
    if let Some(letter) = name.strip_prefix("Key") {
        return letter.to_owned();
    }
    if let Some(digit) = name.strip_prefix("Digit") {
        return digit.to_owned();
    }
    match key {
        KeyCode::ShiftLeft => "Left Shift".into(),
        KeyCode::ShiftRight => "Right Shift".into(),
        KeyCode::ControlLeft => "Left Ctrl".into(),
        KeyCode::ControlRight => "Right Ctrl".into(),
        KeyCode::AltLeft => "Left Alt".into(),
        KeyCode::AltRight => "Right Alt".into(),
        KeyCode::ArrowUp => "Up Arrow".into(),
        KeyCode::ArrowDown => "Down Arrow".into(),
        KeyCode::ArrowLeft => "Left Arrow".into(),
        KeyCode::ArrowRight => "Right Arrow".into(),
        _ => name,
    }
}
