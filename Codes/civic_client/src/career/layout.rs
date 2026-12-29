use super::{
    board,
    desk::{CareerRoot, Control, Page},
    hud, loadout, paths, quests,
    view::{CareerPanel, View},
    workspace,
};
use bevy::{
    input_focus::InputFocus, prelude::*, ui_widgets::ScrollIntoView, window::PrimaryWindow,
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
    slots: civic_ui::career::SlotSize,
}

pub(super) fn render(
    mut commands: Commands,
    roots: Query<Entity, With<CareerRoot>>,
    panel: CareerPanel,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut navigation: super::navigation::Navigation,
    mut last: Local<Frame>,
    places: super::atlas::Places,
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
        slots: civic_ui::career::SlotSize::for_window(window.width(), window.height()),
        compact: window.width() < 1120.,
        hidden: !desk.open() && (blocked.is_blocked() || interaction.0.is_some()),
        height: (window.height()
            - 184.
            - if desk.back_label().is_some() { 28. } else { 0. }
            - if desk.error.is_some() { 64. } else { 0. })
        .clamp(
            240.,
            match desk.page {
                Page::Paths if desk.selected == data.rules.starter => 490.,
                Page::Board => 560.,
                Page::Bag if super::bag::locker(&desk, &data) => 516.,
                _ => 620.,
            },
        ),
    };
    if !desk.is_changed() && frame == *last {
        return;
    }
    navigation.remember(desk.page);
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
            slots: last.slots,
        },
        compact: last.compact,
    };
    hud::spawn(&mut commands, &view, &places);
    if !desk.open() {
        return;
    }
    let width = match desk.page {
        Page::Field => 490.,
        Page::Skills | Page::Preparation => 1020.,
        Page::Board => 1050.,
        Page::Bag => 1320.,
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
            Page::Board => board::show(&view, p, &places),
            Page::Field => {
                if let Some(job) = &desk.career.job {
                    workspace::work(&view, p, job);
                }
            }
            Page::Journal => quests::journal(&view, p),
            Page::Bag => super::bag::show(&view, p),
            Page::Map => super::atlas::map(&view, p, &places),
            Page::Community => super::atlas::people(&view, p, &places),
            Page::World => unreachable!(),
        },
    );
    let target = if let Some(action) = desk.review {
        super::review::dialog(&view, &mut commands, action)
    } else if desk.page == Page::Bag {
        super::bag::dialog(&view, &mut commands).unwrap_or(panel)
    } else {
        panel
    };
    navigation.restore(&mut commands, desk.page, panel, target);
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

#[derive(Component)]
pub(super) struct PauseClock;

pub(super) fn pause_clock(
    mut commands: Commands,
    desk: Res<super::desk::Desk>,
    blocked: Res<crate::input::GameplayInputBlocked>,
    assets: Res<civic_ui::UiAssets>,
    clock: Query<(Entity, &Countdown), With<PauseClock>>,
) {
    use crate::input::InputBlocker;
    let deadline = desk
        .career
        .job
        .as_ref()
        .filter(|_| {
            blocked.contains(InputBlocker::PauseMenu) || blocked.contains(InputBlocker::Settings)
        })
        .map(|j| j.deadline);
    for (entity, time) in &clock {
        if deadline == Some(time.0) {
            return;
        }
        commands.entity(entity).despawn();
    }
    if let Some(end) = deadline {
        commands.spawn((
            PauseClock,
            DespawnOnExit(crate::flow::Screen::Gameplay),
            Countdown(end),
            GlobalZIndex(120),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                right: px(12),
                bottom: px(8),
                padding: UiRect::axes(px(12), px(5)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(civic_ui::INK),
            civic_ui::text("", assets.semibold.clone(), 15., civic_ui::WHITE),
        ));
    }
}
