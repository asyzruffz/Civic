use bevy::{ecs::system::SystemParam, prelude::*};
use serde::{Deserialize, Deserializer, Serialize, de::Error as DeserializeError};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Forward,
    Backward,
    Left,
    Right,
    Run,
    Interact,
    Career,
    Skills,
    Journal,
    Continue,
    Back,
    Console,
    Submit,
    Bag,
    Map,
}

impl Action {
    pub const ALL: [Self; 15] = [
        Self::Forward,
        Self::Backward,
        Self::Left,
        Self::Right,
        Self::Run,
        Self::Interact,
        Self::Career,
        Self::Skills,
        Self::Journal,
        Self::Continue,
        Self::Back,
        Self::Console,
        Self::Submit,
        Self::Bag,
        Self::Map,
    ];

    pub const REBINDABLE: [Self; 12] = [
        Self::Forward,
        Self::Backward,
        Self::Left,
        Self::Right,
        Self::Run,
        Self::Interact,
        Self::Career,
        Self::Skills,
        Self::Journal,
        Self::Continue,
        Self::Bag,
        Self::Map,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Forward => "Move forward",
            Self::Backward => "Move backward",
            Self::Left => "Move left",
            Self::Right => "Move right",
            Self::Run => "Run",
            Self::Interact => "Interact",
            Self::Career => "Career",
            Self::Skills => "Skills",
            Self::Journal => "Quest journal",
            Self::Bag => "Inventory",
            Self::Map => "Map",
            Self::Continue => "Continue dialogue",
            Self::Back => "Pause / Back",
            Self::Console => "Toggle console",
            Self::Submit => "Submit command",
        }
    }
}

#[derive(Resource, Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct KeyBindings {
    #[serde(deserialize_with = "load_keys")]
    keys: [Vec<KeyCode>; Action::ALL.len()],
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
                vec![KeyCode::KeyE],
                vec![KeyCode::KeyC],
                vec![KeyCode::KeyK],
                vec![KeyCode::KeyJ],
                vec![KeyCode::Space],
                vec![KeyCode::Escape],
                vec![KeyCode::Backquote],
                vec![KeyCode::Enter, KeyCode::NumpadEnter],
                vec![KeyCode::KeyB],
                vec![KeyCode::KeyM],
            ],
        }
    }
}

// The original settings stored six actions in order. Keep the player's choices
// even if a movement or interaction key now overlaps a new shortcut.
fn load_keys<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<[Vec<KeyCode>; Action::ALL.len()], D::Error> {
    let mut rows = Vec::<Vec<KeyCode>>::deserialize(deserializer)?;
    if matches!(rows.len(), 6 | 13 | 14) {
        let mut used: HashSet<_> = rows.iter().flatten().copied().collect();
        for mut defaults in KeyBindings::default().keys.into_iter().skip(rows.len()) {
            if defaults.iter().any(|key| used.contains(key)) {
                let spare = [
                    KeyCode::F1,
                    KeyCode::F2,
                    KeyCode::F3,
                    KeyCode::F4,
                    KeyCode::F5,
                    KeyCode::F6,
                    KeyCode::F7,
                    KeyCode::F8,
                ]
                .into_iter()
                .find(|key| !used.contains(key))
                .ok_or_else(|| DeserializeError::custom("no free shortcut"))?;
                defaults = vec![spare];
            }
            used.extend(&defaults);
            rows.push(defaults);
        }
    }
    rows.try_into()
        .map_err(|_| DeserializeError::custom("invalid control count"))
}

impl KeyBindings {
    fn keys(&self, action: Action) -> &Vec<KeyCode> {
        &self.keys[action as usize]
    }

    fn keys_mut(&mut self, action: Action) -> &mut Vec<KeyCode> {
        &mut self.keys[action as usize]
    }

    pub fn just_pressed(&self, action: Action, keys: &ButtonInput<KeyCode>) -> bool {
        self.keys(action).iter().any(|key| keys.just_pressed(*key))
    }

    pub fn pressed(&self, action: Action, keys: &ButtonInput<KeyCode>) -> bool {
        self.keys(action).iter().any(|key| keys.pressed(*key))
    }

    pub fn label(&self, action: Action) -> String {
        self.keys(action)
            .iter()
            .map(|key| key_name(*key))
            .collect::<Vec<_>>()
            .join(" / ")
    }

    pub fn bind(&mut self, action: Action, key: KeyCode) -> Result<(), String> {
        if reserved(key) {
            return Err("That key is reserved.".into());
        }
        if let Some(other) = Action::ALL
            .into_iter()
            .find(|other| *other != action && self.keys(*other).contains(&key))
        {
            return Err(format!(
                "{} is already used for {}.",
                key_name(key),
                other.label()
            ));
        }
        *self.keys_mut(action) = vec![key];
        Ok(())
    }

    pub fn swap_candidate(&self, action: Action, key: KeyCode) -> Option<Self> {
        if reserved(key) || !Action::REBINDABLE.contains(&action) {
            return None;
        }
        let other = Action::REBINDABLE
            .into_iter()
            .find(|a| *a != action && self.keys(*a).contains(&key))?;
        let mut candidate = self.clone();
        let old = self.keys(action)[0];
        candidate.keys_mut(other).retain(|k| *k != key);
        candidate.keys_mut(other).push(old);
        *candidate.keys_mut(action) = vec![key];
        candidate.valid().then_some(candidate)
    }

    pub fn valid(&self) -> bool {
        let mut seen = HashSet::new();
        let defaults = Self::default();
        self.keys(Action::Submit).iter().copied().all(command_key)
            && Action::ALL.into_iter().all(|action| {
                let keys = self.keys(action);
                !keys.is_empty()
                    && keys.iter().all(|key| {
                        (!reserved(*key) || defaults.keys(action).contains(key))
                            && seen.insert(*key)
                    })
            })
    }

    pub fn reset(&mut self, action: Action) -> Result<(), String> {
        let defaults = Self::default();
        for key in defaults.keys(action) {
            if let Some(other) = Action::ALL
                .into_iter()
                .find(|other| *other != action && self.keys(*other).contains(key))
            {
                return Err(format!(
                    "{} is already used for {}.",
                    key_name(*key),
                    other.label()
                ));
            }
        }
        *self.keys_mut(action) = defaults.keys(action).clone();
        Ok(())
    }
}

// Submit runs in an editable field. Its shortcut must not insert text or move the caret.
fn command_key(key: KeyCode) -> bool {
    matches!(
        key,
        KeyCode::Enter
            | KeyCode::NumpadEnter
            | KeyCode::F1
            | KeyCode::F2
            | KeyCode::F3
            | KeyCode::F4
            | KeyCode::F5
            | KeyCode::F6
            | KeyCode::F7
            | KeyCode::F8
            | KeyCode::F9
            | KeyCode::F10
            | KeyCode::F11
            | KeyCode::F12
    )
}

fn reserved(key: KeyCode) -> bool {
    matches!(
        key,
        KeyCode::Escape
            | KeyCode::Tab
            | KeyCode::Enter
            | KeyCode::NumpadEnter
            | KeyCode::Backquote
            | KeyCode::Unidentified(_)
    )
}

fn key_name(key: KeyCode) -> String {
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

/// Resolve a player's configured shortcuts against this frame's keyboard state.
#[derive(SystemParam)]
pub(crate) struct BoundKeys<'w> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    bindings: Res<'w, KeyBindings>,
}

impl BoundKeys<'_> {
    pub fn pressed(&self, action: Action) -> bool {
        self.bindings.pressed(action, &self.keys)
    }

    pub fn just_pressed(&self, action: Action) -> bool {
        self.bindings.just_pressed(action, &self.keys)
    }

    pub fn activates_button(&self) -> bool {
        self.keys.any_just_pressed([KeyCode::Space, KeyCode::Enter])
    }
}
