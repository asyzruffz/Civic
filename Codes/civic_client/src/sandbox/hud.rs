use super::SandboxEntity;
use crate::flow::Screen;
use bevy::{
    input_focus::tab_navigation::{TabGroup, TabIndex},
    prelude::*,
    ui_widgets::{Activate, observe},
};
use civic_ui::{self as ui, UiAssets};

pub(super) fn setup(mut commands: Commands, assets: Res<UiAssets>) {
    commands
        .spawn((
            SandboxEntity,
            TabGroup::default(),
            Node {
                position_type: PositionType::Absolute,
                left: px(20),
                top: px(20),
                max_width: percent(90),
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn(ui::panel(&assets)).with_children(|panel| {
                panel.spawn(ui::text(
                    "Walking sandbox",
                    assets.bold.clone(),
                    18.0,
                    ui::INK,
                ));
                panel.spawn(ui::text(
                    "WASD · Walk\nMiddle mouse drag · Rotate camera\nEsc · Return to title",
                    assets.regular.clone(),
                    14.0,
                    ui::INK,
                ));
                panel.spawn((
                    ui::button(&assets, "Return to title", ui::ButtonStyle::Secondary),
                    TabIndex(0),
                    observe(|_: On<Activate>, mut next: ResMut<NextState<Screen>>| {
                        next.set(Screen::Title)
                    }),
                ));
            });
        });
}
