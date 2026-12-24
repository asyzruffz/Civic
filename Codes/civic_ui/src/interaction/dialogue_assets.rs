use bevy::prelude::*;
use std::collections::BTreeMap;

#[derive(Clone, Default)]
pub struct DialogueAssets {
    pub frame: Handle<Image>,
    pub speaker: Handle<Image>,
    pub advance: DialogueButtonImages,
    pub skip: DialogueButtonImages,
}

#[derive(Clone, Default)]
pub struct DialogueButtonImages {
    pub idle: Handle<Image>,
    pub hover: Handle<Image>,
    pub pressed: Handle<Image>,
}

impl DialogueAssets {
    pub(crate) fn from_art(art: &BTreeMap<String, Handle<Image>>) -> Result<Self, String> {
        let image = |key: &str| {
            art.get(&format!("dialogue.{key}"))
                .cloned()
                .ok_or_else(|| format!("Missing dialogue image '{key}'"))
        };
        let button = |name: &str| -> Result<_, String> {
            Ok(DialogueButtonImages {
                idle: image(&format!("{name}-idle"))?,
                hover: image(&format!("{name}-hover"))?,
                pressed: image(&format!("{name}-pressed"))?,
            })
        };
        Ok(Self {
            frame: image("frame")?,
            speaker: image("speaker")?,
            advance: button("continue")?,
            skip: button("skip")?,
        })
    }

    pub fn images(&self) -> [&Handle<Image>; 8] {
        [
            &self.frame,
            &self.speaker,
            &self.advance.idle,
            &self.advance.hover,
            &self.advance.pressed,
            &self.skip.idle,
            &self.skip.hover,
            &self.skip.pressed,
        ]
    }
}
