use super::controls::*;
use crate::{
    input::{Action, GameplayInputBlocked, InputBlocker, KeyBindings},
    interaction::PendingInteraction,
};
use bevy::{input_focus::InputFocus, prelude::*, window::PrimaryWindow};
use civic_game::{CareerAction, Kit, Profession};

fn data() -> &'static civic_game::GameData {
    static DATA: std::sync::OnceLock<civic_game::GameData> = std::sync::OnceLock::new();
    DATA.get_or_init(|| civic_game::GameData::load(&civic_game::AssetRoot::default()).unwrap())
}

fn fixture() -> App {
    let mut app = App::new();
    app.insert_resource(civic_game::GameData::load(&civic_game::AssetRoot::default()).unwrap())
        .init_resource::<Desk>()
        .init_resource::<KeyBindings>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<GameplayInputBlocked>()
        .init_resource::<PendingInteraction>()
        .init_resource::<InputFocus>()
        .add_observer(open_board)
        .add_observer(open_visit)
        .add_systems(Update, keyboard);
    app.world_mut().spawn((
        Window {
            focused: true,
            ..default()
        },
        PrimaryWindow,
    ));
    app
}

#[test]
fn board_and_shortcut_block_gameplay_until_escape_and_reset_on_exit() {
    let mut app = fixture();
    app.world_mut().trigger(OpenBoard);
    assert_eq!(app.world().resource::<Desk>().page, Page::Board);
    app.update();
    assert!(
        app.world()
            .resource::<GameplayInputBlocked>()
            .contains(InputBlocker::Career)
    );
    app.world_mut()
        .resource_mut::<Desk>()
        .career
        .apply(
            data(),
            CareerAction::Begin(Profession::Student, Kit::Loan),
            0,
            0,
        )
        .unwrap();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.update();
    assert!(!app.world().resource::<GameplayInputBlocked>().is_blocked());
    assert!(app.world().resource::<Desk>().career.job.is_some());
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.clear();
    keys.press(KeyCode::KeyC);
    app.update();
    assert_eq!(app.world().resource::<Desk>().page, Page::Paths);
    let root = app.world_mut().spawn(CareerRoot).id();
    app.add_systems(PostUpdate, cleanup);
    app.update();
    assert!(app.world().resource::<Desk>().career.job.is_none());
    assert!(!app.world().resource::<GameplayInputBlocked>().is_blocked());
    assert!(app.world().get_entity(root).is_err());
}

#[test]
fn career_shortcut_respects_dialogue_and_pending_interactions() {
    let mut app = fixture();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyC);
    app.world_mut()
        .resource_mut::<GameplayInputBlocked>()
        .set(InputBlocker::Dialogue, true);
    app.update();
    assert!(!app.world().resource::<Desk>().open());
    app.world_mut()
        .resource_mut::<GameplayInputBlocked>()
        .set(InputBlocker::Dialogue, false);
    app.world_mut().resource_mut::<PendingInteraction>().0 = Some(1);
    app.update();
    assert!(!app.world().resource::<Desk>().open());
}

fn press(app: &mut App, key: KeyCode) -> Page {
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.reset_all();
    keys.press(key);
    app.update();
    app.world().resource::<Desk>().page
}

#[test]
fn shortcuts_open_distinct_pages_and_keep_the_current_profession() {
    let mut app = fixture();
    assert_eq!(press(&mut app, KeyCode::KeyC), Page::Paths);
    assert_eq!(
        app.world()
            .resource::<Desk>()
            .selected
            .profile(data())
            .stage,
        0
    );
    app.world_mut().resource_mut::<Desk>().selected = Profession::Musician;
    assert_eq!(press(&mut app, KeyCode::KeyK), Page::Skills);
    assert_eq!(app.world().resource::<Desk>().selected, Profession::Student);
    assert_eq!(press(&mut app, KeyCode::KeyJ), Page::Journal);
    assert_eq!(press(&mut app, KeyCode::KeyJ), Page::Market);
    assert!(!app.world().resource::<GameplayInputBlocked>().is_blocked());
    let mut bindings = app.world_mut().resource_mut::<KeyBindings>();
    assert!(bindings.bind(Action::Forward, KeyCode::KeyK).is_err());
    bindings.bind(Action::Skills, KeyCode::KeyU).unwrap();
    bindings.bind(Action::Forward, KeyCode::KeyK).unwrap();
    bindings.bind(Action::Career, KeyCode::KeyI).unwrap();
    bindings.bind(Action::Journal, KeyCode::KeyL).unwrap();
    bindings.bind(Action::Back, KeyCode::KeyP).unwrap();
    assert_eq!(press(&mut app, KeyCode::KeyK), Page::Market);
    assert_eq!(press(&mut app, KeyCode::KeyU), Page::Skills);
    assert_eq!(press(&mut app, KeyCode::KeyI), Page::Paths);
    assert_eq!(press(&mut app, KeyCode::KeyL), Page::Journal);
    assert_eq!(press(&mut app, KeyCode::Escape), Page::Journal);
    assert_eq!(press(&mut app, KeyCode::KeyP), Page::Market);
}

#[test]
fn reviewing_skills_from_board_keeps_offer_and_kit_and_returning_during_work_resumes() {
    let mut app = fixture();
    let mut desk = app.world_mut().resource_mut::<Desk>();
    assert_eq!(
        offers(&desk.career, data()).collect::<Vec<_>>(),
        vec![Profession::Student]
    );
    use civic_game::Move::*;
    desk.career
        .apply(
            data(),
            CareerAction::Begin(Profession::Student, Kit::Loan),
            0,
            0,
        )
        .unwrap();
    for action in [Respond(0), Inspect, Respond(1), Close] {
        desk.career
            .apply(data(), CareerAction::Work(action), 0, 0)
            .unwrap();
    }
    assert_eq!(offers(&desk.career, data()).count(), 7);
    app.world_mut().trigger(OpenBoard);
    assert_eq!(
        app.world().resource::<Desk>().selected,
        Profession::Musician
    );
    let mut desk = app.world_mut().resource_mut::<Desk>();
    desk.kit = Kit::Compact;
    desk.selected = Profession::Cook;
    assert_eq!(press(&mut app, KeyCode::KeyK), Page::Preparation);
    assert_eq!(press(&mut app, KeyCode::Escape), Page::Board);
    let desk = app.world().resource::<Desk>();
    assert_eq!((desk.selected, desk.kit), (Profession::Cook, Kit::Compact));
    app.world_mut()
        .resource_mut::<Desk>()
        .career
        .apply(
            data(),
            CareerAction::Begin(Profession::Cook, Kit::Compact),
            0,
            0,
        )
        .unwrap();
    assert_eq!(press(&mut app, KeyCode::Escape), Page::Market);
    app.world_mut().trigger(OpenBoard);
    assert_eq!(app.world().resource::<Desk>().page, Page::Journal);
    assert_eq!(press(&mut app, KeyCode::KeyK), Page::Skills);
    assert_eq!(app.world().resource::<Desk>().selected, Profession::Cook);
    assert_eq!(press(&mut app, KeyCode::KeyC), Page::Paths);
    assert_eq!(app.world().resource::<Desk>().selected, Profession::Student);
}

fn render_fixture() -> App {
    let mut app = fixture();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_resource::<civic_ui::UiAssets>()
        .init_resource::<crate::session::Session>()
        .add_observer(activate)
        .add_systems(PostUpdate, super::layout::render);
    app
}

fn labels(app: &mut App) -> Vec<String> {
    let world = app.world_mut();
    world
        .query::<&Text>()
        .iter(world)
        .map(|t| t.0.clone())
        .collect()
}

fn click(app: &mut App, control: Control) {
    let world = app.world_mut();
    let target = world
        .query::<(Entity, &Control)>()
        .iter(world)
        .find(|(_, c)| **c == control)
        .unwrap()
        .0;
    world.resource_mut::<ButtonInput<KeyCode>>().reset_all();
    world.trigger(bevy::ui_widgets::Activate { entity: target });
    app.update();
}

#[test]
fn foundation_stands_alone_and_locked_cards_have_no_preview_or_action() {
    let mut app = render_fixture();
    press(&mut app, KeyCode::KeyC);
    let foundation = labels(&mut app);
    assert!(foundation.iter().any(|s| s == "Student"));
    assert!(
        !foundation
            .iter()
            .any(|s| s == "Locked" || s.contains("Esc"))
    );
    for tier in 1..=3 {
        click(&mut app, Control::Tier(tier));
        let text = labels(&mut app);
        assert_eq!(
            text.iter().filter(|s| *s == "Locked").count(),
            tier_roles(data(), tier).count()
        );
        for role in tier_roles(data(), tier) {
            let profile = role.profile(data());
            assert!(!text.iter().any(|s| s.contains(&profile.name)
                || s.contains(&profile.placement)
                || s.contains(&profile.job)));
        }
        let world = app.world_mut();
        assert!(
            !world
                .query::<&Control>()
                .iter(world)
                .any(|c| matches!(c, Control::Select(_)))
        );
        assert_eq!(world.query::<&civic_ui::Tooltip>().iter(world).count(), 0);
    }
}

#[test]
fn tracked_story_guides_the_board_and_only_earned_professions_are_revealed() {
    use Profession::*;
    use civic_game::{Move, Outcome, Story};
    let mut app = render_fixture();
    let mut desk = app.world_mut().resource_mut::<Desk>();
    for role in [Student, Musician, Musician] {
        desk.career
            .apply(data(), CareerAction::Begin(role, Kit::Loan), 0, 0)
            .unwrap();
        while let Some(job) = &desk.career.job {
            let choice = if job.outcome() == Outcome::Full {
                Move::Close
            } else {
                job.cue.map_or(Move::Inspect, Move::Respond)
            };
            desk.career
                .apply(data(), CareerAction::Work(choice), 0, 0)
                .unwrap();
        }
    }
    press(&mut app, KeyCode::KeyC);
    let paths = labels(&mut app);
    assert!(paths.iter().any(|s| s == "Musician"));
    assert!(
        !paths
            .iter()
            .any(|s| s.contains("Actor") || s.contains("Cook"))
    );
    click(&mut app, Control::Tier(0));
    assert!(!labels(&mut app).iter().any(|s| s.contains("Musician")));
    press(&mut app, KeyCode::KeyJ);
    click(&mut app, Control::Track(Story::Showcase));
    press(&mut app, KeyCode::Escape);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    app.world_mut().trigger(OpenBoard);
    app.update();
    assert_eq!(app.world().resource::<Desk>().selected, Actor);
    assert!(!labels(&mut app).iter().any(|s| s.contains("Actor")));
    click(&mut app, Control::Guide(Actor));
    let snapshot = app.world().resource::<Desk>().career.clone();
    app.world_mut().trigger(OpenVisit {
        key: Actor.profile(data()).contact.clone(),
        offers: vec![Actor],
        career: Box::new(snapshot),
    });
    app.update();
    click(&mut app, Control::Page(Page::Preparation));
    assert!(!labels(&mut app).iter().any(|s| s.contains("Actor")));
}

#[test]
fn tier_buttons_align_at_minimum_and_default_window_sizes() {
    use bevy::{
        app::{HierarchyPropagatePlugin, PropagateSet},
        camera::{ComputedCameraValues, RenderTargetInfo},
        ui::{ui_layout_system, ui_surface::UiSurface, update::propagate_ui_target_cameras},
    };
    for (width, height, columns) in [(960, 640, 2), (1440, 900, 4)] {
        let mut app = render_fixture();
        app.init_resource::<UiScale>()
            .init_resource::<UiSurface>()
            .init_resource::<bevy::text::FontCx>()
            .init_resource::<RemSize>()
            .add_plugins(HierarchyPropagatePlugin::<ComputedUiRenderTargetInfo>::new(
                PostUpdate,
            ))
            .add_systems(
                PostUpdate,
                propagate_ui_target_cameras.after(super::layout::render),
            )
            .configure_sets(
                PostUpdate,
                PropagateSet::<ComputedUiRenderTargetInfo>::default()
                    .after(propagate_ui_target_cameras)
                    .before(ui_layout_system),
            )
            .add_systems(PostUpdate, ui_layout_system);
        let world = app.world_mut();
        world
            .query::<&mut Window>()
            .single_mut(world)
            .unwrap()
            .resolution
            .set(width as f32, height as f32);
        world.spawn((
            Camera2d,
            Camera {
                computed: ComputedCameraValues {
                    target_info: Some(RenderTargetInfo {
                        physical_size: UVec2::new(width, height),
                        scale_factor: 1.,
                    }),
                    ..default()
                },
                ..default()
            },
        ));
        press(&mut app, KeyCode::KeyC);
        click(&mut app, Control::Tier(1));
        let world = app.world_mut();
        let mut tabs = world
            .query::<(&Control, &ComputedNode, &UiGlobalTransform)>()
            .iter(world)
            .filter_map(|(c, n, t)| {
                if let Control::Tier(i) = c {
                    Some((*i, n.size(), t.translation))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        tabs.sort_by_key(|tab| tab.0);
        assert_eq!(tabs.len(), 4);
        for row in tabs.chunks(columns) {
            assert!(row[0].1.x >= 105. && row[0].1.y >= 42., "{tabs:?}");
            for pair in row.windows(2) {
                let [(_, a, p), (_, b, q)] = pair else {
                    unreachable!()
                };
                assert_eq!(p.y, q.y);
                assert!((a.x - b.x).abs() <= 1.);
                assert!((q.x - p.x - (a.x + b.x) / 2. - 10.).abs() <= 1.);
            }
        }
    }
}

#[test]
fn journal_is_read_only_and_field_actions_require_the_matching_visit() {
    use civic_game::Move;
    let mut app = render_fixture();
    let mut snapshot = civic_game::Career::default();
    let role = Profession::Student;
    snapshot
        .apply(data(), CareerAction::Begin(role, Kit::Loan), 0, 0)
        .unwrap();
    app.world_mut().resource_mut::<Desk>().career = snapshot.clone();
    press(&mut app, KeyCode::KeyJ);
    let work = |app: &mut App| {
        let world = app.world_mut();
        world
            .query::<&Control>()
            .iter(world)
            .filter_map(|c| match c {
                Control::Submit(CareerAction::Work(choice)) => Some(*choice),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert!(work(&mut app).is_empty());
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    let destination = snapshot.job.as_ref().unwrap().destination(data());
    app.world_mut().trigger(OpenVisit {
        key: destination.to_owned(),
        offers: vec![],
        career: Box::new(snapshot.clone()),
    });
    app.update();
    assert!(work(&mut app).contains(&Move::Respond(0)));
    assert!(!work(&mut app).contains(&Move::Close));
    app.world_mut().trigger(OpenVisit {
        key: role.profile(data()).contact.clone(),
        offers: vec![],
        career: Box::new(snapshot),
    });
    app.update();
    assert_eq!(work(&mut app), vec![Move::Close]);
}
