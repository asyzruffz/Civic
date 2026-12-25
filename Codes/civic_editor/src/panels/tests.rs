use super::{scene_assets::*, *};
use bevy::text::EditableText;
use std::path::PathBuf;

#[test]
fn filtering_reveals_matching_files_and_ancestors_without_changing_expansion() {
    let folder = PathBuf::from("Scenes/Props");
    let mut app = App::new();
    app.init_resource::<Library>()
        .init_resource::<Search>()
        .add_systems(Update, filter);
    let input = app
        .world_mut()
        .spawn((QueryField, EditableText::new("")))
        .id();
    let parent = app
        .world_mut()
        .spawn((
            AssetRow {
                search: "scenes/props".into(),
                descendants: vec!["scenes/props/bench.scn.ron props.bench".into()],
                ancestors: vec![],
            },
            Node::default(),
        ))
        .id();
    let child = app
        .world_mut()
        .spawn((
            AssetRow {
                search: "scenes/props/bench.scn.ron props.bench".into(),
                descendants: vec![],
                ancestors: vec![folder.clone()],
            },
            Node::default(),
        ))
        .id();
    app.update();
    assert_eq!(
        app.world().get::<Node>(parent).unwrap().display,
        Display::Flex
    );
    assert_eq!(
        app.world().get::<Node>(child).unwrap().display,
        Display::None
    );
    *app.world_mut().get_mut::<EditableText>(input).unwrap() = EditableText::new("bench");
    app.update();
    assert_eq!(
        app.world().get::<Node>(parent).unwrap().display,
        Display::Flex
    );
    assert_eq!(
        app.world().get::<Node>(child).unwrap().display,
        Display::Flex
    );
    assert!(
        app.world()
            .resource::<Library>()
            .expanded_folders
            .is_empty()
    );
    *app.world_mut().get_mut::<EditableText>(input).unwrap() = EditableText::new("");
    app.world_mut()
        .resource_mut::<Library>()
        .expanded_folders
        .insert(folder);
    app.update();
    assert_eq!(
        app.world().get::<Node>(child).unwrap().display,
        Display::Flex
    );
}
