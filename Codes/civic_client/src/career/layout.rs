use super::{board, controls::*, hud, loadout, paths, quests, workspace};
use crate::{input::GameplayInputBlocked, interaction::PendingInteraction};
use bevy::{
    input_focus::{FocusCause, InputFocus},
    prelude::*,
    window::PrimaryWindow,
};
use civic_game::{Career, Profession, now_seconds};
use civic_ui::{
    GameplayIcon as Icon, UiAssets,
    career::{CareerUi, WindowHeading},
};

pub(super) use civic_ui::career::Countdown;

pub(super) fn countdown(mut clocks: Query<(&Countdown, &mut Text)>) {
    for (clock, mut text) in &mut clocks {
        let left = clock.0.saturating_sub(now_seconds());
        let value = format!("{}:{:02} left", left / 60, left % 60);
        if text.0 != value {
            text.0 = value;
        }
    }
}

pub(super) use civic_ui::career::grid;

pub(super) struct View<'a> {
    pub desk: &'a Desk,
    pub career: &'a Career,
    pub data: &'a civic_game::GameData,
    pub ui: CareerUi<'a>,
    pub compact: bool,
}

impl<'a> std::ops::Deref for View<'a> {
    type Target = CareerUi<'a>;

    fn deref(&self) -> &Self::Target {
        &self.ui
    }
}

pub(super) fn icon(role: Profession) -> Icon {
    use Profession::*;
    match role {
        Student => Icon::Student,
        Musician => Icon::Musician,
        Actor => Icon::Actor,
        Entertainer => Icon::Microphone,
        Cook => Icon::Market,
        Courier | PoliceOfficer => Icon::Map,
        Technician | Engineer | Electrician => Icon::Tools,
        Doctor | Paramedic => Icon::Supplies,
        Clerk | Journalist => Icon::Journal,
        EventPlanner | Dispatcher => Icon::Deadline,
        Firefighter => Icon::Objective,
        Accountant => Icon::Trade,
        SocialWorker | Politician => Icon::Chat,
        Entrepreneur => Icon::Market,
        Producer => Icon::Company,
        Designer | Inventor => Icon::Offer,
    }
}

impl View<'_> {
    fn heading_info(&self) -> WindowHeading<'_, Control> {
        let c = self.career;
        let page = self.desk.page;
        let title = match page {
            Page::Paths => "Career",
            Page::Skills => "Skills",
            Page::Preparation => "Prepare for work",
            Page::Board | Page::Field => self
                .desk
                .location
                .as_deref()
                .and_then(|key| self.data.name(key))
                .unwrap_or("Market directory"),
            Page::Journal => "Quest journal",
            Page::Market => unreachable!(),
        };
        WindowHeading {
            title,
            subtitle: match page {
                Page::Paths => Some(format!("{} career XP", c.xp)),
                Page::Journal | Page::Field => None,
                _ => Some(format!(
                    "{}   /   {} XP",
                    c.active.profile(self.data).name,
                    c.xp
                )),
            },
            balance: (!matches!(page, Page::Paths | Page::Field))
                .then(|| format!("{} credits    •    {} reputation", c.credits, c.reputation)),
            deadline: c.job.as_ref().map(|j| j.deadline),
            back: (page == Page::Preparation).then_some(Control::Page(Page::Board)),
            close: Control::Close,
            error: self.desk.error.as_deref(),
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
    desk: Res<Desk>,
    data: Res<civic_game::GameData>,
    assets: Res<UiAssets>,
    server: Res<AssetServer>,
    blocked: Res<GameplayInputBlocked>,
    interaction: Res<PendingInteraction>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut focus: ResMut<InputFocus>,
    mut last: Local<Frame>,
) {
    let Ok(window) = windows.single() else { return };
    let frame = Frame {
        compact: window.width() < 1120.,
        hidden: !desk.open() && (blocked.is_blocked() || interaction.0.is_some()),
        height: (window.height() - 190.).clamp(
            240.,
            match desk.page {
                Page::Paths if desk.selected == Profession::Student => 490.,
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
            server: &server,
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
        Page::Paths if desk.selected == Profession::Student => 680.,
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
            Page::Market => unreachable!(),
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
        commands.trigger(bevy::ui_widgets::ScrollIntoView { entity });
    }
}
