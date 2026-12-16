//! Showcase page selection and footer.
use bevy::{input_focus::tab_navigation::TabIndex, prelude::*};
use civic_ui::{self as ui, NavigationSelection, UiAssets};

#[derive(Component)]
pub struct ShowcasePage(pub usize);

#[derive(Component)]
pub(crate) struct ShowcasePagination;

pub fn spawn_footer(parent: &mut ChildSpawnerCommands, assets: &UiAssets) {
    parent
        .spawn(Node {
            width: percent(100),
            flex_shrink: 0.0,
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|footer| {
            footer
                .spawn((ui::navigation_group(0), ShowcasePagination))
                .with_children(|pages| {
                    pages.spawn((ui::pagination_step(assets, "PREV", -1, 2), TabIndex(0)));
                    for index in 0..2 {
                        pages.spawn((
                            ui::pagination_item(assets, (index + 1).to_string(), index, index == 0),
                            TabIndex(0),
                        ));
                    }
                    pages.spawn((ui::pagination_step(assets, "NEXT", 1, 2), TabIndex(0)));
                });
        });
}

pub fn sync_showcase_page(
    selection: Query<
        &NavigationSelection,
        (With<ShowcasePagination>, Changed<NavigationSelection>),
    >,
    mut pages: Query<(&ShowcasePage, &mut Node)>,
) {
    let Ok(selection) = selection.single() else {
        return;
    };
    for (page, mut node) in &mut pages {
        node.display = if selection.0 == page.0 {
            Display::Flex
        } else {
            Display::None
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pagination_hides_and_restores_the_showcase() {
        let mut app = App::new();
        app.add_systems(Update, sync_showcase_page);
        let selector = app
            .world_mut()
            .spawn((ShowcasePagination, NavigationSelection(0)))
            .id();
        let content = app
            .world_mut()
            .spawn((ShowcasePage(0), Node::default()))
            .id();
        let second_page = app
            .world_mut()
            .spawn((ShowcasePage(1), Node::default()))
            .id();
        app.update();
        assert_eq!(
            app.world().get::<Node>(second_page).unwrap().display,
            Display::None
        );
        assert_eq!(
            app.world().get::<Node>(content).unwrap().display,
            Display::Flex
        );
        app.world_mut()
            .get_mut::<NavigationSelection>(selector)
            .unwrap()
            .0 = 1;
        app.update();
        assert_eq!(
            app.world().get::<Node>(content).unwrap().display,
            Display::None
        );
        assert_eq!(
            app.world().get::<Node>(second_page).unwrap().display,
            Display::Flex
        );
        app.world_mut()
            .get_mut::<NavigationSelection>(selector)
            .unwrap()
            .0 = 0;
        app.update();
        assert_eq!(
            app.world().get::<Node>(content).unwrap().display,
            Display::Flex
        );
    }
}
