use bevy::{
    prelude::*,
    ui::{ShadowStyle, VisualBox, widget::NodeImageMode},
};

pub const INK: Color = Color::srgb(0.125, 0.208, 0.184);
pub const MUTED: Color = Color::srgb(0.43, 0.42, 0.38);
pub const TEAL: Color = Color::srgb(0.055, 0.384, 0.373);
pub const PAPER: Color = Color::srgb(0.957, 0.937, 0.906);
pub const WHITE: Color = Color::srgb(1.0, 0.988, 0.969);

/// Shared font and nine-slice handles. Paths are relative to Bevy's asset root.
#[derive(Resource, Clone)]
pub struct UiAssets {
    pub regular: Handle<Font>,
    pub medium: Handle<Font>,
    pub semibold: Handle<Font>,
    pub bold: Handle<Font>,
    pub raised: Handle<Image>,
    pub base: Handle<Image>,
    pub inset: Handle<Image>,
    pub pressed: Handle<Image>,
    pub field: Handle<Image>,
    pub primary: Handle<Image>,
    pub primary_hover: Handle<Image>,
    pub primary_pressed: Handle<Image>,
    pub outline: Handle<Image>,
    pub secondary_hover: Handle<Image>,
    pub check: Handle<Image>,
    pub search: Handle<Image>,
    pub calendar: Handle<Image>,
    pub info: Handle<Image>,
}

impl UiAssets {
    pub fn load(server: &AssetServer) -> Self {
        Self {
            regular: server.load("Fonts/Inter/Inter-Regular.ttf"),
            medium: server.load("Fonts/Inter/Inter-Medium.ttf"),
            semibold: server.load("Fonts/Inter/Inter-SemiBold.ttf"),
            bold: server.load("Fonts/Inter/Inter-Bold.ttf"),
            base: server.load("UI/surfaces/base.png"),
            raised: server.load("UI/surfaces/raised.png"),
            inset: server.load("UI/surfaces/inset.png"),
            pressed: server.load("UI/surfaces/pressed.png"),
            field: server.load("UI/surfaces/inset.png"),
            primary: server.load("UI/surfaces/primary.png"),
            primary_hover: server.load("UI/surfaces/primary-hover.png"),
            primary_pressed: server.load("UI/surfaces/primary-pressed.png"),
            outline: server.load("UI/surfaces/secondary.png"),
            secondary_hover: server.load("UI/surfaces/secondary-hover.png"),
            check: server.load("UI/icons-light/check.png"),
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

/// Soft opposing shadows that lift a surface from the warm background.
pub fn raised_shadow(distance: f32, blur: f32) -> BoxShadow {
    BoxShadow(vec![
        ShadowStyle {
            color: Color::srgba(0.45, 0.36, 0.25, 0.32),
            x_offset: px(distance),
            y_offset: px(distance),
            spread_radius: px(0),
            blur_radius: px(blur),
        },
        ShadowStyle {
            color: Color::srgba(1.0, 1.0, 0.98, 0.82),
            x_offset: px(-distance),
            y_offset: px(-distance),
            spread_radius: px(0),
            blur_radius: px(blur),
        },
    ])
}

/// A dark contact shadow for light knobs on colored or inset tracks.
pub fn knob_shadow() -> BoxShadow {
    BoxShadow::new(
        Color::srgba(0.27, 0.22, 0.17, 0.48),
        px(1),
        px(2),
        px(0),
        px(5),
    )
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
        raised_shadow(6.0, 12.0),
    )
}
