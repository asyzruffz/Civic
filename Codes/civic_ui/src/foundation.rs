use bevy::{
    prelude::*,
    ui::{ShadowStyle, VisualBox, widget::NodeImageMode},
};

use crate::DialogueAssets;

pub const INK: Color = Color::srgb(0.125, 0.208, 0.184);
pub const MUTED: Color = Color::srgb(0.43, 0.42, 0.38);
pub const TEAL: Color = Color::srgb(0.055, 0.384, 0.373);
pub const PAPER: Color = Color::srgb(0.957, 0.937, 0.906);
pub const WHITE: Color = Color::srgb(1.0, 0.988, 0.969);

/// Shared font and nine-slice handles. Paths are relative to Bevy's asset root.
#[derive(Resource, Clone, Default)]
pub struct UiAssets {
    pub dialogue: DialogueAssets,
    pub regular: Handle<Font>,
    pub medium: Handle<Font>,
    pub semibold: Handle<Font>,
    pub bold: Handle<Font>,
    pub raised: Handle<Image>,
    pub base: Handle<Image>,
    pub inset: Handle<Image>,
    pub inset_pill: Handle<Image>,
    pub pressed: Handle<Image>,
    pub field: Handle<Image>,
    pub primary: Handle<Image>,
    pub primary_pill: Handle<Image>,
    pub primary_hover: Handle<Image>,
    pub primary_pressed: Handle<Image>,
    pub outline: Handle<Image>,
    pub secondary_hover: Handle<Image>,
    pub check: Handle<Image>,
    pub chevron_right_light: Handle<Image>,
    pub search: Handle<Image>,
    pub calendar: Handle<Image>,
    pub info: Handle<Image>,
}

impl UiAssets {
    pub fn load(server: &AssetServer) -> Self {
        Self {
            dialogue: DialogueAssets::load(server),
            regular: server.load("Fonts/Inter/Inter-Regular.ttf"),
            medium: server.load("Fonts/Inter/Inter-Medium.ttf"),
            semibold: server.load("Fonts/Inter/Inter-SemiBold.ttf"),
            bold: server.load("Fonts/Inter/Inter-Bold.ttf"),
            base: server.load("UI/surfaces/base.png"),
            raised: server.load("UI/surfaces/raised.png"),
            inset: server.load("UI/surfaces/inset.png"),
            inset_pill: server.load("UI/surfaces/inset-pill.png"),
            pressed: server.load("UI/surfaces/pressed.png"),
            field: server.load("UI/surfaces/inset.png"),
            primary: server.load("UI/surfaces/primary.png"),
            primary_pill: server.load("UI/surfaces/primary-pill.png"),
            primary_hover: server.load("UI/surfaces/primary-hover.png"),
            primary_pressed: server.load("UI/surfaces/primary-pressed.png"),
            outline: server.load("UI/surfaces/secondary.png"),
            secondary_hover: server.load("UI/surfaces/secondary-hover.png"),
            check: server.load("UI/icons-light/check.png"),
            chevron_right_light: server.load("UI/icons-light/chevron-right.png"),
            search: server.load("UI/icons/search.png"),
            calendar: server.load("UI/icons/calendar.png"),
            info: server.load("UI/icons/info.png"),
        }
    }
}

/// A sliced surface. Use a node at least twice `border` in each dimension.
pub fn surface(image: Handle<Image>, border: f32) -> ImageNode {
    ImageNode {
        image,
        visual_box: VisualBox::BorderBox,
        image_mode: NodeImageMode::Sliced(TextureSlicer {
            border: BorderRect::all(border),
            center_scale_mode: SliceScaleMode::Stretch,
            sides_scale_mode: SliceScaleMode::Stretch,
            max_corner_scale: 1.0,
        }),
        ..default()
    }
}

/// A pill surface with a nonzero center slice, including at fractional UI scales.
pub fn pill_surface(image: Handle<Image>) -> ImageNode {
    surface(image, 31.0)
}

/// Dark contact and diffuse shadows that lift a surface from the warm background.
pub fn raised_shadow(distance: f32, blur: f32) -> BoxShadow {
    BoxShadow(vec![
        ShadowStyle {
            color: Color::srgba(0.27, 0.22, 0.17, 0.22),
            x_offset: px(distance),
            y_offset: px(distance),
            spread_radius: px(0),
            blur_radius: px(blur),
        },
        ShadowStyle {
            color: Color::srgba(0.27, 0.22, 0.17, 0.28),
            x_offset: px(distance * 0.3),
            y_offset: px(distance * 0.45),
            spread_radius: px(0),
            blur_radius: px((blur * 0.4).max(2.0)),
        },
    ])
}

/// Standard levels of elevation for neutral surfaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Elevation {
    Flat,
    Hover,
    Raised,
    Modal,
    Popover,
}

pub fn elevation_shadow(level: Elevation) -> BoxShadow {
    match level {
        Elevation::Flat => BoxShadow::default(),
        Elevation::Hover => raised_shadow(2.0, 5.0),
        Elevation::Raised => raised_shadow(4.0, 8.0),
        Elevation::Modal => raised_shadow(6.0, 12.0),
        Elevation::Popover => raised_shadow(9.0, 18.0),
    }
}

pub fn text(value: impl Into<String>, font: Handle<Font>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(value),
        TextFont {
            font: font.into(),
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

pub fn icon(image: Handle<Image>, size: f32) -> impl Bundle {
    (
        ImageNode::new(image),
        Node {
            width: px(size),
            height: px(size),
            flex_shrink: 0.0,
            ..default()
        },
    )
}

/// Standard vertical panel. Attach children to this bundle with `with_children`.
pub fn panel(assets: &UiAssets) -> impl Bundle {
    (
        surface(assets.raised.clone(), 20.0),
        Node {
            width: percent(100),
            padding: UiRect::all(px(18)),
            flex_direction: FlexDirection::Column,
            row_gap: px(12),
            border_radius: BorderRadius::all(px(16)),
            ..default()
        },
        elevation_shadow(Elevation::Flat),
    )
}
