use super::{
    hud,
    review::{self, ReviewState},
};
use crate::{
    atlas,
    career::{self, CareerView},
    input::GameplayInputBlocked,
    interaction::PendingInteraction,
    inventory::{self, BagView, Selection, StorageAccess, locker},
    panels::{Control, Page, PanelNavigation, PanelRoot, View},
    quests::{self, Tracking},
    session::GameplayState,
    work,
};
use bevy::ecs::system::SystemParam;
use bevy::{
    input_focus::InputFocus, prelude::*, ui_widgets::ScrollIntoView, window::PrimaryWindow,
};
use civic_game::{GameData, now_seconds};
use civic_ui::UiAssets;
use civic_ui::career::{CareerUi, Countdown};

#[derive(SystemParam)]
pub(super) struct PanelContext<'w> {
    pub panel_navigation: Res<'w, PanelNavigation>,
    pub state: Res<'w, GameplayState>,
    pub data: Res<'w, GameData>,
    pub assets: Res<'w, UiAssets>,
    pub blocked: Res<'w, GameplayInputBlocked>,
    pub interaction: Res<'w, PendingInteraction>,
}

#[derive(SystemParam)]
pub(super) struct Pages<'w, 's> {
    places: atlas::Places<'w, 's>,
    tracking: Res<'w, Tracking>,
    bag: Res<'w, Selection>,
    storage: Res<'w, StorageAccess>,
    browse: Res<'w, career::Browse>,
    map: Res<'w, atlas::MapSelection>,
    review: Res<'w, ReviewState>,
}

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
    roots: Query<Entity, With<PanelRoot>>,
    panel: PanelContext,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut navigation: super::navigation::Navigation,
    mut last: Local<Frame>,
    pages: Pages,
) {
    let Pages {
        places,
        tracking,
        bag,
        storage,
        browse,
        map,
        review,
    } = pages;
    let PanelContext {
        panel_navigation,
        state,
        data,
        assets,
        blocked,
        interaction,
    } = panel;
    let Ok(window) = windows.single() else { return };
    let frame = Frame {
        slots: civic_ui::career::SlotSize::for_window(window.width(), window.height()),
        compact: window.width() < 1120.,
        hidden: !panel_navigation.open() && (blocked.is_blocked() || interaction.0.is_some()),
        height: (window.height()
            - 184.
            - if panel_navigation.back_label().is_some() {
                28.
            } else {
                0.
            }
            - if state.error.is_some() { 64. } else { 0. })
        .clamp(
            240.,
            match panel_navigation.page {
                Page::Paths if browse.selected == data.rules.starter => 490.,
                Page::Board => 560.,
                Page::Bag if locker(&storage, &data) => 516.,
                _ => 620.,
            },
        ),
    };
    if !panel_navigation.is_changed()
        && !state.is_changed()
        && !tracking.is_changed()
        && !bag.is_changed()
        && !storage.is_changed()
        && !browse.is_changed()
        && !map.is_changed()
        && !review.is_changed()
        && frame == *last
    {
        return;
    }
    navigation.remember(panel_navigation.page);
    *last = frame;
    for root in &roots {
        commands.entity(root).despawn();
    }
    if last.hidden {
        return;
    }
    let view = View {
        panel_navigation: &panel_navigation,
        career: &state.career,
        state: &state,
        data: &data,
        ui: CareerUi {
            assets: &assets,
            height: last.height,
            slots: last.slots,
        },
        compact: last.compact,
    };
    hud::spawn(&mut commands, &view, &places, &tracking);
    if !panel_navigation.open() {
        return;
    }
    let width = match panel_navigation.page {
        Page::Field => 490.,
        Page::Skills | Page::Preparation => 1020.,
        Page::Board => 1050.,
        Page::Bag => 1320.,
        _ => 1160.,
    };
    let bag_view = BagView::new(&view, &bag, &storage);
    let career_view = CareerView::new(&view, &browse);
    let panel = view.window(
        &mut commands,
        PanelRoot,
        width,
        panel_navigation.page == Page::Field,
        view.heading_info(),
        |p| match panel_navigation.page {
            Page::Paths => career::paths(&career_view, p),
            Page::Skills | Page::Preparation => career::loadout(&career_view, p),
            Page::Board => career::board(&career_view, p, &places),
            Page::Field => {
                if let Some(job) = &state.career.job {
                    work::workspace(&view, p, job, browse.location.as_deref());
                }
            }
            Page::Journal => quests::journal(&view, p, &tracking),
            Page::Bag => inventory::show(&bag_view, p),
            Page::Map => atlas::map(&view, p, &places, &tracking, &map),
            Page::Community => atlas::people(&view, p, &places),
            Page::World => unreachable!(),
        },
    );
    let target = if let Some(action) = review.current(&panel_navigation) {
        review::dialog(&view, &mut commands, action)
    } else if panel_navigation.page == Page::Bag {
        inventory::dialog(&bag_view, &mut commands).unwrap_or(panel)
    } else {
        panel
    };
    navigation.restore(&mut commands, panel_navigation.page, panel, target);
}

type Focusable = Or<(
    With<Control>,
    With<inventory::Choice>,
    With<career::Choice>,
    With<quests::Choice>,
    With<atlas::Choice>,
)>;

pub(super) fn reveal_control(
    focus: Res<InputFocus>,
    buttons: Query<(), Focusable>,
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
    state: Res<GameplayState>,
    blocked: Res<crate::input::GameplayInputBlocked>,
    assets: Res<civic_ui::UiAssets>,
    clock: Query<(Entity, &Countdown), With<PauseClock>>,
) {
    use crate::input::InputBlocker;
    let deadline = state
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
