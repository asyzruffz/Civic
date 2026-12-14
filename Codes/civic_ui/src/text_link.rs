use bevy::{
    picking::hover::Hovered,
    prelude::*,
    text::Underline,
    ui::{InteractionDisabled, Pressed},
    ui_widgets::{Activate, Button, observe},
};

use crate::{INK, MUTED, TEAL, UiAssets};

#[derive(Component)]
pub(crate) struct TextLink;

#[derive(Component)]
struct BrowserDestination(String);

/// A text action that emits `Activate`. Add `TabIndex` and an observer to use it.
/// Add `InteractionDisabled` while an action is unavailable.
pub fn text_link(assets: &UiAssets, label: impl Into<String>) -> impl Bundle {
    (
        Button,
        TextLink,
        Hovered::default(),
        Text::new(label),
        TextFont {
            font: assets.medium.clone().into(),
            font_size: FontSize::Px(12.0),
            ..default()
        },
        TextColor(TEAL),
        Underline,
        Node::default(),
    )
}

/// A text link that opens a URL or local path in the default browser on activation.
/// Add `TabIndex` to include it in keyboard navigation. Opening failures are logged.
pub fn browser_link(
    assets: &UiAssets,
    label: impl Into<String>,
    destination: impl Into<String>,
) -> impl Bundle {
    (
        text_link(assets, label),
        BrowserDestination(destination.into()),
        observe(open_browser_link),
    )
}

fn open_browser_link(event: On<Activate>, links: Query<&BrowserDestination>) {
    if let Ok(destination) = links.get(event.entity)
        && let Err(error) = webbrowser::open(&destination.0)
    {
        warn!("Could not open browser link: {error}");
    }
}

pub(crate) fn update_text_links(
    mut links: Query<
        (
            &Hovered,
            Has<Pressed>,
            Has<InteractionDisabled>,
            &mut TextColor,
        ),
        With<TextLink>,
    >,
) {
    for (hovered, pressed, disabled, mut color) in &mut links {
        color.0 = if disabled {
            MUTED
        } else if pressed || hovered.get() {
            INK
        } else {
            TEAL
        };
    }
}
