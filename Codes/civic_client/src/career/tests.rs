use super::{CareerPlugin, visits::tier_roles, wardrobe::dress_player};
use crate::{
    career::{Browse, Choice, OpenBoard, OpenVisit},
    interface::fixtures::*,
    inventory::Selection,
    panels::{Control, Page, PanelNavigation},
    quests::Tracking,
    session::GameplayState,
};
use bevy::{prelude::*, text::FontCx};
use civic_game::{AssetRoot, CareerAction, GameData, Kit, Profession};
use civic_ui::Tooltip as UiTooltip;

#[test]
fn career_operates_without_other_gameplay_features() {
    let mut app = standalone_fixture();
    app.add_plugins(CareerPlugin);
    app.world_mut().trigger(OpenBoard);
    assert_eq!(app.world().resource::<PanelNavigation>().page, Page::Board);
    let button = app.world_mut().spawn(Choice::Tier(1)).id();
    app.world_mut()
        .trigger(bevy::ui_widgets::Activate { entity: button });
    app.update();
    let browse = app.world().resource::<Browse>();
    assert_eq!(
        browse
            .selected
            .profile(app.world().resource::<GameData>())
            .stage,
        1
    );
    assert!(!app.world().contains_resource::<Tracking>());
    assert!(!app.world().contains_resource::<Selection>());
}

#[test]
fn career_choice_keeps_keyboard_focus_after_redraw() {
    use bevy::input_focus::{FocusCause, InputFocus};

    let mut app = render_fixture();
    press(&mut app, KeyCode::KeyC);
    let world = app.world_mut();
    let target = world
        .query::<(Entity, &Choice)>()
        .iter(world)
        .find_map(|(entity, choice)| (*choice == Choice::Tier(1)).then_some(entity))
        .unwrap();
    world
        .resource_mut::<InputFocus>()
        .set(target, FocusCause::Navigated);
    click(&mut app, Choice::Tier(1));
    let world = app.world();
    let focused = world.resource::<InputFocus>().get().unwrap();
    assert!(world.get::<Choice>(focused) == Some(&Choice::Tier(1)));
}

#[test]
fn reviewing_skills_from_board_keeps_offer_and_kit_and_returning_during_work_resumes() {
    let mut app = fixture();
    let mut state = app.world_mut().resource_mut::<GameplayState>();
    assert_eq!(
        state.career.offers(data()).collect::<Vec<_>>(),
        vec![STUDENT]
    );
    use civic_game::Move::*;
    state
        .career
        .apply(data(), CareerAction::Begin(STUDENT, Kit::Loan), 0, 0)
        .unwrap();
    for action in [Respond(0), Inspect, Respond(1), Close] {
        state
            .career
            .apply(data(), CareerAction::Work(action), 0, 0)
            .unwrap();
    }
    assert_eq!(state.career.offers(data()).count(), 7);
    app.world_mut().trigger(OpenBoard);
    assert_eq!(app.world().resource::<Browse>().selected, MUSICIAN);
    let mut browse = app.world_mut().resource_mut::<Browse>();
    browse.kit = Kit::Compact;
    browse.selected = COOK;
    assert_eq!(press(&mut app, KeyCode::KeyK), Page::Preparation);
    assert_eq!(press(&mut app, KeyCode::Escape), Page::Board);
    let browse = app.world().resource::<Browse>();
    assert_eq!((browse.selected, browse.kit), (COOK, Kit::Compact));
    app.world_mut()
        .resource_mut::<GameplayState>()
        .career
        .apply(data(), CareerAction::Begin(COOK, Kit::Compact), 0, 0)
        .unwrap();
    assert_eq!(press(&mut app, KeyCode::Escape), Page::World);
    app.world_mut().trigger(OpenBoard);
    assert_eq!(
        app.world().resource::<PanelNavigation>().page,
        Page::Journal
    );
    assert_eq!(press(&mut app, KeyCode::KeyK), Page::Skills);
    assert_eq!(app.world().resource::<Browse>().selected, COOK);
    assert_eq!(press(&mut app, KeyCode::KeyC), Page::Paths);
    assert_eq!(app.world().resource::<Browse>().selected, STUDENT);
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
            .any(|s| s == "Locked" || s == "Close" || s.contains("Esc"))
    );
    for tier in 1..=3 {
        click(&mut app, Choice::Tier(tier));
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
                .query::<&Choice>()
                .iter(world)
                .any(|c| matches!(c, Choice::Select(_)))
        );
        assert_eq!(world.query::<&UiTooltip>().iter(world).count(), 0);
    }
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
            .init_resource::<FontCx>()
            .init_resource::<RemSize>()
            .add_plugins(HierarchyPropagatePlugin::<ComputedUiRenderTargetInfo>::new(
                PostUpdate,
            ))
            .add_systems(
                PostUpdate,
                propagate_ui_target_cameras.after(crate::panels::PanelSystems::Render),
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
        click(&mut app, Choice::Tier(1));
        let world = app.world_mut();
        let mut tabs = world
            .query::<(&Choice, &ComputedNode, &UiGlobalTransform)>()
            .iter(world)
            .filter_map(|(c, n, t)| {
                if let Choice::Tier(i) = c {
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
fn replacement_pack_drives_board_text_and_rewards() {
    let root = AssetRoot::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures/harbor"));
    let mut app = with_renderer(fixture_for(GameData::load(&root).unwrap()));
    app.world_mut().trigger(OpenBoard);
    app.update();
    assert_eq!(app.world().resource::<Browse>().offers, [Profession(700)]);
    let text = labels(&mut app);
    for expected in [
        "Pilot",
        "Captain",
        "17 XP",
        "24 credits",
        "6 practice",
        "0:45",
    ] {
        assert!(
            text.iter().any(|label| label.contains(expected)),
            "{expected} missing from {text:?}"
        );
    }
}

#[test]
fn player_wears_the_active_profession_while_browsing_other_roles() {
    use crate::{
        assets::ClientAssets,
        character::{CharacterSkin, LocallyControlled},
    };
    use bevy::world_serialization::WorldAsset;

    let root = AssetRoot::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Assets"));
    let data = GameData::load(&root).unwrap();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, root.asset_plugin()))
        .insert_resource(root)
        .insert_resource(GameplayState::new(&data))
        .insert_resource(Browse::new(&data))
        .init_asset::<WorldAsset>()
        .init_asset::<AnimationGraph>()
        .init_asset::<AnimationClip>()
        .init_asset::<Image>()
        .init_asset::<Font>()
        .add_systems(Update, dress_player);
    ClientAssets::install(&mut app).unwrap();
    let assets = &app.world().resource::<ClientAssets>().character;
    let outfits = assets.outfits.clone();
    assert!(data.professions().eq(outfits.keys().copied()));
    let model = WorldAssetRoot(assets.scene.clone());
    let owner = app
        .world_mut()
        .spawn(LocallyControlled {
            camera: Entity::PLACEHOLDER,
        })
        .id();
    let rig = app.world_mut().spawn((ChildOf(owner), model)).id();
    app.world_mut().resource_mut::<Browse>().selected = MUSICIAN;
    for role in data.professions() {
        app.world_mut()
            .resource_mut::<GameplayState>()
            .career
            .active = role;
        app.update();
        let worn = app.world().get::<CharacterSkin>(rig).unwrap();
        assert_eq!(worn.0.as_ref(), outfits.get(&role));
        let name = role.profile(&data).name.to_lowercase().replace(' ', "-");
        let path = outfits[&role].path().unwrap().path();
        assert_eq!(
            path,
            std::path::Path::new(&format!("3D/characters/textures/player/{name}.png"))
        );
        assert!(
            app.world()
                .resource::<AssetRoot>()
                .path()
                .join(path)
                .is_file()
        );
    }
}

#[test]
fn reviewing_skills_keeps_the_offer_and_selected_kit() {
    let mut app = render_fixture();
    let data = app.world().resource::<GameData>();
    let key = STUDENT.profile(data).contact.clone();
    let career = app.world().resource::<GameplayState>().career.clone();
    app.world_mut().trigger(OpenVisit {
        key,
        offers: vec![STUDENT],
        career: Box::new(career),
    });
    app.update();
    click(&mut app, Choice::Kit(Kit::Compact));
    click(&mut app, Control::Page(Page::Preparation));
    click(&mut app, Control::Back);
    let panel_navigation = app.world().resource::<PanelNavigation>();
    assert_eq!(panel_navigation.page, Page::Board);
    let browse = app.world().resource::<Browse>();
    assert_eq!(browse.selected, STUDENT);
    assert_eq!(browse.kit, Kit::Compact);
}
