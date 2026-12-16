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
use civic_game::SimulationPaused;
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
    mut paused: ResMut<SimulationPaused>,
) {
    if !screen.get().is_gameplay() {
        menu.open = false;
    } else if !settings.open && !blocked.console && keys.just_pressed(KeyCode::Escape) {
        menu.open = !menu.open;
    }
    blocked.pause_menu = menu.open;
    paused.0 = menu.open;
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
            .init_resource::<SimulationPaused>()
            .add_systems(Update, toggle);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        assert!(app.world().resource::<PauseMenu>().open);
        assert!(app.world().resource::<SimulationPaused>().0);
    }

    #[test]
    fn escape_toggles_only_during_gameplay_and_blocks_simulation_and_input() {
        let mut app = App::new();
        app.insert_resource(State::new(Screen::Title))
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<PauseMenu>()
            .init_resource::<SettingsMenu>()
            .init_resource::<GameplayInputBlocked>()
            .init_resource::<SimulationPaused>()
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
        assert!(app.world().resource::<SimulationPaused>().0);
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
        assert!(!app.world().resource::<SimulationPaused>().0);
        app.world_mut().resource_mut::<PauseMenu>().open = true;
        app.world_mut().insert_resource(State::new(Screen::Title));
        app.update();
        assert!(!app.world().resource::<GameplayInputBlocked>().pause_menu);
        assert!(!app.world().resource::<SimulationPaused>().0);
    }
}
