//! Local presentation preferences shared between title and gameplay.
use super::{
    SettingsMenu,
    storage::{GameSettings, SettingsStorage},
};
use crate::camera::{ControlledCamera, OrbitCamera};
use bevy::{
    audio::{GlobalVolume, Volume},
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui_widgets::SliderValue,
};
use civic_ui::{self as ui, UiAssets};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq)]
#[serde(default)]
pub(crate) struct Preferences {
    pub distances: bool,
    pub nearby: bool,
    pub large_prompts: bool,
    pub contrast: bool,
    sensitivity: f32,
    distance: f32,
    volume: f32,
    mute: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            distances: true,
            nearby: true,
            large_prompts: false,
            contrast: false,
            sensitivity: 0.5,
            distance: 0.5,
            volume: 1.,
            mute: false,
        }
    }
}

#[derive(Component)]
pub(super) enum Toggle {
    Distances,
    Nearby,
    Large,
    Contrast,
    Mute,
}

#[derive(Component)]
pub(super) enum Level {
    Speed,
    Zoom,
    Volume,
}

pub(super) fn draw(
    page: &mut ChildSpawnerCommands,
    assets: &UiAssets,
    index: usize,
    values: Preferences,
) {
    page.spawn(Node {
        padding: UiRect::all(px(24)),
        ..ui::career::column(18.)
    })
    .with_children(|group| {
        let switch = |p: &mut ChildSpawnerCommands, label: &str, kind: Toggle, on: bool| {
            p.spawn((ui::switch(assets, label, on), kind, TabIndex(0)));
        };
        let slider = |p: &mut ChildSpawnerCommands, label: &str, kind: Level, value: f32| {
            p.spawn(ui::text(label, assets.semibold.clone(), 16., ui::INK));
            p.spawn((ui::slider(assets, value), kind, TabIndex(0)));
        };
        match index {
            0 => {
                switch(
                    group,
                    "Marker distances",
                    Toggle::Distances,
                    values.distances,
                );
                switch(
                    group,
                    "Nearby points of interest",
                    Toggle::Nearby,
                    values.nearby,
                );
            }
            2 => {
                slider(group, "Orbit sensitivity", Level::Speed, values.sensitivity);
                slider(group, "Camera distance", Level::Zoom, values.distance);
            }
            3 => {
                switch(
                    group,
                    "Larger world prompts",
                    Toggle::Large,
                    values.large_prompts,
                );
                switch(
                    group,
                    "High contrast markers",
                    Toggle::Contrast,
                    values.contrast,
                );
            }
            4 => {
                slider(group, "Master volume", Level::Volume, values.volume);
                switch(group, "Mute", Toggle::Mute, values.mute);
                group.spawn((
                    ui::text_link(assets, "Test sound"),
                    TabIndex(0),
                    bevy::ui_widgets::observe(
                        |_: On<bevy::ui_widgets::Activate>,
                         mut commands: Commands,
                         mut pitches: ResMut<Assets<Pitch>>| {
                            let tone = pitches
                                .add(Pitch::new(440., std::time::Duration::from_millis(230)));
                            commands.spawn((
                                AudioPlayer(tone),
                                PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.12)),
                            ));
                        },
                    ),
                ));
            }
            _ => unreachable!(),
        }
    });
}

pub(super) fn update(
    toggles: Query<(&Toggle, &ui::Checked), Changed<ui::Checked>>,
    sliders: Query<(&Level, &SliderValue), Changed<SliderValue>>,
    mut settings: ResMut<GameSettings>,
    menu: Res<SettingsMenu>,
    storage: Res<SettingsStorage>,
    mut dirty: Local<bool>,
) {
    let mut values = settings.preferences;
    for (kind, value) in &toggles {
        match kind {
            Toggle::Large => values.large_prompts = value.0,
            Toggle::Contrast => values.contrast = value.0,
            Toggle::Nearby => values.nearby = value.0,
            Toggle::Distances => values.distances = value.0,
            Toggle::Mute => values.mute = value.0,
        }
    }
    for (kind, value) in &sliders {
        match kind {
            Level::Speed => values.sensitivity = value.0,
            Level::Zoom => values.distance = value.0,
            Level::Volume => values.volume = value.0,
        }
    }
    if values != settings.preferences {
        settings.preferences = values;
        *dirty = true;
    }
    if !menu.open && *dirty {
        if let Err(reason) = storage.save(&settings) {
            warn!("Saving preferences failed: {reason}");
        }
        *dirty = false;
    }
}

pub(super) fn apply(
    settings: Res<GameSettings>,
    mut cameras: Query<&mut OrbitCamera, With<ControlledCamera>>,
    volume: Option<ResMut<GlobalVolume>>,
) {
    let values = settings.preferences;
    for mut camera in &mut cameras {
        if settings.is_changed() || camera.is_added() {
            camera.distance = 8. + 8. * values.distance.clamp(0., 1.);
            camera.sensitivity = 0.002 + 0.008 * values.sensitivity.clamp(0., 1.);
        }
    }
    if settings.is_changed()
        && let Some(mut volume) = volume
    {
        volume.volume = Volume::Linear(if values.mute {
            0.
        } else {
            values.volume.clamp(0., 1.)
        });
    }
}
