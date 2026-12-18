//! Text-free artwork for composable game interfaces. Load only what a screen needs.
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
    pub fn image(self, server: &AssetServer) -> ImageNode {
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
        let image = server.load(format!("UI/gameplay/{name}.png"));
        match border {
            Some(border) => sliced(image, border),
            None => ImageNode::new(image),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum GameplayIcon {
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
    Market,
    Journal,
    Student,
    Musician,
    Actor,
    Party,
    Company,
    Chat,
    Trade,
}

impl GameplayIcon {
    pub fn image(self, server: &AssetServer, size: f32) -> impl Bundle {
        let name = match self {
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
            Self::Market => "market",
            Self::Journal => "journal",
            Self::Student => "student",
            Self::Musician => "musician",
            Self::Actor => "actor",
            Self::Party => "party",
            Self::Company => "company",
            Self::Chat => "chat",
            Self::Trade => "trade",
        };
        crate::icon(server.load(format!("UI/gameplay/icons/{name}.png")), size)
    }
}
