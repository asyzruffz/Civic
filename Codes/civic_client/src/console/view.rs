use super::{Console, ConsoleInput, ConsoleOutput, ConsoleRoot};
use bevy::{
    input_focus::{
        FocusCause, InputFocus,
        tab_navigation::{TabGroup, TabIndex},
    },
    prelude::*,
    ui::ScrollPosition,
    ui_widgets::ScrollArea,
    window::PrimaryWindow,
};
use civic_ui::{self as ui, UiAssets};

const MIN_OUTPUT_HEIGHT: f32 = 40.0;
const OUTPUT_VERTICAL_PADDING: f32 = 20.0;
// Top and bottom margins, panel padding, the row gap, and the input field.
const CONSOLE_VERTICAL_SPACE: f32 = 20.0 * 2.0 + 18.0 * 2.0 + 12.0 + 40.0;

#[derive(Component)]
pub(super) struct ConsoleOutputArea;

#[derive(Component)]
pub(super) struct ConsoleScrollArea;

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
                panel
                    .spawn((ui::field_display_surface(&assets), ConsoleOutputArea))
                    .with_children(|field| {
                        let area = ui::scroll_area(field, &assets, 0.0, |viewport| {
                            viewport.spawn((
                                ui::text(
                                    "Type help for commands.",
                                    assets.regular.clone(),
                                    14.0,
                                    ui::MUTED,
                                ),
                                ConsoleOutput,
                                Node {
                                    width: percent(100),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                            ));
                        });
                        field.commands().entity(area).insert((
                            ConsoleScrollArea,
                            Node {
                                width: percent(100),
                                height: percent(100),
                                column_gap: px(10),
                                ..default()
                            },
                        ));
                    });
                panel.spawn((ui::text_input(&assets, ""), ConsoleInput, TabIndex(0)));
            });
        });
}

pub(super) fn sync_visibility(
    console: Res<Console>,
    mut roots: Query<&mut Visibility, With<ConsoleRoot>>,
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
}

pub(super) fn sync_output(
    console: Res<Console>,
    mut output: Query<&mut Text, With<ConsoleOutput>>,
    areas: Query<&Children, With<ConsoleScrollArea>>,
    mut scroll: Query<&mut ScrollPosition, With<ScrollArea>>,
) {
    if console.is_changed() {
        let mut changed = false;
        for mut text in &mut output {
            if text.0 != console.output {
                text.0.clone_from(&console.output);
                changed = true;
            }
        }
        if changed {
            for children in &areas {
                for child in children.iter() {
                    if let Ok(mut position) = scroll.get_mut(child) {
                        position.y = 0.0;
                    }
                }
            }
        }
    }
}

pub(super) fn fit_output(
    windows: Query<&Window, With<PrimaryWindow>>,
    output: Query<&ComputedNode, With<ConsoleOutput>>,
    mut areas: Query<&mut Node, With<ConsoleOutputArea>>,
) {
    let (Ok(window), Ok(output)) = (windows.single(), output.single()) else {
        return;
    };
    let scale = output.inverse_scale_factor;
    let screen_height = window.physical_height() as f32 * scale;
    let maximum = (screen_height - CONSOLE_VERTICAL_SPACE).max(MIN_OUTPUT_HEIGHT);
    let height =
        (output.size().y * scale + OUTPUT_VERTICAL_PADDING).clamp(MIN_OUTPUT_HEIGHT, maximum);
    for mut area in &mut areas {
        if area.height != px(height) {
            area.height = px(height);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::window::WindowResolution;

    #[test]
    fn output_grows_to_fit_and_tracks_available_window_height() {
        let mut app = App::new();
        app.add_systems(Update, fit_output);
        let window = app
            .world_mut()
            .spawn((
                Window {
                    resolution: WindowResolution::new(800, 600),
                    ..default()
                },
                PrimaryWindow,
            ))
            .id();
        let output = app
            .world_mut()
            .spawn((
                ConsoleOutput,
                ComputedNode {
                    size: Vec2::new(600.0, 80.0),
                    inverse_scale_factor: 1.0,
                    ..default()
                },
            ))
            .id();
        let area = app
            .world_mut()
            .spawn((ConsoleOutputArea, Node::default()))
            .id();
        app.update();
        assert_eq!(app.world().get::<Node>(area).unwrap().height, px(100));
        app.world_mut()
            .get_mut::<ComputedNode>(output)
            .unwrap()
            .size
            .y = 900.0;
        app.update();
        assert_eq!(
            app.world().get::<Node>(area).unwrap().height,
            px(600.0 - CONSOLE_VERTICAL_SPACE)
        );
        app.world_mut()
            .get_mut::<Window>(window)
            .unwrap()
            .resolution
            .set(800.0, 400.0);
        app.update();
        assert_eq!(
            app.world().get::<Node>(area).unwrap().height,
            px(400.0 - CONSOLE_VERTICAL_SPACE)
        );
        app.world_mut()
            .get_mut::<ComputedNode>(output)
            .unwrap()
            .inverse_scale_factor = 0.5;
        app.update();
        assert_eq!(
            app.world().get::<Node>(area).unwrap().height,
            px(200.0 - CONSOLE_VERTICAL_SPACE)
        );
        app.world_mut()
            .get_mut::<ComputedNode>(output)
            .unwrap()
            .size
            .y = 20.0;
        app.update();
        assert_eq!(
            app.world().get::<Node>(area).unwrap().height,
            px(MIN_OUTPUT_HEIGHT)
        );
    }

    #[test]
    fn new_response_resets_scroll_without_resetting_it_for_other_console_changes() {
        let mut app = App::new();
        app.init_resource::<Console>()
            .init_resource::<InputFocus>()
            .add_systems(Update, sync_output);
        let area = app.world_mut().spawn(ConsoleScrollArea).id();
        let viewport = app
            .world_mut()
            .spawn((
                ScrollArea,
                ScrollPosition(Vec2::new(0.0, 100.0)),
                ChildOf(area),
            ))
            .id();
        let text = app
            .world_mut()
            .spawn((ConsoleOutput, Text::new("Old response"), ChildOf(viewport)))
            .id();
        app.update();
        assert_eq!(
            app.world().get::<Text>(text).unwrap().0,
            "Type help for commands."
        );
        assert_eq!(app.world().get::<ScrollPosition>(viewport).unwrap().y, 0.0);
        app.world_mut()
            .get_mut::<ScrollPosition>(viewport)
            .unwrap()
            .y = 75.0;
        app.world_mut().resource_mut::<Console>().open = true;
        app.update();
        assert_eq!(app.world().get::<ScrollPosition>(viewport).unwrap().y, 75.0);
    }
}
