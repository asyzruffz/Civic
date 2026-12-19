//! Gameplay-wide local pause overlay.
use crate::{
    console::ConsoleToggle,
    flow::Screen,
    input::{ControlSystems, GameplayInputBlocked},
    settings::{self, SettingsEscape, SettingsMenu},
};
use bevy::{
    app::AppExit,
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui_widgets::{Activate, observe},
};
use civic_ui::{self as ui, DialogInitialFocus, DialogState, UiAssets};

pub(crate) struct PauseMenuPlugin;

#[derive(Resource, Default)]
struct PauseMenu {
    open: bool,
}

#[derive(Component)]
struct PauseDialog;

impl Plugin for PauseMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PauseMenu>()
            .add_systems(Startup, setup)
            .add_systems(
                PreUpdate,
                toggle
                    .after(bevy::input::InputSystems)
                    .before(ConsoleToggle)
                    .before(SettingsEscape)
                    .before(ControlSystems::Sample),
            )
            .add_systems(Update, sync);
    }
}

fn setup(mut commands: Commands, assets: Res<UiAssets>) {
    commands
        .spawn((ui::dialog(), PauseDialog))
        .with_children(|root| {
            root.spawn(ui::dialog_panel(&assets))
                .with_children(|panel| {
                    panel.spawn((
                        ui::button(&assets, "Resume", ui::ButtonStyle::Primary),
                        DialogInitialFocus,
                        TabIndex(0),
                        observe(|_: On<Activate>, mut menu: ResMut<PauseMenu>| menu.open = false),
                    ));
                    panel.spawn((
                        ui::button(&assets, "Settings", ui::ButtonStyle::Secondary),
                        TabIndex(0),
                        observe(settings::open),
                    ));
                    panel.spawn((
                        ui::button(&assets, "Return to Menu", ui::ButtonStyle::Secondary),
                        TabIndex(0),
                        observe(
                            |_: On<Activate>,
                             mut menu: ResMut<PauseMenu>,
                             mut next: ResMut<NextState<Screen>>| {
                                menu.open = false;
                                next.set(Screen::Title);
                            },
                        ),
                    ));
                    panel.spawn((
                        ui::button(&assets, "Quit", ui::ButtonStyle::Secondary),
                        TabIndex(0),
                        observe(|_: On<Activate>, mut commands: Commands| {
                            commands.write_message(AppExit::Success);
                        }),
                    ));
                });
        });
}

fn toggle(
    keys: Res<ButtonInput<KeyCode>>,
    screen: Res<State<Screen>>,
    settings: Res<SettingsMenu>,
    mut menu: ResMut<PauseMenu>,
    mut blocked: ResMut<GameplayInputBlocked>,
) {
    if !screen.get().is_gameplay() {
        menu.open = false;
    } else if !settings.open && !blocked.console && keys.just_pressed(KeyCode::Escape) {
        menu.open = !menu.open;
    }
    blocked.pause_menu = menu.open;
}

fn sync(menu: Res<PauseMenu>, mut dialogs: Query<&mut DialogState, With<PauseDialog>>) {
    for mut dialog in &mut dialogs {
        dialog.open = menu.open;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_leaves_pause_open_while_settings_is_open() {
        let mut app = App::new();
        app.insert_resource(State::new(Screen::Sandbox))
            .insert_resource(SettingsMenu { open: true })
            .insert_resource(PauseMenu { open: true })
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<GameplayInputBlocked>()
            .add_systems(Update, toggle);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        assert!(app.world().resource::<PauseMenu>().open);
        assert!(app.world().resource::<GameplayInputBlocked>().pause_menu);
    }

    #[test]
    fn escape_toggles_only_during_gameplay_and_blocks_input() {
        let mut app = App::new();
        app.insert_resource(State::new(Screen::Title))
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<PauseMenu>()
            .init_resource::<SettingsMenu>()
            .init_resource::<GameplayInputBlocked>()
            .add_systems(Update, toggle);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        assert!(!app.world().resource::<PauseMenu>().open);
        app.world_mut().insert_resource(State::new(Screen::Sandbox));
        app.update();
        assert!(app.world().resource::<PauseMenu>().open);
        assert!(app.world().resource::<GameplayInputBlocked>().pause_menu);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::Escape);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        assert!(!app.world().resource::<PauseMenu>().open);
        assert!(!app.world().resource::<GameplayInputBlocked>().pause_menu);
        app.world_mut().resource_mut::<PauseMenu>().open = true;
        app.world_mut().insert_resource(State::new(Screen::Title));
        app.update();
        assert!(!app.world().resource::<GameplayInputBlocked>().pause_menu);
    }

    #[test]
    fn open_menu_does_not_stop_the_simulation() {
        use civic_game::{Character, MoveIntent, Position, SimulationPlugin};
        use std::time::Duration;

        let mut app = App::new();
        app.insert_resource(State::new(Screen::Sandbox))
            .insert_resource(Time::<Fixed>::from_seconds(0.1))
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<PauseMenu>()
            .init_resource::<SettingsMenu>()
            .init_resource::<GameplayInputBlocked>()
            .add_plugins(SimulationPlugin)
            .add_systems(Update, toggle);
        let player = app.world_mut().spawn((Character, MoveIntent(Vec2::X))).id();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.world_mut().run_schedule(Update);
        app.world_mut()
            .resource_mut::<Time<Fixed>>()
            .advance_by(Duration::from_millis(100));
        app.world_mut().run_schedule(FixedUpdate);
        assert!(app.world().resource::<GameplayInputBlocked>().pause_menu);
        assert!(app.world().get::<Position>(player).unwrap().0.x > 0.0);
    }
}
