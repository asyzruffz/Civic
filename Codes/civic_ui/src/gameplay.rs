//! Text-free artwork for composable game interfaces. Load only what a screen needs.
use crate::{UiAssets, icon};
use bevy::{
    prelude::*,
    ui::{VisualBox, widget::NodeImageMode},
};

/// Insets are in logical pixels. Artwork is rasterized at twice the design size.
pub(crate) fn sliced(image: Handle<Image>, border: BorderRect) -> ImageNode {
    ImageNode {
        image,
        visual_box: VisualBox::BorderBox,
        image_mode: NodeImageMode::Sliced(TextureSlicer {
            border: border * 2.,
            max_corner_scale: 0.5,
            ..default()
        }),
        ..default()
    }
}

#[derive(Clone, Copy, Debug)]
pub enum GameplaySurface {
    Panel,
    Hud,
    Counter,
    Message,
    Slot,
    Equipped,
    Marker,
    Career,
    Journal,
    Member,
    Ready,
    Reward,
}

impl GameplaySurface {
    /// Attach to a Node. Give fixed-size art its native aspect ratio.
    pub fn image(self, assets: &UiAssets) -> ImageNode {
        let (name, border) = match self {
            Self::Panel => ("panel", Some(BorderRect::axes(76., 60.))),
            Self::Hud => ("hud", Some(BorderRect::axes(52., 32.))),
            Self::Counter => ("counter", Some(BorderRect::axes(34., 25.))),
            Self::Message => ("message", Some(BorderRect::axes(44., 40.))),
            Self::Slot => ("slot", None),
            Self::Equipped => ("equipped", None),
            Self::Marker => ("marker", None),
            Self::Career => ("career", None),
            Self::Journal => ("journal", Some(BorderRect::axes(62., 37.))),
            Self::Member => ("member", None),
            Self::Ready => ("ready", None),
            Self::Reward => ("reward", None),
        };
        let image = assets.artwork(name);
        match border {
            Some(border) => sliced(image, border),
            None => ImageNode::new(image),
        }
    }
}

#[derive(Clone, Debug)]
pub enum GameplayIcon {
    Named(String),
    Inventory,
    Microphone,
    Tools,
    Supplies,
    Effect,
    Offer,
    Objective,
    Deadline,
    Reward,
    Clock,
    Map,
    Journal,
    Party,
    Company,
    Chat,
    Trade,
}

impl GameplayIcon {
    pub fn image(self, assets: &UiAssets, size: f32) -> impl Bundle {
        let name = match &self {
            Self::Named(name) => name.as_str(),
            Self::Inventory => "inventory",
            Self::Microphone => "microphone",
            Self::Tools => "tools",
            Self::Supplies => "supplies",
            Self::Effect => "effect",
            Self::Offer => "offer",
            Self::Objective => "objective",
            Self::Deadline => "deadline",
            Self::Reward => "reward",
            Self::Clock => "clock",
            Self::Map => "map",
            Self::Journal => "journal",
            Self::Party => "party",
            Self::Company => "company",
            Self::Chat => "chat",
            Self::Trade => "trade",
        };
        let image = assets
            .art
            .get(&format!("icons.{name}"))
            .cloned()
            .unwrap_or_else(|| assets.artwork("icons.offer"));
        icon(image, size)
    }
}
