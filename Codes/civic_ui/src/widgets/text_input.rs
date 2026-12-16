use crate::{INK, UiAssets, surface};
use bevy::{
    prelude::*,
    text::{EditableText, TextCursorStyle},
    ui_widgets::TextInput,
};

/// Single-line editable field. Add `TabIndex` and a semantic label in the host UI.
/// Read its `EditableText` component to retrieve the current value.
pub fn text_input(assets: &UiAssets, initial: &str) -> impl Bundle {
    (
        TextInput,
        EditableText::new(initial),
        TextLayout::no_wrap(),
        TextFont {
            font: assets.regular.clone().into(),
            font_size: FontSize::Px(14.0),
            ..default()
        },
        TextColor(INK),
        TextCursorStyle::default(),
        Node {
            width: percent(100),
            height: px(40),
            padding: UiRect::axes(px(14), px(10)),
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        surface(assets.field.clone(), 16.0),
    )
}
