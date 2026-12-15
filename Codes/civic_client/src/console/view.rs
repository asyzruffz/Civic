use super::{Console, ConsoleInput, ConsoleOutput, ConsoleRoot};
use bevy::{
    input_focus::{
        FocusCause, InputFocus,
        tab_navigation::{TabGroup, TabIndex},
    },
    prelude::*,
};
use civic_ui::{self as ui, UiAssets};

pub(super) fn setup(mut commands: Commands, assets: Res<UiAssets>) {
    commands
        .spawn((
            ConsoleRoot,
            Visibility::Hidden,
            GlobalZIndex(200),
            TabGroup::modal(),
            Node {
                position_type: PositionType::Absolute,
                left: px(20),
                top: px(20),
                width: px(700),
                max_width: percent(95),
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn(ui::panel(&assets)).with_children(|panel| {
                panel.spawn(ui::text("Console", assets.bold.clone(), 16.0, ui::INK));
                panel.spawn((
                    ui::text(
                        "Type help for commands.",
                        assets.regular.clone(),
                        14.0,
                        ui::INK,
                    ),
                    ConsoleOutput,
                ));
                panel.spawn((ui::text_input(&assets, ""), ConsoleInput, TabIndex(0)));
            });
        });
}

pub(super) fn sync(
    console: Res<Console>,
    mut roots: Query<&mut Visibility, With<ConsoleRoot>>,
    mut output: Query<&mut Text, With<ConsoleOutput>>,
    fields: Query<Entity, With<ConsoleInput>>,
    mut focus: ResMut<InputFocus>,
    mut was_open: Local<bool>,
) {
    for mut visible in &mut roots {
        *visible = if console.open {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if console.open
        && !*was_open
        && let Ok(field) = fields.single()
    {
        focus.set(field, FocusCause::Navigated);
    }
    *was_open = console.open;
    if console.is_changed() {
        for mut text in &mut output {
            text.0.clone_from(&console.output);
        }
    }
}
