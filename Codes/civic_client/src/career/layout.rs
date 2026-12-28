use super::{
    board,
    desk::{CareerRoot, Control, Page},
    hud, loadout, paths, quests,
    view::{CareerPanel, View},
    workspace,
};
use bevy::{
    input_focus::{FocusCause, InputFocus},
    prelude::*,
    ui_widgets::ScrollIntoView,
    window::PrimaryWindow,
};
use civic_game::now_seconds;
use civic_ui::career::{CareerUi, Countdown};

pub(super) fn countdown(mut clocks: Query<(&Countdown, &mut Text)>) {
    for (clock, mut text) in &mut clocks {
        let left = clock.0.saturating_sub(now_seconds());
        let value = format!("{}:{:02} left", left / 60, left % 60);
        if text.0 != value {
            text.0 = value;
        }
    }
}

#[derive(Default, PartialEq)]
pub(super) struct Frame {
    hidden: bool,
    compact: bool,
    height: f32,
}

pub(super) fn render(
    mut commands: Commands,
    roots: Query<Entity, With<CareerRoot>>,
    panel: CareerPanel,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut focus: ResMut<InputFocus>,
    mut last: Local<Frame>,
) {
    let CareerPanel {
        desk,
        data,
        assets,
        blocked,
        interaction,
    } = panel;
    let Ok(window) = windows.single() else { return };
    let frame = Frame {
        compact: window.width() < 1120.,
        hidden: !desk.open() && (blocked.is_blocked() || interaction.0.is_some()),
        height: (window.height() - 190.).clamp(
            240.,
            match desk.page {
                Page::Paths if desk.selected == data.rules.starter => 490.,
                Page::Board => 530.,
                _ => 620.,
            },
        ),
    };
    if !desk.is_changed() && frame == *last {
        return;
    }
    *last = frame;
    for root in &roots {
        commands.entity(root).despawn();
    }
    if last.hidden {
        return;
    }
    let view = View {
        desk: &desk,
        career: &desk.career,
        data: &data,
        ui: CareerUi {
            assets: &assets,
            height: last.height,
        },
        compact: last.compact,
    };
    if !desk.open() {
        hud::spawn(&mut commands, &view);
        return;
    }
    let width = match desk.page {
        Page::Field => 490.,
        Page::Paths if desk.selected == data.rules.starter => 680.,
        Page::Skills | Page::Preparation => 1020.,
        Page::Board => 1050.,
        _ => 1160.,
    };
    let panel = view.window(
        &mut commands,
        CareerRoot,
        width,
        desk.page == Page::Field,
        view.heading_info(),
        |p| match desk.page {
            Page::Paths => paths::show(&view, p),
            Page::Skills | Page::Preparation => loadout::show(&view, p),
            Page::Board => board::show(&view, p),
            Page::Field => {
                if let Some(job) = &desk.career.job {
                    workspace::work(&view, p, job);
                }
            }
            Page::Journal => quests::journal(&view, p),
            Page::Bag => super::bag::show(&view, p),
            Page::World => unreachable!(),
        },
    );
    focus.set(panel, FocusCause::Navigated);
}

pub(super) fn reveal_control(
    focus: Res<InputFocus>,
    buttons: Query<(), With<Control>>,
    mut commands: Commands,
) {
    if focus.is_changed()
        && let Some(entity) = focus.get().filter(|id| buttons.contains(*id))
    {
        commands.trigger(ScrollIntoView { entity });
    }
}
