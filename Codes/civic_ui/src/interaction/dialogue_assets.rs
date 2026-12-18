use bevy::prelude::*;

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
    pub fn load(server: &AssetServer) -> Self {
        let button = |name: &str| DialogueButtonImages {
            idle: server.load(format!("UI/gameplay/dialogue/{name}-idle.png")),
            hover: server.load(format!("UI/gameplay/dialogue/{name}-hover.png")),
            pressed: server.load(format!("UI/gameplay/dialogue/{name}-pressed.png")),
        };
        Self {
            frame: server.load("UI/gameplay/dialogue/frame.png"),
            speaker: server.load("UI/gameplay/dialogue/speaker.png"),
            advance: button("continue"),
            skip: button("skip"),
        }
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
